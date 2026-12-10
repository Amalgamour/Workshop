use std::fs;
use std::path::PathBuf;
use std::process::Command;
use why_collector_spike::index::build;
use why_collector_spike::page::{Card, Face};
use why_collector_spike::plain::{render, render_hits};
use why_collector_spike::typing::as_you_type;
use why_collector_spike::web::EdgeKind;
use why_collector_spike::{derive, load_dir, suggest_text};

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pages")
}

fn loaded() -> why_collector_spike::Index {
    load_dir(&fixture()).unwrap()
}

#[test]
fn sample_why_is_verbatim() {
    let index = loaded();
    let page = index.page("10.11.21.0013").unwrap();
    assert_eq!(page.whys.len(), 1);
    assert_eq!(page.whys[0].card, "what-is-my-name");
    assert_eq!(page.whys[0].why, "This is how we let the compute solve.");
}

#[test]
fn suggest_name_returns_that_why() {
    let hits = suggest_text(&loaded(), "what is my name");
    let hit = hits.iter().find(|h| h.page == "10.11.21.0013").unwrap();
    assert_eq!(hit.whys[0].why, "This is how we let the compute solve.");
    assert!(hit.matched.contains(&"name".to_string()));
    assert!(hit.hole.is_none());
}

#[test]
fn suggest_ranks_more_words_first() {
    let hits = suggest_text(&loaded(), "recipes rot");
    let pages: Vec<_> = hits.iter().map(|h| h.page.as_str()).collect();
    assert_eq!(pages[0], "10.11.21.1100");
    assert_eq!(pages[1], "10.11.21.1500");
    assert_eq!(pages[2], "10.11.21.1600");
    assert_eq!(hits[0].num, 4);
    assert_eq!(hits[0].den, 4);
    assert!(hits[2].num < hits[0].num);
}

#[test]
fn tie_breaks_by_address() {
    let hits = suggest_text(&loaded(), "recipes rot kept");
    assert_eq!(hits[0].page, "10.11.21.1100");
    assert_eq!(hits[1].page, "10.11.21.1500");
    assert_eq!(hits[0].num, hits[1].num);
}

#[test]
fn missing_04_is_a_hole() {
    let hits = suggest_text(&loaded(), "bob");
    let hit = hits.iter().find(|h| h.page == "10.11.21.1300").unwrap();
    assert!(hit.whys.is_empty());
    assert_eq!(hit.hole.as_deref(), Some("no face 04 why line"));
}

#[test]
fn missing_04_is_a_finding() {
    let index = loaded();
    assert!(index.findings.iter().any(|f| {
        f.detail.contains("card bob on face 01") && f.detail.contains("no face 04 card")
    }));
}

#[test]
fn both_ways_are_written_and_one_way_is_not_repaired() {
    let edges = derive(&loaded());
    let pair = |a, b, kind| {
        edges.iter().any(|e| e.from == a && e.to == b && e.kind == kind)
    };
    assert!(pair("10.11.21.1100", "10.11.21.0013", EdgeKind::Written));
    assert!(pair("10.11.21.0013", "10.11.21.1100", EdgeKind::Written));
    assert!(pair("10.11.21.1200", "10.11.21.1100", EdgeKind::OneWay));
    assert!(!pair("10.11.21.1100", "10.11.21.1200", EdgeKind::Written));
    assert!(!pair("10.11.21.1100", "10.11.21.1200", EdgeKind::OneWay));
}

#[test]
fn shared_word_comes_from_why_lines_only() {
    let edges = derive(&loaded());
    let shared = edges
        .iter()
        .find(|e| {
            e.kind == EdgeKind::SharedWord
                && e.from == "10.11.21.1100"
                && e.to == "10.11.21.1500"
        })
        .unwrap();
    assert_eq!(shared.words, vec!["kept".to_string(), "recipes".to_string(), "rot".to_string()]);
    assert!(edges.iter().all(|e| {
        !(e.kind == EdgeKind::SharedWord && e.from == "10.11.21.1100" && e.to == "10.11.21.1200")
    }));
}

#[test]
fn the_word_why_does_not_glue_pages() {
    let edges = derive(&loaded());
    assert!(edges.iter().all(|e| {
        !(e.kind == EdgeKind::SharedWord && e.words == vec!["why".to_string()])
    }));
    let timer = loaded().page("10.11.21.1200").unwrap().whys[0].why.clone();
    assert!(timer.to_ascii_lowercase().contains("why"));
}

#[test]
fn render_is_stable_and_says_it_is_derived() {
    let index = loaded();
    let edges = derive(&index);
    let once = render(&index, &edges);
    let twice = render(&index, &edges);
    assert_eq!(once, twice);
    assert!(once.starts_with("# why-collector derived index\n# derived from the pages. not a source."));
    assert!(once.contains("why what-is-my-name: This is how we let the compute solve."));
}

#[test]
fn old_why_disappears_when_the_page_changes() {
    let make = |why: &str| {
        let face = Face {
            path: "mem".into(),
            page: "10.11.21.1100".into(),
            face: 4,
            title: None,
            cards: vec![Card {
                key: "keep-why".into(),
                fields: vec![("why".into(), why.into())],
                body: String::new(),
            }],
        };
        build(vec![face], Vec::new())
    };
    let old = "Recipes rot when the why is not kept.";
    let new = "The reason is kept beside the steps.";
    let first = render(&make(old), &[]);
    let second = render(&make(new), &[]);
    assert!(first.contains(old));
    assert!(!second.contains(old));
    assert!(second.contains(new));
}

#[test]
fn empty_dir_matches_nothing() {
    let dir = std::env::temp_dir().join(format!("why-collector-empty-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let index = load_dir(&dir).unwrap();
    assert!(index.pages.is_empty());
    assert_eq!(render_hits(&suggest_text(&index, "name")), "no page matched\n");
    let text = render(&index, &derive(&index));
    assert!(text.contains("# none"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn filler_is_not_a_guess() {
    assert!(suggest_text(&loaded(), "the a an").is_empty());
}

#[test]
fn non_ascii_file_is_skipped() {
    let dir = std::env::temp_dir().join(format!("why-collector-ascii-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::copy(
        fixture().join("10.11.21.1600.sink.04.md"),
        dir.join("10.11.21.1600.sink.04.md"),
    )
    .unwrap();
    fs::write(dir.join("10.11.21.1400.bad.04.md"), b"## bad\nwhy: caf\xE9\n").unwrap();
    let index = load_dir(&dir).unwrap();
    assert!(index.page("10.11.21.1600").is_some());
    assert!(index.page("10.11.21.1400").is_none());
    assert!(index.findings.iter().any(|f| f.detail.contains("D04") && f.detail.contains("0xE9")));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn readme_is_ignored_and_orphan_is_a_finding() {
    let index = loaded();
    assert!(index.findings.iter().any(|f| f.path.ends_with("no-address.md")));
    assert!(index.findings.iter().all(|f| !f.path.ends_with("README.md")));
    assert!(index.pages.keys().all(|p| p.starts_with("10.11.21.")));
}

#[test]
fn typing_grows_the_web_and_keeps_the_why() {
    let index = loaded();
    let steps = as_you_type(&index, "the timer recipes");
    let words: Vec<_> = steps.iter().map(|s| s.word.as_str()).collect();
    assert_eq!(words, vec!["timer", "recipes"]);
    assert_eq!(steps[0].hits.len(), 1);
    assert_eq!(steps[0].hits[0].page, "10.11.21.1200");
    assert_eq!(steps[0].hits[0].whys[0].why, "A timer marks the pass. Why wait.");
    assert!(steps[0].edges.is_empty());
    assert!(steps[1].hits.iter().any(|h| h.page == "10.11.21.1100"));
    assert!(steps[1].hits.iter().any(|h| h.page == "10.11.21.1500"));
    assert!(steps[1].edges.iter().any(|e| {
        e.kind == EdgeKind::SharedWord && e.from == "10.11.21.1100" && e.to == "10.11.21.1500"
    }));
    let lunch = steps[1].hits.iter().find(|h| h.page == "10.11.21.1100").unwrap();
    assert_eq!(lunch.whys[0].why, index.page("10.11.21.1100").unwrap().whys[0].why);
}

#[test]
fn filler_only_typing_is_empty() {
    assert!(as_you_type(&loaded(), "the a an").is_empty());
}

#[test]
fn cli_suggest_prints_the_why() {
    let bin = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/debug/why-collector");
    let out = Command::new(&bin)
        .args(["suggest", fixture().to_str().unwrap(), "what", "is", "my", "name"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("page 10.11.21.0013"));
    assert!(stdout.contains("why what-is-my-name: This is how we let the compute solve."));
}

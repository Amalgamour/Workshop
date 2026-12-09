mod common;

use common::{Env, PG};
use std::fs;
use std::process::Command;

fn wo_sections(text: &str) -> Vec<&str> {
    text
        .lines()
        .filter(|l| l.starts_with("## "))
        .map(|l| l.trim_start_matches("## "))
        .collect()
}

#[test]
fn closed_pass_prints_work_order_sections_in_order() {
    let e = Env::checked("0413closed");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"]);
    e.held("05", "pri", &["close", PG, "1", "--as", "pri"]);
    e.ok(&["verify", PG, "--fix", "--as", "pri"]);
    let wo = fs::read_to_string(e.page().join("05.01/WORK-ORDER.md")).unwrap();
    let secs = wo_sections(&wo);
    assert_eq!(secs.len(), 8, "{wo}");
    assert_eq!(secs[0], "1 authority");
    assert!(wo.contains("```"), "return section shows recorded text:\n{wo}");
}

#[test]
fn work_order_reprint_is_stable_and_hand_edit_is_changed() {
    let e = Env::checked("0413stable");
    e.ok(&["verify", PG, "--fix", "--as", "pri"]);
    let p = e.page().join("05.01/WORK-ORDER.md");
    let a = fs::read_to_string(&p).unwrap();
    e.ok(&["verify", PG, "--fix", "--as", "pri"]);
    let b = fs::read_to_string(&p).unwrap();
    assert_eq!(a, b);
    fs::write(&p, format!("{a}\nhand edit\n")).unwrap();
    let (ok, out) = e.wf(&["verify", PG, "--as", "pri"]);
    assert!(!ok, "{out}");
    assert!(out.contains("WORK-ORDER.md") || out.contains("differ"), "{out}");
}

#[test]
fn packed_hashes_unchanged_after_work_order() {
    let e = Env::checked("0413hash");
    let prompt_before = fs::read_to_string(e.page().join("05.01/PROMPT.md")).unwrap();
    e.ok(&["verify", PG, "--fix", "--as", "pri"]);
    let prompt_after = fs::read_to_string(e.page().join("05.01/PROMPT.md")).unwrap();
    assert_eq!(prompt_before, prompt_after);
}

#[test]
fn missing_work_order_does_not_block_claim() {
    let e = Env::ready("0413old");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.held("05", "pri", &["issue", PG, "1", "--as", "pri"]);
    e.ok(&["verify", PG, "--fix", "--as", "pri"]);
    let wo = e.page().join("05.01/WORK-ORDER.md");
    assert!(wo.is_file());
    let _ = fs::remove_file(&wo);
    e.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);
}

#[test]
fn packed_unclaimed_shows_not_yet_for_claim() {
    let e = Env::ready("0413pack");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.held("05", "pri", &["issue", PG, "1", "--as", "pri"]);
    e.ok(&["verify", PG, "--fix", "--as", "pri"]);
    let wo = fs::read_to_string(e.page().join("05.01/WORK-ORDER.md")).unwrap();
    assert!(wo.contains("## 3 claim\nnot yet"), "{wo}");
}

#[test]
fn draft_without_words_prints_grant_ref_only() {
    let e = Env::ready("0413words");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.ok(&["verify", PG, "--fix", "--as", "pri"]);
    let wo = fs::read_to_string(e.page().join("05.01/WORK-ORDER.md")).unwrap();
    assert!(wo.contains("words: not quoted; grant ref only"), "{wo}");
}

#[test]
fn demo_0498_05_01_work_order_from_packs_log() {
    let root = std::env::temp_dir().join(format!("lab0413-0498-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("pages/90.50.10.0498/05.01")).unwrap();
    let repo = env!("CARGO_MANIFEST_DIR");
    let _ = Command::new("git")
        .current_dir(repo)
        .args(["fetch", "origin", "packs"])
        .status();
    let log = Command::new("git")
        .current_dir(repo)
        .args(["show", "origin/packs:pages/90.50.10.0498/log.jsonl"])
        .output()
        .expect("show log");
    assert!(log.status.success(), "{}", String::from_utf8_lossy(&log.stderr));
    fs::write(root.join("pages/90.50.10.0498/log.jsonl"), &log.stdout).unwrap();
    for rel in [
        "00.md", "01.md", "02.md", "03.md", "04.md", "05.md", "06.md", "07.md", "08.md",
        "05.01/PACK.md", "05.01/PROMPT.md", "05.01/AGENTS.md",
    ] {
        let o = Command::new("git")
            .current_dir(repo)
            .arg("show")
            .arg(format!("origin/packs:pages/90.50.10.0498/{rel}"))
            .output()
            .unwrap();
        if o.status.success() {
            let path = root.join("pages/90.50.10.0498").join(rel);
            if let Some(p) = path.parent() {
                fs::create_dir_all(p).unwrap();
            }
            fs::write(path, &o.stdout).unwrap();
        }
    }
    let e = Env { root: root.clone() };
    e.ok(&["verify", "90.50.10.0498", "--fix", "--as", "pri"]);
    let wo = fs::read_to_string(root.join("pages/90.50.10.0498/05.01/WORK-ORDER.md")).unwrap();
    assert!(wo.contains("90.50.10.0498.05.01"), "{wo}");
    assert!(wo.contains("## 6 signoff"), "{wo}");
    assert!(wo.contains("signed off: Prima") || wo.contains("outcome: passed"), "{wo}");
}
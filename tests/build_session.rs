mod common;

use common::Env;
use wf::page::Page;
use wf::prompt::{AskResult, Prompter};
use wf::build::run_with;

const PG: &str = "10.10.10.9092";

fn page_dir(e: &Env) -> std::path::PathBuf {
    e.root.join("pages").join(PG)
}

fn lock(e: &Env, face: &str, who: &str) {
    e.ok(&["lockout", PG, face, "--reason", "build", "--as", who]);
}

fn unlock(e: &Env, who: &str) {
    e.ok(&["release", PG, "--as", who]);
}

fn held(e: &Env, face: &str, who: &str, args: &[&str]) {
    lock(e, face, who);
    e.ok(args);
    unlock(e, who);
}

fn init_page_for_build(e: &Env) {
    e.ok(&[
        "init-page",
        PG,
        "--title",
        "build test",
        "--person",
        "mat",
        "--prime",
        "pri",
        "--grant",
        "src/,docs/",
        "--grant-ref",
        "t1",
        "--as",
        "mat",
    ]);
    held(
        e,
        "04",
        "pri",
        &[
            "face-write",
            PG,
            "04",
            "--section",
            "goals",
            "--text",
            "build goals",
            "--as",
            "pri",
        ],
    );
    lock(e, "01", "pri");
    e.ok(&[
        "face-write",
        PG,
        "01",
        "--text",
        "Goal: test wf build.\nDone when: checks pass.",
        "--as",
        "pri",
    ]);
    e.ok(&["face-write", PG, "06", "--text", "note", "--as", "pri"]);
    unlock(e, "pri");
}

struct BuildScript {
    lines: Vec<String>,
    i: usize,
}

impl Prompter for BuildScript {
    fn say(&mut self, _line: &str) {}
    fn ask(&mut self, prompt: &str) -> AskResult {
        let _ = prompt;
        if self.i >= self.lines.len() {
            return AskResult::Eof;
        }
        let ans = self.lines[self.i].clone();
        self.i += 1;
        AskResult::Answer(ans)
    }
}

#[test]
fn wf_build_seals_and_issues_structured_pack() {
    let e = Env::new("wf-build-one");
    init_page_for_build(&e);
    std::fs::create_dir_all(e.root.join("game/docs")).unwrap();
    std::fs::write(e.root.join("game/docs/b.md"), "b\n").unwrap();
    let script = [
        "pri",
        "prime",
        PG,
        "write",
        "practice",
        "2",
        "file-exists:docs/b.md",
        "checks pass",
        "",
        "",
        "write",
        "Doc item",
        "learn",
        "type words",
        "1",
        "small",
        "file exists",
        "file-exists:docs/b.md",
        "no",
        "yes",
    ]
    .join("\n");
    let mut pr = BuildScript {
        lines: script.lines().map(|s| s.to_string()).collect(),
        i: 0,
    };
    run_with(&e.root, &mut pr).unwrap();
    let page = Page::load(&page_dir(&e)).unwrap();
    let pass = page.pass(1).unwrap();
    assert_eq!(pass.tail, "pack");
    assert!(pass.issue.is_some(), "build session must issue the pack");
    assert!(pass.pack.is_some());
    let jobs = wf::render::jobs(&pass.fields);
    assert!(jobs.iter().any(|(id, _)| id == "w02"));
    let w01 = jobs.iter().find(|(id, _)| id == "w01").unwrap().1.clone();
    assert!(w01.contains("kind: write"), "{w01}");
    assert!(w01.contains("file: docs/b.md"), "{w01}");
}

#[test]
fn wf_build_fills_missing_faces_and_issues_pack() {
    let e = Env::new("wf-build-faces");
    e.ok(&[
        "init-page",
        PG,
        "--title",
        "build test",
        "--person",
        "mat",
        "--prime",
        "pri",
        "--grant",
        "src/,docs/",
        "--grant-ref",
        "t1",
        "--as",
        "mat",
    ]);
    std::fs::create_dir_all(e.root.join("game/docs")).unwrap();
    std::fs::write(e.root.join("game/docs/b.md"), "b\n").unwrap();
    let script = [
        "pri",
        "prime",
        PG,
        "g",
        "d",
        "goals",
        "out",
        "stop",
        "2",
        "chk",
        "dw",
        "",
        "",
        "write",
        "t",
        "r",
        "h",
        "docs/b.md",
        "s",
        "dw",
        "c",
        "no",
        "yes",
    ]
    .join("\n");
    let mut pr = BuildScript {
        lines: script.lines().map(|s| s.to_string()).collect(),
        i: 0,
    };
    run_with(&e.root, &mut pr).unwrap();
    let page = Page::load(&page_dir(&e)).unwrap();
    assert!(face_designed(&page, "01"));
    assert!(face_designed(&page, "04"));
    assert_eq!(page.pass(1).unwrap().tail, "pack");
}

fn face_designed(page: &Page, face: &str) -> bool {
    page.faces
        .get(face)
        .is_some_and(|f| !f.text.trim().is_empty())
}

#[test]
fn wf_build_refuses_open_pass_before_overview() {
    let e = Env::new("wf-build-open");
    init_page_for_build(&e);
    let f = e.root.join("pack.txt");
    std::fs::write(
        &f,
        "repo: game\nstart: main\noutcome: x\nw01: kind: note | title: n | reason: r | how: h | file: none | done when: d | check: n\nmay touch: docs/\nchecks: none\nstop if: none\ndone-when: ok.\n",
    )
    .unwrap();
    held(
        &e,
        "04",
        "pri",
        &["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"],
    );
    held(&e, "05", "pri", &["pack", PG, "1", "--as", "pri"]);
    held(&e, "05", "pri", &["issue", PG, "1", "--as", "pri"]);
    let mut pr = BuildScript {
        lines: vec!["pri".into(), "prime".into(), PG.into()],
        i: 0,
    };
    let err = run_with(&e.root, &mut pr).unwrap_err();
    assert!(err.contains("05.01") && err.contains("not closed"), "{err}");
}

#[test]
fn wf_build_refuses_out_of_set_sub_lead() {
    let e = Env::new("wf-build-refuse");
    init_page_for_build(&e);
    let mut pr = BuildScript {
        lines: vec!["sub".into(), "prime".into(), PG.into()],
        i: 0,
    };
    let err = run_with(&e.root, &mut pr).unwrap_err();
    assert!(
        err.contains("refused") || err.contains("only the Prime"),
        "{err}"
    );
}
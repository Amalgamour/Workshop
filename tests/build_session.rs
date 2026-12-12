mod common;

use common::Env;
use workstation::page::Page;
use workstation::prompt::{AskResult, Prompter};
use workstation::build::run_with;

const PG: &str = "10.10.10.9092";

fn page_dir(e: &Env) -> std::path::PathBuf {
    e.root.join("pages").join(PG)
}

fn page_lock(e: &Env, face: &str, who: &str) {
    e.ok(&["lockout", PG, face, "--reason", "build", "--as", who]);
}

fn page_unlock(e: &Env, who: &str) {
    e.ok(&["release", PG, "--as", who]);
}

fn page_held(e: &Env, face: &str, who: &str, args: &[&str]) -> String {
    page_lock(e, face, who);
    let out = e.ok(args);
    page_unlock(e, who);
    out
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
    page_held(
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
    page_lock(e, "01", "pri");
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
    page_unlock(e, "pri");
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
    let jobs = workstation::render::jobs(&pass.fields);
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
    page_held(
        &e,
        "04",
        "pri",
        &["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"],
    );
    page_held(&e, "05", "pri", &["pack", PG, "1", "--as", "pri"]);
    page_held(&e, "05", "pri", &["issue", PG, "1", "--as", "pri"]);
    let mut pr = BuildScript {
        lines: vec!["pri".into(), "prime".into(), PG.into()],
        i: 0,
    };
    let err = run_with(&e.root, &mut pr).unwrap_err();
    assert!(err.contains("05.01") && err.contains("not closed"), "{err}");
}

fn first_build_script() -> String {
    [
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
        "docs/b.md",
        "small",
        "file exists",
        "file-exists:docs/b.md",
        "no",
        "yes",
    ]
    .join("\n")
}

fn close_pass_one(e: &Env) {
    page_held(&e, "05", "bob", &["claim", PG, "1", "--as", "bob"]);
    let pg_dir = page_dir(e);
    let prompt = std::fs::read_to_string(pg_dir.join("05.01/PROMPT.md")).unwrap();
    let hash = prompt
        .lines()
        .find_map(|l| l.strip_prefix("Pack hash: "))
        .unwrap()
        .split(' ')
        .next()
        .unwrap();
    let branch = format!("pass/{PG}.05.01");
    e.git(&["checkout", "-q", "-B", &branch, "main"]);
    std::fs::write(e.root.join("game/docs/b.md"), "line\n").unwrap();
    std::fs::create_dir_all(e.root.join("game/.workshop/returns")).unwrap();
    let ret = format!(
        "pack: {hash}\ndone: practice\nchanged: A docs/b.md\nnoticed: none\nw01:\n  why: learn\n  status: done\n  did: typed\n  issues: none\nw02:\n  why: close\n  status: done\n  did: note\n  issues: none\npack review: ok\nproof: ok\ndesign review: ok\nnot done: none\nunprompted: none\noverflow: none\n"
    );
    std::fs::write(
        e.root.join(format!("game/.workshop/returns/{PG}.05.01.md")),
        ret,
    )
    .unwrap();
    e.git(&["add", "docs/b.md", ".workshop/returns/"]);
    e.git(&["commit", "-q", "-m", "work"]);
    let sha = e.git(&["rev-parse", "HEAD"]);
    e.git(&["checkout", "-q", "main"]);
    let file = format!(".workshop/returns/{PG}.05.01.md");
    page_held(
        e,
        "05",
        "bob",
        &[
            "return",
            PG,
            "1",
            "--branch",
            &branch,
            "--commit",
            &sha,
            "--file",
            &file,
            "--as",
            "bob",
        ],
    );
    page_held(
        e,
        "05",
        "cat",
        &["check", PG, "1", "--note", "fine", "--as", "cat"],
    );
    page_lock(e, "05", "pri");
    e.ok(&[
        "signoff",
        PG,
        "1",
        "--outcome",
        "passed",
        "--note",
        "ok",
        "--as",
        "pri",
    ]);
    e.ok(&["close", PG, "1", "--as", "pri"]);
    page_unlock(e, "pri");
}

#[test]
fn wf_build_issues_second_pass_after_close_and_06_note() {
    let e = Env::new("wf-build-r2");
    init_page_for_build(&e);
    std::fs::create_dir_all(e.root.join("game/docs")).unwrap();
    std::fs::write(e.root.join("game/docs/b.md"), "b\n").unwrap();
    let mut pr = BuildScript {
        lines: first_build_script()
            .lines()
            .map(|s| s.to_string())
            .collect(),
        i: 0,
    };
    run_with(&e.root, &mut pr).unwrap();
    close_pass_one(&e);
    let page = Page::load(&page_dir(&e)).unwrap();
    assert_eq!(page.pass(1).unwrap().tail, "closed");
    let script2 = [
        "pri",
        "prime",
        PG,
        "read closed 05.01 and face 04",
        "pass two",
        "none",
        "2",
        "file-exists:docs/c.md",
        "checks pass",
        "",
        "",
        "write",
        "Second doc",
        "learn",
        "type",
        "docs/c.md",
        "small",
        "exists",
        "file-exists:docs/c.md",
        "no",
        "yes",
    ]
    .join("\n");
    let mut pr2 = BuildScript {
        lines: script2.lines().map(|s| s.to_string()).collect(),
        i: 0,
    };
    run_with(&e.root, &mut pr2).unwrap();
    let page = Page::load(&page_dir(&e)).unwrap();
    assert_eq!(page.pass(2).unwrap().tail, "pack");
    assert!(page.pass(2).unwrap().issue.is_some());
    assert!(
        page.hold.is_none(),
        "wf build must not leave a session lockout held"
    );
    assert!(page
        .faces
        .get("06")
        .is_some_and(|f| f.text.contains("read closed 05.01")));
}

struct BuildSay {
    says: Vec<String>,
    lines: Vec<String>,
    i: usize,
}

impl Prompter for BuildSay {
    fn say(&mut self, line: &str) {
        self.says.push(line.to_string());
    }
    fn ask(&mut self, _prompt: &str) -> AskResult {
        if self.i >= self.lines.len() {
            return AskResult::Eof;
        }
        let ans = self.lines[self.i].clone();
        self.i += 1;
        AskResult::Answer(ans)
    }
}

fn run_build_until_pack_list(e: &Env, packed_only: bool) -> String {
    let f = e.root.join("pack.txt");
    std::fs::write(
        &f,
        "repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: b must change\ndone-when: checks pass.\n",
    )
    .unwrap();
    page_held(&e, "04", "pri", &["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"]);
    page_held(&e, "05", "pri", &["pack", PG, "1", "--as", "pri"]);
    if !packed_only {
        page_held(&e, "05", "pri", &["issue", PG, "1", "--as", "pri"]);
    }
    let mut pr = BuildSay {
        says: vec![],
        lines: vec!["pri".into(), "prime".into(), PG.into()],
        i: 0,
    };
    let _ = run_with(&e.root, &mut pr).unwrap_err();
    pr.says.join("\n")
}

#[test]
fn wf_build_existing_packs_shows_packed_tail_before_issue() {
    let e = Env::new("wf-build-packed");
    init_page_for_build(&e);
    let joined = run_build_until_pack_list(&e, true);
    assert!(joined.contains("05.01 — tail packed"), "{joined}");
}

#[test]
fn wf_build_existing_packs_shows_ready_tail_after_issue() {
    let e = Env::new("wf-build-ready");
    init_page_for_build(&e);
    let joined = run_build_until_pack_list(&e, false);
    assert!(joined.contains("05.01 — tail ready"), "{joined}");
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
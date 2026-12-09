#![allow(dead_code)]

mod common;

use common::Env;
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

const PG: &str = "10.10.10.9091";

fn lock(e: &Env, face: &str, who: &str) {
    e.ok(&["lockout", PG, face, "--reason", "work", "--as", who]);
}

fn unlock(e: &Env, who: &str) {
    e.ok(&["release", PG, "--as", who]);
}

fn held(e: &Env, face: &str, who: &str, args: &[&str]) -> String {
    lock(e, face, who);
    let out = e.ok(args);
    unlock(e, who);
    out
}

fn pipe_work(e: &Env, lines: &str) -> (bool, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_wf"));
    c.env("WF_ROOT", &e.root)
        .args(["work"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = c.spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(lines.as_bytes())
        .unwrap();
    let o = child.wait_with_output().unwrap();
    (
        o.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        ),
    )
}

fn page_dir(e: &Env) -> std::path::PathBuf {
    e.root.join("pages").join(PG)
}

fn init_ready(e: &Env) {
    e.ok(&[
        "init-page",
        PG,
        "--title",
        "practice",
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
            "practice",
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
        "Goal: practice wf work.\nDone when: checks pass.",
        "--as",
        "pri",
    ]);
    e.ok(&["face-write", PG, "06", "--text", "note", "--as", "pri"]);
    unlock(e, "pri");
}

fn draft_old(e: &Env) {
    let f = e.root.join("pack-old.txt");
    fs::write(
        &f,
        "repo: game\ntemplates: 4\nstart: main\noutcome: practice\nw01: Write docs/practice.md line\nw02: kind: note | title: learned | reason: close | how: answer | file: none | done when: done | check: none\nmay touch: docs/\nchecks: file-exists:docs/practice.md\nstop if: none\ndone-when: checks pass.\n",
    )
    .unwrap();
    held(
        e,
        "04",
        "pri",
        &["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"],
    );
    held(e, "05", "pri", &["pack", PG, "1", "--as", "pri"]);
    held(e, "05", "pri", &["issue", PG, "1", "--as", "pri"]);
}

fn draft_new(e: &Env) {
    let f = e.root.join("pack-new.txt");
    fs::write(
        &f,
        "repo: game\nstart: main\noutcome: practice\nw01: kind: build | title: Practice doc | reason: learn | how: type words | file: docs/new.md | done when: file exists | check: file-exists:docs/new.md\nw02: kind: note | title: note | reason: r | how: h | file: none | done when: d | check: n\nmay touch: docs/\nchecks: file-exists:docs/new.md\nstop if: none\ndone-when: checks pass.\n",
    )
    .unwrap();
    held(
        e,
        "04",
        "pri",
        &["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"],
    );
    held(e, "05", "pri", &["pack", PG, "1", "--as", "pri"]);
    held(e, "05", "pri", &["issue", PG, "1", "--as", "pri"]);
}

fn old_shape_script() -> String {
    [
        "bob",
        "builder",
        PG,
        "yes",
        "to practice wf work",
        "practice line one",
        "",
        "done",
        "typed into return only",
        "none",
        "learning",
        "none",
        "learned stop resume",
        "all jobs",
        "05.02",
        "none",
        "none",
        "none",
        "none",
        "docs/AXIOMS.md ok",
        "whys ok",
        "finished old pack",
        "none",
        "none",
        "none",
        "check ok",
        "yes",
    ]
    .join("\n")
    + "\n"
}

#[test]
fn work_old_shape_claim_return_and_show() {
    let e = Env::new("work-old");
    init_ready(&e);
    draft_old(&e);
    let face06_before = fs::read_to_string(page_dir(&e).join("06.md")).unwrap_or_default();
    let (ok, out) = pipe_work(&e, &old_shape_script());
    assert!(ok, "wf work failed: {out}");
    assert!(out.contains("DONE"), "{out}");
    let log = fs::read_to_string(page_dir(&e).join("log.jsonl")).unwrap();
    assert!(log.contains("\"kind\":\"claim\""), "{log}");
    assert!(log.contains("\"kind\":\"return\""), "{log}");
    let page = wf::page::Page::load(&page_dir(&e)).unwrap();
    assert_eq!(page.pass(1).unwrap().tail, "return");
    let face06_after = fs::read_to_string(page_dir(&e).join("06.md")).unwrap_or_default();
    assert_eq!(face06_before, face06_after, "face 06 must not change");
    e.ok(&["verify", PG]);
    let show = e.ok(&["show", PG, "1"]);
    assert!(show.contains("tail: return"), "{show}");
    let full = e.ok(&["show", PG, "1", "--full"]);
    assert!(full.contains("pack:"), "{full}");
    assert!(
        full.contains("practice line one"),
        "typed words must appear in return: {full}"
    );
}

#[test]
fn work_new_shape_pack() {
    let e = Env::new("work-new");
    init_ready(&e);
    draft_new(&e);
    let script2 = [
        "ann",
        "builder",
        PG,
        "yes",
        "because",
        "hello new shape",
        "",
        "done",
        "wrote doc",
        "none",
        "doing",
        "none",
        "x",
        "end",
        "next",
        "none",
        "none",
        "none",
        "none",
        "design ok",
        "review ok",
        "summary",
        "none",
        "none",
        "none",
        "proof ok",
        "yes",
    ]
    .join("\n")
        + "\n";
    let (ok2, out2) = pipe_work(&e, &script2);
    assert!(ok2, "{out2}");
    assert!(out2.contains("DONE"), "{out2}");
    let page = wf::page::Page::load(&page_dir(&e)).unwrap();
    assert_eq!(page.pass(1).unwrap().tail, "return");
}

#[test]
fn work_stop_then_resume() {
    let e = Env::new("work-stop");
    init_ready(&e);
    draft_old(&e);
    let part = ["bob", "builder", PG, "yes", "why1", "stop"].join("\n") + "\n";
    let (ok, out) = pipe_work(&e, &part);
    assert!(ok, "{out}");
    assert!(out.contains("Stopped"), "{out}");
    let resume = [
        "bob",
        "builder",
        PG,
        "yes",
        "line",
        "",
        "done",
        "did it",
        "none",
        "d",
        "n",
        "l",
        "s",
        "n",
        "none",
        "none",
        "none",
        "none",
        "design",
        "review",
        "done all",
        "none",
        "none",
        "none",
        "proof",
        "yes",
    ]
    .join("\n")
        + "\n";
    let (ok2, out2) = pipe_work(&e, &resume);
    assert!(ok2, "{out2}");
    assert!(out2.contains("DONE"), "{out2}");
}

#[test]
fn code_item_does_not_append_typed_words() {
    let e = Env::new("work-code");
    init_ready(&e);
    let f = e.root.join("pack-code.txt");
    fs::write(
        &f,
        "repo: game\nstart: main\noutcome: x\nw01: kind: build | title: code | reason: r | how: edit | file: src/a.rs | done when: ok | check: grep -q a src/a.rs\nw02: kind: note | title: n | reason: r | how: h | file: none | done when: d | check: n\nmay touch: src/a.rs\nchecks: grep -q '2' src/a.rs\nstop if: n\ndone-when: ok\n",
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
    let br = format!("pass/{PG}.05.01");
    e.git(&["checkout", "-q", "-B", &br, "main"]);
    fs::write(e.root.join("game/src/a.rs"), "a = 2\n").unwrap();
    e.git(&["add", "src/a.rs"]);
    e.git(&["commit", "-q", "-m", "pre"]);
    e.git(&["checkout", "-q", "main"]);
    let script = [
        "bob",
        "builder",
        PG,
        "yes",
        "fix constant",
        "ready",
        "done",
        "set a=2 in editor",
        "none",
        "d",
        "n",
        "l",
        "s",
        "n",
        "none",
        "none",
        "none",
        "none",
        "design",
        "review",
        "ok",
        "none",
        "none",
        "none",
        "proof",
        "yes",
    ]
    .join("\n")
        + "\n";
    let (ok, out) = pipe_work(&e, &script);
    assert!(ok, "{out}");
    let body = fs::read_to_string(e.root.join("game/src/a.rs")).unwrap();
    assert!(!body.contains("fix constant"), "typed words must not land in code file");
}

#[test]
fn eof_before_filing_records_no_return() {
    let e = Env::new("work-eof");
    init_ready(&e);
    draft_old(&e);
    let part = [
        "bob", "builder", PG, "yes", "why", "words", "", "done", "did", "none",
    ]
    .join("\n")
        + "\n";
    let (ok, _) = pipe_work(&e, &part);
    assert!(ok);
    let page = wf::page::Page::load(&page_dir(&e)).unwrap();
    assert_eq!(page.pass(1).unwrap().tail, "open");
    assert!(
        e.root
            .join(".workshop/work-sessions")
            .join(format!("{PG}.05.01.json"))
            .is_file(),
        "eof mid-job must save session"
    );
    assert!(page.hold.is_none(), "eof must release lockout");
}

#[test]
fn stop_during_pack_questions_saves_cleanly() {
    let e = Env::new("work-pack-stop");
    init_ready(&e);
    draft_old(&e);
    let part = [
        "bob",
        "builder",
        PG,
        "yes",
        "why",
        "alpha words",
        "",
        "done",
        "typed into return",
        "none",
        "d",
        "n",
        "l",
        "s",
        "n",
        "stop",
    ]
    .join("\n")
        + "\n";
    let (ok, out) = pipe_work(&e, &part);
    assert!(ok, "{out}");
    assert!(out.contains("Stopped"), "{out}");
}
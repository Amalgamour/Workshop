#![allow(dead_code)]

mod common;

use common::Env;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use workstation::prompt::{AskResult, Prompter};
use workstation::work::run_with;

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
    let mut c = Command::new(env!("CARGO_BIN_EXE_workstation"));
    c.env("WF_ROOT", &e.root)
        .args(["work-legacy"])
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
    let page = workstation::page::Page::load(&page_dir(&e)).unwrap();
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
    let page = workstation::page::Page::load(&page_dir(&e)).unwrap();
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
    struct CodeReadyPrompt {
        lines: Vec<String>,
        i: usize,
        game: std::path::PathBuf,
    }
    impl Prompter for CodeReadyPrompt {
        fn say(&mut self, _line: &str) {}
        fn ask(&mut self, _prompt: &str) -> AskResult {
            if self.i >= self.lines.len() {
                return AskResult::Eof;
            }
            let ans = self.lines[self.i].clone();
            self.i += 1;
            if ans.eq_ignore_ascii_case("ready") {
                fs::write(self.game.join("src/a.rs"), "a = 2\n").unwrap();
            }
            AskResult::Answer(ans)
        }
    }
    let mut pr = CodeReadyPrompt {
        lines: script.lines().map(|s| s.to_string()).collect(),
        i: 0,
        game: e.root.join("game"),
    };
    let r = run_with(&e.root, &mut pr);
    assert!(r.is_ok(), "{:?}", r.err());
    let body = fs::read_to_string(e.root.join("game/src/a.rs")).unwrap();
    assert!(!body.contains("fix constant"), "typed words must not land in code file");
    let page = workstation::page::Page::load(&page_dir(&e)).unwrap();
    let ret = page.pass(1).unwrap().ret.as_ref().unwrap();
    let commit = ret["commit"].as_str().unwrap();
    let names = e.git(&["show", "--name-only", "--pretty=format:", commit]);
    assert!(
        names.lines().any(|l| l == "src/a.rs"),
        "return commit must include code edit; got: {names}"
    );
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
    let page = workstation::page::Page::load(&page_dir(&e)).unwrap();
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
fn wf_check_runs_file_exists() {
    let e = Env::new("work-check-fe");
    init_ready(&e);
    draft_old(&e);
    let script = [
        "bob",
        "builder",
        PG,
        "yes",
        "why",
        "words",
        "",
        "done",
        "did",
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
        "done",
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
    let chk = held(&e, "05", "mat", &["check", PG, "1", "--as", "mat"]);
    assert!(
        chk.contains("file-exists:docs/practice.md: ok") || chk.contains("check 05.01: pass"),
        "{chk}"
    );
    assert!(!chk.contains("not found"), "{chk}");
}

fn unset_local_git_identity(game: &Path) {
    let _ = Command::new("git")
        .current_dir(game)
        .args(["config", "--local", "--unset-all", "user.name"])
        .output();
    let _ = Command::new("git")
        .current_dir(game)
        .args(["config", "--local", "--unset-all", "user.email"])
        .output();
}

#[test]
fn return_commit_without_local_git_identity() {
    let e = Env::new("work-no-id");
    unset_local_git_identity(&e.root.join("game"));
    init_ready(&e);
    draft_old(&e);
    let part = [
        "bob",
        "builder",
        PG,
        "yes",
        "why",
        "alpha",
        "",
        "done",
        "did",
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
        "done",
        "none",
        "none",
        "none",
        "proof",
        "yes",
    ]
    .join("\n")
        + "\n";
    let (ok, out) = pipe_work(&e, &part);
    assert!(ok, "{out}");
    assert!(out.contains("DONE"), "{out}");
}

#[test]
fn preexisting_in_scope_dirty_not_in_return_commit() {
    let e = Env::new("work-stranger-a");
    init_ready(&e);
    let f = e.root.join("pack-stranger.txt");
    fs::write(
        &f,
        "repo: game\ntemplates: 4\nstart: main\noutcome: practice\nw01: Write docs/practice.md line\nw02: kind: note | title: learned | reason: close | how: answer | file: none | done when: done | check: none\nmay touch: src/,docs/\nchecks: file-exists:docs/practice.md\nstop if: none\ndone-when: checks pass.\n",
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
    fs::write(e.root.join("game/src/a.rs"), "a = 999\n").unwrap();
    let script = [
        "bob", "builder", PG, "yes", "why", "line", "", "done", "did", "none", "d", "n", "l", "s",
        "n", "none", "none", "none", "none", "design", "done", "none", "none", "none", "proof", "yes",
    ]
    .join("\n")
        + "\n";
    let (ok, out) = pipe_work(&e, &script);
    assert!(ok, "{out}");
    let page = workstation::page::Page::load(&page_dir(&e)).unwrap();
    let commit = page.pass(1).unwrap().ret.as_ref().unwrap()["commit"]
        .as_str()
        .unwrap();
    let names = e.git(&["show", "--name-only", "--pretty=format:", commit]);
    assert!(
        !names.contains("src/a.rs"),
        "unchanged pre-session dirty file must not be in return commit: {names}"
    );
}

#[test]
fn return_commit_keeps_global_git_identity() {
    let e = Env::new("work-global-id");
    unset_local_git_identity(&e.root.join("game"));
    let home = e.root.join("fake-home");
    fs::create_dir_all(&home).unwrap();
    fs::write(
        home.join(".gitconfig"),
        "[user]\n\temail = global@example.com\n\tname = Global User\n",
    )
    .unwrap();
    init_ready(&e);
    draft_old(&e);
    let script = [
        "bob", "builder", PG, "yes", "why", "line", "", "done", "did", "none", "d", "n", "l", "s",
        "n", "none", "none", "none", "none", "design", "done", "none", "none", "none", "proof", "yes",
    ]
    .join("\n")
        + "\n";
    let mut c = Command::new(env!("CARGO_BIN_EXE_workstation"));
    c.env("WF_ROOT", &e.root)
        .env("HOME", &home)
        .args(["work-legacy"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = c.spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();
    let o = child.wait_with_output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let page = workstation::page::Page::load(&page_dir(&e)).unwrap();
    let commit = page.pass(1).unwrap().ret.as_ref().unwrap()["commit"]
        .as_str()
        .unwrap();
    let who = Command::new("git")
        .current_dir(e.root.join("game"))
        .args(["log", "-1", "--format=%an|%ae", commit])
        .output()
        .unwrap();
    assert!(who.status.success());
    let line = String::from_utf8_lossy(&who.stdout);
    assert_eq!(
        line.trim(),
        "Global User|global@example.com",
        "return commit should use global git identity, not worker fallback: {line}"
    );
}

#[test]
fn pre_staged_file_not_in_return_commit() {
    let e = Env::new("work-prestage");
    init_ready(&e);
    draft_old(&e);
    fs::create_dir_all(e.root.join("game/docs")).unwrap();
    fs::write(e.root.join("game/docs/staged-only.md"), "decoy\n").unwrap();
    let o = Command::new("git")
        .current_dir(e.root.join("game"))
        .args(["add", "docs/staged-only.md"])
        .output()
        .unwrap();
    assert!(o.status.success());
    struct StageOnFilePrompt {
        lines: Vec<String>,
        i: usize,
    }
    impl Prompter for StageOnFilePrompt {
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
    let script = [
        "bob",
        "builder",
        PG,
        "yes",
        "why",
        "line",
        "",
        "done",
        "did",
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
        "done",
        "none",
        "none",
        "none",
        "proof",
        "yes",
    ]
    .join("\n");
    let mut pr = StageOnFilePrompt {
        lines: script.lines().map(|s| s.to_string()).collect(),
        i: 0,
    };
    run_with(&e.root, &mut pr).unwrap();
    let page = workstation::page::Page::load(&page_dir(&e)).unwrap();
    let commit = page.pass(1).unwrap().ret.as_ref().unwrap()["commit"]
        .as_str()
        .unwrap();
    let names = e.git(&["show", "--name-only", "--pretty=format:", commit]);
    assert!(
        !names.contains("staged-only.md"),
        "return commit must not pick up pre-staged decoy: {names}"
    );
    let staged = e.git(&["diff", "--cached", "--name-only"]);
    assert!(
        staged.contains("docs/staged-only.md"),
        "pre-staged file should remain staged: {staged}"
    );
}

#[test]
fn unnamed_in_scope_file_in_return_commit() {
    let e = Env::new("work-unnamed");
    init_ready(&e);
    let f = e.root.join("pack-src.txt");
    fs::write(
        &f,
        "repo: game\nstart: main\noutcome: x\nw01: kind: build | title: code | reason: r | how: edit | file: src/a.rs | done when: ok | check: grep -q a src/a.rs\nw02: kind: note | title: n | reason: r | how: h | file: none | done when: d | check: n\nmay touch: src/\nchecks: grep -q a src/a.rs\nstop if: n\ndone-when: ok\n",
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
    struct ExtraFilePrompt {
        lines: Vec<String>,
        i: usize,
        game: std::path::PathBuf,
        done: bool,
    }
    impl Prompter for ExtraFilePrompt {
        fn say(&mut self, _line: &str) {}
        fn ask(&mut self, prompt: &str) -> AskResult {
            if prompt.starts_with("> ") && !self.done {
                fs::write(self.game.join("src/a.rs"), "a = 2\n").unwrap();
                fs::write(self.game.join("src/extra-unnamed.rs"), "pub fn x() {}\n").unwrap();
                self.done = true;
            }
            if self.i >= self.lines.len() {
                return AskResult::Eof;
            }
            let ans = self.lines[self.i].clone();
            self.i += 1;
            AskResult::Answer(ans)
        }
    }
    let script = [
        "bob", "builder", PG, "yes", "why", "ready", "done", "did", "none", "d", "n", "l", "s",
        "n", "none", "none", "none", "none", "design", "ok", "none", "none", "none", "proof", "yes",
    ]
    .join("\n");
    let mut pr = ExtraFilePrompt {
        lines: script.lines().map(|s| s.to_string()).collect(),
        i: 0,
        game: e.root.join("game"),
        done: false,
    };
    run_with(&e.root, &mut pr).unwrap();
    let page = workstation::page::Page::load(&page_dir(&e)).unwrap();
    let commit = page.pass(1).unwrap().ret.as_ref().unwrap()["commit"]
        .as_str()
        .unwrap();
    let names = e.git(&["show", "--name-only", "--pretty=format:", commit]);
    assert!(
        names.contains("src/extra-unnamed.rs"),
        "new in-scope file must be in return commit: {names}"
    );
}

#[test]
fn collapsed_untracked_in_scope_file_stays_out_of_return() {
    let e = Env::new("work-collapsed-sub");
    init_ready(&e);
    fs::create_dir_all(e.root.join("game/docs/sub")).unwrap();
    fs::write(e.root.join("game/docs/sub/p.md"), "pre-existing\n").unwrap();
    fs::write(e.root.join("game/docs/pre.md"), "also untouched\n").unwrap();
    draft_old(&e);
    let script = [
        "bob", "builder", PG, "yes", "why", "only practice", "", "done", "did", "none", "d", "n",
        "l", "s", "n", "none", "none", "none", "none", "design", "ok", "none", "none", "none",
        "proof", "yes",
    ]
    .join("\n")
        + "\n";
    let (ok, out) = pipe_work(&e, &script);
    assert!(ok, "{out}");
    let page = workstation::page::Page::load(&page_dir(&e)).unwrap();
    let commit = page.pass(1).unwrap().ret.as_ref().unwrap()["commit"]
        .as_str()
        .unwrap();
    let names = e.git(&["show", "--name-only", "--pretty=format:", commit]);
    assert!(
        names.contains("docs/practice.md"),
        "session doc must be committed: {names}"
    );
    assert!(
        !names.contains("docs/sub/p.md"),
        "untouched file in collapsed untracked dir must not leak: {names}"
    );
    assert!(
        !names.contains("docs/pre.md"),
        "untouched file under collapsed docs/ must not leak: {names}"
    );
}

#[test]
fn first_filing_does_not_warn_about_workshop() {
    let e = Env::new("work-no-workshop-warn");
    init_ready(&e);
    draft_old(&e);
    struct Capture {
        lines: Vec<String>,
        i: usize,
        out: Vec<String>,
    }
    impl Prompter for Capture {
        fn say(&mut self, line: &str) {
            self.out.push(line.to_string());
        }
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
    let script = [
        "bob", "builder", PG, "yes", "why", "words", "", "done", "did", "none", "d", "n", "l", "s",
        "n", "none", "none", "none", "none", "design", "ok", "none", "none", "none", "proof", "yes",
    ]
    .join("\n");
    let mut pr = Capture {
        lines: script.lines().map(|s| s.to_string()).collect(),
        i: 0,
        out: Vec::new(),
    };
    run_with(&e.root, &mut pr).unwrap();
    let joined = pr.out.join("\n");
    assert!(
        !joined.contains(".workshop/ changed during this session"),
        "false .workshop warning on first filing: {joined}"
    );
}

#[test]
fn outside_may_touch_warns_and_return_still_files() {
    let e = Env::new("work-outside");
    init_ready(&e);
    draft_old(&e);
    struct OutsidePrompt {
        lines: Vec<String>,
        i: usize,
        game: std::path::PathBuf,
        done: bool,
        out: Vec<String>,
    }
    impl Prompter for OutsidePrompt {
        fn say(&mut self, line: &str) {
            self.out.push(line.to_string());
        }
        fn ask(&mut self, prompt: &str) -> AskResult {
            if prompt.starts_with("> ") && !self.done {
                fs::create_dir_all(self.game.join("build")).unwrap();
                fs::write(self.game.join("build/o.txt"), "junk\n").unwrap();
                self.done = true;
            }
            if self.i >= self.lines.len() {
                return AskResult::Eof;
            }
            let ans = self.lines[self.i].clone();
            self.i += 1;
            AskResult::Answer(ans)
        }
    }
    let script = [
        "bob", "builder", PG, "yes", "why", "words", "", "done", "did", "none", "d", "n", "l", "s",
        "n", "none", "none", "none", "none", "design", "ok", "none", "none", "none", "proof", "yes",
    ]
    .join("\n");
    let mut pr = OutsidePrompt {
        lines: script.lines().map(|s| s.to_string()).collect(),
        i: 0,
        game: e.root.join("game"),
        done: false,
        out: Vec::new(),
    };
    let out = run_with(&e.root, &mut pr);
    assert!(out.is_ok(), "{:?}", out.err());
    let page = workstation::page::Page::load(&page_dir(&e)).unwrap();
    assert_eq!(page.pass(1).unwrap().tail, "return");
    let joined = pr.out.join("\n");
    assert!(
        joined.contains("outside may touch"),
        "expected warning: {joined}"
    );
    let commit = page.pass(1).unwrap().ret.as_ref().unwrap()["commit"]
        .as_str()
        .unwrap();
    let names = e.git(&["show", "--name-only", "--pretty=format:", commit]);
    assert!(!names.contains("build/o.txt"), "{names}");
}

#[test]
fn resume_adds_more_typed_lines_without_duplicating() {
    let e = Env::new("work-resume-type");
    init_ready(&e);
    draft_old(&e);
    let part = ["bob", "builder", PG, "yes", "why", "line one", "stop"].join("\n") + "\n";
    let (ok, _) = pipe_work(&e, &part);
    assert!(ok);
    let resume = [
        "bob", "builder", PG, "yes", "line two", "", "done", "did", "none", "d", "n", "l", "s", "n",
        "none", "none", "none", "none", "design", "ok", "none", "none", "none", "proof", "yes",
    ]
    .join("\n")
        + "\n";
    let (ok2, _) = pipe_work(&e, &resume);
    assert!(ok2);
    let body = fs::read_to_string(e.root.join("game/docs/practice.md")).unwrap();
    assert!(body.contains("line one"), "{body}");
    assert!(body.contains("line two"), "{body}");
    assert_eq!(body.matches("line one").count(), 1, "{body}");
    assert!(
        !body.contains("line one\n\nline two"),
        "resume must not insert a blank line between old and new text: {body:?}"
    );
}

fn draft_code_new_rs(e: &Env) {
    let f = e.root.join("pack-code-new.txt");
    fs::write(
        &f,
        "repo: game\nstart: main\noutcome: x\nw01: kind: build | title: add | reason: r | how: add new.rs | file: src/new.rs | done when: ok | check: file-exists:src/new.rs\nw02: kind: note | title: n | reason: r | how: h | file: none | done when: d | check: n\nmay touch: src/\nchecks: file-exists:src/new.rs\nstop if: n\ndone-when: ok\n",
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
}

#[test]
fn stop_resume_clean_start_puts_session_file_in_commit() {
    let e = Env::new("work-stop-resume-file");
    init_ready(&e);
    draft_code_new_rs(&e);
    let part = ["bob", "builder", PG, "yes", "why", "stop"].join("\n") + "\n";
    let (ok, out) = pipe_work(&e, &part);
    assert!(ok, "{out}");
    assert!(out.contains("Stopped"), "{out}");
    fs::write(e.root.join("game/src/new.rs"), "pub fn new_fn() {}\n").unwrap();
    let resume = [
        "bob", "builder", PG, "yes", "ready", "done", "did", "none", "d", "n", "l", "s", "n",
        "none", "none", "none", "none", "design", "ok", "none", "none", "none", "proof", "yes",
    ]
    .join("\n")
        + "\n";
    let (ok2, out2) = pipe_work(&e, &resume);
    assert!(ok2, "{out2}");
    let page = workstation::page::Page::load(&page_dir(&e)).unwrap();
    let commit = page.pass(1).unwrap().ret.as_ref().unwrap()["commit"]
        .as_str()
        .unwrap();
    let names = e.git(&["show", "--name-only", "--pretty=format:", commit]);
    assert!(
        names.contains("src/new.rs"),
        "file created after stop on clean tree must be in return commit: {names}"
    );
}

#[test]
fn stop_resume_doc_mid_typing_files_document() {
    let e = Env::new("work-stop-resume-doc");
    init_ready(&e);
    draft_old(&e);
    let part = ["bob", "builder", PG, "yes", "why", "first bit", "stop"].join("\n") + "\n";
    let (ok, out) = pipe_work(&e, &part);
    assert!(ok, "{out}");
    let resume = [
        "bob", "builder", PG, "yes", "second bit", "", "done", "did", "none", "d", "n", "l", "s",
        "n", "none", "none", "none", "none", "design", "ok", "none", "none", "none", "proof", "yes",
    ]
    .join("\n")
        + "\n";
    let (ok2, out2) = pipe_work(&e, &resume);
    assert!(ok2, "{out2}");
    let page = workstation::page::Page::load(&page_dir(&e)).unwrap();
    let commit = page.pass(1).unwrap().ret.as_ref().unwrap()["commit"]
        .as_str()
        .unwrap();
    let names = e.git(&["show", "--name-only", "--pretty=format:", commit]);
    assert!(
        names.contains("docs/practice.md"),
        "document from mid-typing resume must be committed: {names}"
    );
}

#[test]
fn new_file_inside_untracked_subdir_in_commit() {
    let e = Env::new("work-untracked-sub");
    init_ready(&e);
    fs::create_dir_all(e.root.join("game/src/sub")).unwrap();
    let f = e.root.join("pack-sub.txt");
    fs::write(
        &f,
        "repo: game\nstart: main\noutcome: x\nw01: kind: build | title: code | reason: r | how: edit | file: src/a.rs | done when: ok | check: grep -q a src/a.rs\nw02: kind: note | title: n | reason: r | how: h | file: none | done when: d | check: n\nmay touch: src/\nchecks: grep -q nested src/sub/nested.rs\nstop if: n\ndone-when: ok\n",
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
    struct SubPrompt {
        lines: Vec<String>,
        i: usize,
        game: std::path::PathBuf,
        done: bool,
    }
    impl Prompter for SubPrompt {
        fn say(&mut self, _line: &str) {}
        fn ask(&mut self, prompt: &str) -> AskResult {
            if prompt.starts_with("> ") && !self.done {
                fs::write(self.game.join("src/a.rs"), "a = 2\n").unwrap();
                fs::write(self.game.join("src/sub/nested.rs"), "nested\n").unwrap();
                self.done = true;
            }
            if self.i >= self.lines.len() {
                return AskResult::Eof;
            }
            let ans = self.lines[self.i].clone();
            self.i += 1;
            AskResult::Answer(ans)
        }
    }
    let script = [
        "bob", "builder", PG, "yes", "why", "ready", "done", "did", "none", "d", "n", "l", "s",
        "n", "none", "none", "none", "none", "design", "ok", "none", "none", "none", "proof", "yes",
    ]
    .join("\n");
    let mut pr = SubPrompt {
        lines: script.lines().map(|s| s.to_string()).collect(),
        i: 0,
        game: e.root.join("game"),
        done: false,
    };
    run_with(&e.root, &mut pr).unwrap();
    let page = workstation::page::Page::load(&page_dir(&e)).unwrap();
    let commit = page.pass(1).unwrap().ret.as_ref().unwrap()["commit"]
        .as_str()
        .unwrap();
    let names = e.git(&["show", "--name-only", "--pretty=format:", commit]);
    assert!(
        names.contains("src/sub/nested.rs"),
        "file inside initially-untracked dir must be in return commit: {names}"
    );
}

#[test]
fn invalid_job_status_is_reasked() {
    let e = Env::new("work-status-valid");
    init_ready(&e);
    draft_old(&e);
    let script = [
        "bob", "builder", PG, "yes", "why", "words", "", "banana", "done", "did", "none", "d",
        "n", "l", "s", "n", "none", "none", "none", "none", "design", "ok", "none", "none", "none",
        "proof", "yes",
    ]
    .join("\n")
        + "\n";
    let (ok, out) = pipe_work(&e, &script);
    assert!(ok, "{out}");
    let page = workstation::page::Page::load(&page_dir(&e)).unwrap();
    assert_eq!(page.pass(1).unwrap().tail, "return");
}

#[test]
fn invalid_pack_typo_is_reasked() {
    let e = Env::new("work-pack-typo-valid");
    init_ready(&e);
    draft_old(&e);
    let script = [
        "bob", "builder", PG, "yes", "why", "words", "", "done", "did", "none", "d", "n", "l", "s",
        "n", "none", "none", "none", "none", "design", "ok", "none", "none", "yes", "none", "proof",
        "yes",
    ]
    .join("\n")
        + "\n";
    let (ok, out) = pipe_work(&e, &script);
    assert!(ok, "{out}");
    let page = workstation::page::Page::load(&page_dir(&e)).unwrap();
    assert_eq!(page.pass(1).unwrap().tail, "return");
}

#[test]
fn deleted_untracked_at_start_not_passed_to_git_add() {
    let e = Env::new("work-del-untracked");
    init_ready(&e);
    draft_old(&e);
    fs::create_dir_all(e.root.join("game/docs/sub")).unwrap();
    fs::write(e.root.join("game/docs/sub/p.md"), "p\n").unwrap();
    fs::write(e.root.join("game/docs/sub/q.md"), "q\n").unwrap();
    let part = ["bob", "builder", PG, "yes", "why", "one line", "stop"].join("\n") + "\n";
    let (ok, out) = pipe_work(&e, &part);
    assert!(ok, "{out}");
    fs::remove_file(e.root.join("game/docs/sub/q.md")).unwrap();
    fs::write(e.root.join("game/docs/sub/p.md"), "p edited\n").unwrap();
    let resume = [
        "bob", "builder", PG, "yes", "", "done", "did", "none", "d", "n", "l", "s", "n", "none",
        "none", "none", "none", "design", "done", "none", "none", "none", "proof", "yes",
    ]
    .join("\n")
        + "\n";
    let (ok, out) = pipe_work(&e, &resume);
    assert!(ok, "{out}");
    let page = workstation::page::Page::load(&page_dir(&e)).unwrap();
    assert_eq!(page.pass(1).unwrap().tail, "return");
}

#[test]
fn deleted_tracked_in_scope_can_still_file_return() {
    let e = Env::new("work-del-tracked");
    init_ready(&e);
    fs::create_dir_all(e.root.join("game/docs/sub")).unwrap();
    fs::write(e.root.join("game/docs/sub/t.md"), "t\n").unwrap();
    e.git(&["add", "docs/sub/t.md"]);
    e.git(&["commit", "-q", "-m", "add t"]);
    draft_old(&e);
    let part = ["bob", "builder", PG, "yes", "why", "one line", "stop"].join("\n") + "\n";
    let (ok, out) = pipe_work(&e, &part);
    assert!(ok, "{out}");
    fs::remove_file(e.root.join("game/docs/sub/t.md")).unwrap();
    let resume = [
        "bob", "builder", PG, "yes", "", "done", "did", "none", "d", "n", "l", "s", "n", "none",
        "none", "none", "none", "design", "done", "none", "none", "none", "proof", "yes",
    ]
    .join("\n")
        + "\n";
    let (ok, out) = pipe_work(&e, &resume);
    assert!(ok, "{out}");
    let page = workstation::page::Page::load(&page_dir(&e)).unwrap();
    assert_eq!(page.pass(1).unwrap().tail, "return");
    let ret = page.pass(1).unwrap().ret.as_ref().unwrap();
    let commit = ret["commit"].as_str().unwrap();
    let names = e.git(&["show", "--name-status", "--pretty=format:", commit]);
    assert!(
        names.contains("D\tdocs/sub/t.md") || names.contains("D docs/sub/t.md"),
        "expected deletion staged; got: {names}"
    );
    let rfile = page.pass(1).unwrap().pack.as_ref().map(|pk| pk["return_file"].as_str().unwrap());
    let rfile = rfile.expect("return_file");
    let body = fs::read_to_string(e.root.join("game").join(rfile)).unwrap();
    assert!(
        body.lines()
            .any(|l| l.starts_with("changed:") && l.contains('D') && l.contains("docs/sub/t.md")),
        "changed line should list deletion: {body}"
    );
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
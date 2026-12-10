//! Hostile findings from the Dec 10 fire sale.
//!
//! The tests below are ignored so `cargo test --tests` stays green.
//! Each ignored test asserts the safe behavior. It fails while the defect is present.
//! Run one with: `cargo test --test firesale_hostile -- --ignored --exact <name> --nocapture`

mod common;

use common::Env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const PG: &str = "10.10.10.9091";

fn wf(root: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_wf"))
        .env("WF_ROOT", root)
        .args(args)
        .output()
        .unwrap();
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

fn wf_ok(root: &Path, args: &[&str]) -> String {
    let (ok, out) = wf(root, args);
    assert!(ok, "wf {args:?} failed: {out}");
    out
}

fn wf_in(root: &Path, args: &[&str], stdin: &str) -> (bool, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_wf"))
        .env("WF_ROOT", root)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

fn held(root: &Path, face: &str, who: &str, args: &[&str]) -> String {
    wf_ok(root, &["lockout", PG, face, "--reason", "firesale", "--as", who]);
    let out = wf_ok(root, args);
    wf_ok(root, &["release", PG, "--as", who]);
    out
}

fn kit(name: &str) -> Env {
    let e = Env::new(name);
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
        &e.root,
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
    wf_ok(&e.root, &["lockout", PG, "01", "--reason", "firesale", "--as", "pri"]);
    wf_ok(
        &e.root,
        &[
            "face-write",
            PG,
            "01",
            "--text",
            "Goal: practice.\nDone when: checks pass.",
            "--as",
            "pri",
        ],
    );
    wf_ok(&e.root, &["face-write", PG, "06", "--text", "note", "--as", "pri"]);
    wf_ok(&e.root, &["release", PG, "--as", "pri"]);
    fs::create_dir_all(e.root.join("game/docs")).unwrap();
    e
}

fn issue(root: &Path, pack: &str) {
    let path = root.join("pack.txt");
    fs::write(&path, pack).unwrap();
    let file = path.to_str().unwrap();
    held(root, "04", "pri", &["draft", PG, "--file", file, "--as", "pri"]);
    held(root, "05", "pri", &["pack", PG, "1", "--as", "pri"]);
    held(root, "05", "pri", &["issue", PG, "1", "--as", "pri"]);
}

fn pack_body(file: &str, checks: &str, may: &str, repo: &str) -> String {
    format!(
        "repo: {repo}\nstart: main\noutcome: hostile\nw01: kind: write | title: T | reason: r | how: type words | file: {file} | done when: exists | check: {checks}\nw02: kind: note | title: note | reason: r | how: h | file: none | done when: d | check: n\nmay touch: {may}\nchecks: {checks}\nstop if: none\ndone-when: checks pass.\n"
    )
}

fn work_script(name: &str, words: &str) -> String {
    format!(
        "{name}\nworker\n{PG}\nyes\nbecause\n{words}\n\ndone\ndid the thing\nnone\ndoing\nnothing\nlearned\nstopped\nnext\nnone\nnone\nnone\nnone\ncompared\nwhys\nsum\nnone\nyes\n"
    )
}

#[test]
fn help_runs() {
    let (ok, out) = wf(Path::new("."), &["help"]);
    assert!(ok, "{out}");
    assert!(out.contains("wf"), "{out}");
}

#[test]
#[ignore = "firesale: job file ../ is written outside the repo"]
fn job_file_dotdot_is_not_written_outside_the_repo() {
    let e = kit("dotdot");
    issue(
        &e.root,
        &pack_body("../outside.md", "file-exists:../outside.md", "docs/", "game"),
    );
    let (ok, out) = wf_in(&e.root, &["work"], &work_script("Matthew", "ESCAPED"));
    assert!(ok, "{out}");
    let outside = e.root.join("outside.md");
    assert!(
        !outside.exists(),
        "wrote outside the repo: {}",
        outside.display()
    );
}

#[test]
#[ignore = "firesale: an absolute job file is written outside the kit"]
fn absolute_job_file_is_not_written() {
    let e = kit("absfile");
    let marker: PathBuf = std::env::temp_dir().join(format!("wf-firesale-abs-{}.md", std::process::id()));
    let _ = fs::remove_file(&marker);
    let path = marker.display().to_string();
    issue(
        &e.root,
        &pack_body(&path, &format!("file-exists:{path}"), "docs/", "game"),
    );
    let (_ok, out) = wf_in(&e.root, &["work"], &work_script("Matthew", "ABS"));
    assert!(!marker.exists(), "wrote {path}. work said: {out}");
}

#[test]
#[ignore = "firesale: may touch docs/../../ is treated as inside the grant"]
fn may_touch_dotdot_is_outside_the_grant() {
    let e = kit("maytouch");
    let path = e.root.join("pack.txt");
    fs::write(
        &path,
        pack_body("docs/new.md", "file-exists:docs/new.md", "docs/../../", "game"),
    )
    .unwrap();
    let file = path.to_str().unwrap();
    held(&e.root, "04", "pri", &["draft", PG, "--file", file, "--as", "pri"]);
    wf_ok(&e.root, &["lockout", PG, "05", "--reason", "firesale", "--as", "pri"]);
    let (ok, out) = wf(&e.root, &["pack", PG, "1", "--as", "pri"]);
    assert!(
        !ok && out.contains("outside the grant"),
        "pack should refuse docs/../../: {out}"
    );
}

#[test]
#[ignore = "firesale: file-exists with ../ can pass on a file outside the commit"]
fn check_file_exists_stays_inside_the_returned_tree() {
    let e = kit("exists");
    issue(
        &e.root,
        &pack_body(
            "docs/new.md",
            "file-exists:../../../../../../etc/passwd",
            "docs/",
            "game",
        ),
    );
    let (ok, out) = wf_in(&e.root, &["work"], &work_script("Matthew", "hello"));
    assert!(ok, "{out}");
    wf_ok(&e.root, &["lockout", PG, "05", "--reason", "check", "--as", "chk"]);
    let (cok, cout) = wf(
        &e.root,
        &["check", PG, "1", "--note", "looks fine", "--as", "chk"],
    );
    assert!(
        !cout.contains("check 05.01: pass"),
        "check passed by reading outside the tree (exit ok={cok}): {cout}"
    );
}

#[test]
#[ignore = "firesale: matthew can check a return claimed by Matthew"]
fn checker_name_matches_the_builder_ignoring_ascii_case() {
    let e = kit("case");
    issue(
        &e.root,
        &pack_body("docs/new.md", "file-exists:docs/new.md", "docs/", "game"),
    );
    let (ok, out) = wf_in(&e.root, &["work"], &work_script("Matthew", "hello"));
    assert!(ok, "{out}");
    wf_ok(&e.root, &["lockout", PG, "05", "--reason", "check", "--as", "matthew"]);
    let (cok, cout) = wf(
        &e.root,
        &["check", PG, "1", "--note", "looks fine", "--as", "matthew"],
    );
    assert!(
        !cok && cout.contains("may not check"),
        "case-shifted name was allowed to check: {cout}"
    );
}

#[test]
#[ignore = "firesale: a blank worker name can claim and file"]
fn blank_worker_name_is_refused() {
    let e = kit("blank");
    issue(
        &e.root,
        &pack_body("docs/new.md", "file-exists:docs/new.md", "docs/", "game"),
    );
    let (ok, out) = wf_in(&e.root, &["work"], &work_script(" ", "hello"));
    assert!(!ok && !out.contains("claimed"), "blank name was accepted: {out}");
}

#[test]
#[ignore = "firesale: wf show --full prints a raw ESC from the return"]
fn show_full_escapes_a_control_character() {
    let e = kit("esc");
    issue(
        &e.root,
        &pack_body("docs/new.md", "file-exists:docs/new.md", "docs/", "game"),
    );
    let words = format!("hello{}world", '\u{1b}');
    let (ok, out) = wf_in(&e.root, &["work"], &work_script("Matthew", &words));
    assert!(ok, "{out}");
    let (sok, sout) = wf(&e.root, &["show", PG, "05.01", "--full"]);
    assert!(sok, "{sout}");
    assert!(
        !sout.contains('\u{1b}'),
        "show --full contains a raw ESC byte"
    );
    assert!(
        sout.contains("\\u{1b}"),
        "show --full did not escape the byte: {sout}"
    );
}

#[test]
#[ignore = "firesale: wf check exits 0 when the verdict is fail"]
fn failed_check_exits_nonzero() {
    let e = kit("checkexit");
    issue(
        &e.root,
        &pack_body("docs/new.md", "file-exists:docs/missing.md", "docs/", "game"),
    );
    let (ok, out) = wf_in(&e.root, &["work"], &work_script("Matthew", "hello"));
    assert!(ok, "{out}");
    wf_ok(&e.root, &["lockout", PG, "05", "--reason", "check", "--as", "chk"]);
    let (cok, cout) = wf(
        &e.root,
        &["check", PG, "1", "--note", "looks fine", "--as", "chk"],
    );
    assert!(
        cout.contains("check 05.01: fail"),
        "expected a fail verdict: {cout}"
    );
    assert!(!cok, "fail verdict still exited 0: {cout}");
}

#[test]
#[ignore = "firesale: empty GIT_AUTHOR_NAME overrides wf's per-commit identity"]
fn empty_author_env_still_files_the_return() {
    let e = kit("emptyauthor");
    issue(
        &e.root,
        &pack_body("docs/new.md", "file-exists:docs/new.md", "docs/", "game"),
    );
    let mut child = Command::new(env!("CARGO_BIN_EXE_wf"))
        .env("WF_ROOT", &e.root)
        .env("GIT_AUTHOR_NAME", "")
        .env("GIT_AUTHOR_EMAIL", "")
        .env("GIT_COMMITTER_NAME", "")
        .env("GIT_COMMITTER_EMAIL", "")
        .args(["work"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(work_script("Matthew", "hello").as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.status.success() && !text.contains("empty ident"),
        "empty author env blocked the return: {text}"
    );
}

#[test]
#[ignore = "firesale: a corrupt session file strands the open claim"]
fn corrupt_session_no_does_not_strand_the_claim() {
    let e = kit("badsession");
    issue(
        &e.root,
        &pack_body("docs/new.md", "file-exists:docs/new.md", "docs/", "game"),
    );
    let stop = format!("Matthew\nworker\n{PG}\nyes\nbecause\nstop\n");
    let (ok, out) = wf_in(&e.root, &["work"], &stop);
    assert!(ok, "{out}");
    let sess = e
        .root
        .join(".workshop/work-sessions")
        .join(format!("{PG}.05.01.json"));
    fs::write(&sess, "{not json").unwrap();
    let no = format!("Matthew\nworker\n{PG}\nno\n");
    let (_ok, out) = wf_in(&e.root, &["work"], &no);
    assert!(
        !out.contains("Nothing ready"),
        "saying no stranded the claim: {out}"
    );
}

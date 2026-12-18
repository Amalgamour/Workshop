//! Page 90.50.10.0424. Book board lines show claimed by, the active lock, step and next.
//! Grant: src/board.rs, tests/page_0424.rs. Windows-safe: no std::os::unix;
//! no check command that is only true, grep or test.

mod common;

use common::{Env, PG};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;

/// Pre-lockout log with exactly four entries (init + three faces), title `t`.
/// Proves the book-line prefix `"  10.10.10.0401  t  entries 4"` that Env::ready
/// can no longer show after lockout entries (known at start; see wf book_board lock).
fn write_four_entry_page(dir: &PathBuf) {
    fs::create_dir_all(dir).unwrap();
    let init = serde_json::json!({
        "address": PG, "title": "t", "person": "mat", "prime": "pri",
        "grant": ["src/"], "grant_ref": "t1"
    });
    let faces = [
        serde_json::json!({"face": "04", "mode": "section", "section": "goals", "text": "a works"}),
        serde_json::json!({"face": "01", "mode": "replace", "section": "", "text": "Goal: a.\nDone when: checks pass."}),
        serde_json::json!({"face": "06", "mode": "replace", "section": "", "text": "read 04"}),
    ];
    let mut prev = "0".to_string();
    let mut text = String::new();
    let mut push = |kind: &str, data: serde_json::Value, seq: usize| {
        let v = serde_json::json!({
            "seq": seq, "actor": "pri", "role": "prime", "kind": kind,
            "data": data, "prev": prev, "time_s": 1_795_456_800u64
        });
        let line = v.to_string();
        prev = Sha256::digest(line.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
        text.push_str(&line);
        text.push('\n');
    };
    push("init", init, 1);
    for (i, data) in faces.into_iter().enumerate() {
        push("face", data, i + 2);
    }
    fs::write(dir.join("log.jsonl"), text).unwrap();
}

fn book_line(e: &Env) -> String {
    let out = e.ok(&["board"]);
    out.lines()
        .find(|l| l.contains(PG) && !l.contains("unreadable"))
        .unwrap_or_else(|| panic!("no readable book line for {PG} in:\n{out}"))
        .to_string()
}

#[test]
fn ready_page_with_no_pass_shows_holder_step_none_and_draft_next() {
    let e = Env::ready("0424-ready");
    let line = book_line(&e);
    assert!(line.contains("  10.10.10.0401  t  entries "), "{line}");
    assert!(line.contains("| claimed by none |"), "{line}");
    assert!(!line.contains("lock held by"), "{line}");
    assert!(!line.contains("holder"), "{line}");
    assert!(line.contains("| step none |"), "{line}");
    assert!(line.contains("| next: Prime writes a 06 note, then ws draft 10.10.10.0401 |"), "{line}");
    assert!(line.contains("ws draft"), "{line}");
}

#[test]
fn prefix_still_starts_with_addr_title_entries_4() {
    let e = Env::new("0424-prefix4");
    write_four_entry_page(&e.root.join("pages").join(PG));
    let out = e.ok(&["board"]);
    assert!(out.contains("  10.10.10.0401  t  entries 4"), "{out}");
    let line = book_line(&e);
    assert!(line.starts_with("  10.10.10.0401  t  entries 4"), "{line}");
    assert!(line.contains("| claimed by none |"), "{line}");
    assert!(!line.contains("lock held by"), "{line}");
    assert!(!line.contains("holder"), "{line}");
    assert!(line.contains("| step none |"), "{line}");
}

#[test]
fn after_pack_before_claim_holder_none_step_pack() {
    let e = Env::ready("0424-pack");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let line = book_line(&e);
    assert!(line.contains("| claimed by none |"), "{line}");
    assert!(!line.contains("lock held by"), "{line}");
    assert!(!line.contains("holder"), "{line}");
    assert!(line.contains("| step packed |"), "{line}");
    assert!(line.contains("ws issue"), "{line}");
}

#[test]
fn board_ready_next_says_issue_or_claim_after_issue() {
    let e = Env::ready("0424-ready-next");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
  let card = e.ok(&["board", PG, "--card", "1"]);
    assert!(card.contains("ws issue"), "{card}");
    e.held("05", "pri", &["issue", PG, "1", "--as", "pri"]);
    let card = e.ok(&["board", PG, "--card", "1"]);
    assert!(card.contains("ws claim"), "{card}");
    let line = book_line(&e);
    assert!(line.contains("| step ready |"), "{line}");
    assert!(line.contains("ws claim"), "{line}");
}

#[test]
fn after_claim_holder_bob_step_open() {
    let e = Env::ready("0424-claim");
    e.open("src/a.rs", "cargo --version");
    let line = book_line(&e);
    assert!(line.contains("| claimed by bob |"), "{line}");
    assert!(!line.contains("lock held by"), "{line}");
    assert!(!line.contains("holder"), "{line}");
    assert!(line.contains("| step open |"), "{line}");
    assert!(line.contains("ws return"), "{line}");
}

#[test]
fn after_return_holder_still_bob_step_return() {
    let e = Env::ready("0424-return");
    e.open("src/a.rs", "cargo --version");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    assert!(e.ret(1, &sha, "bob").0, "return");
    let line = book_line(&e);
    assert!(line.contains("| claimed by bob |"), "{line}");
    assert!(!line.contains("lock held by"), "{line}");
    assert!(!line.contains("holder"), "{line}");
    assert!(line.contains("| step return |"), "{line}");
    assert!(line.contains("ws check"), "{line}");
}

#[test]
fn returned_pass_shows_lock_then_claim_only_after_release() {
    let e = Env::ready("0424-return-lock");
    e.open("src/a.rs", "cargo --version");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    e.lock("05", "bob");
    let branch = format!("pass/{PG}.05.01");
    let file = format!(".workshop/returns/{PG}.05.01.md");
    let (ok, out) = e.wf(&["return", PG, "1", "--branch", &branch, "--commit", &sha, "--file", &file, "--as", "bob"]);
    assert!(ok, "{out}");
    let held = book_line(&e);
    assert!(held.contains("| claimed by bob |"), "{held}");
    assert!(held.contains("| lock held by bob |"), "{held}");
    assert!(held.contains("| step return |"), "{held}");
    assert!(held.contains("ws check"), "{held}");
    assert!(!held.contains("holder"), "{held}");
    e.unlock("bob");
    let released = book_line(&e);
    assert!(released.contains("| claimed by bob |"), "{released}");
    assert!(!released.contains("lock held by"), "{released}");
    assert!(released.contains("| step return |"), "{released}");
    assert!(released.contains("ws check"), "{released}");
    assert!(!released.contains("holder"), "{released}");
}

#[test]
fn after_close_holder_and_step_none_next_draft() {
    let e = Env::ready("0424-close");
    e.close_one(1);
    let line = book_line(&e);
    assert!(line.contains("| claimed by none |"), "{line}");
    assert!(!line.contains("lock held by"), "{line}");
    assert!(!line.contains("holder"), "{line}");
    assert!(line.contains("| step none |"), "{line}");
    assert!(line.contains("| next: Prime writes a 06 note, then ws draft 10.10.10.0401 |"), "{line}");
    assert!(line.contains("ws draft"), "{line}");
}

#[test]
fn withdrawn_pass_is_not_current() {
    let e = Env::ready("0424-withdrawn");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.ok(&["withdraw", PG, "1", "--why", "packed pass unused (t0424)", "--as", "pri"]);
    let p = workstation::page::Page::load(&e.page()).unwrap();
    assert_eq!(p.pass(1).unwrap().tail, "withdrawn");
    let line = book_line(&e);
    assert!(line.contains("| claimed by none |"), "{line}");
    assert!(!line.contains("lock held by"), "{line}");
    assert!(!line.contains("holder"), "{line}");
    assert!(line.contains("| step none |"), "{line}");
    assert!(line.contains("ws draft"), "{line}");
    assert!(!line.contains("| step withdrawn |"), "{line}");
    assert!(!line.contains("| step pack |"), "{line}");
    assert!(!line.contains("| step packed |"), "{line}");
}

#[test]
fn halted_page_next_is_halt_sentence() {
    let e = Env::ready("0424-halt");
    e.ok(&["halt", PG, "--note", "wait for Matthew (t301u)", "--as", "pri"]);
    let line = book_line(&e);
    assert!(line.contains("| next: halted. Prime (pri) or the person (mat) resumes it: ws resume 10.10.10.0401 --note"), "{line}");
    assert!(line.contains("HALTED"), "{line}");
}

#[test]
fn unreadable_page_line_is_unchanged() {
    let e = Env::ready("0424-unreadable");
    fs::create_dir_all(e.root.join("pages/1.2.3.6")).unwrap();
    fs::write(e.root.join("pages/1.2.3.6/log.jsonl"), "not json\n{}\n").unwrap();
    fs::create_dir_all(e.root.join("pages/1.2.3.7")).unwrap();
    let out = e.ok(&["board"]);
    assert!(out.contains("  1.2.3.6  unreadable: log line 1 is not JSON"), "{out}");
    assert!(out.contains("  1.2.3.7  unreadable: no log.jsonl"), "{out}");
}

#[test]
fn board_writes_nothing() {
    let e = Env::ready("0424-ro");
    let log = e.log();
    let out = e.ok(&["board"]);
    assert!(!out.is_empty(), "{out}");
    assert!(!e.page().join(".wf-lock").exists(), "board made a lock file");
    assert_eq!(e.log(), log, "board changed the log");
    let page_out = e.ok(&["board", PG]);
    assert!(!page_out.is_empty(), "{page_out}");
    assert_eq!(e.log(), log, "page board changed the log");
}

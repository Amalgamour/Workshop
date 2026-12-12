mod common;

use common::{Env, PG};
use serde_json::json;

/// Withdraw at pack, with no claim. The pass stays in the log and no longer holds its files.
#[test]
fn withdraw_at_pack_with_no_claim_keeps_the_pass() {
    let e = Env::ready("wd-pack");
    let help = e.ok(&["help"]);
    assert!(help.contains("withdraw <page> <NN> --why T"), "{help}");
    e.draft("src/a.rs", "cargo --version");
    e.no(&["withdraw", PG, "1", "--why", "not packed yet (t0408)", "--as", "pri"], "is at 'draft'");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.no(&["withdraw", PG, "1", "--why", "only prime may (t0408)", "--as", "bob"], "only the prime");
    let out = e.ok(&["withdraw", PG, "1", "--why", "packed pass unused (t0408)", "--as", "pri"]);
    assert!(out.contains("withdrew 05.01"), "{out}");
    let log = e.log();
    assert!(log.contains("\"kind\":\"draft\""), "{log}");
    assert!(log.contains("\"kind\":\"pack\""), "{log}");
    assert!(log.contains("\"kind\":\"withdraw\""), "{log}");
    let p = workstation::page::Page::load(&e.page()).unwrap();
    let x = p.pass(1).unwrap();
    assert_eq!(x.tail, "withdrawn");
    assert!(x.claim.is_none());
    assert!(!x.is_open_tail());
    let status = e.ok(&["status", PG]);
    assert!(status.contains("05.01 withdrawn"), "{status}");
    let before = e.log();
    e.no(&["withdraw", PG, "1", "--why", "already gone (t0408)", "--as", "pri"], "is at 'withdrawn'");
    assert_eq!(e.log(), before);
    e.ok(&["halt", PG, "--note", "packed pass withdrawn (t0408)", "--as", "pri"]);
}

/// Open, return, review and closed are past pack, so withdraw is refused and writes nothing.
#[test]
fn withdraw_is_refused_at_open_or_later() {
    let e = Env::ready("wd-open");
    e.open("src/a.rs", "cargo --version");
    let before = e.log();
    e.no(&["withdraw", PG, "1", "--why", "too late (t0408)", "--as", "pri"], "is at 'open'");
    assert_eq!(e.log(), before);

    let e = Env::ready("wd-return");
    e.open("src/a.rs", "cargo --version");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    assert!(e.ret(1, &sha, "bob").0, "return");
    e.no(&["withdraw", PG, "1", "--why", "too late (t0408)", "--as", "pri"], "is at 'return'");

    let e = Env::checked("wd-review");
    e.no(&["withdraw", PG, "1", "--why", "too late (t0408)", "--as", "pri"], "is at 'review'");

    let e = Env::checked("wd-closed");
    e.lock("05", "pri");
    e.ok(&["signoff", PG, "1", "--outcome", "passed", "--as", "pri"]);
    e.ok(&["close", PG, "1", "--as", "pri"]);
    e.unlock("pri");
    let before = e.log();
    e.no(&["withdraw", PG, "1", "--why", "too late (t0408)", "--as", "pri"], "is at 'closed'");
    assert_eq!(e.log(), before);
    assert!(workstation::page::Page::load(&e.page()).unwrap().pass(1).is_ok());
}

/// After withdraw, a builder cannot claim the pass, and the log is unchanged.
#[test]
fn a_later_claim_is_refused() {
    let e = Env::ready("wd-claim");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.ok(&["withdraw", PG, "1", "--why", "unused pack (t0408)", "--as", "pri"]);
    e.lock("05", "bob");
    let before = e.log();
    e.no(&["claim", PG, "1", "--as", "bob"], "is at 'withdrawn'");
    assert_eq!(e.log(), before);
    let p = workstation::page::Page::load(&e.page()).unwrap();
    let x = p.pass(1).unwrap();
    assert_eq!(x.tail, "withdrawn");
    assert!(x.claim.is_none());
    assert!(before.lines().any(|l| l.contains("\"kind\":\"withdraw\"") && l.contains("\"pass\":1")));
    e.unlock("bob");
}

/// Missing --why is refused and writes nothing.
#[test]
fn withdraw_without_why_is_refused_and_log_unchanged() {
    let e = Env::ready("wd-no-why");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let before = e.log();
    e.no(&["withdraw", PG, "1", "--as", "pri"], "missing --why");
    assert_eq!(e.log(), before);
    e.no(&["withdraw", PG, "1", "--why", "", "--as", "pri"], "missing --why");
    assert_eq!(e.log(), before);
    e.no(&["withdraw", PG, "1", "--why", "   ", "--as", "pri"], "--why needs a reason and a (ref)");
    assert_eq!(e.log(), before);
}

/// A why with no (ref) is refused and writes nothing.
#[test]
fn withdraw_why_without_ref_is_refused() {
    let e = Env::ready("wd-bad-why");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let before = e.log();
    e.no(&["withdraw", PG, "1", "--why", "no ref here", "--as", "pri"], "--why needs a reason and a (ref)");
    assert_eq!(e.log(), before);
    e.no(&["withdraw", PG, "1", "--why", "(t0408)", "--as", "pri"], "--why needs a reason");
    assert_eq!(e.log(), before);
}

/// The why text is stored in the withdraw log entry next to pass.
#[test]
fn withdraw_writes_why_in_the_log_entry() {
    let e = Env::ready("wd-why-log");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.ok(&["withdraw", PG, "1", "--why", "scope wrong (t0408)", "--as", "pri"]);
    let log = e.log();
    let line = log.lines().find(|l| l.contains("\"kind\":\"withdraw\"")).expect("withdraw line");
    assert!(line.contains("\"pass\":1"), "{line}");
    assert!(line.contains("\"why\":\"scope wrong (t0408)\""), "{line}");
}

/// After withdraw, a new 06 note then draft makes 05.02 and pack 05.02 works.
#[test]
fn after_withdraw_draft_and_pack_next_pass_works() {
    let e = Env::ready("wd-repack");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.ok(&["withdraw", PG, "1", "--why", "wrong scope (t0408)", "--as", "pri"]);
    e.held("04", "pri", &["face-write", PG, "06", "--text", "read 04 after withdraw", "--as", "pri"]);
    e.draft("src/a.rs", "cargo --version");
    let p = workstation::page::Page::load(&e.page()).unwrap();
    assert_eq!(p.pass(1).unwrap().tail, "withdrawn");
    assert_eq!(p.pass(2).unwrap().tail, "draft");
    e.held("05", "pri", &["pack", PG, "2", "--as", "pri"]);
    let p = workstation::page::Page::load(&e.page()).unwrap();
    assert_eq!(p.pass(2).unwrap().tail, "pack");
}

/// A packed (not withdrawn) pass still blocks the next draft.
#[test]
fn packed_pass_still_blocks_draft() {
    let e = Env::ready("wd-block");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.held("04", "pri", &["face-write", PG, "06", "--text", "try next while packed", "--as", "pri"]);
    let f = e.root.join("pack.txt");
    std::fs::write(&f, "repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: b must change\n").unwrap();
    e.held_no("04", "pri", &["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"], "is at 'pack' and not closed");
}

/// An old withdraw entry with only {"pass": 1} (no why) still replays as withdrawn.
#[test]
fn old_withdraw_log_without_why_still_replays() {
    let e = Env::ready("wd-old");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let mut p = workstation::page::Page::load(&e.page()).unwrap();
    p.add("pri", "prime", "withdraw", json!({"pass": 1})).unwrap();
    workstation::reprint_views(&p).unwrap();
    let log = e.log();
    let line = log.lines().find(|l| l.contains("\"kind\":\"withdraw\"")).expect("withdraw line");
    assert!(line.contains("\"pass\":1"), "{line}");
    assert!(!line.contains("\"why\""), "{line}");
    let p = workstation::page::Page::load(&e.page()).unwrap();
    assert_eq!(p.pass(1).unwrap().tail, "withdrawn");
    assert!(!p.pass(1).unwrap().is_open_tail());
}

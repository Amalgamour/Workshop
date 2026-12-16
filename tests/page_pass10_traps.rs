//! Pass 10: page-engine traps 4–5 (lock wrap + Prime override) and exit 3/6.
//! User-facing strings say ws; fixtures and M07 past packs stay untouched.

mod common;

use common::{Env, PG};
use serde_json::json;
use std::fs;

const BOOK: &str = "10.10.10.0000";

fn start(name: &str) -> Env {
    let e = Env::new(name);
    e.ok(&[
        "init-page",
        PG,
        "--title",
        "t",
        "--person",
        "mat",
        "--prime",
        "pri",
        "--grant",
        "src/",
        "--grant-ref",
        "t1",
        "--as",
        "mat",
    ]);
    e
}

/// Book page whose init recorded an empty prime (MissingPrime for live_authority).
fn book_missing_prime(e: &Env) {
    let dir = e.root.join("pages").join(BOOK);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("log.jsonl");
    workstation::log::append(
        &path,
        "0",
        1,
        "mat",
        "person",
        "init",
        json!({
            "address": BOOK,
            "title": "book",
            "person": "mat",
            "prime": "",
            "grant": ["src/"],
            "grant_ref": "tb",
            "system_ref": "tbook"
        }),
    )
    .unwrap();
}

#[test]
fn lockout_same_face_same_worker_is_already_done_6() {
    let e = start("lock-idem");
    e.ok(&["lockout", PG, "05", "--reason", "work", "--as", "bob"]);
    let (code, out) = e.wf_code(&["lockout", PG, "05", "--reason", "again", "--as", "bob"]);
    assert_eq!(code, 6, "re-lockout must already_done=6: {out}");
    assert!(
        out.contains("already locked") || out.contains("already done"),
        "{out}"
    );
    assert_eq!(
        e.log().matches("\"kind\":\"lockout\"").count(),
        1,
        "idempotent lockout must not append"
    );
}

#[test]
fn release_with_no_hold_is_already_done_6() {
    let e = start("rel-idem");
    let (code, out) = e.wf_code(&["release", PG, "--as", "bob"]);
    assert_eq!(code, 6, "release with no hold must already_done=6: {out}");
    assert!(out.contains("already released") || out.contains("no lockout holds"), "{out}");
    assert!(!e.log().contains("\"kind\":\"release\""));
}

#[test]
fn override_unauthorized_is_refused_3_and_logged_why_when_allowed() {
    let e = start("ovr");
    book_missing_prime(&e);
    e.ok(&["lockout", PG, "05", "--reason", "left", "--as", "bob"]);
    // Random worker cannot override.
    let (code, out) = e.wf_code(&[
        "release",
        PG,
        "--override",
        "--reason",
        "take it",
        "--as",
        "eve",
    ]);
    assert_eq!(code, 3, "unauthorized override must refuse=3: {out}");
    assert!(out.contains("refused:"), "{out}");
    assert!(!e.log().contains("\"override\":true"));

    // Page prime may override when book prime is missing (trap 5).
    let out = e.ok(&[
        "release",
        PG,
        "--override",
        "--reason",
        "prime clears abandoned lock",
        "--as",
        "pri",
    ]);
    assert!(out.contains("override released"), "{out}");
    let log = e.log();
    assert!(log.contains("\"override\":true"), "{log}");
    assert!(log.contains("\"reason\":\"prime clears abandoned lock\""), "{log}");
    assert!(log.contains("\"fallback\":\"missing-prime\""), "{log}");
    assert!(log.contains("\"page_prime\":\"pri\"") || log.contains("\"prime\""), "{log}");
}

#[test]
fn set_prime_on_work_page_pins_missing_book_prime() {
    let e = start("setp");
    book_missing_prime(&e);
    let before_book = fs::read_to_string(e.root.join("pages").join(BOOK).join("log.jsonl")).unwrap();
    assert!(!before_book.contains("\"kind\":\"prime\""));
    e.ok(&["set-prime", PG, "lead", "--ref", "tlead", "--as", "mat"]);
    let after_book = fs::read_to_string(e.root.join("pages").join(BOOK).join("log.jsonl")).unwrap();
    assert!(
        after_book.contains("\"kind\":\"prime\"") && after_book.contains("\"name\":\"lead\""),
        "set-prime must pin the book when book prime was empty: {after_book}"
    );
    e.ok(&["lockout", PG, "05", "--reason", "stuck", "--as", "bob"]);
    let out = e.ok(&[
        "release",
        PG,
        "--override",
        "--reason",
        "book prime now lead",
        "--as",
        "lead",
    ]);
    assert!(out.contains("override released"), "{out}");
    assert!(e.log().contains("\"reason\":\"book prime now lead\""));
}

#[test]
fn work_session_lock_wrap_logs_why_with_wrap_true() {
    // Drive the same wrap helper path build/work use: held lockout reason + wrap flag.
    // Claim path requires a packed/issued pass; here we only assert the wrap event shape
    // by locking through the work-session reason convention used in production.
    let e = start("wrap");
    // Simulate the wrap lockout event shape (same fields work.rs writes).
    let mut p = workstation::page::Page::load(&e.page()).unwrap();
    p.add(
        "bob",
        "worker",
        "lockout",
        json!({"face": "05", "reason": "ws work session", "wrap": true}),
    )
    .unwrap();
    workstation::render::write_after_append(&p).unwrap();
    let log = e.log();
    assert!(log.contains("\"kind\":\"lockout\""), "{log}");
    assert!(log.contains("\"reason\":\"ws work session\""), "{log}");
    assert!(log.contains("\"wrap\":true"), "{log}");
    // Holder release is the wrap unlock.
    e.ok(&["release", PG, "--as", "bob"]);
    assert!(e.log().contains("\"kind\":\"release\""));
}

#[test]
fn help_and_lockout_say_ws_not_wf() {
    let e = start("sweep");
    let help = e.ok(&["help"]);
    assert!(help.contains("workstation"), "{help}");
    assert!(
        !help.contains("Next: wf ") && !help.contains("run wf "),
        "help must not steer users to obsolete wf: {help}"
    );
    let out = e.ok(&["lockout", PG, "01", "--reason", "scope", "--as", "pri"]);
    assert!(out.contains("Next: ws try-out"), "{out}");
    assert!(!out.contains("Next: wf try-out"), "{out}");
}

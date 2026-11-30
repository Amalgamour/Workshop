//! Status treats a withdrawn pass as final: not active, and the next act is a new draft.
//! status is a private module, so these tests use wf status, wf observe, and wf board --card.

mod common;

use common::{Env, PG};

fn withdraw_packed(name: &str) -> Env {
    let e = Env::ready(name);
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.ok(&["withdraw", PG, "1", "--why", "unused pack (t0408)", "--as", "pri"]);
    e
}

fn line_starting<'a>(text: &'a str, label: &str) -> &'a str {
    text.lines().find(|l| l.trim_start().starts_with(label)).unwrap_or("")
}

#[test]
fn withdrawn_pass_is_not_listed_as_active() {
    let e = withdraw_packed("st-active");
    let status = e.ok(&["status", PG]);
    let active = line_starting(&status, "active:");
    assert!(active.contains("none"), "{active}");
    assert!(!active.contains("05.01"), "{active}");
    assert!(!active.contains("withdrawn"), "{active}");
    let final_line = line_starting(&status, "final:");
    assert!(final_line.contains("05.01 withdrawn"), "{final_line}");
}

#[test]
fn next_after_withdraw_asks_for_a_new_draft_not_signoff() {
    let e = withdraw_packed("st-next");
    let status = e.ok(&["status", PG]);
    let next = line_starting(&status, "next:");
    assert!(!next.contains("signoff"), "{next}");
    assert!(next.contains("06"), "{next}");
    assert!(next.contains(&format!("wf draft {PG}")), "{next}");
    // pass_next's withdrawn sentence is what the card prints. status itself is private.
    let card = e.ok(&["board", PG, "--card", "1"]);
    let card_next = line_starting(&card, "next:");
    assert!(card_next.contains("the next act is a new 06 note, then wf draft"), "{card_next}");
    assert!(card_next.contains(PG), "{card_next}");
    assert!(!card_next.contains("signoff"), "{card_next}");
}

#[test]
fn a_new_draft_is_active_while_the_withdrawn_pass_stays_final() {
    let e = withdraw_packed("st-redraft");
    e.held("04", "pri", &["face-write", PG, "06", "--text", "read 04 after withdraw", "--as", "pri"]);
    e.draft("src/a.rs", "cargo --version");
    let status = e.ok(&["status", PG]);
    let active = line_starting(&status, "active:");
    assert!(active.contains("05.02 draft"), "{active}");
    assert!(!active.contains("05.01"), "{active}");
    assert!(!active.contains("withdrawn"), "{active}");
    let next = line_starting(&status, "next:");
    assert!(next.contains("wf pack"), "{next}");
    assert!(!next.contains("signoff"), "{next}");
    let final_line = line_starting(&status, "final:");
    assert!(final_line.contains("05.01 withdrawn"), "{final_line}");
}

#[test]
fn a_withdrawn_only_page_does_not_stall() {
    let e = withdraw_packed("st-stall");
    let view = e.ok(&["observe", PG, "--stall-hours", "0"]);
    assert!(!view.contains("stalled:"), "{view}");
}

#[test]
fn drift_ignores_a_withdrawn_pass() {
    let e = withdraw_packed("st-drift");
    e.held("04", "pri", &["face-write", PG, "04", "--section", "goals", "--text", "a works more", "--as", "pri"]);
    let view = e.ok(&["observe", PG, "--stall-hours", "100000"]);
    assert!(!view.contains("drift:"), "{view}");
}

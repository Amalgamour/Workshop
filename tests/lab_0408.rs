mod common;

use common::{Env, PG};

/// Outside trial: a packed pass with no claim, withdrawn by the fixture Prime.
///
/// This tree refuses draft and pack until that face is held. The older tool has
/// no lockout command. Take the lock only when this binary lists it, so both
/// trees reach withdraw and the baseline fails on that step.
#[test]
fn packed_unclaimed_pass_withdrawn_by_prime_refuses_a_later_claim() {
    let e = Env::new("lab-0408");
    let help = step(&e, &["help"]);
    let locks = help.contains("lockout <page>");

    step(&e, &[
        "init-page", PG, "--title", "t", "--person", "mat", "--prime", "pri", "--grant", "src/", "--grant-ref", "t1", "--as", "mat",
    ]);
    lock(&e, locks, "04", "goals");
    step(&e, &["face-write", PG, "04", "--section", "goals", "--text", "a works", "--as", "pri"]);
    unlock(&e, locks);
    lock(&e, locks, "01", "card");
    step(&e, &["face-write", PG, "01", "--text", "Goal: a.\nDone when: checks pass.", "--as", "pri"]);
    step(&e, &["face-write", PG, "06", "--text", "read 04", "--as", "pri"]);
    unlock(&e, locks);

    let pack = e.root.join("pack.txt");
    std::fs::write(
        &pack,
        "repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: b must change\ndone-when: checks pass.\n",
    )
    .unwrap();
    lock(&e, locks, "04", "draft");
    step(&e, &["draft", PG, "--file", pack.to_str().unwrap(), "--as", "pri"]);
    unlock(&e, locks);
    lock(&e, locks, "05", "pack");
    step(&e, &["pack", PG, "1", "--as", "pri"]);
    unlock(&e, locks);

    let packed = e.log();
    assert!(packed.contains("\"kind\":\"draft\""), "{packed}");
    assert!(packed.contains("\"kind\":\"pack\""), "{packed}");
    assert!(!packed.contains("\"kind\":\"claim\""), "{packed}");
    assert!(!packed.contains("\"kind\":\"withdraw\""), "{packed}");

    let (ok, out) = e.wf(&["withdraw", PG, "1", "--why", "lab trial of 0408.05.02 (t461u)", "--as", "pri"]);
    assert!(ok, "step withdraw failed: {out}");
    assert!(out.contains("withdrew 05.01"), "step withdraw failed: {out}");
    let withdrawn = e.log();
    assert!(withdrawn.starts_with(&packed), "withdraw rewrote the log:\n{withdrawn}");
    let added: Vec<_> = withdrawn[packed.len()..].lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(added.len(), 1, "step withdraw appended: {added:?}");
    assert!(added[0].contains("\"kind\":\"withdraw\""), "step withdraw appended: {}", added[0]);
    assert!(added[0].contains("\"pass\":1"), "step withdraw appended: {}", added[0]);
    assert!(added[0].contains("\"why\":\"lab trial of 0408.05.02 (t461u)\""), "step withdraw appended: {}", added[0]);
    assert!(withdrawn.contains("\"kind\":\"draft\""), "{withdrawn}");
    assert!(withdrawn.contains("\"kind\":\"pack\""), "{withdrawn}");

    // Claim checks the lock before the tail. Hold face 05 so the refusal is the withdrawn pass.
    lock_as(&e, locks, "05", "later claim", "bob");
    let before = e.log();
    e.no(&["claim", PG, "1", "--as", "bob"], "is at 'withdrawn'");
    assert_eq!(e.log(), before, "step claim changed the log");
}

fn lock(e: &Env, locks: bool, face: &str, reason: &str) {
    lock_as(e, locks, face, reason, "pri");
}

fn lock_as(e: &Env, locks: bool, face: &str, reason: &str, who: &str) {
    if locks {
        step(e, &["lockout", PG, face, "--reason", reason, "--as", who]);
    }
}

fn unlock(e: &Env, locks: bool) {
    if locks {
        step(e, &["release", PG, "--as", "pri"]);
    }
}

fn step(e: &Env, args: &[&str]) -> String {
    let (ok, out) = e.wf(args);
    assert!(ok, "step {} failed: {out}", args[0]);
    out
}

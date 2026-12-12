mod common;

use common::{Env, PG};

#[test]
fn unclaim_prime_clears_open_claim() {
    let e = Env::ready("unclaim-ok");
    e.open("src/a.rs", "cargo --version");
    e.held(
        "05",
        "pri",
        &[
            "unclaim",
            PG,
            "1",
            "--why",
            "builder stuck (t301u)",
            "--as",
            "pri",
        ],
    );
    let p = workstation::page::Page::load(&e.page()).unwrap();
    assert!(p.pass(1).unwrap().claim.is_none());
    assert_eq!(p.pass(1).unwrap().tail, "pack");
    e.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);
}

#[test]
fn unclaim_refuses_non_prime() {
    let e = Env::ready("unclaim-np");
    e.open("src/a.rs", "cargo --version");
    e.held_no(
        "05",
        "mat",
        &["unclaim", PG, "1", "--why", "no", "--as", "mat"],
        "only the prime",
    );
}

#[test]
fn unclaim_needs_why() {
    let e = Env::ready("unclaim-why");
    e.open("src/a.rs", "cargo --version");
    e.held_no(
        "05",
        "pri",
        &["unclaim", PG, "1", "--as", "pri"],
        "missing --why",
    );
}
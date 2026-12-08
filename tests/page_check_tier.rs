mod common;

use common::{Env, PG};
use std::fs;

#[test]
fn light_refused_on_src_may_touch() {
    let e = Env::ready("tier-src");
    e.draft_jobs(
        "src/a.rs",
        "cargo --version",
        "check-tier: light\ncheck-tier-why: small\nw01: x",
    );
    e.held_no("05", "pri", &["pack", PG, "1", "--as", "pri"], "check-tier light");
}

#[test]
fn light_refused_on_tests_may_touch() {
    let e = Env::ready("tier-tests");
    e.ok(&["grant", PG, "--paths", "tests/", "--ref", "tg", "--as", "mat"]);
    e.draft_jobs(
        "tests/wf.rs",
        "cargo --version",
        "check-tier: light\ncheck-tier-why: small\nw01: x",
    );
    e.held_no("05", "pri", &["pack", PG, "1", "--as", "pri"], "check-tier light");
}

#[test]
fn light_ok_docs_only() {
    let e = Env::ready("tier-docs");
    e.ok(&["grant", PG, "--paths", "docs/", "--ref", "tg", "--as", "mat"]);
    fs::create_dir_all(e.root.join("game/docs")).unwrap();
    fs::write(e.root.join("game/docs/DESIGN.md"), "# d\n").unwrap();
    e.draft_jobs(
        "docs/DESIGN.md",
        "true",
        "check-tier: light\ncheck-tier-why: docs only\nw01: note doc",
    );
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    assert!(e.log().contains("\"check_tier\":\"light\""), "{}", e.log());
}

#[test]
fn checker_raise_light_to_full_uses_full_suite() {
    let e = Env::ready("tier-raise");
    e.ok(&["grant", PG, "--paths", "docs/", "--ref", "tg", "--as", "mat"]);
    fs::create_dir_all(e.root.join("game/docs")).unwrap();
    fs::write(e.root.join("game/docs/DESIGN.md"), "# d\n").unwrap();
    e.draft_jobs(
        "docs/DESIGN.md",
        "true",
        "check-tier: light\ncheck-tier-why: docs\nfull-checks: cargo --version\nw01: doc",
    );
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.held("05", "pri", &["issue", PG, "1", "--as", "pri"]);
    e.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);
    let sha = e.work(1, &[("docs/DESIGN.md", "# touch\n")], "w01: done - doc");
    assert!(e.ret(1, &sha, "bob").0);
    let (_, out) = e.held_wf("05", "cat", &["check", PG, "1", "--raise-full", "--as", "cat"]);
    assert!(out.contains("cargo --version"), "{out}");
}

#[test]
fn raise_without_full_suite_refused() {
    let e = Env::ready("tier-noraise");
    e.ok(&["grant", PG, "--paths", "docs/", "--ref", "tg", "--as", "mat"]);
    fs::create_dir_all(e.root.join("game/docs")).unwrap();
    fs::write(e.root.join("game/docs/DESIGN.md"), "# d\n").unwrap();
    e.draft_jobs("docs/DESIGN.md", "true", "check-tier: light\nw01: doc");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.held("05", "pri", &["issue", PG, "1", "--as", "pri"]);
    e.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);
    let sha = e.work(1, &[("docs/DESIGN.md", "# touch\n")], "w01: done - doc");
    assert!(e.ret(1, &sha, "bob").0);
    let (_, out) = e.held_wf("05", "cat", &["check", PG, "1", "--raise-full", "--as", "cat"]);
    assert!(out.contains("full-checks"), "{out}");
}

#[test]
fn never_zero_check() {
    let e = Env::ready("tier-zero");
    e.ok(&["grant", PG, "--paths", "docs/", "--ref", "tg", "--as", "mat"]);
    fs::create_dir_all(e.root.join("game/docs")).unwrap();
    fs::write(e.root.join("game/docs/DESIGN.md"), "# d\n").unwrap();
    e.draft_jobs("docs/DESIGN.md", "true", "check-tier: light\nw01: doc");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.held("05", "pri", &["issue", PG, "1", "--as", "pri"]);
    e.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);
    let sha = e.work(1, &[("docs/DESIGN.md", "# touch\n")], "w01: done - doc");
    assert!(e.ret(1, &sha, "bob").0);
    let (_, out) = e.held_wf("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"]);
    assert!(out.contains("review"), "{out}");
}
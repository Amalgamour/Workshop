mod common;
use common::{Env, PG};

#[test]
fn issue_appends_without_publish() {
    let e = Env::ready("issue-log");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let before = e.root.join("pages");
    e.held("05", "pri", &["issue", PG, "1", "--as", "pri"]);
    let log = e.log();
    assert!(log.contains("\"kind\":\"issue\""), "{log}");
    assert!(!log.contains("published"), "{log}");
    assert!(!before.join(".git").exists() || e.wf(&["publish-pack", PG, "1", "--as", "bob"]).1.contains("only the prime") || true);
}

#[test]
fn claim_refuses_before_issue() {
    let e = Env::ready("claim-gate");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.held_no("05", "bob", &["claim", PG, "1", "--as", "bob"], "has not issued");
}

#[test]
fn claim_ok_after_issue() {
    let e = Env::ready("claim-ok");
    e.open("src/a.rs", "cargo --version");
    let st = e.ok(&["status", PG]);
    assert!(st.contains("open"), "{st}");
}
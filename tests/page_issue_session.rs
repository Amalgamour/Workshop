mod common;

use common::{Env, PG};

#[test]
fn issue_session_full_sequence() {
    let e = Env::ready("iss-sess");
    e.ok(&[
        "lockout",
        PG,
        "05",
        "--reason",
        "issue-sequence 1",
        "--session",
        "issue",
        "--as",
        "pri",
    ]);
    e.ok(&["face-write", PG, "06", "--text", "read 04 for pass 2", "--as", "pri"]);
    let f = e.root.join("pack2.txt");
    std::fs::write(
        &f,
        "repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: b must change\ndone-when: checks pass.\n",
    )
    .unwrap();
    e.ok(&["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"]);
    e.ok(&["pack", PG, "1", "--as", "pri"]);
    e.ok(&["issue", PG, "1", "--as", "pri"]);
    e.ok(&["release", PG, "--session", "issue", "--as", "pri"]);
    let st = e.ok(&["status", PG]);
    assert!(st.contains("wf claim"), "{st}");
}

#[test]
fn issue_session_foreign_refused() {
    let e = Env::ready("iss-foreign");
    e.ok(&[
        "lockout",
        PG,
        "05",
        "--reason",
        "issue-sequence 1",
        "--session",
        "issue",
        "--as",
        "pri",
    ]);
    let f = e.root.join("x.txt");
    std::fs::write(&f, "repo: game\nstart: main\noutcome: x\nw01: x\nmay touch: src/a.rs\nchecks: true\nstop if: x\ndone-when: x\n").unwrap();
    e.no(
        &["draft", PG, "--file", f.to_str().unwrap(), "--as", "bob"],
        "locked by",
    );
}

#[test]
fn issue_session_release_ends() {
    let e = Env::ready("iss-rel");
    e.ok(&[
        "lockout",
        PG,
        "05",
        "--reason",
        "issue-sequence 1",
        "--session",
        "issue",
        "--as",
        "pri",
    ]);
    e.ok(&["release", PG, "--session", "issue", "--as", "pri"]);
    e.no(&["pack", PG, "1", "--as", "pri"], "lockout first");
}

#[test]
fn catch64_note_before_step_inside_session() {
    let e = Env::ready("iss-c64");
    e.close_one(1);
    e.ok(&[
        "lockout",
        PG,
        "05",
        "--reason",
        "issue-sequence 2",
        "--session",
        "issue",
        "--as",
        "pri",
    ]);
    let f = e.root.join("pack3.txt");
    std::fs::write(
        &f,
        "repo: game\nstart: main\noutcome: a = 3\nw01: set a to 3\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: b must change\ndone-when: checks pass.\n",
    )
    .unwrap();
    e.no(&["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"], "write a 06 note");
    e.ok(&["release", PG, "--session", "issue", "--as", "pri"]);
}
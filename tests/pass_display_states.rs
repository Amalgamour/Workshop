//! Display labels `packed` vs `ready` for tail `pack` (log storage unchanged).

mod common;
use common::*;

#[test]
fn show_status_and_board_distinguish_packed_from_ready() {
    let e = Env::ready("disp-states");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);

    let show = e.ok(&["show", PG, "1"]);
    assert!(show.contains("tail: packed"), "{show}");
    assert!(!show.contains("tail: pack\n"), "{show}");

    let st = e.ok(&["status", PG]);
    assert!(st.contains("05.01 packed"), "{st}");
    assert!(st.contains("05.01  packed"), "{st}"); // BOARD row padding

    let b = e.ok(&["board", PG]);
    assert!(b.contains("Packed [sealed, not issued]: 1"), "{b}");
    assert!(b.contains("Ready [ready for a bay]: 0"), "{b}");
    assert!(b.contains("    05.01") && b.contains("(packed)"), "{b}");

    e.issue_pass(1);
    let show2 = e.ok(&["show", PG, "1"]);
    assert!(show2.contains("tail: ready"), "{show2}");

    let st2 = e.ok(&["status", PG]);
    assert!(st2.contains("05.01 ready"), "{st2}");

    let b2 = e.ok(&["board", PG]);
    assert!(b2.contains("Packed [sealed, not issued]: 0"), "{b2}");
    assert!(b2.contains("Ready [ready for a bay]: 1"), "{b2}");
    assert!(b2.contains("(ready)"), "{b2}");
}

#[test]
fn claimed_pass_still_shows_open_not_ready() {
    let e = Env::ready("disp-open");
    e.open("src/a.rs", "cargo --version");
    let st = e.ok(&["status", PG]);
    assert!(st.contains("05.01 open"), "{st}");
    assert!(!st.contains("05.01 ready"), "{st}");
}
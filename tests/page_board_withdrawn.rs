//! A withdrawn pass has its own board column and is not stale.
//! Grant: src/board.rs, tests/page_board_withdrawn.rs.

mod common;

use common::{Env, PG};

/// Withdrawn is column 6, not Draft. Age and a later face edit do not mark it stale.
#[test]
fn withdrawn_is_its_own_column_and_is_not_stale() {
    let e = Env::ready("board-wd");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.ok(&["withdraw", PG, "1", "--why", "packed pass unused (t0408)", "--as", "pri"]);
    let p = wf::page::Page::load(&e.page()).unwrap();
    assert_eq!(p.pass(1).unwrap().tail, "withdrawn");

    let b = e.ok(&["board", PG]);
    let lines: Vec<&str> = b.lines().collect();
    let draft = lines.iter().position(|l| l.starts_with("  Draft [estimate]:")).expect("draft column");
    assert!(!lines[draft + 1].starts_with("    05.01"), "withdrawn sits in Draft:\n{b}");
    let wd = lines
        .iter()
        .position(|l| l.starts_with("  Withdrawn [released]: 1;"))
        .unwrap_or_else(|| panic!("withdrawn column missing:\n{b}"));
    assert!(lines[wd + 1].starts_with("    05.01"), "not in its own column:\n{b}");
    assert!(!lines[wd + 1].contains("STALE"), "{b}");
    assert!(!b.contains("STALE 05.01"), "{b}");

    let card = e.ok(&["board", PG, "--card", "1"]);
    assert!(card.contains("column:     Withdrawn [released]"), "{card}");
    assert!(card.contains("tail withdrawn"), "{card}");
    assert!(card.contains("stale:      none found in the log"), "{card}");
    assert!(!card.contains("STALE"), "{card}");

    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let (ok, aged) = e.wf_at(&["board", PG, "--card", "1"], Some(now + 48 * 3600));
    assert!(ok, "{aged}");
    assert!(aged.contains("stale:      none found in the log"), "{aged}");
    assert!(!aged.contains("wait:"), "{aged}");
    assert!(!aged.contains("STALE"), "{aged}");

    e.held("04", "pri", &["face-write", PG, "04", "--section", "goals", "--text", "a works more", "--as", "pri"]);
    let drifted = e.ok(&["board", PG, "--card", "1"]);
    assert!(!drifted.contains("drift:"), "{drifted}");
    assert!(drifted.contains("stale:      none found in the log"), "{drifted}");

    let book = e.ok(&["board"]);
    let line = book
        .lines()
        .find(|l| l.contains(PG) && !l.contains("unreadable"))
        .unwrap_or_else(|| panic!("no book line:\n{book}"));
    assert!(line.contains("| holder none |"), "{line}");
    assert!(line.contains("| step none |"), "{line}");
    assert!(line.contains("| next: Prime writes a 06 note, then wf draft 10.10.10.0401 |"), "{line}");
    assert!(!line.contains("| step withdrawn |"), "{line}");
}

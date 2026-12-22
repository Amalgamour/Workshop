//! WS03 Priority 1: dedicated path-containment integration tests.

#[path = "common/path_containment.rs"]
mod path_containment;

use path_containment::assignment_dir_contained;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn fixture_book() -> PathBuf {
    let base = std::env::temp_dir().join(format!(
        "ws03-path-{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("workers/grok-01/assignment/PACK1")).unwrap();
    fs::create_dir_all(base.join("workers/grok-01-sibling/assignment/PACK1")).unwrap();
    base
}

#[test]
fn ws03_nested_assignment_under_worker() {
    let book = fixture_book();
    let assign = book.join("workers/grok-01/assignment/PACK1");
    assert!(assignment_dir_contained(&book, "grok-01", assign.to_str().unwrap(), "PACK1").is_ok());
    let _ = fs::remove_dir_all(&book);
}

#[test]
fn ws03_mixed_separators_in_assignment_dir_string() {
    let book = fixture_book();
    let assign = book.join("workers/grok-01/assignment/PACK1");
    let mixed = assign.display().to_string().replace('/', "\\");
    assert!(assignment_dir_contained(&book, "grok-01", &mixed, "PACK1").is_ok());
    let _ = fs::remove_dir_all(&book);
}

#[test]
fn ws03_book_path_with_spaces() {
    let parent = std::env::temp_dir().join(format!(
        "ws03 spaces {} {} {}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let book = parent.join("book root");
    fs::create_dir_all(book.join("workers/grok-01/assignment/SPA CE")).unwrap();
    let assign = book.join("workers/grok-01/assignment/SPA CE");
    assert!(assignment_dir_contained(&book, "grok-01", assign.to_str().unwrap(), "SPA CE").is_ok());
    let _ = fs::remove_dir_all(&parent);
}

#[test]
fn ws03_sibling_worker_dir_must_fail_containment() {
    let book = fixture_book();
    let sibling = book.join("workers/grok-01-sibling/assignment/PACK1");
    assert!(assignment_dir_contained(&book, "grok-01", sibling.to_str().unwrap(), "PACK1").is_err());
    let _ = fs::remove_dir_all(&book);
}

#[test]
fn ws03_outside_root_negative_control() {
    let book = fixture_book();
    let outside = std::env::temp_dir().join(format!("ws03-outside-{}", std::process::id()));
    fs::create_dir_all(&outside).unwrap();
    assert!(assignment_dir_contained(&book, "grok-01", outside.to_str().unwrap(), "PACK1").is_err());
    let _ = fs::remove_dir_all(&outside);
    let _ = fs::remove_dir_all(&book);
}

/// Windows `\\?\` verbatim paths: stripped and checked on windows-latest CI only.
#[test]
#[cfg(windows)]
fn ws03_verbatim_prefix_windows() {
    let book = fixture_book();
    let assign = book.join("workers/grok-01/assignment/PACK1");
    let verbatim = format!(r"\\?\{}", assign.display());
    assert!(
        assignment_dir_contained(&book, "grok-01", &verbatim, "PACK1").is_ok()
    );
    let _ = fs::remove_dir_all(&book);
}

#[test]
#[cfg(not(windows))]
fn ws03_verbatim_prefix_documented_unix_skip() {
    // 8.3 short paths and `\\?\` are not reproduced on Linux CI; see windows-latest os-bench.
}
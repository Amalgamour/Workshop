//! W2 fix 1: unknown CLI flags must refuse (never silent exit 0).

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_ws")
}

struct Run {
    status: i32,
    json: Value,
    raw: String,
}

fn ws(root: &Path, args: &[&str]) -> Run {
    let o: Output = Command::new(bin())
        .current_dir(root)
        .env("WORKSTATION_ROOT", root)
        .args(args)
        .output()
        .expect("spawn ws");
    let stdout = String::from_utf8_lossy(&o.stdout).to_string();
    let stderr = String::from_utf8_lossy(&o.stderr).to_string();
    let raw = format!("{stdout}{stderr}");
    let status = o.status.code().unwrap_or(1);
    let json = serde_json::from_str(&stdout).unwrap_or(Value::Null);
    Run { status, json, raw }
}

static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn scratch(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ws-w2-flags-{tag}-{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0),
        SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

fn book(root: &Path) {
    let r = ws(
        root,
        &[
            "init",
            "--project-name",
            "w2flags",
            "--person",
            "codex-prime",
            "--prime",
            "codex-prime",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
}

fn assert_unknown_flag(r: &Run) {
    assert_ne!(r.status, 0, "unknown flag must not exit 0: {}", r.raw);
    let blob = format!("{}{}", r.json["error"], r.raw).to_ascii_lowercase();
    assert!(
        blob.contains("unknown flag") || blob.contains("not silently"),
        "must name unknown flag: {}",
        r.raw
    );
}

#[test]
fn unknown_flag_on_packs_create_refuses() {
    let root = scratch("pc");
    book(&root);
    let r = ws(
        &root,
        &[
            "packs",
            "create",
            "--id",
            "A001",
            "--builder",
            "x",
            "--checker",
            "y",
            "--objective",
            "o",
            "--starting-revision",
            "HEAD",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_unknown_flag(&r);
}

#[test]
fn unknown_flag_on_packs_issue_refuses() {
    let root = scratch("pi");
    book(&root);
    let r = ws(
        &root,
        &[
            "packs",
            "issue",
            "--id",
            "A001",
            "--file-permission",
            "src/",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_unknown_flag(&r);
}

#[test]
fn unknown_flag_on_workers_status_refuses() {
    let root = scratch("ws");
    book(&root);
    let r = ws(
        &root,
        &[
            "workers",
            "status",
            "--id",
            "codex-prime",
            "--typo-flag",
            "1",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_unknown_flag(&r);
}

#[test]
fn unknown_flag_on_checks_assign_refuses() {
    let root = scratch("ca");
    book(&root);
    let r = ws(
        &root,
        &[
            "checks",
            "assign",
            "--id",
            "A001",
            "--assignee",
            "someone",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_unknown_flag(&r);
}

#[test]
fn known_flags_still_work_on_gate_status() {
    let root = scratch("ok");
    book(&root);
    let r = ws(&root, &["gate", "status", "--as", "codex-prime", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["ok"], true);
}

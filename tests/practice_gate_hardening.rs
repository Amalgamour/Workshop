//! Practice prototype: fire-sale gate hardening (Checker F-01..F-04).
//! Branch: practice/fire-sale-2026-12-17-gate-hardening — not a Stage 0.5 pass.

use serde_json::{json, Value};
use std::fs;
use std::io::Write;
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
        "ws-harden-{tag}-{}-{}-{}",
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
            "harden",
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
    for (id, caps) in [("builder-a", "builder"), ("builder-b", "builder"), ("claude-01", "checker")]
    {
        let r = ws(
            root,
            &[
                "workers",
                "register",
                "--id",
                id,
                "--model",
                "m",
                "--provider",
                "cli",
                "--capabilities",
                caps,
                "--as",
                "codex-prime",
                "--json",
            ],
        );
        assert_eq!(r.status, 0, "register {id}: {}", r.raw);
    }
}

fn seed_git(root: &Path) -> (String, String) {
    let g = |args: &[&str]| {
        let o = Command::new("git").current_dir(root).args(args).output().unwrap();
        assert!(o.status.success(), "{:?}", args);
        String::from_utf8_lossy(&o.stdout).trim().to_string()
    };
    g(&["init"]);
    g(&["config", "user.email", "h@test"]);
    g(&["config", "user.name", "h"]);
    let _ = Command::new("git")
        .current_dir(root)
        .args(["commit", "--allow-empty", "-m", "s"])
        .output();
    let start = g(&["rev-parse", "HEAD"]);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/a.rs"), "fn a(){}\n").unwrap();
    g(&["add", "src/a.rs"]);
    g(&["commit", "-m", "a"]);
    let end = g(&["rev-parse", "HEAD"]);
    (start, end)
}

fn create_issue_pull(root: &Path) {
    let r = ws(
        root,
        &[
            "packs",
            "create",
            "--id",
            "A001",
            "--builder",
            "builder-a",
            "--checker",
            "claude-01",
            "--objective",
            "harden",
            "--reason",
            "f",
            "--items",
            "w01:x",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        root,
        &["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        root,
        &["packs", "pull", "--id", "A001", "--as", "builder-a", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
}

fn truncate_events(root: &Path, keep: usize) {
    let path = root.join(".ws/gate/events.jsonl");
    let full = fs::read_to_string(&path).unwrap();
    let kept: String = full.lines().take(keep).collect::<Vec<_>>().join("\n") + "\n";
    fs::write(&path, kept).unwrap();
}

/// F-01: after truncation, list and inspect must not disagree (both fail closed).
#[test]
fn f01_truncated_log_list_and_inspect_agree_fail_closed() {
    let root = scratch("f01");
    book(&root);
    seed_git(&root);
    create_issue_pull(&root);
    assert!(root.join(".ws/gate/packs/A001.json").is_file());
    truncate_events(&root, 2);
    // Ghost view file may still sit on disk until a successful open rewrites views.
    let list = ws(&root, &["packs", "list", "--as", "codex-prime", "--json"]);
    let inspect = ws(
        &root,
        &["packs", "inspect", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_ne!(list.status, 0, "list must not succeed on truncated SoT: {}", list.raw);
    assert_ne!(
        inspect.status, 0,
        "inspect must not succeed on truncated SoT: {}",
        inspect.raw
    );
    let blob = format!("{}{}", list.raw, inspect.raw).to_ascii_lowercase();
    assert!(
        blob.contains("truncated") || blob.contains("incomplete"),
        "must name truncation: list={} inspect={}",
        list.raw,
        inspect.raw
    );
}

/// F-03: rebuild must refuse truncated log (not quietly drop packs).
#[test]
fn f03_rebuild_refuses_truncated_log() {
    let root = scratch("f03");
    book(&root);
    seed_git(&root);
    create_issue_pull(&root);
    truncate_events(&root, 2);
    // Direct rebuild via CLI — open would also fail; rebuild path must refuse before wipe.
    let r = ws(&root, &["gate", "rebuild", "--as", "codex-prime", "--json"]);
    assert_ne!(r.status, 0, "rebuild must refuse: {}", r.raw);
    assert!(
        r.raw.to_ascii_lowercase().contains("truncated")
            || r.raw.to_ascii_lowercase().contains("incomplete"),
        "{}",
        r.raw
    );
    // Pack view must still exist (refused before wipe).
    assert!(
        root.join(".ws/gate/packs/A001.json").is_file(),
        "rebuild must not wipe views on truncated log"
    );
}

/// F-04: malformed tail → loud refuse with clear repair message (exit non-zero).
#[test]
fn f04_malformed_tail_refuses_rebuild_loudly() {
    let root = scratch("f04");
    book(&root);
    seed_git(&root);
    create_issue_pull(&root);
    let path = root.join(".ws/gate/events.jsonl");
    let mut f = fs::OpenOptions::new().append(true).open(&path).unwrap();
    // Checker shape: no `body` object — poison the SoT.
    writeln!(
        f,
        r#"{{"kind":"pack.issue","actor":"codex-prime","seq":999999,"time":"2099-01-01T00:00:00Z","data":{{"id":"ZZTOP"}}}}"#
    )
    .unwrap();
    let r = ws(&root, &["gate", "rebuild", "--as", "codex-prime", "--json"]);
    assert_ne!(r.status, 0, "rebuild must fail: {}", r.raw);
    let low = r.raw.to_ascii_lowercase();
    assert!(
        low.contains("malformed") || low.contains("repair"),
        "clear repair guidance: {}",
        r.raw
    );
}

/// F-02 (option b): peer path in files_changed → cross-worker refusal text, not only git mismatch.
#[test]
fn f02_cross_worker_files_changed_message_not_only_git_mismatch() {
    let root = scratch("f02");
    book(&root);
    let (start, end) = seed_git(&root);
    create_issue_pull(&root);
    fs::create_dir_all(root.join("workers/builder-b/build")).unwrap();
    fs::write(root.join("workers/builder-b/build/inject.rs"), "x\n").unwrap();
    let ret_path = root.join("workers/builder-a/assignment/A001/RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    body["disposition"] = json!("Did");
    body["items"]["w01"]["done"] = json!(true);
    body["starting_commit"] = json!(start);
    body["returning_commit"] = json!(end);
    body["files_changed"] = json!(["workers/builder-b/build/inject.rs"]);
    body["performance"] = json!({ "measurements": [], "notes": "" });
    body["explanation"] = json!("x");
    body["why_approach"] = json!("y");
    let out = root.join("workers/builder-a/assignment/A001/RETURN-did.json");
    fs::write(&out, serde_json::to_string_pretty(&body).unwrap()).unwrap();
    let r = ws(
        &root,
        &[
            "returns",
            "submit",
            "--id",
            "A001",
            "--disposition",
            "Did",
            "--file",
            out.to_str().unwrap(),
            "--as",
            "builder-a",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "{}", r.raw);
    let err = format!("{}{}", r.json["error"], r.raw).to_ascii_lowercase();
    assert!(
        err.contains("cross-worker"),
        "must cite cross-worker, not only git mismatch: {err}"
    );
}

fn sync_meta_to_log(root: &Path) {
    let path = root.join(".ws/gate/events.jsonl");
    let full = fs::read_to_string(&path).unwrap();
    let last_n = full
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| v["n"].as_u64())
        .max()
        .unwrap_or(0);
    let meta_path = root.join(".ws/gate/meta.json");
    let mut meta: Value = serde_json::from_str(&fs::read_to_string(&meta_path).unwrap()).unwrap();
    meta["next_event"] = json!(last_n + 1);
    fs::write(&meta_path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();
}

/// G-01: truncate events.jsonl AND sync meta.next_event — list must not succeed empty.
#[test]
fn g01_synced_truncation_list_inspect_rebuild_fail_closed() {
    let root = scratch("g01");
    book(&root);
    seed_git(&root);
    create_issue_pull(&root);
    assert!(root.join(".ws/gate/packs/A001.json").is_file());
    truncate_events(&root, 2);
    sync_meta_to_log(&root);
    let list = ws(&root, &["packs", "list", "--as", "codex-prime", "--json"]);
    let inspect = ws(
        &root,
        &["packs", "inspect", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    let rebuild = ws(&root, &["gate", "rebuild", "--as", "codex-prime", "--json"]);
    assert_ne!(list.status, 0, "list must refuse synced truncation: {}", list.raw);
    assert_ne!(inspect.status, 0, "inspect must refuse: {}", inspect.raw);
    assert_ne!(rebuild.status, 0, "rebuild must refuse: {}", rebuild.raw);
    let blob = format!("{}{}{}", list.raw, inspect.raw, rebuild.raw).to_ascii_lowercase();
    assert!(
        blob.contains("truncated") || blob.contains("incomplete"),
        "must name truncation: {blob}"
    );
    assert!(
        root.join(".ws/gate/packs/A001.json").is_file(),
        "refuse before wiping pack view"
    );
}

/// G-02: out-of-order event n must refuse rebuild (same class as gate verify).
#[test]
fn g02_out_of_order_n_refuses_rebuild() {
    let root = scratch("g02");
    book(&root);
    seed_git(&root);
    create_issue_pull(&root);
    let path = root.join(".ws/gate/events.jsonl");
    let full = fs::read_to_string(&path).unwrap();
    let mut lines: Vec<String> = full.lines().map(|l| l.to_string()).collect();
    assert!(lines.len() >= 2);
    let mut a: Value = serde_json::from_str(&lines[0]).unwrap();
    let mut b: Value = serde_json::from_str(&lines[1]).unwrap();
    let na = a["n"].as_u64().unwrap();
    let nb = b["n"].as_u64().unwrap();
    a["n"] = json!(nb);
    b["n"] = json!(na);
    lines[0] = serde_json::to_string(&a).unwrap();
    lines[1] = serde_json::to_string(&b).unwrap();
    fs::write(&path, lines.join("\n") + "\n").unwrap();
    let r = ws(&root, &["gate", "rebuild", "--as", "codex-prime", "--json"]);
    assert_ne!(r.status, 0, "rebuild must refuse sequence break: {}", r.raw);
    let low = r.raw.to_ascii_lowercase();
    assert!(
        low.contains("sequence") || low.contains("repair"),
        "must name sequence: {}",
        r.raw
    );
}

/// G-03: deflated meta.next_event must refuse open/list.
#[test]
fn g03_deflated_meta_next_event_refuses() {
    let root = scratch("g03");
    book(&root);
    seed_git(&root);
    create_issue_pull(&root);
    let meta_path = root.join(".ws/gate/meta.json");
    let mut meta: Value = serde_json::from_str(&fs::read_to_string(&meta_path).unwrap()).unwrap();
    meta["next_event"] = json!(1);
    fs::write(&meta_path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();
    let list = ws(&root, &["packs", "list", "--as", "codex-prime", "--json"]);
    assert_ne!(list.status, 0, "list must refuse deflated meta: {}", list.raw);
    let low = list.raw.to_ascii_lowercase();
    assert!(
        low.contains("incomplete") || low.contains("deflated") || low.contains("truncated"),
        "{}",
        list.raw
    );
}

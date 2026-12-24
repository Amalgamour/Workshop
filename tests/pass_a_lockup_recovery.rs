//! Pass A — gate lock-up recovery (meta one-behind) + refuse other mismatches.
//! Branch: practice/2026-12-24-lockup-and-stop
//!
//! Proves: exact one-behind with a whole last events.jsonl line recovers on open
//! and leaves a `gate.meta_recovered` record; kill-during-meta (simulated) opens;
//! ≥2 behind / ahead / torn last line / empty meta still refuse; damaged SoT
//! lines are never dropped.

use serde_json::{json, Value};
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
        "ws-passa-{tag}-{}-{}-{}",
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
            "passa-lockup",
            "--person",
            "codex-prime",
            "--prime",
            "codex-prime",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "init: {}", r.raw);
    for (id, caps) in [("grok-01", "builder"), ("claude-01", "checker")] {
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

fn issue_and_pull(root: &Path) {
    let r = ws(
        root,
        &[
            "packs",
            "create",
            "--id",
            "A001",
            "--builder",
            "grok-01",
            "--checker",
            "claude-01",
            "--objective",
            "passa",
            "--reason",
            "lockup",
            "--items",
            "w01:x",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "create: {}", r.raw);
    let r = ws(
        root,
        &["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "issue: {}", r.raw);
    let r = ws(
        root,
        &["packs", "pull", "--id", "A001", "--as", "grok-01", "--json"],
    );
    assert_eq!(r.status, 0, "pull: {}", r.raw);
}

fn events_path(root: &Path) -> PathBuf {
    root.join(".ws/gate/events.jsonl")
}

fn meta_path(root: &Path) -> PathBuf {
    root.join(".ws/gate/meta.json")
}

fn last_event_n(root: &Path) -> u64 {
    let text = fs::read_to_string(events_path(root)).unwrap();
    let last = text.lines().filter(|l| !l.trim().is_empty()).last().unwrap();
    let v: Value = serde_json::from_str(last).unwrap();
    v["n"].as_u64().unwrap()
}

fn set_meta_next(root: &Path, next: u64) {
    let p = meta_path(root);
    let mut meta: Value = serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
    meta["next_event"] = json!(next);
    fs::write(&p, serde_json::to_string_pretty(&meta).unwrap()).unwrap();
}

fn count_kind(root: &Path, kind: &str) -> usize {
    fs::read_to_string(events_path(root))
        .unwrap_or_default()
        .lines()
        .filter(|l| {
            serde_json::from_str::<Value>(l)
                .ok()
                .and_then(|o| o.get("kind").and_then(|k| k.as_str()).map(|k| k == kind))
                .unwrap_or(false)
        })
        .count()
}

/// Pass A: meta.next_event exactly one behind a whole last log line → open recovers.
#[test]
fn passa_index_one_behind_whole_line_recovers_with_record() {
    let root = scratch("one-behind");
    book(&root);
    issue_and_pull(&root);

    let last_n = last_event_n(&root);
    // Kill window SIM: log advanced; meta still at last_n (would-next is last_n+1).
    set_meta_next(&root, last_n);

    let before_recovery = count_kind(&root, "gate.meta_recovered");
    let r = ws(&root, &["packs", "list", "--as", "codex-prime", "--json"]);
    assert_eq!(
        r.status, 0,
        "exact one-behind must open/recover, not lock: {}",
        r.raw
    );
    assert_eq!(r.json["ok"], true, "{}", r.json);

    let meta: Value = serde_json::from_str(&fs::read_to_string(meta_path(&root)).unwrap()).unwrap();
    let meta_next = meta["next_event"].as_u64().unwrap();
    let new_last = last_event_n(&root);
    assert_eq!(
        meta_next,
        new_last + 1,
        "meta must realign to log after recovery"
    );
    assert!(
        count_kind(&root, "gate.meta_recovered") > before_recovery,
        "project log must record gate.meta_recovered"
    );

    let v = ws(&root, &["gate", "verify", "--json"]);
    assert_eq!(v.status, 0, "verify after recovery: {}", v.raw);
}

/// Pass A: kill during index write — log line durable, meta still old (or tmp present).
/// After fix: opens (recover). Before fix: refuses "meta deflated".
#[test]
fn passa_kill_during_index_write_leaves_openable_project() {
    let root = scratch("kill-meta");
    book(&root);
    issue_and_pull(&root);

    let last_n = last_event_n(&root);
    let old_meta = fs::read_to_string(meta_path(&root)).unwrap();
    // Simulate: submit wrote a new log line then died before meta rename.
    let extra = json!({
        "n": last_n + 1,
        "unix": 1,
        "kind": "worker.notice",
        "actor": "codex-prime",
        "body": { "to": "grok-01", "kind": "kill-window-sim", "text": "sim" }
    });
    {
        use std::io::Write;
        let mut f = fs::OpenOptions::new()
            .append(true)
            .open(events_path(&root))
            .unwrap();
        writeln!(f, "{}", serde_json::to_string(&extra).unwrap()).unwrap();
    }
    // Old meta still on disk (kill before meta update); leftover temp as mid-write debris.
    fs::write(meta_path(&root), &old_meta).unwrap();
    fs::write(
        root.join(".ws/gate/meta.json.tmp"),
        "{ \"next_event\": 999, incomplete",
    )
    .unwrap();

    let r = ws(&root, &["gate", "verify", "--json"]);
    assert_eq!(
        r.status, 0,
        "kill-during-meta (old meta + whole new line) must open: {}",
        r.raw
    );
    assert!(
        count_kind(&root, "gate.meta_recovered") >= 1,
        "recovery record required"
    );
    // Temp debris must not become SoT.
    let meta: Value = serde_json::from_str(&fs::read_to_string(meta_path(&root)).unwrap()).unwrap();
    assert_ne!(meta["next_event"], 999);
}

#[test]
fn passa_refuses_meta_two_or_more_behind() {
    let root = scratch("two-behind");
    book(&root);
    issue_and_pull(&root);
    let last_n = last_event_n(&root);
    assert!(last_n >= 3, "need enough events for ≥2 behind");
    set_meta_next(&root, last_n - 1); // log_next = last_n+1; meta = last_n-1 → 2 behind
    let r = ws(&root, &["packs", "list", "--as", "codex-prime", "--json"]);
    assert_ne!(r.status, 0, "≥2 behind must refuse: {}", r.raw);
    let low = r.raw.to_ascii_lowercase();
    assert!(
        low.contains("deflated") || low.contains("incomplete") || low.contains("next_event"),
        "{}",
        r.raw
    );
}

#[test]
fn passa_refuses_meta_ahead_of_log() {
    let root = scratch("ahead");
    book(&root);
    issue_and_pull(&root);
    let last_n = last_event_n(&root);
    set_meta_next(&root, last_n + 5);
    let r = ws(&root, &["packs", "list", "--as", "codex-prime", "--json"]);
    assert_ne!(r.status, 0, "meta ahead must refuse: {}", r.raw);
    let low = r.raw.to_ascii_lowercase();
    assert!(
        low.contains("truncated") || low.contains("incomplete"),
        "{}",
        r.raw
    );
}

#[test]
fn passa_refuses_torn_last_line_and_does_not_drop_it() {
    let root = scratch("torn");
    book(&root);
    issue_and_pull(&root);
    let path = events_path(&root);
    let before = fs::read(&path).unwrap();
    {
        use std::io::Write;
        let mut f = fs::OpenOptions::new().append(true).open(&path).unwrap();
        write!(f, "{{\"n\":99,\"unix\":1,\"kind\":\"return.submit\",\"actor\":\"x\",\"body\":{{").unwrap();
    }
    let after_plant = fs::read(&path).unwrap();
    assert!(after_plant.len() > before.len());

    let r = ws(&root, &["gate", "verify", "--json"]);
    assert_ne!(r.status, 0, "torn last line must refuse: {}", r.raw);
    let low = r.raw.to_ascii_lowercase();
    assert!(
        low.contains("malformed") || low.contains("repair") || low.contains("parse"),
        "{}",
        r.raw
    );
    // Damaged bytes still on disk — never dropped by open/verify.
    let still = fs::read(&path).unwrap();
    assert_eq!(still, after_plant, "must not truncate/drop damaged SoT line");
}

#[test]
fn passa_refuses_empty_or_unreadable_meta() {
    let root = scratch("empty-meta");
    book(&root);
    issue_and_pull(&root);
    fs::write(meta_path(&root), "").unwrap();
    let r = ws(&root, &["packs", "list", "--as", "codex-prime", "--json"]);
    assert_ne!(r.status, 0, "empty meta must refuse: {}", r.raw);

    let root2 = scratch("bad-meta");
    book(&root2);
    issue_and_pull(&root2);
    fs::write(meta_path(&root2), "{not-json").unwrap();
    let r = ws(&root2, &["packs", "list", "--as", "codex-prime", "--json"]);
    assert_ne!(r.status, 0, "unreadable meta must refuse: {}", r.raw);
}

/// A2.2 behavior: `meta.json.tmp` is never SoT — live empty meta refuses even when tmp
/// holds pretty JSON; leftover tmp beside a good live meta does not block open.
#[test]
fn passa_meta_tmp_is_not_source_of_truth() {
    let root = scratch("meta-tmp");
    book(&root);
    issue_and_pull(&root);
    let live = meta_path(&root);
    let tmp = root.join(".ws/gate/meta.json.tmp");
    let good = fs::read_to_string(&live).unwrap();

    // Crash-after-temp-write simulation: tmp has a forged next_event; live stays good.
    fs::write(&tmp, "{ \"next_event\": 999999, \"version\": 1 }\n").unwrap();
    let r = ws(&root, &["packs", "list", "--as", "codex-prime", "--json"]);
    assert_eq!(r.status, 0, "leftover tmp must not block open: {}", r.raw);
    let meta: Value = serde_json::from_str(&fs::read_to_string(&live).unwrap()).unwrap();
    assert_ne!(
        meta["next_event"].as_u64().unwrap_or(0),
        999999,
        "must read live meta.json, not .tmp"
    );

    // Live truncated empty; only tmp has content → still refuse (tmp is not promoted).
    fs::write(&live, "").unwrap();
    fs::write(&tmp, &good).unwrap();
    let r = ws(&root, &["packs", "list", "--as", "codex-prime", "--json"]);
    assert_ne!(
        r.status, 0,
        "empty live meta must refuse even if meta.json.tmp is valid: {}",
        r.raw
    );
    assert_eq!(
        fs::read_to_string(&live).unwrap(),
        "",
        "refuse must leave empty live meta unchanged"
    );
}

/// A2.1: one-behind + whole last line with **no trailing newline** must not join
/// `gate.meta_recovered` onto that line. Both lines stay whole; a second open works.
#[test]
fn passa_a21_missing_trailing_newline_recovers_without_joining() {
    let root = scratch("a21-join");
    book(&root);
    issue_and_pull(&root);
    let path = events_path(&root);
    let raw = fs::read(&path).unwrap();
    assert!(raw.ends_with(b"\n"));
    fs::write(&path, &raw[..raw.len() - 1]).unwrap(); // strip final newline only
    let last_n = last_event_n(&root);
    set_meta_next(&root, last_n);

    let before = fs::read(&path).unwrap();
    assert!(!before.ends_with(b"\n"));

    let r = ws(&root, &["gate", "verify", "--json"]);
    assert_eq!(r.status, 0, "first open/verify must succeed: {}", r.raw);

    let after = fs::read(&path).unwrap();
    assert!(
        !after.windows(2).any(|w| w == b"}{"),
        "must not join JSON objects: {}",
        String::from_utf8_lossy(&after[after.len().saturating_sub(200)..])
    );
    let lines: Vec<&[u8]> = after
        .split(|b| *b == b'\n')
        .filter(|l| !l.is_empty())
        .collect();
    assert!(lines.len() >= 2, "expected prior lines + recovery");
    for (i, line) in lines.iter().enumerate() {
        let v: Value = serde_json::from_slice(line)
            .unwrap_or_else(|e| panic!("line {i} must be whole JSON: {e}"));
        assert!(v.get("kind").is_some(), "line {i}");
    }
    assert!(
        count_kind(&root, "gate.meta_recovered") >= 1,
        "recovery record required"
    );

    let r2 = ws(&root, &["gate", "verify", "--json"]);
    assert_eq!(r2.status, 0, "second open must work: {}", r2.raw);
}

/// A2.1: last line not whole + no trailing newline → refuse; every byte unchanged.
#[test]
fn passa_a21_incomplete_last_line_no_newline_refuses_unchanged() {
    let root = scratch("a21-torn");
    book(&root);
    issue_and_pull(&root);
    let path = events_path(&root);
    let raw = fs::read(&path).unwrap();
    assert!(raw.ends_with(b"\n"));
    // Strip newline then truncate so the last line is incomplete JSON.
    let mut damaged = raw[..raw.len() - 1].to_vec();
    damaged.truncate(damaged.len().saturating_sub(40));
    fs::write(&path, &damaged).unwrap();
    let planted = fs::read(&path).unwrap();
    assert!(!planted.ends_with(b"\n"));

    let r = ws(&root, &["gate", "verify", "--json"]);
    assert_ne!(r.status, 0, "incomplete last line must refuse: {}", r.raw);
    assert_eq!(
        fs::read(&path).unwrap(),
        planted,
        "refuse must leave every byte alone"
    );
}

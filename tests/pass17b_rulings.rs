//! Pass 17b: Director rulings Dec 16 2026 (Matthew, 8:46 AM CST).
//! Q-USAGE (3.13): empty wired usage hook; status/TUI show
//!   "not wired (Director ruling Dec 16)".
//! Q-PAID (10.9): cost ledger in gate log; hand + worker report; status/TUI totals.
//! Q-PAID (10.16): no paid limit; no refuse-on-cost. Deferred by ruling.
//! Real tests — remove the feature and these fail.

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use workstation::gate::{provider_usage_hook, PAID_LIMIT_DEFERRED, USAGE_NOT_WIRED};
use workstation::prompt::VecPrompt;
use workstation::session::{run_with, SessionOpts};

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

fn scratch() -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ws-p17b-{}-{}-{}",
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
            "p17b-rulings",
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

fn session_out(root: &Path, cmds: &[&str]) -> String {
    let mut lines = vec!["yes".to_string(), "no".to_string()];
    for c in cmds {
        lines.push((*c).to_string());
    }
    lines.push("quit".to_string());
    let mut pr = VecPrompt::new(lines);
    run_with(root, SessionOpts::default(), &mut pr).expect("session");
    pr.out.join("\n")
}

// --- 3.13 usage hook ---

#[test]
fn usage_hook_exists_and_is_called_on_workers_status() {
    let root = scratch();
    book(&root);
    // Direct hook shape (exists).
    let hook = provider_usage_hook(Some("grok-01"));
    assert_eq!(hook["hook"], "provider_usage");
    assert_eq!(hook["wired"], true);
    assert_eq!(hook["recording"], false);
    assert_eq!(hook["status"].as_str(), Some(USAGE_NOT_WIRED));
    assert!(hook["entries"].as_array().unwrap().is_empty());

    let r = ws(
        &root,
        &["workers", "status", "--id", "grok-01", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let usage = &r.json["data"]["usage"];
    assert_eq!(
        usage["hook"].as_str(),
        Some("provider_usage"),
        "hook must be called on workers status: {}",
        r.json
    );
    assert_eq!(usage["status"].as_str(), Some(USAGE_NOT_WIRED), "{}", r.json);
    assert_eq!(usage["wired"], true);
    assert_eq!(usage["recording"], false);

    // Limits path also returns the hook.
    let r = ws(
        &root,
        &[
            "projects",
            "set-limits",
            "--max-workers",
            "4",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(
        r.json["data"]["provider_usage"]["hook"].as_str(),
        Some("provider_usage"),
        "limits path must call usage hook: {}",
        r.json
    );
    assert_eq!(
        r.json["data"]["provider_usage"]["status"].as_str(),
        Some(USAGE_NOT_WIRED)
    );

    let out = session_out(&root, &["show workers", "director"]);
    assert!(
        out.contains(USAGE_NOT_WIRED),
        "TUI must show usage not-wired marker: {out}"
    );
    assert!(
        !out.to_ascii_lowercase().contains("not yet ruled"),
        "Pass 18 'not yet ruled' must be replaced: {out}"
    );
}

// --- 10.9 cost ledger ---

#[test]
fn cost_ledger_records_manual_and_worker_report() {
    let root = scratch();
    book(&root);

    let r = ws(
        &root,
        &[
            "projects",
            "cost-record",
            "--amount",
            "1.50",
            "--unit",
            "usd",
            "--why",
            "hand entry for API batch",
            "--source",
            "manual",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "manual cost-record: {}", r.raw);
    let ledger = &r.json["data"]["cost"]["ledger"];
    assert_eq!(ledger["entry_count"], 1, "{}", r.json);
    assert!(
        ledger["totals"]["usd"].as_f64().unwrap_or(0.0) > 1.0,
        "totals must include usd: {}",
        r.json
    );
    assert_eq!(
        r.json["data"]["paid_limit"].as_str(),
        Some(PAID_LIMIT_DEFERRED),
        "{}",
        r.json
    );

    let r = ws(
        &root,
        &[
            "workers",
            "cost-report",
            "--amount",
            "0.25",
            "--unit",
            "usd",
            "--why",
            "worker reported token spend",
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "worker cost-report: {}", r.raw);
    assert_eq!(r.json["data"]["cost"]["ledger"]["entry_count"], 2, "{}", r.json);

    let r = ws(&root, &["projects", "cost", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["cost"]["ledger"]["entry_count"], 2);
    assert_eq!(
        r.json["data"]["cost"]["paid_limit"].as_str(),
        Some(PAID_LIMIT_DEFERRED)
    );
    assert_eq!(
        r.json["data"]["cost"]["provider_usage"]["status"].as_str(),
        Some(USAGE_NOT_WIRED)
    );

    // Views rebuild from the log (WS-D6).
    let before = r.json["data"]["cost"]["ledger"].clone();
    let _ = fs::remove_dir_all(root.join(".ws/gate/packs"));
    let _ = fs::remove_file(root.join(".ws/gate/project.json"));
    let r = ws(&root, &["gate", "rebuild", "--json"]);
    assert_eq!(r.status, 0, "rebuild: {}", r.raw);
    let r = ws(&root, &["projects", "cost", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(
        r.json["data"]["cost"]["ledger"]["entry_count"],
        before["entry_count"],
        "ledger must survive rebuild: {}",
        r.json
    );

    let out = session_out(&root, &["director"]);
    assert!(
        out.contains("Cost ledger") || out.contains("entries="),
        "TUI must show ledger: {out}"
    );
    assert!(
        out.contains(PAID_LIMIT_DEFERRED) || out.contains("deferred (Director ruling Dec 16)"),
        "TUI must show paid limit deferred: {out}"
    );
}

// --- 10.16: no refuse on cost ---

#[test]
fn high_recorded_cost_never_refuses_work() {
    let root = scratch();
    book(&root);
    // Record a huge cost — must not block create/issue/launch.
    let r = ws(
        &root,
        &[
            "projects",
            "cost-record",
            "--amount",
            "999999",
            "--unit",
            "usd",
            "--why",
            "prove no paid limit",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);

    let r = ws(
        &root,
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
            "still allowed after huge cost",
            "--reason",
            "no paid refuse",
            "--items",
            "w01:go",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "create must not refuse on cost: {}", r.raw);
    let r = ws(
        &root,
        &["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "issue must not refuse on cost: {}", r.raw);

    // No max_paid / paid-limit refuse string anywhere in status.
    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let raw = r.raw.to_ascii_lowercase();
    assert!(
        !raw.contains("paid limit exceeded") && !raw.contains("max_paid"),
        "must not refuse or surface a paid-limit gate: {}",
        r.raw
    );
    assert_eq!(
        r.json["data"]["cost"]["paid_limit"].as_str(),
        Some(PAID_LIMIT_DEFERRED)
    );
}

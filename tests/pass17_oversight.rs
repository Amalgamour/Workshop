//! Pass 17: oversight hooks (CLI) — escalate, objective, decisions,
//! approval, max-workers=running, revoke, auto-retry / recursive /
//! resource limits. Not 3.13 / 10.9 / 10.16 (Pass 17b).
//! Real tests — remove the feature and these fail.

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

fn scratch() -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ws-p17-{}-{}-{}",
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
            "p17-oversight",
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
}

fn reg(root: &Path, id: &str, caps: &str) {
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

fn sleep_script(root: &Path) -> PathBuf {
    #[cfg(not(windows))]
    {
        let p = root.join("sleep.sh");
        fs::write(&p, "#!/bin/sh\nsleep 30\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&p).unwrap().permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&p, perms).unwrap();
        }
        p
    }
    #[cfg(windows)]
    {
        let p = root.join("sleep.cmd");
        fs::write(&p, "@echo off\r\nping -n 31 127.0.0.1 >nul\r\n").unwrap();
        p
    }
}

#[test]
fn project_objective_on_status_and_handoff() {
    let root = scratch();
    book(&root);
    let r = ws(
        &root,
        &[
            "projects",
            "set-objective",
            "--text",
            "prove SeqAddr at A=1",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(
        r.json["data"]["objective"].as_str().unwrap_or(""),
        "prove SeqAddr at A=1"
    );
    let r = ws(&root, &["handoff", "export", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(
        r.json["data"]["project"]["objective"]
            .as_str()
            .unwrap_or(""),
        "prove SeqAddr at A=1"
    );
    // WS-D6 rebuild keeps objective.
    let r = ws(&root, &["gate", "rebuild", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(
        r.json["data"]["objective"].as_str().unwrap_or(""),
        "prove SeqAddr at A=1"
    );
}

#[test]
fn escalate_creates_open_decision_director_resolves() {
    let root = scratch();
    book(&root);
    reg(&root, "grok-01", "builder");
    reg(&root, "claude-01", "checker");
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
            "x",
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
        &root,
        &["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        &root,
        &["packs", "pull", "--id", "A001", "--as", "grok-01", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        &root,
        &[
            "packs",
            "question",
            "--id",
            "A001",
            "--text",
            "which prism owns the point?",
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let qid = r.json["data"]["question"]["qid"]
        .as_str()
        .unwrap()
        .to_string();

    let r = ws(
        &root,
        &[
            "packs",
            "escalate",
            "--qid",
            &qid,
            "--why",
            "creative ownership call",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "escalate: {}", r.raw);
    let did = r.json["data"]["decision"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        r.json["data"]["decision"]["status"].as_str().unwrap_or(""),
        "open"
    );

    let r = ws(&root, &["decisions", "list", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let open = r.json["data"]["open"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(
        open.iter().any(|d| d["id"].as_str() == Some(did.as_str())),
        "open decisions must include {did}: {}",
        r.raw
    );

    let r = ws(&root, &["projects", "status", "--json"]);
    assert!(
        r.json["data"]["open_decisions"]
            .as_array()
            .map(|a| !a.is_empty())
            .unwrap_or(false),
        "status must surface open_decisions: {}",
        r.raw
    );

    let r = ws(
        &root,
        &[
            "decisions",
            "resolve",
            "--id",
            &did,
            "--text",
            "prism P owns it",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "resolve: {}", r.raw);
    let r = ws(&root, &["decisions", "list", "--json"]);
    let open = r.json["data"]["open"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(
        open.iter().all(|d| d["id"].as_str() != Some(did.as_str())),
        "resolved decision must leave open list: {}",
        r.raw
    );
}

#[test]
fn builder_cannot_escalate() {
    let root = scratch();
    book(&root);
    reg(&root, "grok-01", "builder");
    reg(&root, "claude-01", "checker");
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
            "x",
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
        &root,
        &["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        &root,
        &["packs", "pull", "--id", "A001", "--as", "grok-01", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        &root,
        &[
            "packs",
            "question",
            "--id",
            "A001",
            "--text",
            "q",
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let qid = r.json["data"]["question"]["qid"]
        .as_str()
        .unwrap()
        .to_string();
    let r = ws(
        &root,
        &[
            "packs",
            "escalate",
            "--qid",
            &qid,
            "--why",
            "nope",
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "builder escalate → 3: {}", r.raw);
}

#[test]
fn approval_required_blocks_launch_until_granted() {
    let root = scratch();
    book(&root);
    let script = sleep_script(&root);
    let r = ws(
        &root,
        &[
            "projects",
            "set-limits",
            "--require-approval",
            "launch",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        &root,
        &[
            "workers",
            "register",
            "--id",
            "shell-01",
            "--model",
            "m",
            "--provider",
            "cli",
            "--capabilities",
            "builder",
            "--executable",
            script.to_str().unwrap(),
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);

    let r = ws(
        &root,
        &["workers", "launch", "--id", "shell-01", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 3, "launch without approval → 3: {}", r.raw);
    assert!(
        r.raw.to_ascii_lowercase().contains("approv"),
        "{}",
        r.raw
    );

    let r = ws(
        &root,
        &[
            "approvals",
            "request",
            "--op",
            "launch",
            "--target",
            "shell-01",
            "--why",
            "run shell",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let aid = r.json["data"]["approval"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let r = ws(
        &root,
        &[
            "approvals",
            "grant",
            "--id",
            &aid,
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);

    let r = ws(
        &root,
        &["workers", "launch", "--id", "shell-01", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "launch after grant: {}", r.raw);
    // Stop so we don't leave sleep hanging forever in the suite.
    let _ = ws(
        &root,
        &["workers", "stop", "--id", "shell-01", "--as", "codex-prime", "--json"],
    );
}

#[test]
fn max_workers_counts_running_not_registered() {
    let root = scratch();
    book(&root);
    let script = sleep_script(&root);
    let r = ws(
        &root,
        &[
            "projects",
            "set-limits",
            "--max-workers",
            "1",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    // Register two: registration itself must NOT hit max_workers (10.11 = running).
    for id in ["shell-01", "shell-02"] {
        let r = ws(
            &root,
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
                "builder",
                "--executable",
                script.to_str().unwrap(),
                "--as",
                "codex-prime",
                "--json",
            ],
        );
        assert_eq!(r.status, 0, "register {id} must be allowed: {}", r.raw);
    }
    let r = ws(
        &root,
        &["workers", "launch", "--id", "shell-01", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "first launch: {}", r.raw);
    let r = ws(
        &root,
        &["workers", "launch", "--id", "shell-02", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 3, "second running must refuse: {}", r.raw);
    assert!(
        r.raw.contains("max_workers") || r.raw.to_ascii_lowercase().contains("running"),
        "{}",
        r.raw
    );
    let _ = ws(
        &root,
        &["workers", "stop", "--id", "shell-01", "--as", "codex-prime", "--json"],
    );
}

#[test]
fn revoke_strips_builder_capability() {
    let root = scratch();
    book(&root);
    reg(&root, "grok-01", "builder");
    reg(&root, "claude-01", "checker");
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
            "x",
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
        &root,
        &["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);

    let r = ws(
        &root,
        &[
            "workers",
            "revoke",
            "--id",
            "grok-01",
            "--capabilities",
            "builder",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "revoke: {}", r.raw);

    let r = ws(
        &root,
        &["packs", "pull", "--id", "A001", "--as", "grok-01", "--json"],
    );
    assert_eq!(r.status, 3, "revoked builder pull → 3: {}", r.raw);
}

#[test]
fn worker_cannot_register_another_worker() {
    let root = scratch();
    book(&root);
    reg(&root, "grok-01", "builder");
    let r = ws(
        &root,
        &[
            "workers",
            "register",
            "--id",
            "spawned-01",
            "--model",
            "m",
            "--provider",
            "cli",
            "--capabilities",
            "builder",
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "recursive register → 3: {}", r.raw);
    assert!(
        r.raw.to_ascii_lowercase().contains("recursive")
            || r.raw.to_ascii_lowercase().contains("worker"),
        "{}",
        r.raw
    );
}

#[test]
fn max_auto_retries_refuses_further_launch_after_failures() {
    let root = scratch();
    book(&root);
    let script = root.join("fail.sh");
    fs::write(&script, "#!/bin/sh\nexit 1\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&script).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&script, perms).unwrap();
    }
    let r = ws(
        &root,
        &[
            "projects",
            "set-limits",
            "--max-auto-retries",
            "1",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        &root,
        &[
            "workers",
            "register",
            "--id",
            "fail-01",
            "--model",
            "m",
            "--provider",
            "cli",
            "--capabilities",
            "builder",
            "--executable",
            script.to_str().unwrap(),
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);

    // First launch (counts as attempt 0→1 after fail/reconcile path).
    let r = ws(
        &root,
        &["workers", "launch", "--id", "fail-01", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "first launch: {}", r.raw);
    // Wait for process to exit.
    std::thread::sleep(std::time::Duration::from_millis(200));
    let _ = ws(
        &root,
        &["workers", "status", "--id", "fail-01", "--json"],
    );

    // Second launch = one auto-retry (allowed when max=1).
    let r = ws(
        &root,
        &["workers", "launch", "--id", "fail-01", "--as", "codex-prime", "--json"],
    );
    // May succeed spawn then die, or already fail — either way under the limit.
    assert!(
        r.status == 0 || r.status == 3 || r.status == 6,
        "second launch status {}: {}",
        r.status,
        r.raw
    );
    std::thread::sleep(std::time::Duration::from_millis(200));
    let _ = ws(
        &root,
        &["workers", "status", "--id", "fail-01", "--json"],
    );

    // Third launch must hit max_auto_retries.
    let r = ws(
        &root,
        &["workers", "launch", "--id", "fail-01", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 3, "third launch → max_auto_retries: {}", r.raw);
    assert!(
        r.raw.to_ascii_lowercase().contains("retry")
            || r.raw.contains("max_auto_retries"),
        "{}",
        r.raw
    );
}

#[test]
fn max_events_refuses_further_mutations() {
    let root = scratch();
    book(&root);
    // Init already wrote events; set a tight ceiling just above current.
    let r = ws(&root, &["projects", "status", "--json"]);
    let n = r.json["data"]["events"].as_u64().unwrap_or(1);
    let ceiling = n + 1; // allow one more mutation, then refuse
    let r = ws(
        &root,
        &[
            "projects",
            "set-limits",
            "--max-events",
            &ceiling.to_string(),
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "set-limits itself is the last allowed: {}", r.raw);

    let r = ws(
        &root,
        &[
            "workers",
            "register",
            "--id",
            "extra-01",
            "--model",
            "m",
            "--provider",
            "cli",
            "--capabilities",
            "builder",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "over max_events → 3: {}", r.raw);
    assert!(
        r.raw.contains("max_events") || r.raw.to_ascii_lowercase().contains("resource"),
        "{}",
        r.raw
    );
}

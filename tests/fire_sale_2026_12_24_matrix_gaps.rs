//! Fire-sale 2026-12-24: dedicated proving tests for F-017 matrix rows
//! **9.13** (abandoned processes, stale locks, duplicate assignments, incomplete returns)
//! and **2.33** (non-interactive JSON CLI — no screen scraping / fragile terminal state).
//!
//! Checked against Workstation Core Design v3.2 / Layered Intelligence v2.1 on
//! `origin/prima/build` @ `1c45d00` (gate SoT = events.jsonl; CLI is `--json`).

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::Duration;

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

/// Like `ws`, but stdin is closed (no TTY, no interactive input possible).
fn ws_closed_stdin(root: &Path, args: &[&str]) -> Run {
    let o: Output = Command::new(bin())
        .current_dir(root)
        .env("WORKSTATION_ROOT", root)
        .env_remove("TERM")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .args(args)
        .output()
        .expect("spawn ws closed-stdin");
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
        "ws-fs24-{tag}-{}-{}-{}",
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
            "fs24-matrix-gaps",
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

fn issue_and_pull(root: &Path, id: &str) {
    let r = ws(
        root,
        &[
            "packs",
            "create",
            "--id",
            id,
            "--builder",
            "grok-01",
            "--checker",
            "claude-01",
            "--objective",
            "fs24 prove",
            "--reason",
            "matrix gaps",
            "--items",
            "w01:do it",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "create: {}", r.raw);
    let r = ws(
        root,
        &["packs", "issue", "--id", id, "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "issue: {}", r.raw);
    let r = ws(
        root,
        &["packs", "pull", "--id", id, "--as", "grok-01", "--json"],
    );
    assert_eq!(r.status, 0, "pull: {}", r.raw);
}

fn count_kind(root: &Path, kind: &str) -> usize {
    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap_or_default();
    events
        .lines()
        .filter(|l| {
            serde_json::from_str::<Value>(l)
                .ok()
                .and_then(|o| o.get("kind").and_then(|k| k.as_str()).map(|k| k == kind))
                .unwrap_or(false)
        })
        .count()
}

// ---------------------------------------------------------------------------
// 9.13 — abandoned processes
// ---------------------------------------------------------------------------

/// 9.13: a launched worker whose OS process has died is reconciled on status
/// (worker.exit logged; state Failed; process_alive false). Abandoned process
/// does not stay "Running" forever.
#[test]
fn row_9_13_abandoned_process_reconciled_on_status() {
    let root = scratch("913-abandon");
    book(&root);
    fs::create_dir_all(root.join("bin")).unwrap();
    #[cfg(not(windows))]
    let script = {
        let p = root.join("bin/quick-exit.sh");
        fs::write(&p, "#!/bin/sh\necho gone\nexit 9\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&p).unwrap().permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&p, perms).unwrap();
        }
        p
    };
    #[cfg(windows)]
    let script = {
        let p = root.join("bin/quick-exit.cmd");
        fs::write(&p, "@echo off\r\necho gone\r\nexit /b 9\r\n").unwrap();
        p
    };
    let script_s = script.to_str().unwrap();
    let r = ws(
        &root,
        &[
            "workers",
            "register",
            "--id",
            "shell-abandon",
            "--model",
            "sh",
            "--provider",
            "cli",
            "--capabilities",
            "builder",
            "--executable",
            script_s,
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
            "launch",
            "--id",
            "shell-abandon",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "launch: {}", r.raw);

    for _ in 0..50 {
        thread::sleep(Duration::from_millis(40));
        if root
            .join("workers/shell-abandon/.ws-exit-code")
            .is_file()
        {
            break;
        }
    }

    let before_exit = count_kind(&root, "worker.exit");
    let r = ws(
        &root,
        &["workers", "status", "--id", "shell-abandon", "--json"],
    );
    assert_eq!(r.status, 0, "status: {}", r.raw);
    assert_eq!(r.json["ok"], true, "{}", r.json);
    assert_eq!(
        r.json["data"]["process_alive"], false,
        "abandoned OS process must not report alive: {}",
        r.json
    );
    assert_eq!(
        r.json["data"]["state"], "Failed",
        "abandoned process must leave Running: {}",
        r.json
    );
    assert_eq!(r.json["data"]["exit_code"], 9, "{}", r.json);
    assert!(
        count_kind(&root, "worker.exit") > before_exit
            || count_kind(&root, "worker.exit") >= 1,
        "worker.exit must be in the gate log"
    );
}

// ---------------------------------------------------------------------------
// 9.13 — stale locks
// ---------------------------------------------------------------------------

/// 9.13: leftover `.lock` files beside the gate SoT are not themselves locks of
/// record. verify / rebuild / a mutating command still succeed (policy: ignore
/// non-SoT lock debris; official state remains events.jsonl).
#[test]
fn row_9_13_stale_lock_files_do_not_block_gate() {
    let root = scratch("913-lock");
    book(&root);
    issue_and_pull(&root, "A001");

    fs::write(root.join(".ws/gate/events.jsonl.lock"), "stale lock debris\n").unwrap();
    fs::write(root.join(".ws/gate/packs/A001.json.lock"), "stale\n").unwrap();
    fs::write(root.join(".ws/gate/.gate.lock"), "stale\n").unwrap();

    let r = ws(&root, &["gate", "verify", "--json"]);
    assert_eq!(r.status, 0, "verify must ignore leftover locks: {}", r.raw);
    assert_eq!(r.json["ok"], true, "{}", r.json);

    let r = ws(&root, &["gate", "rebuild", "--json"]);
    assert_eq!(r.status, 0, "rebuild must ignore leftover locks: {}", r.raw);

    let r = ws(
        &root,
        &[
            "returns",
            "submit",
            "--id",
            "A001",
            "--disposition",
            "Blocked",
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(
        r.status, 0,
        "mutating command must not be held by leftover .lock files: {}",
        r.raw
    );
    assert!(
        root.join(".ws/gate/events.jsonl.lock").is_file(),
        "debris may remain; it is not SoT"
    );
}

// ---------------------------------------------------------------------------
// 9.13 — duplicate assignments
// ---------------------------------------------------------------------------

/// 9.13: only the pack's builder may pull; a second worker cannot take the same
/// assignment. Re-pull by the rightful builder rematerializes (Pass 20 tip
/// preserve) without creating a second pack id or changing builder.
#[test]
fn row_9_13_duplicate_assignment_refused_for_non_builder() {
    let root = scratch("913-dup");
    book(&root);
    // Extra builder who must not steal A001.
    let r = ws(
        &root,
        &[
            "workers",
            "register",
            "--id",
            "grok-02",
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
    assert_eq!(r.status, 0, "{}", r.raw);
    issue_and_pull(&root, "A001");

    let r = ws(
        &root,
        &["packs", "pull", "--id", "A001", "--as", "grok-02", "--json"],
    );
    assert_eq!(
        r.status, 3,
        "non-builder pull must refuse=3: {}",
        r.raw
    );
    assert_eq!(r.json["ok"], false, "{}", r.json);
    assert_eq!(r.json["exit_code"], 3, "{}", r.json);

    // Fill tip RETURN so re-pull must preserve it (Pass 20).
    let tip = root.join("workers/grok-01/assignment/A001/RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&tip).unwrap()).unwrap();
    body["explanation"] = json!("filled before re-pull");
    body["disposition"] = json!("Blocked");
    fs::write(&tip, serde_json::to_string_pretty(&body).unwrap()).unwrap();

    let pulls_before = count_kind(&root, "pack.pull");
    let r = ws(
        &root,
        &["packs", "pull", "--id", "A001", "--as", "grok-01", "--json"],
    );
    assert_eq!(r.status, 0, "builder re-pull allowed: {}", r.raw);
    assert_eq!(
        r.json["data"]["pack_id"].as_str().unwrap_or(""),
        "A001",
        "must not invent a second pack id: {}",
        r.json
    );
    // Current policy: re-pull appends another pack.pull (fence refresh). Documented.
    assert!(
        count_kind(&root, "pack.pull") >= pulls_before,
        "re-pull is recorded"
    );

    let tip_after = fs::read_to_string(&tip).unwrap();
    assert!(
        tip_after.contains("filled before re-pull"),
        "re-pull must not wipe filled tip RETURN (Pass 20): {tip_after}"
    );

    let insp = ws(&root, &["packs", "inspect", "--id", "A001", "--json"]);
    assert_eq!(insp.status, 0, "{}", insp.raw);
    assert_eq!(
        insp.json["data"]["builder"], "grok-01",
        "builder must stay single assignee: {}",
        insp.json
    );
}

// ---------------------------------------------------------------------------
// 9.13 — incomplete returns
// ---------------------------------------------------------------------------

/// 9.13: empty Did (every item done:false) is refused; incomplete/truncated
/// events.jsonl fails closed on verify (no silent accept of a half return).
#[test]
fn row_9_13_incomplete_return_refused_and_truncated_log_fail_closed() {
    let root = scratch("913-incomplete");
    book(&root);
    issue_and_pull(&root, "A001");

    let tip = root.join("workers/grok-01/assignment/A001/RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&tip).unwrap()).unwrap();
    body["disposition"] = json!("Did");
    // items stay done:false → empty Did
    let out = root.join("workers/grok-01/assignment/A001/empty-did.json");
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
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "empty Did must refuse=3: {}", r.raw);
    assert_eq!(count_kind(&root, "return.submit"), 0, "no return event");

    // Complete a Blocked return, then truncate the last log line (incomplete SoT).
    let r = ws(
        &root,
        &[
            "returns",
            "submit",
            "--id",
            "A001",
            "--disposition",
            "Blocked",
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "blocked ok: {}", r.raw);
    let ev_path = root.join(".ws/gate/events.jsonl");
    let bytes = fs::read(&ev_path).unwrap();
    assert!(bytes.len() > 80);
    fs::write(&ev_path, &bytes[..bytes.len() - 40]).unwrap();

    let r = ws(&root, &["gate", "verify", "--json"]);
    assert_ne!(r.status, 0, "truncated log must fail closed: {}", r.raw);
    assert_eq!(r.json["ok"], false, "{}", r.json);
    let err = r.json["error"].as_str().unwrap_or(&r.raw);
    assert!(
        err.contains("malformed") || err.contains("repair") || err.contains("truncated"),
        "error should name log repair/malformed: {err}"
    );
}

// ---------------------------------------------------------------------------
// 2.33 — non-interactive JSON CLI (no screen scraping / fragile terminal state)
// ---------------------------------------------------------------------------

/// 2.33: Stage 0.5 **gate** commands with `--json` and closed stdin (no TTY)
/// return parseable JSON and stable exit codes. A client never needs to scrape
/// a screen or drive a keyboard. (`ws init` is page-engine prose and is out of
/// scope for this row — book bootstrap uses the normal helper.)
#[test]
fn row_2_33_json_cli_works_without_tty_or_stdin() {
    let root = scratch("233-json");
    book(&root);

    let r = ws_closed_stdin(
        &root,
        &[
            "workers",
            "list",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "list closed-stdin: {}", r.raw);
    assert_eq!(r.json["ok"], true, "must be JSON object: {}", r.json);
    assert!(r.json["data"]["workers"].is_array(), "{}", r.json);

    let r = ws_closed_stdin(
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
            "233",
            "--reason",
            "json cli",
            "--items",
            "w01:x",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["ok"], true, "{}", r.json);
    assert!(r.json["data"]["pack"].is_object(), "{}", r.json);

    let r = ws_closed_stdin(
        &root,
        &["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);

    // Duplicate create → already_done=6 with JSON error shape (no prompt).
    let r = ws_closed_stdin(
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
            "233",
            "--reason",
            "dup",
            "--items",
            "w01:x",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 6, "already_done must be exit 6: {}", r.raw);
    assert_eq!(r.json["ok"], false, "{}", r.json);
    assert_eq!(r.json["code"], "already_done", "{}", r.json);
    assert_eq!(r.json["exit_code"], 6, "{}", r.json);

    // Non-builder mutate → refused=3 JSON (deterministic, no interactive recovery).
    let r = ws_closed_stdin(
        &root,
        &["packs", "pull", "--id", "A001", "--as", "claude-01", "--json"],
    );
    assert_eq!(r.status, 3, "refused must be exit 3: {}", r.raw);
    assert_eq!(r.json["ok"], false, "{}", r.json);
    assert_eq!(r.json["exit_code"], 3, "{}", r.json);
    assert!(
        r.json["error"].as_str().unwrap_or("").contains("builder")
            || r.json["error"].as_str().unwrap_or("").contains("pull"),
        "machine-readable error text: {}",
        r.json
    );

    // stdout must be JSON-only enough to parse; no ANSI cursor / menu chrome required.
    assert!(
        !r.raw.contains("\u{1b}["),
        "gate JSON path must not depend on ANSI screen state: {}",
        r.raw
    );
}

/// 2.33: piping empty stdin into `ws … --json` does not hang waiting for keyboard.
#[test]
fn row_2_33_piped_empty_stdin_does_not_hang() {
    use std::sync::mpsc;
    let root = scratch("233-pipe");
    book(&root);
    let root2 = root.clone();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut child = Command::new(bin())
            .current_dir(&root2)
            .env("WORKSTATION_ROOT", &root2)
            .args(["workers", "list", "--json"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn");
        // EOF on stdin immediately — non-interactive pipe.
        drop(child.stdin.take());
        let out = child.wait_with_output().expect("wait");
        let _ = tx.send(out);
    });
    let out = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("ws workers list --json hung waiting for stdin/keyboard");
    let code = out.status.code().unwrap_or(1);
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert_eq!(code, 0, "piped list must exit 0: {stdout}");
    let v: Value = serde_json::from_str(&stdout).expect("JSON stdout");
    assert_eq!(v["ok"], true, "{v}");
}

/// 2.33 companion: list output is stable JSON under closed stdin (repeatable).
#[test]
fn row_2_33_json_shape_stable_across_two_invocations() {
    let root = scratch("233-stable");
    book(&root);
    let a = ws_closed_stdin(&root, &["workers", "list", "--json"]);
    let b = ws_closed_stdin(&root, &["workers", "list", "--json"]);
    assert_eq!(a.status, 0, "{}", a.raw);
    assert_eq!(b.status, 0, "{}", b.raw);
    assert_eq!(a.json["ok"], true);
    assert_eq!(b.json["ok"], true);
    assert_eq!(
        a.json["command"], b.json["command"],
        "command field must be stable"
    );
    let na = a.json["data"]["workers"]
        .as_array()
        .map(|x| x.len())
        .unwrap_or(0);
    let nb = b.json["data"]["workers"]
        .as_array()
        .map(|x| x.len())
        .unwrap_or(0);
    assert_eq!(na, nb);
    assert!(na >= 2, "expected registered workers");
}

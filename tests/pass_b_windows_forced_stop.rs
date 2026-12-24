//! Pass B — forced-stop during `returns submit` must not leave a locked gate.
//! Runs on Linux (SIGKILL) and Windows (`taskkill /F`). Prima starts Windows CI
//! by hand on practice branches; this test must also pass where Linux applies.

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

static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn scratch(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ws-passb-{tag}-{}-{}-{}",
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
            "passb-forced-stop",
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

fn issue_pull_blocked_file(root: &Path) -> PathBuf {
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
            "passb",
            "--reason",
            "forced stop",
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

    let tip = root.join("workers/grok-01/assignment/A001/RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&tip).unwrap()).unwrap();
    body["disposition"] = json!("Blocked");
    body["explanation"] = json!("passb forced stop");
    let out = root.join("workers/grok-01/assignment/A001/RETURN-blocked.json");
    fs::write(&out, serde_json::to_string_pretty(&body).unwrap()).unwrap();
    out
}

fn force_kill(child: &mut std::process::Child) {
    #[cfg(windows)]
    {
        let pid = child.id();
        let _ = Command::new("taskkill")
            .args(["/F", "/PID", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = child.wait();
    }
    #[cfg(not(windows))]
    {
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Pass B: force-stop `returns submit` mid-flight; project must still open (verify 0).
/// Covers the same meta-lag lock-up class as Pass A, on real OS kill semantics.
#[test]
fn passb_forced_stop_during_submit_project_still_opens() {
    let root = scratch("kill-submit");
    book(&root);
    let ret = issue_pull_blocked_file(&root);
    let ret_rel = ret
        .strip_prefix(&root)
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/");

    let ev_path = root.join(".ws/gate/events.jsonl");
    let size0 = fs::metadata(&ev_path).map(|m| m.len()).unwrap_or(0);

    // Time a clean submit for a kill window (throwaway clone).
    let root_time = scratch("kill-time");
    book(&root_time);
    let ret_t = issue_pull_blocked_file(&root_time);
    let ret_t_rel = ret_t
        .strip_prefix(&root_time)
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/");
    let t0 = std::time::Instant::now();
    let _ = ws(
        &root_time,
        &[
            "returns",
            "submit",
            "--id",
            "A001",
            "--disposition",
            "Blocked",
            "--file",
            &ret_t_rel,
            "--as",
            "grok-01",
            "--json",
        ],
    );
    let submit_secs = t0.elapsed().as_secs_f64().max(0.002);

    let mut child = Command::new(bin())
        .current_dir(&root)
        .env("WORKSTATION_ROOT", &root)
        .args([
            "returns",
            "submit",
            "--id",
            "A001",
            "--disposition",
            "Blocked",
            "--file",
            &ret_rel,
            "--as",
            "grok-01",
            "--json",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn submit");

    // Prefer kill once the log grows (meta-lag window); else random short wait.
    let deadline = std::time::Instant::now() + Duration::from_secs_f64(submit_secs * 3.0 + 1.0);
    while std::time::Instant::now() < deadline {
        if fs::metadata(&ev_path).map(|m| m.len()).unwrap_or(0) > size0 {
            break;
        }
        if child.try_wait().ok().flatten().is_some() {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    if child.try_wait().ok().flatten().is_none() {
        // Small extra delay into the write_views / meta window.
        thread::sleep(Duration::from_millis(2));
        force_kill(&mut child);
    } else {
        let _ = child.wait();
    }

    let v = ws(&root, &["gate", "verify", "--json"]);
    assert_eq!(
        v.status, 0,
        "forced-stop must not lock the gate (verify): {}",
        v.raw
    );
    assert_eq!(v.json["ok"], true, "{}", v.json);

    let rb = ws(&root, &["gate", "rebuild", "--json"]);
    assert_eq!(
        rb.status, 0,
        "forced-stop must not lock rebuild: {}",
        rb.raw
    );
}

/// Pass B companion: SIM one-behind (whole line, old meta) opens on this OS too.
#[test]
fn passb_sim_one_behind_opens_after_verify() {
    let root = scratch("sim");
    book(&root);
    let ret = issue_pull_blocked_file(&root);
    let ret_rel = ret
        .strip_prefix(&root)
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/");
    let meta_path = root.join(".ws/gate/meta.json");
    let old_meta = fs::read_to_string(&meta_path).unwrap();
    let r = ws(
        &root,
        &[
            "returns",
            "submit",
            "--id",
            "A001",
            "--disposition",
            "Blocked",
            "--file",
            &ret_rel,
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "submit: {}", r.raw);
    fs::write(&meta_path, old_meta).unwrap();
    let v = ws(&root, &["gate", "verify", "--json"]);
    assert_eq!(v.status, 0, "SIM one-behind must open: {}", v.raw);
}

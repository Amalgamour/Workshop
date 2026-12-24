//! Pass C — `workers stop` must end the whole process group (not only the sh
//! wrapper). Ask the OS whether the real worker is gone; do not trust status
//! alone. Cover polite-ignore, pid reuse, and resume leaving exactly one copy.
//!
//! Windows: same checks via tasklist / OS probes; Windows is not proven until
//! Prima hand-runs CI.

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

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
        "ws-passc-{tag}-{}-{}-{}",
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

fn write_script(root: &Path, name: &str, body: &str) -> String {
    let bin_dir = root.join("bin");
    fs::create_dir_all(&bin_dir).unwrap();
    let p = bin_dir.join(name);
    fs::write(&p, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&p).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&p, perms).unwrap();
    }
    p.to_str().unwrap().to_string()
}

fn register_exec(root: &Path, exe: &str) {
    let r = ws(
        root,
        &[
            "workers",
            "register",
            "--id",
            "shell-w",
            "--model",
            "sh",
            "--provider",
            "cli",
            "--capabilities",
            "builder",
            "--executable",
            exe,
            "--can-resume",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "register: {}", r.raw);
}

fn launch(root: &Path) -> u32 {
    let r = ws(
        root,
        &[
            "workers",
            "launch",
            "--id",
            "shell-w",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "launch: {}", r.raw);
    let pid = r.json["data"]["pid"].as_u64().unwrap_or(0) as u32;
    assert!(pid > 0, "pid: {}", r.json);
    pid
}

fn os_pid_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    #[cfg(windows)]
    {
        Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .output()
            .ok()
            .map(|o| {
                let t = String::from_utf8_lossy(&o.stdout);
                t.contains(&pid.to_string())
            })
            .unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        if let Ok(stat) = fs::read_to_string(format!("/proc/{pid}/stat")) {
            if let Some(after) = stat.find(") ").map(|i| &stat[i + 2..]) {
                if after.starts_with('Z') {
                    return false;
                }
            }
        }
        Command::new("kill")
            .args(["-0", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }
}

/// Descendants of `pid` (Linux: /proc ppid walk; Windows: best-effort wmic).
fn os_child_pids(pid: u32) -> Vec<u32> {
    let mut out = Vec::new();
    #[cfg(not(windows))]
    {
        let Ok(rd) = fs::read_dir("/proc") else {
            return out;
        };
        for e in rd.flatten() {
            let name = e.file_name();
            let Some(s) = name.to_str() else { continue };
            let Ok(cand) = s.parse::<u32>() else { continue };
            let stat = fs::read_to_string(format!("/proc/{cand}/stat")).unwrap_or_default();
            // stat: pid (comm) state ppid ...
            let after = stat.find(") ").map(|i| &stat[i + 2..]).unwrap_or("");
            let mut parts = after.split_whitespace();
            let _state = parts.next();
            if let Some(ppid_s) = parts.next() {
                if ppid_s.parse::<u32>().ok() == Some(pid) {
                    out.push(cand);
                }
            }
        }
    }
    #[cfg(windows)]
    {
        let _ = pid;
    }
    out
}

fn wait_file(path: &Path, timeout: Duration) -> bool {
    let start = Instant::now();
    while start.elapsed() < timeout {
        if path.is_file() {
            return true;
        }
        thread::sleep(Duration::from_millis(20));
    }
    false
}

fn file_size(path: &Path) -> u64 {
    fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

/// Pass C: stop kills real worker + children; output stops growing; resume → one live copy.
#[test]
fn passc_stop_kills_real_worker_and_resume_is_single() {
    let root = scratch("group");
    let r = ws(
        root.as_path(),
        &[
            "init",
            "--project-name",
            "passc",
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

    // Worker ignores SIGTERM (polite stop) and keeps writing — group KILL must win.
    #[cfg(not(windows))]
    let script = write_script(
        &root,
        "ignore-term.sh",
        r#"#!/bin/sh
trap '' TERM
OUT="${WS_WORKER_ROOT}/evidence/tick.txt"
mkdir -p "$(dirname "$OUT")"
# child that also ignores TERM
( trap '' TERM; while true; do echo tick >> "$OUT"; sleep 0.05; done ) &
while true; do echo parent >> "$OUT"; sleep 0.05; done
"#,
    );
    #[cfg(windows)]
    let script = {
        let p = root.join("bin/ignore-term.cmd");
        fs::create_dir_all(root.join("bin")).unwrap();
        fs::write(
            &p,
            "@echo off\r\n\
set OUT=%WS_WORKER_ROOT%\\evidence\\tick.txt\r\n\
mkdir %WS_WORKER_ROOT%\\evidence 2>nul\r\n\
:loop\r\n\
echo tick>>\"%OUT%\"\r\n\
ping -n 1 127.0.0.1 >nul\r\n\
goto loop\r\n",
        )
        .unwrap();
        p.to_str().unwrap().to_string()
    };

    register_exec(&root, &script);
    let wrapper_pid = launch(&root);
    let tick = root.join("workers/shell-w/evidence/tick.txt");
    assert!(
        wait_file(&tick, Duration::from_secs(5)),
        "worker must start writing"
    );
    let size1 = file_size(&tick);
    thread::sleep(Duration::from_millis(200));
    let size2 = file_size(&tick);
    assert!(size2 > size1, "output must grow before stop");

    let children_before = os_child_pids(wrapper_pid);
    assert!(
        !children_before.is_empty() || cfg!(windows),
        "expected at least one child of sh wrapper on Linux (got {children_before:?})"
    );

    let r = ws(
        &root,
        &["workers", "stop", "--id", "shell-w", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "stop: {}", r.raw);
    assert_eq!(r.json["data"]["worker"]["state"], "Paused", "{}", r.json);

    // OS checks — not our status field alone.
    assert!(
        !os_pid_alive(wrapper_pid),
        "wrapper pid {wrapper_pid} must be gone"
    );
    for c in &children_before {
        assert!(!os_pid_alive(*c), "child pid {c} must be gone after stop");
    }

    let size_stop = file_size(&tick);
    thread::sleep(Duration::from_millis(300));
    let size_after = file_size(&tick);
    assert_eq!(
        size_after, size_stop,
        "output file must stop growing after stop ({size_stop} -> {size_after})"
    );

    // Resume → exactly one live process group leader.
    let r = ws(
        &root,
        &[
            "workers",
            "resume",
            "--id",
            "shell-w",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "resume: {}", r.raw);
    let pid2 = r.json["data"]["pid"].as_u64().unwrap_or(0) as u32;
    assert!(pid2 > 0 && os_pid_alive(pid2), "resumed pid live: {}", r.json);
    assert!(
        !os_pid_alive(wrapper_pid),
        "old wrapper must stay dead after resume"
    );

    // Count live writers: only the new tree should grow the file.
    let size_r1 = file_size(&tick);
    thread::sleep(Duration::from_millis(250));
    let size_r2 = file_size(&tick);
    assert!(size_r2 > size_r1, "one live copy should write after resume");

    let _ = ws(
        &root,
        &["workers", "stop", "--id", "shell-w", "--as", "codex-prime", "--json"],
    );
}

/// Pass C gap 3: saved pid now belongs to another program — that program survives;
/// refuse; clear stale pid so the worker is not stuck Running.
#[test]
fn passc_refuse_stop_when_pid_reused_by_foreign_process() {
    let root = scratch("reuse");
    let r = ws(
        &root,
        &[
            "init",
            "--project-name",
            "passc-reuse",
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

    #[cfg(not(windows))]
    let script = write_script(
        &root,
        "short.sh",
        "#!/bin/sh\necho hi > \"${WS_WORKER_ROOT}/evidence/x.txt\"\nsleep 0.2\n",
    );
    #[cfg(windows)]
    let script = {
        let p = root.join("bin/short.cmd");
        fs::create_dir_all(root.join("bin")).unwrap();
        fs::write(
            &p,
            "@echo off\r\nmkdir %WS_WORKER_ROOT%\\evidence 2>nul\r\necho hi>%WS_WORKER_ROOT%\\evidence\\x.txt\r\n",
        )
        .unwrap();
        p.to_str().unwrap().to_string()
    };
    register_exec(&root, &script);
    let _ = launch(&root);
    // Wait until worker exits so we can plant a foreign live pid.
    thread::sleep(Duration::from_millis(500));

    // Start a foreign process that must survive.
    #[cfg(not(windows))]
    let mut foreign = Command::new("sleep")
        .arg("60")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("sleep");
    #[cfg(windows)]
    let mut foreign = Command::new("ping")
        .args(["-n", "60", "127.0.0.1"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("ping");
    let foreign_pid = foreign.id();
    assert!(os_pid_alive(foreign_pid));

    // Plant foreign pid into the worker view (simulates reuse after restart).
    let ev_path = root.join(".ws/gate/events.jsonl");
    let text = fs::read_to_string(&ev_path).unwrap();
    let mut lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
    let mut planted = false;
    for line in lines.iter_mut().rev() {
        if let Ok(mut v) = serde_json::from_str::<Value>(line) {
            if v["kind"] == "worker.launch" || v["kind"] == "worker.resume" {
                v["body"]["pid"] = json!(foreign_pid);
                *line = serde_json::to_string(&v).unwrap();
                planted = true;
                break;
            }
        }
    }
    assert!(planted, "need a launch event to plant foreign pid");
    let mut out = lines.join("\n");
    out.push('\n');
    fs::write(&ev_path, out).unwrap();
    // Align meta next_event with log.
    let last: Value = serde_json::from_str(lines.last().unwrap()).unwrap();
    let last_n = last["n"].as_u64().unwrap();
    let meta_path = root.join(".ws/gate/meta.json");
    let mut meta: Value = serde_json::from_str(&fs::read_to_string(&meta_path).unwrap()).unwrap();
    meta["next_event"] = json!(last_n + 1);
    fs::write(&meta_path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();

    let before_stop_count = fs::read_to_string(&ev_path)
        .unwrap()
        .matches("\"kind\":\"worker.stop\"")
        .count();
    let r = ws(
        &root,
        &["workers", "stop", "--id", "shell-w", "--as", "codex-prime", "--json"],
    );
    assert_ne!(r.status, 0, "must refuse foreign pid stop: {}", r.raw);
    let low = r.raw.to_ascii_lowercase();
    assert!(
        low.contains("reuse") || low.contains("not this worker") || low.contains("foreign"),
        "error should name pid reuse: {}",
        r.raw
    );
    assert!(
        os_pid_alive(foreign_pid),
        "foreign process must survive"
    );
    let after_events = fs::read_to_string(&ev_path).unwrap();
    assert!(
        after_events.contains("\"kind\":\"worker.stale_pid\""),
        "must clear stale pid via worker.stale_pid event"
    );
    assert_eq!(
        after_events.matches("\"kind\":\"worker.stop\"").count(),
        before_stop_count,
        "must not append worker.stop for a foreign pid"
    );
    // Worker is not stuck Running with the foreign pid.
    let st = ws(
        &root,
        &["workers", "status", "--id", "shell-w", "--json"],
    );
    assert_eq!(st.status, 0, "{}", st.raw);
    assert_eq!(
        st.json["data"]["state"], "Paused",
        "stale clear leaves Paused: {}",
        st.json
    );
    assert!(
        st.json["data"]["pid"].is_null()
            || st.json["data"]["pid"].as_u64().unwrap_or(0) == 0,
        "pid cleared: {}",
        st.json
    );

    let _ = foreign.kill();
    let _ = foreign.wait();
}

/// Pass C gap 1: worker launched without setpgid (old binary shape) must still stop.
#[cfg(not(windows))]
#[test]
fn passc_stop_old_style_launch_without_setpgid() {
    let root = scratch("oldpg");
    let r = ws(
        &root,
        &[
            "init",
            "--project-name",
            "passc-oldpg",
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
    let script = write_script(
        &root,
        "old-style.sh",
        r#"#!/bin/sh
trap '' TERM
OUT="${WS_WORKER_ROOT}/evidence/tick.txt"
mkdir -p "$(dirname "$OUT")"
( trap '' TERM; while true; do echo tick >> "$OUT"; sleep 0.05; done ) &
while true; do echo parent >> "$OUT"; sleep 0.05; done
"#,
    );
    register_exec(&root, &script);
    // Register + plant a manual launch that did NOT call setpgid (old binary).
    let worker_cwd = root.join("workers/shell-w");
    fs::create_dir_all(worker_cwd.join("evidence")).unwrap();
    let abs_cwd = worker_cwd.canonicalize().unwrap();
    let abs_root = root.canonicalize().unwrap();
    let child = Command::new("sh")
        .arg(&script)
        .current_dir(&abs_cwd)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", std::env::var("HOME").unwrap_or_default())
        .env("WS_WORKER_ID", "shell-w")
        .env("WS_WORKER_ROOT", abs_cwd.display().to_string())
        .env("WORKSTATION_ROOT", abs_root.display().to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("old-style spawn");
    let wrapper_pid = child.id();
    // Detach so Drop doesn't kill; we stop via ws.
    std::mem::forget(child);

    let tick = worker_cwd.join("evidence/tick.txt");
    assert!(wait_file(&tick, Duration::from_secs(5)), "must write");
    let children = os_child_pids(wrapper_pid);
    assert!(!children.is_empty(), "old-style tree has children");

    // Ownership file as a current binary would write (pid+create); without setpgid.
    fs::write(
        worker_cwd.join(".ws-ownership.json"),
        format!(
            "{{\"pid\":{wrapper_pid},\"worker_id\":\"shell-w\",\"create_unix\":{}}}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs()
        ),
    )
    .unwrap();

    // Minimal gate events so status shows Running with this pid.
    let ev_path = root.join(".ws/gate/events.jsonl");
    let mut ev = fs::read_to_string(&ev_path).unwrap();
    if !ev.ends_with('\n') {
        ev.push('\n');
    }
    let n = ev.lines().filter(|l| !l.is_empty()).count() as u64 + 1;
    let launch = json!({
        "n": n,
        "unix": 1u64,
        "kind": "worker.launch",
        "actor": "codex-prime",
        "body": {
            "id": "shell-w",
            "pid": wrapper_pid,
            "executable": script,
            "cwd": "workers/shell-w",
            "state": "Running",
            "mode": "launch",
            "pack_id": "",
            "session_id": "old",
        }
    });
    ev.push_str(&serde_json::to_string(&launch).unwrap());
    ev.push('\n');
    fs::write(&ev_path, &ev).unwrap();
    let meta_path = root.join(".ws/gate/meta.json");
    let mut meta: Value = serde_json::from_str(&fs::read_to_string(&meta_path).unwrap()).unwrap();
    meta["next_event"] = json!(n + 1);
    fs::write(&meta_path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();

    let r = ws(
        &root,
        &["workers", "stop", "--id", "shell-w", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "old-style stop must succeed: {}", r.raw);
    assert!(!os_pid_alive(wrapper_pid), "wrapper gone");
    for c in &children {
        assert!(!os_pid_alive(*c), "child {c} gone after old-style stop");
    }
    let size_stop = file_size(&tick);
    thread::sleep(Duration::from_millis(250));
    assert_eq!(file_size(&tick), size_stop, "output must stop growing");
}

/// Pass C gap 2: wrapper dead, real worker still writing — must not record Paused
/// until orphans are gone; stop must kill them; resume must be single copy.
#[cfg(not(windows))]
#[test]
fn passc_stop_when_wrapper_dead_but_orphan_worker_alive() {
    let root = scratch("orphan");
    let r = ws(
        &root,
        &[
            "init",
            "--project-name",
            "passc-orphan",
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
    let script = write_script(
        &root,
        "orphan.sh",
        r#"#!/bin/sh
trap '' TERM
OUT="${WS_WORKER_ROOT}/evidence/tick.txt"
mkdir -p "$(dirname "$OUT")"
( trap '' TERM; while true; do echo tick >> "$OUT"; sleep 0.05; done ) &
while true; do echo parent >> "$OUT"; sleep 0.05; done
"#,
    );
    register_exec(&root, &script);
    let wrapper_pid = launch(&root);
    let tick = root.join("workers/shell-w/evidence/tick.txt");
    assert!(wait_file(&tick, Duration::from_secs(5)), "must write");
    let children = os_child_pids(wrapper_pid);
    assert!(!children.is_empty(), "need children before killing wrapper");

    // Kill only the wrapper (not the group) — simulates wrapper death leaving orphans.
    let _ = Command::new("kill")
        .args(["-9", &wrapper_pid.to_string()])
        .status();
    thread::sleep(Duration::from_millis(100));
    assert!(!os_pid_alive(wrapper_pid), "wrapper dead");
    let orphan_still: Vec<u32> = children.iter().copied().filter(|c| os_pid_alive(*c)).collect();
    assert!(
        !orphan_still.is_empty(),
        "orphan real worker must still be alive"
    );
    let size1 = file_size(&tick);
    thread::sleep(Duration::from_millis(200));
    assert!(file_size(&tick) > size1, "orphan still writing");

    let r = ws(
        &root,
        &["workers", "stop", "--id", "shell-w", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "stop must clear orphans: {}", r.raw);
    assert_eq!(r.json["data"]["worker"]["state"], "Paused", "{}", r.json);
    for c in &orphan_still {
        assert!(!os_pid_alive(*c), "orphan {c} must be gone");
    }
    let size_stop = file_size(&tick);
    thread::sleep(Duration::from_millis(250));
    assert_eq!(file_size(&tick), size_stop, "output stopped");

    let r = ws(
        &root,
        &[
            "workers",
            "resume",
            "--id",
            "shell-w",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "resume: {}", r.raw);
    let pid2 = r.json["data"]["pid"].as_u64().unwrap_or(0) as u32;
    assert!(os_pid_alive(pid2), "one live resume copy");
    for c in &orphan_still {
        assert!(!os_pid_alive(*c), "old orphan must stay dead after resume");
    }
    let _ = ws(
        &root,
        &["workers", "stop", "--id", "shell-w", "--as", "codex-prime", "--json"],
    );
}

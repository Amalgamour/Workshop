//! One authorized Workstation command per project (Matthew, Dec 24).
//! Two real `ws` processes on one project: first wins, the other is rejected.
//! Fail-on-old: this test fails on work/cursor d0196fa8 (duplicate event numbers
//! / project will not open). Pass-on-new: project always opens, no repeated `n`,
//! rejected commands leave the log unchanged.

use serde_json::Value;
use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_ws")
}

struct Run {
    status: i32,
    json: Value,
    raw: String,
}

fn ws(root: &Path, args: &[&str]) -> Run {
    let o = Command::new(bin())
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

fn spawn_ws(root: &Path, args: &[&str]) -> Child {
    Command::new(bin())
        .current_dir(root)
        .env("WORKSTATION_ROOT", root)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn ws")
}

fn finish(child: Child) -> Run {
    let o = child.wait_with_output().expect("wait ws");
    let stdout = String::from_utf8_lossy(&o.stdout).to_string();
    let stderr = String::from_utf8_lossy(&o.stderr).to_string();
    let raw = format!("{stdout}{stderr}");
    let status = o.status.code().unwrap_or(1);
    let json = serde_json::from_str(&stdout).unwrap_or(Value::Null);
    Run { status, json, raw }
}

static SEQ: AtomicU64 = AtomicU64::new(0);

fn scratch(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ws-onecmd-{tag}-{}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0),
        SEQ.fetch_add(1, Ordering::Relaxed)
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
            "onecmd",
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
    let r = ws(
        root,
        &[
            "workers",
            "register",
            "--id",
            "grok-01",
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
    assert_eq!(r.status, 0, "register: {}", r.raw);
}

fn copy_tree(src: &Path, dst: &Path) {
    let _ = fs::remove_dir_all(dst);
    copy_tree_inner(src, dst);
}

fn copy_tree_inner(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for e in fs::read_dir(src).unwrap() {
        let e = e.unwrap();
        let to = dst.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_tree_inner(&e.path(), &to);
        } else {
            fs::copy(e.path(), to).unwrap();
        }
    }
}

fn events_bytes(root: &Path) -> Vec<u8> {
    fs::read(root.join(".ws/gate/events.jsonl")).unwrap_or_default()
}

fn refusals_bytes(root: &Path) -> Vec<u8> {
    fs::read(root.join(".ws/gate/refusals.jsonl")).unwrap_or_default()
}

fn event_ns(root: &Path) -> Vec<u64> {
    let raw = String::from_utf8_lossy(&events_bytes(root)).into_owned();
    let mut ns = Vec::new();
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(line).unwrap_or(Value::Null);
        ns.push(v["n"].as_u64().unwrap_or(0));
    }
    ns
}

fn duplicate_ns(ns: &[u64]) -> Vec<u64> {
    let mut seen = BTreeSet::new();
    let mut dups = BTreeSet::new();
    for n in ns {
        if !seen.insert(*n) {
            dups.insert(*n);
        }
    }
    dups.into_iter().collect()
}

fn event_kinds(root: &Path) -> Vec<String> {
    let raw = String::from_utf8_lossy(&events_bytes(root)).into_owned();
    raw.lines()
        .filter_map(|line| {
            let v: Value = serde_json::from_str(line.trim()).ok()?;
            v["kind"].as_str().map(|s| s.to_string())
        })
        .collect()
}

fn trials() -> usize {
    std::env::var("ONECMD_TRIALS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(80)
}

fn lock_path(root: &Path) -> PathBuf {
    root.join(".ws/gate/command.lock")
}

/// Re-exec helper: hold the project OS lock until killed.
fn maybe_hold_lock_and_sleep() -> bool {
    let Ok(path) = std::env::var("ONECMD_HOLD_LOCK") else {
        return false;
    };
    let mut f = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(&path)
        .expect("open lock");
    f.try_lock().expect("hold lock");
    let _ = writeln!(f, "holder-pid={}", std::process::id());
    println!("HOLDING");
    let _ = std::io::stdout().flush();
    loop {
        std::thread::sleep(Duration::from_secs(30));
    }
}

fn spawn_lock_holder(root: &Path) -> Child {
    fs::create_dir_all(root.join(".ws/gate")).unwrap();
    let exe = std::env::current_exe().expect("current test exe");
    let mut child = Command::new(exe)
        .env("ONECMD_HOLD_LOCK", lock_path(root))
        .args(["hold_lock_helper", "--exact", "--nocapture"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn lock holder");
    let stdout = child.stdout.take().expect("holder stdout");
    let mut reader = BufReader::new(stdout);
    let start = Instant::now();
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line).unwrap_or(0);
        if line.contains("HOLDING") {
            break;
        }
        if n == 0 || start.elapsed() > Duration::from_secs(5) {
            let _ = child.kill();
            panic!("lock holder did not start");
        }
    }
    child
}

#[test]
fn hold_lock_helper() {
    if maybe_hold_lock_and_sleep() {
        unreachable!();
    }
}

/// DONE WHEN 1: two real ws processes, many times. Fails on d0196fa8.
#[test]
fn two_real_ws_processes_one_project_many_times() {
    let base = scratch("base");
    book(&base);
    let work = scratch("pair");
    let n = trials();
    let mut rejected = 0usize;
    let mut both_ok = 0usize;
    for i in 0..n {
        copy_tree(&base, &work);
        let before_events = events_bytes(&work);
        let before_refusals = refusals_bytes(&work);
        let pause = spawn_ws(
            &work,
            &[
                "projects",
                "pause",
                "--why",
                "pair",
                "--as",
                "codex-prime",
                "--json",
            ],
        );
        let message = spawn_ws(
            &work,
            &[
                "workers",
                "message",
                "--id",
                "grok-01",
                "--text",
                "hello",
                "--as",
                "codex-prime",
                "--json",
            ],
        );
        let a = finish(pause);
        let b = finish(message);

        let v = ws(&work, &["gate", "verify", "--json"]);
        assert_eq!(
            v.status, 0,
            "trial {i}: project must open after concurrent commands: {}",
            v.raw
        );
        let ns = event_ns(&work);
        let dups = duplicate_ns(&ns);
        assert!(
            dups.is_empty(),
            "trial {i}: duplicate event numbers {dups:?} in {ns:?}"
        );

        let busy_a = a.status == 7;
        let busy_b = b.status == 7;
        if busy_a || busy_b {
            rejected += 1;
            assert!(
                !(busy_a && busy_b),
                "trial {i}: both commands rejected; one must be authorized. a={} b={}",
                a.raw,
                b.raw
            );
            let winner = if busy_a { &b } else { &a };
            let loser = if busy_a { &a } else { &b };
            assert_eq!(winner.status, 0, "trial {i}: winner {}", winner.raw);
            assert_eq!(loser.json["code"], "busy", "trial {i}: {}", loser.raw);
            assert_eq!(loser.json["exit_code"], 7, "trial {i}: {}", loser.raw);
            assert_eq!(loser.json["ok"], false, "trial {i}: {}", loser.raw);
            let err = loser.json["error"].as_str().unwrap_or("");
            assert!(
                err.contains("another command is using this project"),
                "trial {i}: busy text: {err}"
            );
            assert!(
                err.contains("run it again"),
                "trial {i}: busy text must say run it again: {err}"
            );
            let kinds = event_kinds(&work);
            if busy_a {
                assert!(
                    !kinds.iter().any(|k| k == "project.pause"),
                    "trial {i}: rejected pause wrote an event: {kinds:?}"
                );
            }
            if busy_b {
                assert!(
                    !kinds.iter().any(|k| k == "worker.message"),
                    "trial {i}: rejected message wrote an event: {kinds:?}"
                );
            }
            assert_eq!(
                refusals_bytes(&work),
                before_refusals,
                "trial {i}: rejected command wrote a refusal receipt"
            );
            let after = events_bytes(&work);
            assert_ne!(
                after, before_events,
                "trial {i}: authorized command should append"
            );
        } else {
            // No overlap: both may run, one after the other. Still no lock-up.
            assert_eq!(a.status, 0, "trial {i}: pause {}", a.raw);
            assert_eq!(b.status, 0, "trial {i}: message {}", b.raw);
            both_ok += 1;
        }
    }
    println!(
        "ONECMD_TRIALS={n} rejected_overlap={rejected} both_ok_no_overlap={both_ok}"
    );
    // On a busy machine every trial may overlap; on a quiet one some may not.
    // The fail-on-old proof is: project always opens and no n repeats.
}

/// DONE WHEN 2: rejected is immediate, distinct JSON code, no wait, no retry.
#[test]
fn busy_is_immediate_and_has_its_own_json_code() {
    let root = scratch("busy");
    book(&root);
    let before = events_bytes(&root);
    let mut holder = spawn_lock_holder(&root);
    let start = Instant::now();
    let r = ws(&root, &["projects", "status", "--json"]);
    let elapsed = start.elapsed();
    let _ = holder.kill();
    let _ = holder.wait();
    assert_eq!(r.status, 7, "{}", r.raw);
    assert_eq!(r.json["code"], "busy", "{}", r.json);
    assert_eq!(r.json["exit_code"], 7, "{}", r.json);
    assert_eq!(r.json["ok"], false, "{}", r.json);
    let err = r.json["error"].as_str().unwrap_or("");
    assert!(
        err.contains("another command is using this project") && err.contains("run it again"),
        "{}",
        r.raw
    );
    assert!(
        elapsed < Duration::from_secs(2),
        "busy must reject at once, not wait; took {elapsed:?}"
    );
    assert_eq!(
        events_bytes(&root),
        before,
        "rejected status must not append"
    );
}

/// DONE WHEN 3: kill the holder; next command gets in with no hand-cleared file.
#[test]
fn killed_holder_does_not_leave_project_held() {
    let root = scratch("crash");
    book(&root);
    let mut holder = spawn_lock_holder(&root);
    let blocked = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(blocked.status, 7, "held: {}", blocked.raw);
    holder.kill().expect("force-stop holder");
    let _ = holder.wait();
    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(
        r.status, 0,
        "after forced stop, next command must enter without clearing a file: {}",
        r.raw
    );
    let v = ws(&root, &["gate", "verify", "--json"]);
    assert_eq!(v.status, 0, "{}", v.raw);
}

/// Forced stop of a real ws command must also leave the project free.
#[test]
fn killed_ws_command_does_not_leave_project_held() {
    let base = scratch("kill-base");
    book(&base);
    let work = scratch("kill-work");
    for i in 0..20 {
        copy_tree(&base, &work);
        let mut child = spawn_ws(
            &work,
            &[
                "projects",
                "pause",
                "--why",
                "kill",
                "--as",
                "codex-prime",
                "--json",
            ],
        );
        let _ = child.kill();
        let _ = child.wait();
        let r = ws(&work, &["projects", "status", "--json"]);
        assert_eq!(
            r.status, 0,
            "trial {i}: after killing ws, status must enter: {}",
            r.raw
        );
        let v = ws(&work, &["gate", "verify", "--json"]);
        assert_eq!(v.status, 0, "trial {i}: {}", v.raw);
        let dups = duplicate_ns(&event_ns(&work));
        assert!(dups.is_empty(), "trial {i}: dups {dups:?}");
    }
}

/// DONE WHEN 4: different projects do not block each other.
#[test]
fn different_projects_do_not_block_each_other() {
    let a = scratch("proj-a");
    let b = scratch("proj-b");
    book(&a);
    book(&b);
    let mut holder = spawn_lock_holder(&a);
    let blocked = ws(&a, &["projects", "status", "--json"]);
    assert_eq!(blocked.status, 7, "{}", blocked.raw);
    let other = ws(&b, &["projects", "status", "--json"]);
    let _ = holder.kill();
    let _ = holder.wait();
    assert_eq!(
        other.status, 0,
        "project B must not wait on project A: {}",
        other.raw
    );
}

fn start_stdout_reader(child: &mut Child) -> Arc<Mutex<Vec<u8>>> {
    let mut stdout = child.stdout.take().expect("stdout");
    let buf = Arc::new(Mutex::new(Vec::new()));
    let out = Arc::clone(&buf);
    std::thread::spawn(move || {
        let mut byte = [0u8; 1];
        loop {
            match stdout.read(&mut byte) {
                Ok(0) | Err(_) => break,
                Ok(_) => out.lock().unwrap().push(byte[0]),
            }
        }
    });
    buf
}

fn wait_for_bytes(buf: &Arc<Mutex<Vec<u8>>>, needle: &[u8], timeout: Duration) -> bool {
    let start = Instant::now();
    while start.elapsed() < timeout {
        if buf.lock().unwrap().windows(needle.len()).any(|w| w == needle) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

fn session_sign_in_and_wait(root: &Path) -> (Child, Arc<Mutex<Vec<u8>>>) {
    let mut child = Command::new(bin())
        .current_dir(root)
        .env("WORKSTATION_ROOT", root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("session");
    let buf = start_stdout_reader(&mut child);
    assert!(
        wait_for_bytes(&buf, b"Right? (yes / no)", Duration::from_secs(8)),
        "session never asked sign-in: {}",
        String::from_utf8_lossy(&buf.lock().unwrap())
    );
    {
        let stdin = child.stdin.as_mut().expect("stdin");
        writeln!(stdin, "yes").unwrap();
        stdin.flush().unwrap();
    }
    assert!(
        wait_for_bytes(&buf, b"workstation>", Duration::from_secs(8)),
        "session never reached the typing prompt: {}",
        String::from_utf8_lossy(&buf.lock().unwrap())
    );
    (child, buf)
}

/// DONE WHEN 4: guided session waiting for typing does not hold the project.
#[test]
fn session_waiting_for_typing_does_not_hold_project() {
    let root = scratch("session");
    book(&root);
    let (mut child, _buf) = session_sign_in_and_wait(&root);
    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(
        r.status, 0,
        "session waiting for typing must not hold the project: {}",
        r.raw
    );
    {
        let stdin = child.stdin.as_mut().expect("stdin");
        writeln!(stdin, "quit").unwrap();
    }
    let _ = child.wait();
}

/// DONE WHEN 4: a session command that starts another ws must not lock itself out.
#[test]
fn session_command_that_starts_ws_does_not_lock_itself_out() {
    let root = scratch("session-nest");
    book(&root);
    let (mut child, buf) = session_sign_in_and_wait(&root);
    {
        let stdin = child.stdin.as_mut().expect("stdin");
        writeln!(stdin, "check p000001 01").unwrap();
        stdin.flush().unwrap();
    }
    let start = Instant::now();
    let mut saw_next = false;
    while start.elapsed() < Duration::from_secs(8) {
        let text = String::from_utf8_lossy(&buf.lock().unwrap()).into_owned();
        if text.matches("workstation>").count() >= 2 {
            saw_next = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let text = String::from_utf8_lossy(&buf.lock().unwrap()).into_owned();
    {
        let stdin = child.stdin.as_mut().expect("stdin");
        writeln!(stdin, "quit").unwrap();
    }
    let _ = child.wait();
    assert!(saw_next, "session nested check never finished: {text}");
    assert!(
        !text.contains("another command is using this project"),
        "nested ws was locked out by the session: {text}"
    );
    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
}

/// DONE WHEN 4: a launched worker still running does not lock the project.
#[test]
fn launched_worker_still_running_does_not_lock_project() {
    let root = scratch("launch");
    book(&root);
    #[cfg(not(windows))]
    let exe = {
        let p = root.join("sleep-worker.sh");
        fs::write(&p, "#!/bin/sh\nsleep 8\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perm = fs::metadata(&p).unwrap().permissions();
            perm.set_mode(0o755);
            fs::set_permissions(&p, perm).unwrap();
        }
        p.to_str().unwrap().to_string()
    };
    #[cfg(windows)]
    let exe = {
        let p = root.join("sleep-worker.cmd");
        fs::write(&p, "@echo off\r\nping -n 9 127.0.0.1 >nul\r\n").unwrap();
        p.to_str().unwrap().to_string()
    };
    let r = ws(
        &root,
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
            &exe,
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
            "shell-w",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "launch: {}", r.raw);
    let status = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(
        status.status, 0,
        "running worker must not hold the project lock: {}",
        status.raw
    );
    let stop = ws(
        &root,
        &[
            "workers",
            "stop",
            "--id",
            "shell-w",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert!(
        stop.status == 0 || stop.status == 6,
        "stop worker: {}",
        stop.raw
    );
}

/// After launch returns, a still-running worker may run `ws` on the same project.
/// A worker that calls `ws` before launch returns can still see busy; that race
/// is named in the job report.
#[test]
fn launched_worker_can_run_ws_on_the_same_project() {
    let root = scratch("worker-ws");
    book(&root);
    let marker = root.join("worker-status.txt");
    #[cfg(not(windows))]
    let exe = {
        let p = root.join("call-ws.sh");
        fs::write(
            &p,
            format!(
                "#!/bin/sh\nsleep 0.4\n\"{}\" projects status --json > \"{}\"\necho $? >> \"{}\"\n",
                bin(),
                marker.display(),
                marker.display()
            ),
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perm = fs::metadata(&p).unwrap().permissions();
            perm.set_mode(0o755);
            fs::set_permissions(&p, perm).unwrap();
        }
        p.to_str().unwrap().to_string()
    };
    #[cfg(windows)]
    let exe = {
        let p = root.join("call-ws.cmd");
        fs::write(
            &p,
            format!(
                "@echo off\r\nping -n 2 127.0.0.1 >nul\r\n\"{}\" projects status --json > \"{}\"\r\necho %ERRORLEVEL% >> \"{}\"\r\n",
                bin(),
                marker.display(),
                marker.display()
            ),
        )
        .unwrap();
        p.to_str().unwrap().to_string()
    };
    let r = ws(
        &root,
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
            &exe,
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
            "shell-w",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "launch: {}", r.raw);
    let start = Instant::now();
    let mut body = String::new();
    while start.elapsed() < Duration::from_secs(8) {
        body = fs::read_to_string(&marker).unwrap_or_default();
        if body.contains("\"ok\"") {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(
        body.contains("\"ok\": true") || body.contains("\"ok\":true"),
        "worker ws status failed: {body}"
    );
    assert!(
        !body.contains("another command is using this project"),
        "worker ws was locked out: {body}"
    );
    let _ = ws(
        &root,
        &[
            "workers",
            "stop",
            "--id",
            "shell-w",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
}

/// Read-looking `projects status` still applies, because open rewrites views.
#[test]
fn projects_status_applies_for_the_project() {
    let root = scratch("status-applies");
    book(&root);
    let mut holder = spawn_lock_holder(&root);
    let r = ws(&root, &["projects", "status", "--json"]);
    let _ = holder.kill();
    let _ = holder.wait();
    assert_eq!(r.status, 7, "status must apply and be rejected when busy: {}", r.raw);
    assert_eq!(r.json["code"], "busy");
}

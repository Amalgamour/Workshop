//! Failure drills for 90.50.10.0427.05.01. These run under `cargo test --locked -p workshop-signin`.

use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use workshop_signin::Clock;

fn scratch(name: &str) -> PathBuf {
    let n = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("signin-drill-{name}-{n}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn entry(seq: u64, kind: &str, actor: &str, data: &str) -> String {
    format!(r#"{{"actor":"{actor}","data":{data},"kind":"{kind}","prev":"0","role":"worker","seq":{seq},"time":"2026-12-08T19:30:40Z","time_s":1796758240}}"#)
}

fn write_log(wf: &Path, page: &str, lines: &[String]) {
    let dir = wf.join("pages").join(page);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("log.jsonl"), lines.join("\n") + "\n").unwrap();
}

fn pack(seq: u64, hash: &str, branch: &str, start: &str) -> String {
    entry(seq, "pack", "prima", &format!(r#"{{"branch":"{branch}","pack_hash":"{hash}","pass":1,"start":"{start}"}}"#))
}

const PAGE: &str = "90.50.10.0999";
const HASH: &str = "abc123abc123abc123abc123abc123abc123abc123abc123abc123abc123abcd";
const BRANCH: &str = "grok3/drill";
const START: &str = "592da4e444e0b4943118d6e49e72757176772381";

fn ready_log(wf: &Path) {
    write_log(wf, PAGE, &[
        pack(1, HASH, BRANCH, START),
        entry(2, "claim", "Grok-3", r#"{"pass":1}"#),
    ]);
}

#[test]
fn three_states_duplicate_start_and_restart() {
    let dir = scratch("states");
    let wf = dir.join("wf");
    ready_log(&wf);
    let db = dir.join("clock.sqlite");
    let mut clock = Clock::open(&db, &wf).unwrap();
    clock.sign_in("in-3", "Grok-3").unwrap();
    clock.sign_in("in-4", "Grok-4").unwrap();
    clock.sign_in("in-5", "Grok-5").unwrap();
    clock.sign_out("out-5", "Grok-5").unwrap();
    clock.register("reg-3", "Grok-3", PAGE, "01", HASH, BRANCH, START).unwrap();
    let started = clock.start("start-3", "Grok-3", PAGE, "1").unwrap();
    assert!(!started.replay);
    let again = clock.start("start-3", "Grok-3", PAGE, "05.01").unwrap();
    assert!(again.replay);
    assert_eq!(again.event_id, started.event_id);
    assert_eq!(again.time, started.time);
    let err = clock.start("start-3", "Grok-3", PAGE, "02").unwrap_err();
    assert!(err.to_string().contains("different payload"));
    assert!(clock.sign_out("out-3", "Grok-3").is_err());
    clock.stop("stop-3", "Grok-3", PAGE, "01").unwrap();
    drop(clock);

    let mut clock = Clock::open(&db, &wf).unwrap();
    let third = clock.start("start-3", "Grok-3", PAGE, "01").unwrap();
    assert!(third.replay);
    assert_eq!(clock.event_count().unwrap(), 7);
    let status = clock.status_text().unwrap();
    assert!(status.contains("Grok-3: on clock, standby"), "{status}");
    assert!(status.contains("Grok-4: on clock, standby"), "{status}");
    assert!(status.contains("Grok-5: off clock"), "{status}");
    assert!(status.contains("worker stopped: event"), "{status}");
    assert!(status.contains("return filed: none"), "{status}");
    assert!(status.contains("done: no"), "{status}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn wrong_pack_and_branch_write_nothing() {
    let dir = scratch("mismatch");
    let wf = dir.join("wf");
    ready_log(&wf);
    let log = fs::read(wf.join("pages").join(PAGE).join("log.jsonl")).unwrap();
    let db = dir.join("clock.sqlite");
    let mut clock = Clock::open(&db, &wf).unwrap();
    clock.sign_in("in", "Grok-3").unwrap();
    let before = clock.event_count().unwrap();
    let bad_hash = clock.register("r-hash", "Grok-3", PAGE, "01", "ffff", BRANCH, START).unwrap_err();
    assert!(bad_hash.to_string().starts_with("pack_hash:"), "{bad_hash}");
    let bad_branch = clock.register("r-branch", "Grok-3", PAGE, "01", HASH, "grok3/other", START).unwrap_err();
    assert!(bad_branch.to_string().starts_with("branch:"), "{bad_branch}");
    assert_eq!(clock.event_count().unwrap(), before);
    assert_eq!(fs::read(wf.join("pages").join(PAGE).join("log.jsonl")).unwrap(), log);
    let missing = dir.join("missing-wf");
    fs::create_dir_all(&missing).unwrap();
    let mut blind = Clock::open(&dir.join("other.sqlite"), &missing).unwrap();
    let unavailable = blind.register("r-miss", "Grok-3", PAGE, "01", HASH, BRANCH, START).unwrap_err();
    assert!(unavailable.to_string().contains("evidence unavailable"), "{unavailable}");
    assert_eq!(blind.event_count().unwrap(), 0);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn rejected_push_recovers_one_return_and_keeps_the_release() {
    let dir = scratch("push");
    let remote = dir.join("remote.git");
    let repo = dir.join("repo");
    let wf = dir.join("wf");
    assert!(Command::new("git").args(["init", "--bare"]).arg(&remote).status().unwrap().success());
    assert!(Command::new("git").args(["init"]).arg(&repo).status().unwrap().success());
    git(&repo, &["config", "user.email", "test@example.com"]);
    git(&repo, &["config", "user.name", "Drill"]);
    fs::write(repo.join("README.md"), "drill\n").unwrap();
    git(&repo, &["add", "--", "README.md"]);
    git(&repo, &["commit", "-m", "drill"]);
    let commit = git_out(&repo, &["rev-parse", "HEAD"]);
    let log_lines = vec![
        pack(1, HASH, BRANCH, START),
        entry(2, "return", "Grok-3", &format!(r#"{{"branch":"token=sekret","commit":"{commit}","file":"C:\\Users\\hidden\\note.md","pass":1}}"#)),
        entry(3, "release", "Grok-3", r#"{"face":"05","lockout":1}"#),
        entry(4, "check", "Grok-5", r#"{"pass":1,"verdict":"pass"}"#),
        entry(5, "close", "prima", r#"{"outcome":"passed","pass":1}"#),
    ];
    write_log(&wf, PAGE, &log_lines);
    let before = fs::read(wf.join("pages").join(PAGE).join("log.jsonl")).unwrap();
    git(&repo, &["remote", "add", "origin", &dir.join("missing.git").display().to_string()]);
    let rejected = Command::new("git").arg("-C").arg(&repo).args(["push", "origin", "HEAD:refs/heads/drill"]).status().unwrap();
    assert!(!rejected.success(), "the first push was supposed to be rejected");
    git(&repo, &["remote", "set-url", "origin", &remote.display().to_string()]);
    let recovered = Command::new("git").arg("-C").arg(&repo).args(["push", "origin", "HEAD:refs/heads/drill"]).status().unwrap();
    assert!(recovered.success(), "recovery push of the same commit failed");
    let after = fs::read(wf.join("pages").join(PAGE).join("log.jsonl")).unwrap();
    assert_eq!(before, after);
    assert_eq!(after.iter().filter(|b| *b == &b'\n').count(), 5);

    let mut clock = Clock::open(&dir.join("clock.sqlite"), &wf).unwrap();
    clock.sign_in("in", "Grok-3").unwrap();
    clock.register("reg", "Grok-3", PAGE, "01", HASH, BRANCH, START).unwrap();
    let status = clock.status_text().unwrap();
    assert_eq!(status.matches("return filed:").count(), 1, "{status}");
    assert!(status.contains("return filed: log entry 2"), "{status}");
    assert!(!status.to_ascii_lowercase().contains("sekret"), "{status}");
    assert!(!status.contains("hidden"), "{status}");
    assert!(status.contains("checker accepted: log entry 4"), "{status}");
    assert!(status.contains("done: yes"), "{status}");
    let text = String::from_utf8(after.clone()).unwrap();
    assert_eq!(text.matches("\"kind\":\"return\"").count(), 1);
    assert!(text.contains("\"kind\":\"release\""));
    let export = clock.export_jsonl(PAGE, "01").unwrap();
    assert!(!export.contains("sekret"), "{export}");
    assert!(!export.contains("hidden"), "{export}");
    assert!(!export.contains(&dir.display().to_string()), "{export}");
    assert_eq!(export.matches("\"kind\":\"work\"").count(), 1);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn service_restarts_on_loopback_only() {
    let dir = scratch("service");
    let bin = env!("CARGO_BIN_EXE_workshop-signin");
    let db = dir.join("clock.sqlite");
    let wf = dir.join("wf");
    fs::create_dir_all(&wf).unwrap();
    let refused = Command::new(bin)
        .args(["start", "--db", &db.display().to_string(), "--wf-run", &wf.display().to_string(), "--listen", "0.0.0.0:9"])
        .output()
        .unwrap();
    assert_eq!(refused.status.code(), Some(2));
    let err = String::from_utf8_lossy(&refused.stderr);
    assert!(err.contains("not a loopback address"), "{err}");

    let mut child = Command::new(bin)
        .args(["start", "--db", &db.display().to_string(), "--wf-run", &wf.display().to_string(), "--listen", "127.0.0.1:0"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let reader = std::io::BufReader::new(stdout);
        for line in std::io::BufRead::lines(reader) {
            if let Ok(line) = line {
                if let Some(url) = line.strip_prefix("workshop-signin listening on http://") {
                    let _ = tx.send(url.to_string());
                    break;
                }
            }
        }
    });
    let addr = rx.recv_timeout(Duration::from_secs(20)).expect("service did not print a listen line");
    let body = http(&addr, "POST", "/v1/sign-in", r#"{"request_id":"s1","slot":"Grok-3"}"#);
    assert!(body.contains("\"event_id\":1"), "{body}");
    let _ = http(&addr, "POST", "/v1/service-stop", "");
    let _ = child.wait();

    let mut child = Command::new(bin)
        .args(["start", "--db", &db.display().to_string(), "--wf-run", &wf.display().to_string(), "--listen", "127.0.0.1:0"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let reader = std::io::BufReader::new(stdout);
        for line in std::io::BufRead::lines(reader) {
            if let Ok(line) = line {
                if let Some(url) = line.strip_prefix("workshop-signin listening on http://") {
                    let _ = tx.send(url.to_string());
                    break;
                }
            }
        }
    });
    let addr = rx.recv_timeout(Duration::from_secs(20)).expect("restart did not listen");
    let status = http(&addr, "GET", "/status", "");
    assert!(status.contains("Grok-3: on clock, standby"), "{status}");
    let _ = http(&addr, "POST", "/v1/service-stop", "");
    let _ = child.wait();
    let _ = fs::remove_dir_all(&dir);
}

fn git(repo: &Path, args: &[&str]) {
    let status = Command::new("git").arg("-C").arg(repo).args(args).status().unwrap();
    assert!(status.success(), "git {args:?} failed");
}

fn git_out(repo: &Path, args: &[&str]) -> String {
    let out = Command::new("git").arg("-C").arg(repo).args(args).output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

fn http(addr: &str, method: &str, path: &str, body: &str) -> String {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let req = format!("{method} {path} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    stream.write_all(req.as_bytes()).unwrap();
    let mut buf = String::new();
    let _ = stream.read_to_string(&mut buf);
    buf.split_once("\r\n\r\n").map(|(_, b)| b.to_string()).unwrap_or(buf)
}

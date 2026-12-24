//! Pass 11 bugs: gate JSON exits, return idempotency, worker.exit, absolute
//! WS_WORKER_ROOT, guided session in ws init book, page claim/elevate/return/override.
//! Real tests — remove the feature and these fail.

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::thread;
use std::time::Duration;

mod common;
use common::{Env, PG};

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
        "ws-p11-{}-{}-{}",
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

fn gate_book(root: &Path) {
    let r = ws(
        root,
        &[
            "init",
            "--project-name",
            "p11-bugs",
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
            "grok",
            "--provider",
            "xai",
            "--capabilities",
            "builder",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "register builder: {}", r.raw);
    let r = ws(
        root,
        &[
            "workers",
            "register",
            "--id",
            "claude-01",
            "--model",
            "claude",
            "--provider",
            "anthropic",
            "--capabilities",
            "checker",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "register checker: {}", r.raw);
}

#[test]
fn packs_inspect_missing_exits_2_ok_false() {
    let root = scratch();
    gate_book(&root);
    let r = ws(&root, &["packs", "inspect", "--id", "NOPE", "--json"]);
    assert_eq!(r.status, 2, "missing pack must exit 2: {}", r.raw);
    assert_eq!(r.json["ok"], false, "must be ok:false: {}", r.json);
    assert_eq!(r.json["exit_code"], 2, "{}", r.json);
    assert_eq!(r.json["code"], "not_found", "{}", r.json);
    assert!(
        r.json["error"].as_str().unwrap_or("").contains("pack not found")
            || r.raw.contains("pack not found"),
        "{}",
        r.raw
    );
}

#[test]
fn returns_submit_retry_is_already_done_6_no_duplicate() {
    let root = scratch();
    gate_book(&root);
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
            "fix return idempotency",
            "--reason",
            "pass 11",
            "--non-git",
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
            "issue",
            "--id",
            "A001",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    // Blocked (not Did): Pass 14 Did needs git-checked commits + a non-empty done set.
    // Idempotency is disposition+content_hash — Blocked exercises the same path.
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
    assert_eq!(r.status, 0, "first submit: {}", r.raw);
    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    let first_count = events.matches("\"kind\":\"return.submit\"").count();
    assert_eq!(first_count, 1, "{events}");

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
    assert_eq!(r.status, 6, "retry must already_done=6: {}", r.raw);
    assert_eq!(r.json["ok"], false, "{}", r.json);
    assert_eq!(r.json["code"], "already_done", "{}", r.json);
    let events2 = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert_eq!(
        events2.matches("\"kind\":\"return.submit\"").count(),
        1,
        "must not duplicate return.submit: {events2}"
    );
}

#[test]
fn quick_exit_script_records_worker_exit_and_leaves_running() {
    let root = scratch();
    gate_book(&root);
    fs::create_dir_all(root.join("bin")).unwrap();
    #[cfg(not(windows))]
    let script = {
        let p = root.join("bin/quick-exit.sh");
        fs::write(&p, "#!/bin/sh\necho quick\nexit 7\n").unwrap();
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
        fs::write(&p, "@echo off\r\necho quick\r\nexit /b 7\r\n").unwrap();
        p
    };
    let script_s = script.to_str().unwrap();
    let r = ws(
        &root,
        &[
            "workers",
            "register",
            "--id",
            "shell-quick",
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
            "shell-quick",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "launch: {}", r.raw);
    // Wait for process to die and write exit code.
    for _ in 0..40 {
        thread::sleep(Duration::from_millis(50));
        let cwd = root.join("workers/shell-quick");
        if cwd.join(".ws-exit-code").is_file() {
            break;
        }
    }
    let r = ws(
        &root,
        &["workers", "status", "--id", "shell-quick", "--json"],
    );
    assert_eq!(r.status, 0, "status: {}", r.raw);
    assert_eq!(
        r.json["data"]["process_alive"], false,
        "process must be dead: {}",
        r.json
    );
    assert_eq!(
        r.json["data"]["state"], "Failed",
        "state must follow exit: {}",
        r.json
    );
    assert_eq!(r.json["data"]["exit_code"], 7, "{}", r.json);
    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert!(
        events.contains("\"kind\":\"worker.exit\"") && events.contains("\"exit_code\":7"),
        "must log worker.exit with code: {events}"
    );
    // WS_WORKER_ROOT absolute: exit file lives at workers/shell-quick/.ws-exit-code, not nested.
    assert!(
        root.join("workers/shell-quick/.ws-exit-code").is_file(),
        "exit code at absolute worker root"
    );
    assert!(
        !root
            .join("workers/shell-quick/workers/shell-quick/.ws-exit-code")
            .exists(),
        "must not nest WS_WORKER_ROOT"
    );
}

#[test]
fn guided_session_works_after_ws_init_without_pack_tg() {
    use workstation::prompt::VecPrompt;
    use workstation::session::{run_with, SessionOpts};

    let root = scratch();
    let r = ws(
        &root,
        &[
            "init",
            "--project-name",
            "p11-session",
            "--person",
            "mat",
            "--prime",
            "pri",
            "--as",
            "mat",
        ],
    );
    assert_eq!(r.status, 0, "init: {}", r.raw);
    assert!(root.join(".ws/book.json").is_file());
    assert!(!root.join("pack.tg.json").exists());

    let mut pr = VecPrompt::new(vec!["yes", "no", "help", "show board", "quit"]);
    run_with(&root, SessionOpts::default(), &mut pr).expect("session must start in fresh book");
    let out = pr.out.join("\n");
    assert!(
        out.contains("Book session") || out.contains("signed in"),
        "session output: {out}"
    );
    assert!(
        !out.contains("Pack not found"),
        "must not die on missing pack.tg.json: {out}"
    );
    assert!(out.contains("help") || out.contains("show"), "{out}");
}

#[test]
fn sealed_prompt_says_ws_claim_and_ws_return() {
    let e = Env::ready("p11-prompt");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let prompt = fs::read_to_string(e.page().join("05.01/PROMPT.md")).unwrap();
    assert!(prompt.contains("ws claim"), "{prompt}");
    assert!(prompt.contains("ws return"), "{prompt}");
    assert!(!prompt.contains("wf claim"), "{prompt}");
    assert!(!prompt.contains("wf return"), "{prompt}");
    assert!(e.log().contains("\"templates\":\"6\""), "{}", e.log());
}

#[test]
fn elevate_retry_is_already_done_6_no_duplicate() {
    let e = Env::ready("p11-elev");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.issue_pass(1);
    e.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);
    e.ok(&[
        "elevate",
        PG,
        "1",
        "--to",
        "prime",
        "--item",
        "w01 unclear scope",
        "--as",
        "bob",
    ]);
    let elev_count = e.log().matches("\"kind\":\"elevate\"").count();
    assert!(elev_count >= 1, "{}", e.log());
    let (code, out) = e.wf_code(&[
        "elevate",
        PG,
        "1",
        "--to",
        "prime",
        "--item",
        "w01 unclear scope",
        "--as",
        "bob",
    ]);
    assert_eq!(code, 6, "duplicate elevate must already_done=6: {out}");
    assert_eq!(
        e.log().matches("\"kind\":\"elevate\"").count(),
        elev_count,
        "must not append duplicate elevate"
    );
}

#[test]
fn other_worker_claim_is_refused_3_same_is_6() {
    let e = Env::ready("p11-claim");
    e.open("src/a.rs", "cargo --version");
    e.lock("05", "eve");
    let (code, out) = e.wf_code(&["claim", PG, "1", "--as", "eve"]);
    e.unlock("eve");
    assert_eq!(code, 3, "other worker → 3: {out}");
    assert!(out.contains("refused:"), "{out}");
    e.lock("05", "bob");
    let (code, out) = e.wf_code(&["claim", PG, "1", "--as", "bob"]);
    e.unlock("bob");
    assert_eq!(code, 6, "same worker → 6: {out}");
}

#[test]
fn refused_return_exits_3() {
    let e = Env::ready("p11-ret3");
    e.open("src/a.rs", "cargo --version");
    e.lock("05", "bob");
    let (code, out) = e.wf_code(&[
        "return",
        PG,
        "1",
        "--branch",
        "wrong-branch",
        "--commit",
        "ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12",
        "--file",
        ".workshop/returns/nope.md",
        "--as",
        "bob",
    ]);
    e.unlock("bob");
    assert_eq!(code, 3, "refused return must exit 3: {out}");
    assert!(out.contains("refused:"), "{out}");
    assert!(e.log().contains("\"kind\":\"return-refused\""), "{}", e.log());
}

#[test]
fn plain_ws_init_prime_can_override_stale_lock() {
    let root = scratch();
    let r = ws(
        &root,
        &[
            "init",
            "--project-name",
            "p11-ovr",
            "--person",
            "mat",
            "--prime",
            "pri",
            "--as",
            "mat",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let book: Value = serde_json::from_str(&fs::read_to_string(root.join(".ws/book.json")).unwrap()).unwrap();
    let page = book["first_page"].as_str().unwrap();
    let r = ws(
        &root,
        &["lockout", page, "05", "--reason", "stale", "--as", "bob"],
    );
    assert_eq!(r.status, 0, "lockout: {}", r.raw);
    let r = ws(
        &root,
        &[
            "release",
            page,
            "--override",
            "--reason",
            "prime clears stale lock",
            "--as",
            "pri",
        ],
    );
    assert_eq!(r.status, 0, "prime override must work on plain init book: {}", r.raw);
    assert!(
        r.raw.contains("override released") || r.raw.contains("released"),
        "{}",
        r.raw
    );
}

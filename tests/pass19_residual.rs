//! Pass 19: eight remaining partly-built Codex rows (recount vs CODEX-REQUIREMENTS).
//! Closes: 10.6, 10.7, 10.12, 10.18, 3.18, 5.12, 7.6, 7.7.
//! Does not build 17b (3.13, 10.9, 10.16). Real tests — remove the feature and these fail.

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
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
    // Gate --json prints pretty-printed objects; parse the whole stdout.
    let json = serde_json::from_str(&stdout).unwrap_or(Value::Null);
    Run { status, json, raw }
}

static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn scratch() -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ws-p19-{}-{}-{}",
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
            "p19-residual",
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

fn make_pack(root: &Path, id: &str, reason: &str) {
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
            "pass 19 pack",
            "--reason",
            reason,
            "--items",
            "w01:do the thing",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "create {id}: {}", r.raw);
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

fn git(root: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .expect("git");
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn seed_git(root: &Path) -> (String, String, Vec<String>) {
    let _ = Command::new("git").args(["init"]).current_dir(root).output();
    let _ = Command::new("git")
        .args(["config", "user.email", "p19@test"])
        .current_dir(root)
        .output();
    let _ = Command::new("git")
        .args(["config", "user.name", "p19"])
        .current_dir(root)
        .output();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/a.rs"), "fn a() {}\n").unwrap();
    let _ = Command::new("git")
        .args(["add", "-A"])
        .current_dir(root)
        .output();
    let _ = Command::new("git")
        .args(["commit", "-m", "start"])
        .current_dir(root)
        .output();
    let start = git(root, &["rev-parse", "HEAD"]);
    fs::write(root.join("src/a.rs"), "fn a() { 1 }\n").unwrap();
    let _ = Command::new("git")
        .args(["add", "-A"])
        .current_dir(root)
        .output();
    let _ = Command::new("git")
        .args(["commit", "-m", "change"])
        .current_dir(root)
        .output();
    let end = git(root, &["rev-parse", "HEAD"]);
    (start, end, vec!["src/a.rs".into()])
}

fn issue_and_pull(root: &Path, id: &str) {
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

// --- 10.6 / 10.7: Director TUI pause project + set priority ---

#[test]
fn tui_pause_and_resume_entire_project() {
    let root = scratch();
    book(&root);
    make_pack(&root, "A001", "tui pause");
    let out = session_out(
        &root,
        &[
            "pause project hold for Matthew",
            "director",
            "resume project continue work",
            "director",
        ],
    );
    let low = out.to_ascii_lowercase();
    assert!(
        low.contains("paused") || out.contains("hold for Matthew"),
        "TUI must pause project: {out}"
    );
    // Gate SoT: project.paused flipped by TUI command.
    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    // After resume, paused should be false.
    assert_eq!(
        r.json["data"]["paused"], false,
        "after TUI resume project must be unpaused: {}",
        r.json
    );
}

#[test]
fn tui_change_pack_priority() {
    let root = scratch();
    book(&root);
    make_pack(&root, "A001", "tui priority");
    let out = session_out(&root, &["priority A001 high", "show assignment A001"]);
    assert!(
        out.to_ascii_lowercase().contains("high") || out.contains("priority"),
        "TUI must change priority: {out}"
    );
    let r = ws(
        &root,
        &["packs", "inspect", "--id", "A001", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(
        r.json["data"]["priority"].as_str(),
        Some("high"),
        "priority must persist in gate SoT: {}",
        r.json
    );
}

// --- 10.12: max_failed_attempts refuse path ---

#[test]
fn max_failed_attempts_refuses_checks_assign() {
    let root = scratch();
    let (start, end, files) = seed_git(&root);
    book(&root);
    make_pack(&root, "A001", "failed attempts");
    issue_and_pull(&root, "A001");

    let r = ws(
        &root,
        &[
            "projects",
            "set-limits",
            "--max-failed-attempts",
            "1",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "set-limits: {}", r.raw);

    // File a Did so checks can assign.
    let mut body = json!({});
    let ret_path = root.join("workers/grok-01/assignment/A001/RETURN.json");
    if ret_path.is_file() {
        body = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    }
    body["disposition"] = json!("Did");
    body["starting_commit"] = json!(start);
    body["returning_commit"] = json!(end);
    body["files_changed"] = json!(files);
    body["performance"] = json!({ "measurements": [], "notes": "" });
    body["explanation"] = json!("implemented the thing");
    body["why_approach"] = json!("smallest change that passes");
    if let Some(items) = body["items"].as_object_mut() {
        for (_k, v) in items.iter_mut() {
            v["done"] = json!(true);
        }
    }
    let did = root.join("workers/grok-01/assignment/A001/RETURN-did.json");
    fs::write(&did, serde_json::to_string_pretty(&body).unwrap()).unwrap();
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
            did.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "submit Did: {}", r.raw);

    let r = ws(
        &root,
        &["checks", "assign", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "first assign: {}", r.raw);
    let r = ws(
        &root,
        &[
            "checks",
            "submit",
            "--id",
            "A001",
            "--outcome",
            "fail",
            "--as",
            "claude-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 5, "fail check → 5: {}", r.raw);

    // Second assign must hit max_failed_attempts (limit 1).
    let r = ws(
        &root,
        &["checks", "assign", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 3, "max_failed_attempts must refuse: {}", r.raw);
    assert!(
        r.raw.contains("max_failed_attempts") || r.json["error"].as_str().unwrap_or("").contains("max_failed"),
        "refuse text must name max_failed_attempts: {}",
        r.raw
    );

    // Director overview surfaces the limit.
    let out = session_out(&root, &["director"]);
    assert!(
        out.contains("max_failed_attempts") || out.contains("failed attempts"),
        "Director view must surface max_failed_attempts: {out}"
    );
}

// --- 10.18: credential/env scrub on launch ---

#[test]
fn worker_launch_does_not_inherit_parent_secrets() {
    let root = scratch();
    book(&root);
    fs::create_dir_all(root.join("workers/grok-01")).unwrap();
    #[cfg(not(windows))]
    let script = {
        let p = root.join("workers/grok-01/probe-env.sh");
        fs::write(
            &p,
            "#!/bin/sh\nif [ -n \"${GITHUB_TOKEN-}\" ] || [ -n \"${AWS_SECRET_ACCESS_KEY-}\" ]; then\n  echo LEAKED > \"$WS_WORKER_ROOT/env-probe.txt\"\nelse\n  echo CLEAN > \"$WS_WORKER_ROOT/env-probe.txt\"\nfi\n",
        )
        .unwrap();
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
        let p = root.join("workers/grok-01/probe-env.cmd");
        // cd first: avoids empty env-probe.txt when redirecting to a long/quoted WS_WORKER_ROOT path.
        fs::write(
            &p,
            "@echo off\r\n\
cd /d \"%WS_WORKER_ROOT%\" || exit /b 2\r\n\
if defined GITHUB_TOKEN goto leak\r\n\
if defined AWS_SECRET_ACCESS_KEY goto leak\r\n\
(echo CLEAN)>env-probe.txt\r\n\
exit /b 0\r\n\
:leak\r\n\
(echo LEAKED)>env-probe.txt\r\n\
exit /b 1\r\n",
        )
        .unwrap();
        p
    };
    let r = ws(
        &root,
        &[
            "workers",
            "register",
            "--id",
            "probe-01",
            "--model",
            "m",
            "--provider",
            "cli",
            "--capabilities",
            "builder",
            "--executable",
            script.to_str().unwrap(),
            "--can-resume",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "register probe-01: {}", r.raw);
    let o = Command::new(bin())
        .current_dir(&root)
        .env("WORKSTATION_ROOT", &root)
        .env("GITHUB_TOKEN", "secret-token-must-not-leak")
        .env("AWS_SECRET_ACCESS_KEY", "aws-secret-must-not-leak")
        .args([
            "workers",
            "launch",
            "--id",
            "probe-01",
            "--as",
            "codex-prime",
            "--json",
        ])
        .output()
        .expect("launch");
    let raw = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert_eq!(o.status.code().unwrap_or(1), 0, "launch: {raw}");
    let probe_path = root.join("workers/probe-01/env-probe.txt");
    let mut probe = String::new();
    for _ in 0..150 {
        if probe_path.is_file() {
            let body = fs::read_to_string(&probe_path).unwrap_or_default();
            if body.contains("CLEAN") || body.contains("LEAKED") {
                probe = body;
                break;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    if probe.is_empty() {
        let stderr = fs::read_to_string(root.join("workers/probe-01/process.stderr"))
            .unwrap_or_default();
        let stdout = fs::read_to_string(root.join("workers/probe-01/process.stdout"))
            .unwrap_or_default();
        probe = fs::read_to_string(&probe_path).unwrap_or_else(|_| "(missing)".into());
        panic!(
            "env-probe.txt missing or empty after launch; probe={probe:?} stderr={stderr:?} stdout={stdout:?} launch={raw}"
        );
    }
    assert!(
        probe.contains("CLEAN"),
        "child must not inherit GITHUB_TOKEN/AWS_SECRET_ACCESS_KEY; got {probe:?}; launch={raw}"
    );
}

// --- 3.18: needs_human live ---

#[test]
fn needs_human_set_on_waiting_and_shown() {
    let root = scratch();
    book(&root);
    make_pack(&root, "A001", "needs human");
    issue_and_pull(&root, "A001");
    let r = ws(
        &root,
        &[
            "packs",
            "question",
            "--id",
            "A001",
            "--text",
            "which approach?",
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "question: {}", r.raw);
    let r = ws(
        &root,
        &["workers", "status", "--id", "grok-01", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(
        r.json["data"]["needs_human"], true,
        "Waiting for input must set needs_human: {}",
        r.json
    );
    assert_eq!(
        r.json["data"]["state"].as_str(),
        Some("Waiting for input"),
        "{}",
        r.json
    );
    let out = session_out(&root, &["show workers"]);
    assert!(
        out.to_ascii_lowercase().contains("needs_human")
            || out.to_ascii_lowercase().contains("needs human")
            || out.contains("needs_human=true"),
        "TUI workers must surface needs_human: {out}"
    );
    let qid = {
        let st = ws(&root, &["packs", "inspect", "--id", "A001", "--json"]);
        st.json["data"]["questions"][0]["qid"]
            .as_str()
            .unwrap_or("Q0001")
            .to_string()
    };
    let r = ws(
        &root,
        &[
            "packs",
            "answer",
            "--qid",
            &qid,
            "--text",
            "use the lattice owner",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "answer: {}", r.raw);
    let r = ws(
        &root,
        &["workers", "status", "--id", "grok-01", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(
        r.json["data"]["needs_human"], false,
        "answer must clear needs_human: {}",
        r.json
    );
}

// --- 5.12: validate requires reason ---

#[test]
fn packs_validate_requires_reason() {
    let root = scratch();
    book(&root);
    make_pack(&root, "A001", "has reason");
    let r = ws(&root, &["packs", "validate", "--id", "A001", "--json"]);
    assert_eq!(r.status, 0, "valid with reason: {}", r.raw);

    // Plant empty reason via log (WS-D6 SoT) so validate must exit 4.
    let events_path = root.join(".ws/gate/events.jsonl");
    let events = fs::read_to_string(&events_path).unwrap();
    let last: Value = events
        .lines()
        .filter(|l| !l.is_empty())
        .last()
        .and_then(|l| serde_json::from_str(l).ok())
        .unwrap();
    let n = last["n"].as_u64().unwrap() + 1;
    let unix = last["unix"].as_u64().unwrap_or(0);
    let bad = json!({
        "n": n,
        "unix": unix,
        "kind": "pack.create",
        "actor": "codex-prime",
        "body": {
            "id": "BAD1",
            "builder": "grok-01",
            "checker": "claude-01",
            "objective": "obj present",
            "reason": "",
            "items": [{"id": "w01", "text": "x"}],
            "issuer": "codex-prime",
            "priority": "",
            "starting_revision": "",
            "non_git": true,
            "predecessor": "none",
            "branch": "",
            "file_permissions": "",
            "core_designs": "",
            "governing_rules": "",
            "fixtures": "",
            "required_outputs": "",
            "acceptance": "",
            "failure_cases": "",
            "stop_conditions": "",
            "return_route": ""
        }
    });
    let mut f = fs::OpenOptions::new()
        .append(true)
        .open(&events_path)
        .unwrap();
    use std::io::Write;
    writeln!(f, "{}", serde_json::to_string(&bad).unwrap()).unwrap();
    // Align rebuildable meta.next_event with the planted log line (G-03).
    let meta_path = root.join(".ws/gate/meta.json");
    let mut meta: Value = serde_json::from_str(&fs::read_to_string(&meta_path).unwrap()).unwrap();
    meta["next_event"] = json!(n + 1);
    fs::write(&meta_path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();
    let r = ws(&root, &["gate", "rebuild", "--json"]);
    assert_eq!(r.status, 0, "rebuild: {}", r.raw);
    let r = ws(&root, &["packs", "validate", "--id", "BAD1", "--json"]);
    assert_eq!(r.status, 4, "empty reason → 4: {}", r.raw);
    assert_eq!(r.json["ok"], false);
    assert!(
        r.raw.to_ascii_lowercase().contains("reason"),
        "error must name reason: {}",
        r.raw
    );
}

// --- 7.6 / 7.7: Did requires explanation + why_approach ---

#[test]
fn did_requires_explanation_and_why_approach() {
    let root = scratch();
    let (start, end, files) = seed_git(&root);
    book(&root);
    make_pack(&root, "A001", "narrative");
    issue_and_pull(&root, "A001");

    let mut body = json!({});
    let ret_path = root.join("workers/grok-01/assignment/A001/RETURN.json");
    if ret_path.is_file() {
        body = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    }
    body["disposition"] = json!("Did");
    body["starting_commit"] = json!(start);
    body["returning_commit"] = json!(end);
    body["files_changed"] = json!(files);
    body["performance"] = json!({ "measurements": [], "notes": "" });
    body["explanation"] = json!("");
    body["why_approach"] = json!("");
    if let Some(items) = body["items"].as_object_mut() {
        for (_k, v) in items.iter_mut() {
            v["done"] = json!(true);
        }
    }
    let path = root.join("workers/grok-01/assignment/A001/RETURN-empty-narrative.json");
    fs::write(&path, serde_json::to_string_pretty(&body).unwrap()).unwrap();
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
            path.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 4, "empty explanation/why_approach → 4: {}", r.raw);
    assert!(
        r.raw.contains("explanation") || r.raw.contains("why_approach"),
        "{}",
        r.raw
    );

    body["explanation"] = json!("did the work");
    body["why_approach"] = json!("because it matches the fixture");
    let path2 = root.join("workers/grok-01/assignment/A001/RETURN-ok.json");
    fs::write(&path2, serde_json::to_string_pretty(&body).unwrap()).unwrap();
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
            path2.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "with narrative fields: {}", r.raw);
}

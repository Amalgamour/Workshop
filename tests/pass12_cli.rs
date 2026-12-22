//! Pass 12: small gate CLI — capabilities, validate, blockers list,
//! workers pause, pack versions. Real tests that fail if removed.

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
        "ws-p12-{}-{}-{}",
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
            "p12-cli",
            "--person",
            "codex-prime",
            "--prime",
            "codex-prime",
            "--as",
            "codex-prime",
        ],
    );
    assert_eq!(r.status, 0, "init: {}", r.raw);
    for (id, model, caps) in [
        ("grok-01", "grok", "builder,research"),
        ("claude-01", "claude", "checker"),
    ] {
        let r = ws(
            root,
            &[
                "workers",
                "register",
                "--id",
                id,
                "--model",
                model,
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

fn make_pack(root: &Path, id: &str) {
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
            "pass 12 pack",
            "--reason",
            "cli holes",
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

#[test]
fn workers_capabilities_lists_registered_caps() {
    let root = scratch();
    book(&root);
    let r = ws(&root, &["workers", "capabilities", "--id", "grok-01", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["ok"], true);
    let caps = r.json["data"]["capabilities"].as_array().unwrap();
    assert!(
        caps.iter().any(|c| c.as_str() == Some("builder")),
        "{}",
        r.json
    );
    assert!(
        caps.iter().any(|c| c.as_str() == Some("research")),
        "{}",
        r.json
    );

    let r = ws(&root, &["workers", "capabilities", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["workers"].as_array().unwrap().len(), 2);

    let r = ws(
        &root,
        &["workers", "capabilities", "--id", "NOPE", "--json"],
    );
    assert_eq!(r.status, 2, "missing worker → 2: {}", r.raw);
    assert_eq!(r.json["ok"], false);
}

#[test]
fn packs_validate_ok_and_invalid() {
    let root = scratch();
    book(&root);
    make_pack(&root, "A001");
    let r = ws(&root, &["packs", "validate", "--id", "A001", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["valid"], true);
    assert!(
        r.json["data"]["issues"]
            .as_array()
            .map(|a| a.is_empty())
            .unwrap_or(false),
        "{}",
        r.json
    );

    let r = ws(&root, &["packs", "validate", "--id", "NOPE", "--json"]);
    assert_eq!(r.status, 2, "missing pack → 2: {}", r.raw);
    assert_eq!(r.json["ok"], false);

    // Create CLI refuses empty objective; plant a log event (WS-D6 SoT) with empty
    // objective so validate must exit 4. Views alone are not enough — Store replays.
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
    let bad = serde_json::json!({
        "n": n,
        "unix": unix,
        "kind": "pack.create",
        "actor": "codex-prime",
        "body": {
            "id": "BAD1",
            "project": "p12-cli",
            "revision": "r1",
            "pack_hash": "deadbeef",
            "issuer": "codex-prime",
            "builder": "grok-01",
            "checker": "claude-01",
            "objective": "",
            "reason": "planted invalid",
            "items": [{"id": "w01", "text": "x"}],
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
    use std::io::Write;
    let mut f = fs::OpenOptions::new()
        .append(true)
        .open(&events_path)
        .unwrap();
    writeln!(f, "{}", bad).unwrap();
    // Keep rebuildable meta.next_event aligned with the planted SoT line (G-03).
    let meta_path = root.join(".ws/gate/meta.json");
    let mut meta: Value = serde_json::from_str(&fs::read_to_string(&meta_path).unwrap()).unwrap();
    meta["next_event"] = serde_json::json!(n + 1);
    fs::write(&meta_path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();
    let r = ws(&root, &["packs", "validate", "--id", "BAD1", "--json"]);
    assert_eq!(r.status, 4, "empty objective → invalid 4: {}", r.raw);
    assert_eq!(r.json["ok"], false);
    assert!(
        r.json["error"]
            .as_str()
            .unwrap_or("")
            .contains("missing objective"),
        "{}",
        r.json
    );
}

#[test]
fn blockers_list_includes_unanswered_question() {
    let root = scratch();
    book(&root);
    make_pack(&root, "A001");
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
            "what is in scope?",
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);

    let r = ws(&root, &["blockers", "list", "--json"]);
    assert_eq!(r.status, 0, "blockers list must exit 0: {}", r.raw);
    assert_eq!(r.json["ok"], true);
    let blockers = r.json["data"]["blockers"].as_array().unwrap();
    assert!(
        blockers.iter().any(|b| b["kind"] == "question"),
        "must list unanswered question: {}",
        r.json
    );
    assert!(
        blockers
            .iter()
            .any(|b| b["kind"] == "pack" && b["state"] == "Blocked"),
        "pack Blocked: {}",
        r.json
    );
    assert!(
        r.json["data"]["count"].as_u64().unwrap_or(0) >= 1,
        "{}",
        r.json
    );
}

#[test]
fn workers_pause_with_why_is_idempotent_6() {
    let root = scratch();
    book(&root);
    let r = ws(
        &root,
        &[
            "workers",
            "pause",
            "--id",
            "grok-01",
            "--why",
            "hold while Prime reviews",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["worker"]["state"], "Paused");
    assert_eq!(r.json["data"]["why"], "hold while Prime reviews");
    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert!(
        events.contains("\"kind\":\"worker.pause\"")
            && events.contains("hold while Prime reviews"),
        "{events}"
    );

    let r = ws(
        &root,
        &[
            "workers",
            "pause",
            "--id",
            "grok-01",
            "--why",
            "again",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 6, "already paused → 6: {}", r.raw);
    assert_eq!(r.json["code"], "already_done");

    let r = ws(
        &root,
        &["workers", "pause", "--id", "grok-01", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 4, "missing --why → 4: {}", r.raw);
}

#[test]
fn packs_versions_lists_create_and_issue() {
    let root = scratch();
    book(&root);
    make_pack(&root, "A001");
    let r = ws(&root, &["packs", "versions", "--id", "A001", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let vers = r.json["data"]["versions"].as_array().unwrap();
    assert_eq!(vers.len(), 1, "create seeds versions: {}", r.json);
    assert_eq!(vers[0]["kind"], "create");

    let r = ws(
        &root,
        &["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(&root, &["packs", "versions", "--id", "A001", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let vers = r.json["data"]["versions"].as_array().unwrap();
    assert!(
        vers.len() >= 2,
        "issue appends a version: {}",
        r.json
    );
    assert!(
        vers.iter().any(|v| v["kind"] == "issue"),
        "{}",
        r.json
    );

    // Rebuild keeps versions (WS-D6).
    let before = r.json["data"]["versions"].clone();
    let _ = fs::remove_file(root.join(".ws/gate/packs/A001.json"));
    let r = ws(&root, &["gate", "rebuild", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(&root, &["packs", "versions", "--id", "A001", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(
        r.json["data"]["versions"], before,
        "versions must rebuild from log"
    );

    let r = ws(&root, &["packs", "versions", "--id", "NOPE", "--json"]);
    assert_eq!(r.status, 2, "{}", r.raw);
}

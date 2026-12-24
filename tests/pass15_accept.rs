//! Pass 15: Prime accept/integrate; Accepted/Integrated states; accepted
//! baseline visible to a replacement Prime (WS-D6: log is SoT, views rebuild).
//! Real tests — remove the feature and these fail.

use serde_json::{json, Value};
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
        "ws-p15-{}-{}-{}",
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

fn git(root: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .expect("git");
    assert!(
        o.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn seed_git(root: &Path) -> (String, String, Vec<String>) {
    git(root, &["init"]);
    git(root, &["config", "user.email", "p15@test"]);
    git(root, &["config", "user.name", "p15"]);
    let _ = Command::new("git")
        .current_dir(root)
        .args(["commit", "--allow-empty", "-m", "start"])
        .output();
    let start = git(root, &["rev-parse", "HEAD"]);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/a.rs"), "fn a() {}\n").unwrap();
    git(root, &["add", "src/a.rs"]);
    git(root, &["commit", "-m", "add a"]);
    let end = git(root, &["rev-parse", "HEAD"]);
    (start, end, vec!["src/a.rs".into()])
}

fn book(root: &Path) {
    let r = ws(
        root,
        &[
            "init",
            "--project-name",
            "p15-accept",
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

fn issued_pulled(root: &Path, id: &str) {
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
            "pass 15",
            "--reason",
            "accept integrate baseline",
            "--items",
            "w01:do it",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        root,
        &["packs", "issue", "--id", id, "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        root,
        &["packs", "pull", "--id", id, "--as", "grok-01", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
}

fn submit_did(root: &Path, id: &str, start: &str, end: &str, files: &[String]) {
    let ret_path = root
        .join("workers/grok-01/assignment")
        .join(id)
        .join("RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    body["disposition"] = json!("Did");
    body["items"]["w01"]["done"] = json!(true);
    body["starting_commit"] = json!(start);
    body["returning_commit"] = json!(end);
    body["files_changed"] = json!(files);
    body["performance"] = json!({ "measurements": [], "notes": "" });
    body["explanation"] = json!("pass narrative explanation");
    body["why_approach"] = json!("smallest correct approach");
    let out = root
        .join("workers/grok-01/assignment")
        .join(id)
        .join("RETURN-did.json");
    fs::write(&out, serde_json::to_string_pretty(&body).unwrap()).unwrap();
    let r = ws(
        root,
        &[
            "returns",
            "submit",
            "--id",
            id,
            "--disposition",
            "Did",
            "--file",
            out.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "return: {}", r.raw);
}

fn to_checked(root: &Path, id: &str, start: &str, end: &str, files: &[String]) {
    submit_did(root, id, start, end, files);
    let r = ws(
        root,
        &["checks", "assign", "--id", id, "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "checks assign: {}", r.raw);
    let r = ws(
        root,
        &[
            "checks",
            "submit",
            "--id",
            id,
            "--outcome",
            "pass",
            "--note",
            "ok",
            "--as",
            "claude-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "checks pass: {}", r.raw);
    let r = ws(root, &["packs", "inspect", "--id", id, "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["state"], "Checked", "{}", r.json);
}

#[test]
fn return_does_not_auto_accept() {
    let root = scratch();
    book(&root);
    let (start, end, files) = seed_git(&root);
    issued_pulled(&root, "A001");
    submit_did(&root, "A001", &start, &end, &files);
    let r = ws(root.as_path(), &["packs", "inspect", "--id", "A001", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(
        r.json["data"]["state"], "Returned",
        "Codex §7: return must not auto-accept: {}",
        r.json
    );
    assert_ne!(r.json["data"]["state"], "Accepted");
    assert_ne!(r.json["data"]["state"], "Integrated");
}

#[test]
fn prime_accept_then_integrate_reaches_states_and_baseline() {
    let root = scratch();
    book(&root);
    let (start, end, files) = seed_git(&root);
    issued_pulled(&root, "A001");
    to_checked(&root, "A001", &start, &end, &files);

    let r = ws(
        &root,
        &[
            "packs",
            "accept",
            "--id",
            "A001",
            "--note",
            "looks good",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "accept: {}", r.raw);
    assert_eq!(r.json["data"]["state"], "Accepted", "{}", r.json);
    assert_eq!(
        r.json["data"]["accepted_baseline"]["pack_id"], "A001",
        "{}",
        r.json
    );
    assert_eq!(
        r.json["data"]["accepted_baseline"]["returning_commit"],
        end,
        "{}",
        r.json
    );

    let r = ws(root.as_path(), &["packs", "inspect", "--id", "A001", "--json"]);
    assert_eq!(r.json["data"]["state"], "Accepted", "{}", r.json);

    let r = ws(
        &root,
        &[
            "packs",
            "integrate",
            "--id",
            "A001",
            "--note",
            "merged to trunk",
            "--landed-commit",
            &end,
            "--base",
            &start,
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "integrate: {}", r.raw);
    assert_eq!(r.json["data"]["state"], "Integrated", "{}", r.json);
    assert_eq!(
        r.json["data"]["accepted_baseline"]["state"],
        "Integrated",
        "{}",
        r.json
    );

    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert!(
        events.contains("\"kind\":\"pack.accept\""),
        "pack.accept in log: {events}"
    );
    assert!(
        events.contains("\"kind\":\"pack.integrate\""),
        "pack.integrate in log: {events}"
    );
}

#[test]
fn accept_requires_checked_integrate_requires_accepted() {
    let root = scratch();
    book(&root);
    let (start, end, files) = seed_git(&root);
    issued_pulled(&root, "A001");
    submit_did(&root, "A001", &start, &end, &files);

    let r = ws(
        &root,
        &[
            "packs",
            "accept",
            "--id",
            "A001",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "accept from Returned → 3: {}", r.raw);

    let r = ws(
        &root,
        &["checks", "assign", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        &root,
        &[
            "checks",
            "submit",
            "--id",
            "A001",
            "--outcome",
            "pass",
            "--note",
            "ok",
            "--as",
            "claude-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);

    let r = ws(
        &root,
        &[
            "packs",
            "integrate",
            "--id",
            "A001",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(
        r.status, 3,
        "integrate from Checked without accept → 3: {}",
        r.raw
    );
}

#[test]
fn accept_retry_is_already_done_6() {
    let root = scratch();
    book(&root);
    let (start, end, files) = seed_git(&root);
    issued_pulled(&root, "A001");
    to_checked(&root, "A001", &start, &end, &files);
    let r = ws(
        &root,
        &[
            "packs",
            "accept",
            "--id",
            "A001",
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
            "accept",
            "--id",
            "A001",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 6, "retry accept → 6: {}", r.raw);
    assert_eq!(r.json["code"], "already_done", "{}", r.json);
}

#[test]
fn builder_cannot_accept() {
    let root = scratch();
    book(&root);
    let (start, end, files) = seed_git(&root);
    issued_pulled(&root, "A001");
    to_checked(&root, "A001", &start, &end, &files);
    let r = ws(
        &root,
        &[
            "packs",
            "accept",
            "--id",
            "A001",
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "builder accept → 3: {}", r.raw);
}

#[test]
fn replacement_prime_sees_accepted_baseline_via_status_and_handoff() {
    let root = scratch();
    book(&root);
    let (start, end, files) = seed_git(&root);
    issued_pulled(&root, "A001");
    to_checked(&root, "A001", &start, &end, &files);
    let r = ws(
        &root,
        &[
            "packs",
            "accept",
            "--id",
            "A001",
            "--note",
            "baseline pin",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);

    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let bl = &r.json["data"]["accepted_baseline"];
    assert_eq!(bl["pack_id"], "A001", "{bl}");
    assert_eq!(bl["state"], "Accepted", "{bl}");
    assert_eq!(bl["returning_commit"], end, "{bl}");
    assert!(
        bl["files_changed"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f.as_str() == Some("src/a.rs")),
        "{bl}"
    );

    let r = ws(&root, &["handoff", "export", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(
        r.json["data"]["accepted_baseline"]["pack_id"], "A001",
        "replacement Prime handoff: {}",
        r.json
    );
    assert_eq!(r.json["data"]["packs"][0]["state"], "Accepted", "{}", r.json);
}

#[test]
fn accept_integrate_survive_gate_rebuild_from_log() {
    let root = scratch();
    book(&root);
    let (start, end, files) = seed_git(&root);
    issued_pulled(&root, "A001");
    to_checked(&root, "A001", &start, &end, &files);
    let r = ws(
        &root,
        &[
            "packs",
            "accept",
            "--id",
            "A001",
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
            "integrate",
            "--id",
            "A001",
            "--landed-commit",
            &end,
            "--base",
            &start,
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);

    let gate = root.join(".ws/gate");
    let project_before = fs::read_to_string(gate.join("project.json")).unwrap();
    let pack_before = fs::read_to_string(gate.join("packs/A001.json")).unwrap();
    let _ = fs::remove_dir_all(gate.join("packs"));
    let _ = fs::remove_dir_all(gate.join("workers"));
    let _ = fs::remove_file(gate.join("project.json"));
    let _ = fs::remove_file(gate.join("meta.json"));
    assert!(gate.join("events.jsonl").is_file());

    let r = ws(&root, &["gate", "rebuild", "--json"]);
    assert_eq!(r.status, 0, "rebuild: {}", r.raw);

    let pack_after = fs::read_to_string(gate.join("packs/A001.json")).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&pack_before).unwrap()["state"],
        "Integrated"
    );
    assert_eq!(
        serde_json::from_str::<Value>(&pack_after).unwrap()["state"],
        "Integrated",
        "WS-D6 pack view from log"
    );
    let project_after = fs::read_to_string(gate.join("project.json")).unwrap();
    let before: Value = serde_json::from_str(&project_before).unwrap();
    let after: Value = serde_json::from_str(&project_after).unwrap();
    assert_eq!(
        before["accepted_baseline"]["pack_id"],
        after["accepted_baseline"]["pack_id"],
        "baseline rebuilds from log"
    );
    assert_eq!(after["accepted_baseline"]["state"], "Integrated");
    assert_eq!(after["accepted_baseline"]["returning_commit"], end);

    let r = ws(&root, &["gate", "verify", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["views_match_log"], true);
}

//! Phase 4: six checker-discovery tests (WS01-CHECKER-DISCOVERY).
//! A fresh named checker discovers and verifies returns without hand-holding.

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
        .expect("spawn");
    let stdout = String::from_utf8_lossy(&o.stdout).to_string();
    let stderr = String::from_utf8_lossy(&o.stderr).to_string();
    Run {
        status: o.status.code().unwrap_or(1),
        json: serde_json::from_str(&stdout).unwrap_or(Value::Null),
        raw: format!("{stdout}{stderr}"),
    }
}

static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn scratch(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ws-p4-disc-{tag}-{}-{}-{}",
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
    assert!(o.status.success(), "{:?}", args);
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn seed_git(root: &Path) -> (String, String, Vec<String>) {
    git(root, &["init"]);
    git(root, &["config", "user.email", "d@t"]);
    git(root, &["config", "user.name", "d"]);
    let _ = Command::new("git")
        .current_dir(root)
        .args(["commit", "--allow-empty", "-m", "s"])
        .output();
    let start = git(root, &["rev-parse", "HEAD"]);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/a.rs"), "fn a(){}\n").unwrap();
    git(root, &["add", "src/a.rs"]);
    git(root, &["commit", "-m", "a"]);
    let end = git(root, &["rev-parse", "HEAD"]);
    (start, end, vec!["src/a.rs".into()])
}

fn book_with_checker(root: &Path, checker: &str) {
    let r = ws(
        root,
        &[
            "init",
            "--project-name",
            "disc",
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
    for (id, caps) in [("builder-a", "builder"), (checker, "checker"), ("stranger", "builder")] {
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
        assert_eq!(r.status, 0, "{}", r.raw);
    }
}

fn returned_pack(root: &Path, id: &str, checker: &str, start: &str, end: &str, files: &[String]) {
    let r = ws(
        root,
        &[
            "packs",
            "create",
            "--id",
            id,
            "--builder",
            "builder-a",
            "--checker",
            checker,
            "--objective",
            "discover",
            "--start",
            start,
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
        &["packs", "pull", "--id", id, "--as", "builder-a", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let tip = root
        .join("workers/builder-a/assignment")
        .join(id)
        .join("RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&tip).unwrap()).unwrap();
    body["disposition"] = json!("Did");
    body["items"]["w01"]["done"] = json!(true);
    body["starting_commit"] = json!(start);
    body["returning_commit"] = json!(end);
    body["files_changed"] = json!(files);
    body["performance"] = json!({ "measurements": [], "notes": "" });
    body["explanation"] = json!("disc");
    body["why_approach"] = json!("checker discovery");
    let out = root
        .join("workers/builder-a/assignment")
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
            "builder-a",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
}

/// 1: Named checker finds the pack via ready-for-check without Prime coaching.
#[test]
fn discovery1_ready_for_check_names_checker_and_pack() {
    let root = scratch("d1");
    book_with_checker(&root, "check-1");
    let (start, end, files) = seed_git(&root);
    returned_pack(&root, "D1", "check-1", &start, &end, &files);
    let r = ws(&root, &["packs", "ready-for-check", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["count_ready"], 1, "{}", r.json);
    assert_eq!(r.json["data"]["ready"][0]["pack_id"], "D1");
    assert_eq!(r.json["data"]["ready"][0]["checker"], "check-1");
    assert_eq!(r.json["data"]["ready"][0]["next_role"], "checker");
}

/// 2: Named checker self-assigns into Checking.
#[test]
fn discovery2_named_checker_self_assigns() {
    let root = scratch("d2");
    book_with_checker(&root, "check-1");
    let (start, end, files) = seed_git(&root);
    returned_pack(&root, "D2", "check-1", &start, &end, &files);
    let r = ws(
        &root,
        &["checks", "assign", "--id", "D2", "--as", "check-1", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(root.as_path(), &["packs", "inspect", "--id", "D2", "--json"]);
    assert_eq!(r.json["data"]["state"], "Checking", "{}", r.json);
}

/// 3: Unrelated worker cannot assign (authority + refusal receipt).
#[test]
fn discovery3_stranger_assign_refused_with_receipt() {
    let root = scratch("d3");
    book_with_checker(&root, "check-1");
    let (start, end, files) = seed_git(&root);
    returned_pack(&root, "D3", "check-1", &start, &end, &files);
    let r = ws(
        &root,
        &["checks", "assign", "--id", "D3", "--as", "stranger", "--json"],
    );
    assert_eq!(r.status, 3, "{}", r.raw);
    let refusals = fs::read_to_string(root.join(".ws/gate/refusals.jsonl")).unwrap();
    assert!(refusals.contains("stranger") || refusals.contains("checker") || refusals.contains("assign"));
}

/// 4: Checker submits linked verdict after self-assign (end-to-end discovery).
#[test]
fn discovery4_checker_submits_linked_verdict() {
    let root = scratch("d4");
    book_with_checker(&root, "check-1");
    let (start, end, files) = seed_git(&root);
    returned_pack(&root, "D4", "check-1", &start, &end, &files);
    let r = ws(
        &root,
        &["checks", "assign", "--id", "D4", "--as", "check-1", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(root.as_path(), &["packs", "inspect", "--id", "D4", "--json"]);
    let rev = r.json["data"]["revision"].as_u64().unwrap();
    let hash = r.json["data"]["pack_hash"].as_str().unwrap().to_string();
    let seq = r.json["data"]["returns"].as_array().unwrap().len() as u64;
    let claims = json!({
        "pack_id": "D4",
        "revision": rev,
        "pack_hash": hash,
        "return_seq": seq,
        "claims": [{"id": "geometry", "status": "verified"}]
    });
    let path = root.join("c.json");
    fs::write(&path, serde_json::to_string_pretty(&claims).unwrap()).unwrap();
    let r = ws(
        &root,
        &[
            "checks",
            "submit",
            "--id",
            "D4",
            "--outcome",
            "pass",
            "--claims-file",
            path.to_str().unwrap(),
            "--as",
            "check-1",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["pack_state"], "Checked", "{}", r.json);
    assert_eq!(r.json["data"]["check"]["scope_status"], "verified", "{}", r.json);
}

/// 5: handoff export next_actions points the named checker at the returned pack.
#[test]
fn discovery5_handoff_next_actions_guides_checker() {
    let root = scratch("d5");
    book_with_checker(&root, "check-1");
    let (start, end, files) = seed_git(&root);
    returned_pack(&root, "D5", "check-1", &start, &end, &files);
    let r = ws(&root, &["handoff", "export", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let actions = r.json["data"]["next_actions"].as_array().unwrap();
    let hit = actions.iter().any(|a| {
        a["pack_id"].as_str() == Some("D5")
            && a["next"]
                .as_str()
                .map(|n| n.contains("assign check") || n.contains("reject"))
                .unwrap_or(false)
    });
    assert!(hit, "next_actions must guide checker: {}", r.json);
    assert!(
        r.json["data"]["ready_for_check"]["count_ready"]
            .as_u64()
            .unwrap_or(0)
            >= 1,
        "{}",
        r.json
    );
}

/// 6: After rebuild, checker still discovers the same ready pack (WS-D6).
#[test]
fn discovery6_ready_survives_gate_rebuild() {
    let root = scratch("d6");
    book_with_checker(&root, "check-1");
    let (start, end, files) = seed_git(&root);
    returned_pack(&root, "D6", "check-1", &start, &end, &files);
    let gate = root.join(".ws/gate");
    let _ = fs::remove_dir_all(gate.join("packs"));
    let _ = fs::remove_dir_all(gate.join("workers"));
    let _ = fs::remove_file(gate.join("project.json"));
    let _ = fs::remove_file(gate.join("meta.json"));
    let r = ws(&root, &["gate", "rebuild", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(&root, &["packs", "ready-for-check", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["count_ready"], 1, "{}", r.json);
    assert_eq!(r.json["data"]["ready"][0]["pack_id"], "D6");
    assert_eq!(r.json["data"]["ready"][0]["checker"], "check-1");
    // Checker can still self-assign after rebuild.
    let r = ws(
        &root,
        &["checks", "assign", "--id", "D6", "--as", "check-1", "--json"],
    );
    assert_eq!(r.status, 0, "assign after rebuild: {}", r.raw);
}

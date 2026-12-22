//! Fire sale practice: ID-aligned proving tests for DRAFT-REQUIREMENTS-MATRIX
//! rows that were `partly` only because stage05 aggregated coverage.
//! One #[test] per matrix row; names `row_<sec>_<n>_…`.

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

fn scratch(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ws-practice-{tag}-{}-{}-{}",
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
            "practice-matrix",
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

fn create_pack(root: &Path, id: &str) {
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
            "matrix row practice",
            "--reason",
            "objective reason",
            "--items",
            "w01:one item",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "create: {}", r.raw);
}

fn issue_pull(root: &Path, id: &str) -> Run {
    let r = ws(
        root,
        &["packs", "issue", "--id", id, "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "issue: {}", r.raw);
    ws(
        root,
        &["packs", "pull", "--id", id, "--as", "grok-01", "--json"],
    )
}

fn git(root: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .expect("git");
    assert!(
        o.status.success(),
        "git {:?}: {}",
        args,
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn fill_did_body(body: &mut Value, start: &str, end: &str, files: &[String]) {
    body["disposition"] = json!("Did");
    body["items"]["w01"]["done"] = json!(true);
    body["starting_commit"] = json!(start);
    body["returning_commit"] = json!(end);
    body["files_changed"] = json!(files);
    body["performance"] = json!({ "measurements": [], "notes": "" });
    body["explanation"] = json!("matrix practice explanation");
    body["why_approach"] = json!("tight row test");
}

/// Return submit through Did — pack reaches `Returned` for checks/returns list rows.
fn submit_did_return(root: &Path, pack_id: &str) {
    let (start, end, files) = seed_git(root);
    create_pack(root, pack_id);
    issue_pull(root, pack_id);
    let ret_path = root
        .join("workers/grok-01/assignment")
        .join(pack_id)
        .join("RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    fill_did_body(&mut body, &start, &end, &files);
    fs::write(&ret_path, serde_json::to_string_pretty(&body).unwrap()).unwrap();
    let r = ws(
        root,
        &[
            "returns",
            "submit",
            "--id",
            pack_id,
            "--disposition",
            "Did",
            "--file",
            ret_path.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "submit Did {pack_id}: {}", r.raw);
    assert_eq!(
        r.json["data"]["return"]["disposition"],
        "Did",
        "{}",
        r.json
    );
}

fn seed_git(root: &Path) -> (String, String, Vec<String>) {
    git(root, &["init"]);
    git(root, &["config", "user.email", "practice@test"]);
    git(root, &["config", "user.name", "practice"]);
    let _ = Command::new("git")
        .current_dir(root)
        .args(["commit", "--allow-empty", "-m", "start"])
        .output();
    let start = git(root, &["rev-parse", "HEAD"]);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/x.rs"), "fn x() {}\n").unwrap();
    git(root, &["add", "src/x.rs"]);
    git(root, &["commit", "-m", "add"]);
    let end = git(root, &["rev-parse", "HEAD"]);
    (start, end, vec!["src/x.rs".into()])
}

// --- §2 programmatic CLI ---

#[test]
fn row_2_1_workers_list_json() {
    let root = scratch("2-1");
    book(&root);
    let r = ws(&root, &["workers", "list", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["ok"], true);
    let ids: Vec<&str> = r.json["data"]["workers"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|w| w["id"].as_str())
        .collect();
    assert!(ids.contains(&"grok-01"));
    assert!(ids.contains(&"claude-01"));
}

#[test]
fn row_2_2_workers_status_fields() {
    let root = scratch("2-2");
    book(&root);
    let r = ws(&root, &["workers", "status", "--id", "grok-01", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["id"], "grok-01");
    assert!(r.json["data"]["state"].is_string());
    assert_eq!(r.json["data"]["model"], "m");
    assert_eq!(r.json["data"]["provider"], "cli");
}

#[test]
fn row_2_3_workers_register_then_listed() {
    let root = scratch("2-3");
    book(&root);
    let r = ws(
        &root,
        &[
            "workers",
            "register",
            "--id",
            "grok-02",
            "--model",
            "m2",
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
    let r = ws(&root, &["workers", "list", "--json"]);
    assert!(
        r.json["data"]["workers"]
            .as_array()
            .unwrap()
            .iter()
            .any(|w| w["id"] == "grok-02")
    );
}

#[test]
fn row_2_5_projects_open_returns_status() {
    let root = scratch("2-5");
    book(&root);
    let r = ws(&root, &["projects", "open", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["project_name"], "practice-matrix");
}

#[test]
fn row_2_6_projects_status_has_name() {
    let root = scratch("2-6");
    book(&root);
    let r = ws(
        &root,
        &[
            "projects",
            "set-objective",
            "--text",
            "SeqAddr trial baseline",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "set-objective: {}", r.raw);
    create_pack(&root, "P206");
    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["ok"], true);
    assert_eq!(r.json["data"]["project_name"], "practice-matrix");
    assert_eq!(
        r.json["data"]["objective"].as_str(),
        Some("SeqAddr trial baseline"),
        "status must surface live gate project fields, not just name: {}",
        r.json
    );
    assert_eq!(r.json["data"]["workers"], 2);
    assert_eq!(r.json["data"]["packs"], 1);
    let summaries = r.json["data"]["pack_summaries"].as_array().unwrap();
    assert!(
        summaries.iter().any(|p| p["id"] == "P206" && p["state"] == "Draft"),
        "pack_summaries must reflect created pack: {:?}",
        summaries
    );
    let r_open = ws(&root, &["projects", "open", "--json"]);
    assert_eq!(r_open.status, 0, "{}", r_open.raw);
    assert_eq!(
        r_open.json["data"]["objective"].as_str(),
        Some("SeqAddr trial baseline")
    );
    assert_eq!(r.json["data"]["running_workers"], 0);
    assert!(r.json["data"]["worker_ids"].as_array().unwrap().len() >= 2);
}

#[test]
fn row_2_7_packs_create_json() {
    let root = scratch("2-7");
    book(&root);
    create_pack(&root, "P007");
    let r = ws(&root, &["packs", "inspect", "--id", "P007", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["id"], "P007");
    assert_eq!(r.json["data"]["state"], "Draft");
}

#[test]
fn row_2_9_packs_issue_sets_issued() {
    let root = scratch("2-9");
    book(&root);
    create_pack(&root, "P009");
    let r = ws(
        &root,
        &["packs", "issue", "--id", "P009", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["pack"]["state"], "Issued");
}

#[test]
fn row_2_10_packs_inspect_happy_path() {
    let root = scratch("2-10");
    book(&root);
    create_pack(&root, "P010");
    let r = ws(&root, &["packs", "inspect", "--id", "P010", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["objective"], "matrix row practice");
    assert_eq!(r.json["data"]["reason"], "objective reason");
    assert_eq!(r.json["data"]["builder"], "grok-01");
}

#[test]
fn row_2_13_workers_message_in_events_and_status() {
    let root = scratch("2-13");
    book(&root);
    let r = ws(
        &root,
        &[
            "workers",
            "message",
            "--id",
            "grok-01",
            "--text",
            "practice matrix ping",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let n = r.json["data"]["event"].as_u64().unwrap();
    let r = ws(
        &root,
        &["events", "list", "--since", &(n - 1).to_string(), "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let kinds: Vec<&str> = r.json["data"]["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|e| e["kind"].as_str())
        .collect();
    assert!(kinds.contains(&"worker.message"));
    let r = ws(&root, &["workers", "status", "--id", "grok-01", "--json"]);
    let msgs = r.json["data"]["messages"].as_array().cloned().unwrap_or_default();
    assert!(msgs.iter().any(|m| m["text"] == "practice matrix ping"));
}

#[test]
fn row_2_17_returns_list_json() {
    let root = scratch("2-17");
    book(&root);
    let r = ws(&root, &["returns", "list", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["returns"].as_array().unwrap().len(), 0);
    submit_did_return(&root, "R017");
    let r = ws(&root, &["returns", "list", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let rows = r.json["data"]["returns"].as_array().unwrap();
    assert_eq!(rows.len(), 1, "returned work must appear in list: {}", r.json);
    assert_eq!(rows[0]["pack_id"], "R017");
    assert_eq!(rows[0]["disposition"], "Did");
    let inspect = ws(&root, &["packs", "inspect", "--id", "R017", "--json"]);
    assert_eq!(inspect.json["data"]["state"], "Returned");
}

#[test]
fn row_2_18_returns_inspect_after_submit() {
    let root = scratch("2-18");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_pack(&root, "R018");
    issue_pull(&root, "R018");
    let ret_path = root.join("workers/grok-01/assignment/R018/RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    fill_did_body(&mut body, &start, &end, &files);
    fs::write(&ret_path, serde_json::to_string_pretty(&body).unwrap()).unwrap();
    let r = ws(
        &root,
        &[
            "returns",
            "submit",
            "--id",
            "R018",
            "--disposition",
            "Did",
            "--file",
            ret_path.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "submit: {}", r.raw);
    let r = ws(&root, &["returns", "inspect", "--id", "R018", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["disposition"], "Did");
}

#[test]
fn row_2_19_checks_assign_after_return() {
    let root = scratch("2-19");
    book(&root);
    create_pack(&root, "C019");
    let early = ws(
        &root,
        &[
            "checks",
            "assign",
            "--id",
            "C019",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(
        early.status, 3,
        "assign before return must refuse: {}",
        early.raw
    );
    let (start, end, files) = seed_git(&root);
    issue_pull(&root, "C019");
    let ret_path = root.join("workers/grok-01/assignment/C019/RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    fill_did_body(&mut body, &start, &end, &files);
    fs::write(&ret_path, serde_json::to_string_pretty(&body).unwrap()).unwrap();
    let r = ws(
        &root,
        &[
            "returns",
            "submit",
            "--id",
            "C019",
            "--disposition",
            "Did",
            "--file",
            ret_path.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        &root,
        &[
            "checks",
            "assign",
            "--id",
            "C019",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["checker"], "claude-01", "{}", r.json);
    assert_eq!(r.json["data"]["pack_id"], "C019");
    let insp = ws(&root, &["packs", "inspect", "--id", "C019", "--json"]);
    assert_eq!(insp.status, 0, "{}", insp.raw);
    assert_eq!(
        insp.json["data"]["state"],
        "Checking",
        "assign must move pack into verification: {}",
        insp.json
    );
    assert_eq!(insp.json["data"]["checker"], "claude-01");
    let checker = ws(&root, &["workers", "status", "--id", "claude-01", "--json"]);
    assert_eq!(checker.json["data"]["assigned_pack"], "C019");
    assert_eq!(checker.json["data"]["state"], "Assigned");
}

#[test]
fn row_2_20_checks_inspect_after_assign() {
    let root = scratch("2-20");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_pack(&root, "K020");
    issue_pull(&root, "K020");
    let ret_path = root.join("workers/grok-01/assignment/K020/RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    fill_did_body(&mut body, &start, &end, &files);
    fs::write(&ret_path, serde_json::to_string_pretty(&body).unwrap()).unwrap();
    let r = ws(
        &root,
        &[
            "returns",
            "submit",
            "--id",
            "K020",
            "--disposition",
            "Did",
            "--file",
            ret_path.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        &root,
        &[
            "checks",
            "assign",
            "--id",
            "K020",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(&root, &["checks", "inspect", "--id", "K020", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["pack_id"], "K020");
    let checks = r.json["data"]["checks"].as_array().unwrap();
    assert!(
        checks.is_empty(),
        "before check submit, inspect shows no outcomes yet: {}",
        r.json
    );
    let pack = ws(&root, &["packs", "inspect", "--id", "K020", "--json"]);
    assert_eq!(pack.json["data"]["state"], "Checking");
    let submit = ws(
        &root,
        &[
            "checks",
            "submit",
            "--id",
            "K020",
            "--outcome",
            "pass",
            "--note",
            "matrix row 2.20 verification",
            "--as",
            "claude-01",
            "--json",
        ],
    );
    assert_eq!(submit.status, 0, "{}", submit.raw);
    assert_eq!(submit.json["data"]["check"]["outcome"], "pass");
    assert_eq!(submit.json["data"]["pack_state"], "Checked");
    let r = ws(&root, &["checks", "inspect", "--id", "K020", "--json"]);
    let checks = r.json["data"]["checks"].as_array().unwrap();
    assert_eq!(checks.len(), 1);
    assert_eq!(checks[0]["outcome"], "pass");
    assert_eq!(checks[0]["by"], "claude-01");
    assert_eq!(checks[0]["note"], "matrix row 2.20 verification");
}

#[test]
fn row_2_22_events_list_json() {
    let root = scratch("2-22");
    book(&root);
    create_pack(&root, "E022");
    let r = ws(&root, &["events", "list", "--since", "0", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert!(r.json["data"]["events"].as_array().unwrap().len() >= 2);
    assert!(
        r.json["data"]["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["kind"].as_str() == Some("pack.create")),
        "expected pack.create in log: {}",
        r.json
    );
}

#[test]
fn row_2_23_handoff_export_snapshot() {
    let root = scratch("2-23");
    book(&root);
    create_pack(&root, "H023");
    let r = ws(&root, &["handoff", "export", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["project"]["project_name"], "practice-matrix");
    assert!(r.json["data"]["workers"].as_array().unwrap().len() >= 2);
    assert!(r.json["data"]["packs"].as_array().unwrap().iter().any(|p| p["id"] == "H023"));
}

#[test]
fn row_2_27_register_duplicate_is_already_done_6() {
    let root = scratch("2-27");
    book(&root);
    let r = ws(
        &root,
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
    assert_eq!(r.status, 6, "duplicate register must be 6: {}", r.raw);
    assert_eq!(r.json["code"], "already_done");
}

#[test]
fn row_2_30_events_list_since_checkpoint() {
    let root = scratch("2-30");
    book(&root);
    create_pack(&root, "E030");
    let r = ws(
        &root,
        &["packs", "issue", "--id", "E030", "--as", "codex-prime", "--json"],
    );
    let checkpoint = r.json["data"]["event"].as_u64().unwrap();
    let r = ws(
        &root,
        &["events", "list", "--since", &checkpoint.to_string(), "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["since"], checkpoint);
    for ev in r.json["data"]["events"].as_array().unwrap() {
        assert!(ev["n"].as_u64().unwrap() > checkpoint);
    }
}

// --- §3 worker observability ---

#[test]
fn row_3_1_worker_identity_on_status() {
    let root = scratch("3-1");
    book(&root);
    let r = ws(&root, &["workers", "status", "--id", "grok-01", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["id"], "grok-01");
    let c = ws(&root, &["workers", "status", "--id", "claude-01", "--json"]);
    assert_eq!(c.json["data"]["id"], "claude-01");
    assert_ne!(r.json["data"]["id"], c.json["data"]["id"]);
    let bad = ws(&root, &["workers", "status", "--id", "no-such-worker", "--json"]);
    assert_eq!(bad.status, 2, "unknown worker must be not_found: {}", bad.raw);
    assert_eq!(bad.json["ok"], false);
    assert_eq!(bad.json["code"], "not_found");
}

#[test]
fn row_3_2_model_and_provider_on_status() {
    let root = scratch("3-2");
    let r = ws(
        &root,
        &[
            "init",
            "--project-name",
            "practice-matrix",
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
    let r = ws(
        &root,
        &[
            "workers",
            "register",
            "--id",
            "grok-01",
            "--model",
            "grok-build-3.2",
            "--provider",
            "vendor-acme",
            "--executable",
            "/usr/bin/grok-build",
            "--version",
            "9.9.9-test",
            "--capabilities",
            "builder",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(&root, &["workers", "status", "--id", "grok-01", "--json"]);
    assert_eq!(r.json["data"]["model"], "grok-build-3.2");
    assert_eq!(r.json["data"]["provider"], "vendor-acme");
    assert_eq!(r.json["data"]["executable"], "/usr/bin/grok-build");
    assert_eq!(r.json["data"]["version"], "9.9.9-test");
    let caps = ws(&root, &["workers", "capabilities", "--id", "grok-01", "--json"]);
    assert_eq!(caps.json["data"]["model"], "grok-build-3.2");
    assert_eq!(caps.json["data"]["provider"], "vendor-acme");
}

#[test]
fn row_3_7_current_pack_after_pull() {
    let root = scratch("3-7");
    book(&root);
    create_pack(&root, "A307");
    issue_pull(&root, "A307");
    let r = ws(&root, &["workers", "status", "--id", "grok-01", "--json"]);
    assert_eq!(r.json["data"]["assigned_pack"], "A307");
}

#[test]
fn row_3_11_return_location_on_pull() {
    let root = scratch("3-11");
    book(&root);
    create_pack(&root, "A311");
    let r = issue_pull(&root, "A311");
    assert!(r.json["data"]["empty_return"].as_str().unwrap().contains("RETURN.json"));
    assert!(r.json["data"]["assignment_dir"].as_str().unwrap().contains("A311"));
}

// --- §5 assignment fields on pack record ---

#[test]
fn row_5_1_project_field_on_pack() {
    let root = scratch("5-1");
    book(&root);
    create_pack(&root, "F501");
    let r = ws(&root, &["packs", "inspect", "--id", "F501", "--json"]);
    assert_eq!(r.json["data"]["project"], "practice-matrix");
}

#[test]
fn row_5_2_assignment_id_on_pack() {
    let root = scratch("5-2");
    book(&root);
    create_pack(&root, "ASSIGN-502-A");
    create_pack(&root, "ASSIGN-502-B");
    let a = ws(
        &root,
        &["packs", "inspect", "--id", "ASSIGN-502-A", "--json"],
    );
    let b = ws(
        &root,
        &["packs", "inspect", "--id", "ASSIGN-502-B", "--json"],
    );
    assert_eq!(a.json["data"]["id"], "ASSIGN-502-A");
    assert_eq!(b.json["data"]["id"], "ASSIGN-502-B");
    assert_ne!(a.json["data"]["id"], b.json["data"]["id"]);
    let wrong = ws(
        &root,
        &["packs", "inspect", "--id", "ASSIGN-502-A", "--json"],
    );
    assert_ne!(wrong.json["data"]["id"], "ASSIGN-502-B");
    let missing = ws(&root, &["packs", "inspect", "--id", "NO-SUCH", "--json"]);
    assert_eq!(missing.status, 2);
    assert_eq!(missing.json["code"], "not_found");
    let listed = ws(&root, &["projects", "status", "--json"]);
    let ids: Vec<&str> = listed.json["data"]["pack_summaries"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|p| p["id"].as_str())
        .collect();
    assert!(ids.contains(&"ASSIGN-502-A"));
    assert!(ids.contains(&"ASSIGN-502-B"));
}

// --- §7 return form ---

#[test]
fn row_7_1_return_leads_did_blocked_need() {
    let root = scratch("7-1");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_pack(&root, "F701");
    issue_pull(&root, "F701");
    let ret_path = root.join("workers/grok-01/assignment/F701/RETURN.json");
    let body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    let choices = body["disposition_choices"].as_array().unwrap();
    let s: Vec<&str> = choices.iter().filter_map(|v| v.as_str()).collect();
    assert_eq!(s, vec!["Did", "Blocked", "Need"]);
    let mut blocked = body.clone();
    blocked["disposition"] = json!("Blocked");
    blocked["explanation"] = json!("blocked reason");
    blocked["why_approach"] = json!("n/a");
    blocked["starting_commit"] = json!(start);
    blocked["returning_commit"] = json!(end);
    blocked["files_changed"] = json!(files);
    fs::write(&ret_path, serde_json::to_string_pretty(&blocked).unwrap()).unwrap();
    let r = ws(
        &root,
        &[
            "returns",
            "submit",
            "--id",
            "F701",
            "--disposition",
            "Blocked",
            "--file",
            ret_path.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
}
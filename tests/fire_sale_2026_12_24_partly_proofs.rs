//! Fire sale 2026-12-24: dedicated F-017 proofs for six `partly` rows
//! (2.11, 2.15, 2.16, 4.6, 4.7, 4.8). One #[test] per matrix row.

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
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
        "ws-fs24-{tag}-{}-{}-{}",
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
            "fs24-partly",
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

fn create_pack(root: &Path, id: &str, predecessor: Option<&str>) {
    let mut args = vec![
        "packs",
        "create",
        "--id",
        id,
        "--builder",
        "grok-01",
        "--checker",
        "claude-01",
        "--objective",
        "partly-proof objective",
        "--reason",
        "partly-proof reason",
        "--items",
        "w01:one item",
        "--non-git",
        "--as",
        "codex-prime",
        "--json",
    ];
    if let Some(p) = predecessor {
        args.extend(["--predecessor", p]);
    }
    let r = ws(root, &args);
    assert_eq!(r.status, 0, "create {id}: {}", r.raw);
}

fn issue_pull(root: &Path, id: &str) {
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

fn write_script(root: &Path, name: &str, body: &str) -> String {
    fs::create_dir_all(root.join("bin")).unwrap();
    let script = root.join("bin").join(name);
    fs::write(&script, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&script).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&script, perms).unwrap();
    }
    script.to_str().unwrap().to_string()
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

fn seed_git(root: &Path) -> (String, String, Vec<String>) {
    git(root, &["init"]);
    git(root, &["config", "user.email", "fs24@test"]);
    git(root, &["config", "user.name", "fs24"]);
    let _ = Command::new("git")
        .current_dir(root)
        .args(["commit", "--allow-empty", "-m", "start"])
        .output();
    let start = git(root, &["rev-parse", "HEAD"]);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/p.rs"), "fn p() {}\n").unwrap();
    git(root, &["add", "src/p.rs"]);
    git(root, &["commit", "-m", "work"]);
    let end = git(root, &["rev-parse", "HEAD"]);
    (start, end, vec!["src/p.rs".into()])
}

fn return_path(root: &Path, pack_id: &str) -> PathBuf {
    root.join("workers/grok-01/assignment")
        .join(pack_id)
        .join("RETURN.json")
}

fn submit_did(root: &Path, pack_id: &str) {
    let (start, end, files) = seed_git(root);
    create_pack(root, pack_id, None);
    issue_pull(root, pack_id);
    let ret_path = return_path(root, pack_id);
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    body["disposition"] = json!("Did");
    body["items"]["w01"]["done"] = json!(true);
    body["starting_commit"] = json!(start);
    body["returning_commit"] = json!(end);
    body["files_changed"] = json!(files);
    body["performance"] = json!({ "measurements": [], "notes": "" });
    body["explanation"] = json!("expl");
    body["why_approach"] = json!("why");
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
    assert_eq!(r.status, 0, "submit: {}", r.raw);
}

fn to_accepted(root: &Path, pack_id: &str) {
    submit_did(root, pack_id);
    let r = ws(
        root,
        &["checks", "assign", "--id", pack_id, "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "assign: {}", r.raw);
    let r = ws(
        root,
        &[
            "checks",
            "submit",
            "--id",
            pack_id,
            "--outcome",
            "pass",
            "--note",
            "ok",
            "--as",
            "claude-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "check: {}", r.raw);
    let r = ws(
        root,
        &[
            "packs",
            "accept",
            "--id",
            pack_id,
            "--note",
            "accept for 4.8",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "accept: {}", r.raw);
    assert_eq!(r.json["data"]["state"], "Accepted");
}

/// Codex §2 / BP 2.11 + §5: supersede lets builder detect stale instructions.
#[test]
fn row_2_11_packs_supersede_notifies_and_blocks_stale_pull() {
    let root = scratch("2-11");
    book(&root);
    create_pack(&root, "A001", None);
    issue_pull(&root, "A001");
    create_pack(&root, "A002", Some("A001"));

    let r = ws(
        &root,
        &[
            "packs",
            "supersede",
            "--id",
            "A001",
            "--successor",
            "A002",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "supersede: {}", r.raw);
    assert_eq!(r.json["data"]["pack"]["state"], "Superseded");
    assert_eq!(r.json["data"]["pack"]["superseded_by"], "A002");
    assert_eq!(r.json["data"]["notice"]["to"], "grok-01");
    let inbox = r.json["data"]["notice"]["inbox"].as_str().unwrap();
    let notice: Value = serde_json::from_str(&fs::read_to_string(inbox).unwrap()).unwrap();
    assert_eq!(notice["kind"], "superseded");
    assert_eq!(notice["successor"], "A002");
    assert!(
        root.join("workers/grok-01/assignment/A001/SUPERSEDED.md")
            .is_file(),
        "SUPERSEDED.md on pulled assignment"
    );

    let r = ws(
        &root,
        &["packs", "pull", "--id", "A001", "--as", "grok-01", "--json"],
    );
    assert_eq!(
        r.status, 3,
        "pull superseded pack must refuse: {}",
        r.raw
    );

    let r = ws(
        &root,
        &[
            "packs",
            "supersede",
            "--id",
            "A001",
            "--successor",
            "A002",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 6, "idempotent supersede: {}", r.raw);

    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert!(
        events.contains("\"kind\":\"pack.supersede\""),
        "pack.supersede on log: {events}"
    );

    let r = ws(&root, &["gate", "rebuild", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let w: Value = serde_json::from_str(
        &fs::read_to_string(root.join(".ws/gate/workers/grok-01.json")).unwrap(),
    )
    .unwrap();
    assert!(
        w["inbox"]
            .as_array()
            .unwrap_or(&vec![])
            .iter()
            .any(|n| n["kind"] == "superseded"),
        "inbox survives rebuild: {w}"
    );
}

/// Codex §2 / BP 2.15: `workers resume` continues authorized session.
#[test]
fn row_2_15_workers_resume_continues_session() {
    let root = scratch("2-15");
    book(&root);
    let script = write_script(
        &root,
        "resume-worker.sh",
        "#!/bin/sh\n\
OUT=\"${WS_WORKER_ROOT}/evidence/session.txt\"\n\
mkdir -p \"$(dirname \"$OUT\")\"\n\
SID=$(sed -n 's/.*\"session_id\"[[:space:]]*:[[:space:]]*\"\\([^\"]*\\)\".*/\\1/p' \"$WS_SESSION_FILE\" | head -1)\n\
echo \"MODE=$WS_MODE SID=$SID\" >> \"$OUT\"\n\
sleep 30\n",
    );
    let r = ws(
        &root,
        &[
            "workers",
            "register",
            "--id",
            "shell-r",
            "--model",
            "sh",
            "--provider",
            "cli",
            "--capabilities",
            "builder",
            "--executable",
            &script,
            "--can-resume",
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
            "shell-r",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "launch: {}", r.raw);
    let sid1 = r.json["data"]["session_id"].as_str().unwrap().to_string();

    let out = root.join("workers/shell-r/evidence/session.txt");
    for _ in 0..40 {
        if out.is_file() && fs::read_to_string(&out).unwrap_or_default().contains("MODE=launch") {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }

    let r = ws(
        &root,
        &["workers", "stop", "--id", "shell-r", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "stop before resume: {}", r.raw);

    let r = ws(
        &root,
        &[
            "workers",
            "resume",
            "--id",
            "shell-r",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "resume: {}", r.raw);
    assert_eq!(r.json["data"]["mode"], "resume");
    assert_eq!(r.json["data"]["session_id"], sid1);
    assert_eq!(r.json["data"]["resume_count"], 1);

    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert!(
        events.contains("\"kind\":\"worker.resume\""),
        "worker.resume logged: {events}"
    );

    let _ = ws(
        &root,
        &["workers", "stop", "--id", "shell-r", "--as", "codex-prime", "--json"],
    );
}

/// Codex §2 / BP 2.16: `workers stop` halts OS process and records pause.
#[test]
fn row_2_16_workers_stop_halts_process_and_is_idempotent() {
    let root = scratch("2-16");
    book(&root);
    let script = write_script(
        &root,
        "stop-worker.sh",
        "#!/bin/sh\nOUT=\"${WS_WORKER_ROOT}/evidence/ran.txt\"\nmkdir -p \"$(dirname \"$OUT\")\"\necho running > \"$OUT\"\nsleep 60\n",
    );
    let r = ws(
        &root,
        &[
            "workers",
            "register",
            "--id",
            "shell-s",
            "--model",
            "sh",
            "--provider",
            "cli",
            "--capabilities",
            "builder",
            "--executable",
            &script,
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
            "shell-s",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "launch: {}", r.raw);
    assert_eq!(
        r.json["data"]["process_alive"], true,
        "running after launch: {}",
        r.json
    );

    let ran = root.join("workers/shell-s/evidence/ran.txt");
    for _ in 0..40 {
        if ran.is_file() {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    assert!(ran.is_file(), "worker process started");

    let r = ws(
        &root,
        &["workers", "stop", "--id", "shell-s", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "stop: {}", r.raw);
    assert_eq!(r.json["data"]["worker"]["state"], "Paused");

    let r = ws(&root, &["workers", "status", "--id", "shell-s", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["state"], "Paused");
    assert_eq!(
        r.json["data"]["process_alive"], false,
        "process must not stay alive: {}",
        r.json
    );

    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert!(
        events.contains("\"kind\":\"worker.stop\""),
        "worker.stop on log: {events}"
    );

    let r = ws(
        &root,
        &["workers", "stop", "--id", "shell-s", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 6, "second stop already_done: {}", r.raw);
    assert_eq!(r.json["code"], "already_done");
}

/// Codex §4: returned artifacts carry identifiable provenance on the gate log.
#[test]
fn row_4_6_return_artifact_identifiable_provenance() {
    let root = scratch("4-6");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_pack(&root, "P046", None);
    issue_pull(&root, "P046");

    let note = root.join("workers/grok-01/evidence/P046/note.txt");
    if let Some(parent) = note.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(&note, "evidence for provenance\n").unwrap();

    let ret_path = return_path(&root, "P046");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    body["disposition"] = json!("Did");
    body["items"]["w01"]["done"] = json!(true);
    body["starting_commit"] = json!(start);
    body["returning_commit"] = json!(end);
    body["files_changed"] = json!(files);
    body["performance"] = json!({ "measurements": [], "notes": "" });
    body["explanation"] = json!("what we did");
    body["why_approach"] = json!("how we did it");
    fs::write(&ret_path, serde_json::to_string_pretty(&body).unwrap()).unwrap();

    let r = ws(
        &root,
        &[
            "returns",
            "submit",
            "--id",
            "P046",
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
    let ret = &r.json["data"]["return"];
    assert_eq!(ret["worker"], "grok-01");
    assert_eq!(ret["pack_id"], "P046");
    assert!(
        ret["pack_hash"].as_str().map(|s| !s.is_empty()).unwrap_or(false),
        "pack_hash pins version: {ret}"
    );
    assert!(
        ret["content_hash"]
            .as_str()
            .map(|s| s.len() == 64)
            .unwrap_or(false),
        "content_hash: {ret}"
    );
    assert!(
        ret["event_seq"].as_u64().unwrap_or(0) >= 1,
        "event_seq: {ret}"
    );
    let ce = &ret["collected_evidence"];
    assert!(
        ce.get("evidence_files").is_some() || ce.get("evidence_sha256").is_some(),
        "collected_evidence scope: {ce}"
    );

    let r = ws(&root, &["returns", "inspect", "--id", "P046", "--json"]);
    assert_eq!(r.status, 0, "inspect: {}", r.raw);
    assert_eq!(r.json["data"]["worker"], "grok-01");
    assert_eq!(r.json["data"]["pack_id"], "P046");
    assert_eq!(r.json["data"]["disposition"], "Did");

    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert!(
        events.contains("\"kind\":\"return.submit\"")
            && events.contains("\"content_hash\"")
            && events.contains("grok-01"),
        "return.submit body retains provenance: {events}"
    );

    let r = ws(&root, &["gate", "rebuild", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let pack: Value = serde_json::from_str(
        &fs::read_to_string(root.join(".ws/gate/packs/P046.json")).unwrap(),
    )
    .unwrap();
    let last = pack["returns"].as_array().and_then(|a| a.last()).unwrap();
    assert_eq!(last["worker"], "grok-01");
    assert!(last.get("content_hash").is_some());
}

/// Codex §4: failed experiments are archived, not deleted (`workers cleanup`).
#[test]
fn row_4_7_failed_experiment_stays_recoverable_in_archive() {
    let root = scratch("4-7");
    book(&root);
    create_pack(&root, "F047", None);
    issue_pull(&root, "F047");

    let failed_artifact = root
        .join("workers/grok-01/build")
        .join("failed-experiment.log");
    fs::write(&failed_artifact, "partial run output\n").unwrap();

    let ret_path = return_path(&root, "F047");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    body["disposition"] = json!("Blocked");
    body["items"]["w01"]["done"] = json!(false);
    body["explanation"] = json!("experiment did not converge");
    body["limitations"] = json!("kept logs under build/");
    fs::write(&ret_path, serde_json::to_string_pretty(&body).unwrap()).unwrap();
    let r = ws(
        &root,
        &[
            "returns",
            "submit",
            "--id",
            "F047",
            "--disposition",
            "Blocked",
            "--file",
            ret_path.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "blocked return: {}", r.raw);

    let r = ws(
        &root,
        &[
            "workers",
            "cleanup",
            "--id",
            "grok-01",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "cleanup: {}", r.raw);
    assert!(
        !root.join("workers/grok-01/build/failed-experiment.log").is_file(),
        "live tree moved aside"
    );
    let archive = r.json["data"]["archive_dir"].as_str().unwrap();
    assert!(
        Path::new(archive).join("build/failed-experiment.log").is_file(),
        "failed experiment file recoverable from archive: {archive}"
    );
    assert!(archive.contains(".ws/gate/archive/grok-01/"));

    let r = ws(
        &root,
        &["workers", "ensure-layout", "--id", "grok-01", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    assert!(root.join("workers/grok-01/START.md").is_file());

    let r = ws(&root, &["returns", "inspect", "--id", "F047", "--json"]);
    assert_eq!(r.status, 0, "return record survives cleanup: {}", r.raw);
}

/// Codex §4: cleanup archives worker tree but not accepted gate state.
#[test]
fn row_4_8_cleanup_cannot_destroy_accepted_work() {
    let root = scratch("4-8");
    book(&root);
    to_accepted(&root, "A048");

    let baseline_before = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(baseline_before.status, 0, "{}", baseline_before.raw);
    let bl = &baseline_before.json["data"]["accepted_baseline"];
    assert_eq!(bl["pack_id"], "A048");
    assert_eq!(bl["state"], "Accepted");

    let r = ws(
        &root,
        &[
            "workers",
            "cleanup",
            "--id",
            "grok-01",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "cleanup: {}", r.raw);
    assert!(!root.join("workers/grok-01").join("START.md").is_file());

    let r = ws(&root, &["packs", "inspect", "--id", "A048", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["state"], "Accepted");

    let after = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(after.json["data"]["accepted_baseline"]["pack_id"], "A048");
    assert_eq!(after.json["data"]["accepted_baseline"]["state"], "Accepted");

    let r = ws(&root, &["returns", "inspect", "--id", "A048", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["pack_id"], "A048");

    let events_before = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    let _ = fs::remove_dir_all(root.join(".ws/gate/packs"));
    let _ = fs::remove_dir_all(root.join(".ws/gate/workers"));
    let r = ws(&root, &["gate", "rebuild", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let events_after = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert_eq!(events_after, events_before);
    let pack: Value = serde_json::from_str(
        &fs::read_to_string(root.join(".ws/gate/packs/A048.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(pack["state"], "Accepted");
    let st = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(st.json["data"]["accepted_baseline"]["pack_id"], "A048");
}
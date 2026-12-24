//! Pass 13: launch hands prompt/pack; resume continues session; event-driven
//! states; supersede notice; answer wake. Real tests — remove the feature and these fail.

use serde_json::Value;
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

fn scratch() -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ws-p13-{}-{}-{}",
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
            "p13-life",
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
    for (id, model, caps) in [
        ("grok-01", "grok", "builder"),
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

fn make_issued_pack(root: &Path, id: &str) {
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
            "pass 13 objective",
            "--reason",
            "lifecycle handoff",
            "--items",
            "w01:do the thing",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "create {id}: {}", r.raw);
    let r = ws(
        root,
        &["packs", "issue", "--id", id, "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "issue {id}: {}", r.raw);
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

#[test]
fn issue_sets_assigned_without_set_state() {
    let root = scratch();
    book(&root);
    make_issued_pack(&root, "A001");
    let r = ws(&root, &["workers", "status", "--id", "grok-01", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(
        r.json["data"]["state"], "Assigned",
        "issue must drive Assigned (not set-state): {}",
        r.json
    );
    assert_eq!(r.json["data"]["assigned_pack"], "A001", "{}", r.json);
}

#[test]
fn launch_passes_prompt_and_pack_env() {
    let root = scratch();
    book(&root);
    make_issued_pack(&root, "A001");
    // Pass 20: write via temp + rename so the waiter never observes a partial env.txt
    // (Prima: flake where the file existed before PROMPT_OK=1 was flushed).
    let script = write_script(
        &root,
        "echo-env.sh",
        "#!/bin/sh\n\
OUT=\"${WS_WORKER_ROOT}/evidence/env.txt\"\n\
TMP=\"${OUT}.tmp\"\n\
mkdir -p \"$(dirname \"$OUT\")\"\n\
{\n\
  echo \"MODE=$WS_MODE\"\n\
  echo \"PACK=$WS_PACK_ID\"\n\
  echo \"ARG1=$1\"\n\
  echo \"PROMPT_FILE=$WS_PROMPT_FILE\"\n\
  echo \"PACK_FILE=$WS_PACK_FILE\"\n\
  echo \"SESSION_FILE=$WS_SESSION_FILE\"\n\
  test -f \"$WS_PROMPT_FILE\" && echo PROMPT_OK=1\n\
  test -f \"$WS_PACK_FILE\" && echo PACK_OK=1\n\
  test -f \"$WS_SESSION_FILE\" && echo SESSION_OK=1\n\
} > \"$TMP\"\n\
mv \"$TMP\" \"$OUT\"\n\
# stay alive briefly so status can see Running\n\
sleep 2\n",
    );
    let r = ws(
        &root,
        &[
            "workers",
            "register",
            "--id",
            "shell-env",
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
    // Point assigned pack via issue on a pack owned by shell-env — recreate pack.
    let r = ws(
        &root,
        &[
            "packs",
            "create",
            "--id",
            "AENV",
            "--builder",
            "shell-env",
            "--checker",
            "claude-01",
            "--objective",
            "env handoff",
            "--reason",
            "pass 13",
            "--items",
            "w01:x",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        &root,
        &["packs", "issue", "--id", "AENV", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);

    let r = ws(
        &root,
        &[
            "workers",
            "launch",
            "--id",
            "shell-env",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "launch: {}", r.raw);
    assert_eq!(r.json["data"]["pack_id"], "AENV", "{}", r.json);
    assert_eq!(r.json["data"]["mode"], "launch", "{}", r.json);
    assert!(
        r.json["data"]["prompt_file"].as_str().unwrap_or("").contains("PROMPT.md"),
        "{}",
        r.json
    );

    let env_path = root.join("workers/shell-env/evidence/env.txt");
    for _ in 0..40 {
        if env_path.is_file() {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    let env = fs::read_to_string(&env_path).expect("env.txt");
    assert!(env.contains("MODE=launch"), "{env}");
    assert!(env.contains("PACK=AENV"), "{env}");
    assert!(env.contains("ARG1=AENV"), "{env}");
    assert!(env.contains("PROMPT_OK=1"), "{env}");
    assert!(env.contains("PACK_OK=1"), "{env}");
    assert!(env.contains("SESSION_OK=1"), "{env}");

    let prompt = fs::read_to_string(root.join("workers/shell-env/PROMPT.md")).unwrap();
    assert!(prompt.contains("env handoff"), "{prompt}");
    assert!(prompt.contains("AENV"), "{prompt}");

    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert!(
        events.contains("\"kind\":\"worker.state\"") && events.contains("\"state\":\"Starting\""),
        "launch must record Starting: {events}"
    );
    assert!(
        events.contains("\"kind\":\"worker.launch\"") && events.contains("\"pack_id\":\"AENV\""),
        "{events}"
    );
}

#[test]
fn resume_continues_same_session_not_fresh_identity() {
    let root = scratch();
    book(&root);
    let script = write_script(
        &root,
        "session-worker.sh",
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
            "shell-sess",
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
            "shell-sess",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "launch: {}", r.raw);
    let sid1 = r.json["data"]["session_id"].as_str().unwrap().to_string();
    assert!(!sid1.is_empty(), "{}", r.json);

    let out = root.join("workers/shell-sess/evidence/session.txt");
    for _ in 0..40 {
        if out.is_file() && fs::read_to_string(&out).unwrap().contains("MODE=launch") {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }

    let r = ws(
        &root,
        &["workers", "stop", "--id", "shell-sess", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "stop: {}", r.raw);

    let r = ws(
        &root,
        &[
            "workers",
            "resume",
            "--id",
            "shell-sess",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "resume: {}", r.raw);
    assert_eq!(r.json["data"]["mode"], "resume", "{}", r.json);
    assert_eq!(
        r.json["data"]["session_id"], sid1,
        "resume must keep the same session_id: {}",
        r.json
    );
    assert_eq!(r.json["data"]["resume_count"], 1, "{}", r.json);

    for _ in 0..40 {
        let t = fs::read_to_string(&out).unwrap_or_default();
        if t.contains("MODE=resume") {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    let t = fs::read_to_string(&out).unwrap();
    assert!(t.contains(&format!("MODE=launch SID={sid1}")), "{t}");
    assert!(t.contains(&format!("MODE=resume SID={sid1}")), "{t}");

    let _ = ws(
        &root,
        &["workers", "stop", "--id", "shell-sess", "--as", "codex-prime", "--json"],
    );
}

#[test]
fn question_and_answer_drive_waiting_and_wake() {
    let root = scratch();
    book(&root);
    make_issued_pack(&root, "A001");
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
    let qid = r.json["data"]["question"]["qid"]
        .as_str()
        .unwrap()
        .to_string();
    let r = ws(&root, &["workers", "status", "--id", "grok-01", "--json"]);
    assert_eq!(
        r.json["data"]["state"], "Waiting for input",
        "question must drive Waiting (not set-state): {}",
        r.json
    );

    let r = ws(
        &root,
        &[
            "packs",
            "answer",
            "--qid",
            &qid,
            "--text",
            "only w01",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "answer: {}", r.raw);
    assert_eq!(r.json["data"]["wake"]["queued"], true, "{}", r.json);
    let inbox = r.json["data"]["wake"]["inbox"].as_str().unwrap();
    assert!(
        Path::new(inbox).is_file(),
        "answer wake inbox must exist: {inbox}"
    );
    let body: Value = serde_json::from_str(&fs::read_to_string(inbox).unwrap()).unwrap();
    assert_eq!(body["kind"], "answer");
    assert_eq!(body["qid"], qid);

    let r = ws(&root, &["workers", "status", "--id", "grok-01", "--json"]);
    assert_eq!(
        r.json["data"]["state"], "Running",
        "answer must clear Waiting → Running (assignment state; no OS pid required): {}",
        r.json
    );
    assert_eq!(
        r.json["data"]["outstanding_questions"]
            .as_array()
            .map(|a| a.len())
            .unwrap_or(1),
        0,
        "qid must leave outstanding_questions: {}",
        r.json
    );
    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert!(
        events.contains("\"kind\":\"worker.wake\"") && events.contains(&qid),
        "{events}"
    );
}

#[test]
fn supersede_notifies_builder_inbox() {
    let root = scratch();
    book(&root);
    make_issued_pack(&root, "A001");
    let r = ws(
        &root,
        &["packs", "pull", "--id", "A001", "--as", "grok-01", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        &root,
        &[
            "packs",
            "create",
            "--id",
            "A002",
            "--builder",
            "grok-01",
            "--checker",
            "claude-01",
            "--objective",
            "successor",
            "--reason",
            "replace",
            "--items",
            "w01:y",
            "--predecessor",
            "A001",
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
    assert!(
        r.json["data"]["notice"]["to"] == "grok-01",
        "must notify builder: {}",
        r.json
    );
    let inbox = r.json["data"]["notice"]["inbox"].as_str().unwrap();
    assert!(Path::new(inbox).is_file(), "{inbox}");
    let body: Value = serde_json::from_str(&fs::read_to_string(inbox).unwrap()).unwrap();
    assert_eq!(body["kind"], "superseded");
    assert_eq!(body["successor"], "A002");
    let marker = root.join("workers/grok-01/assignment/A001/SUPERSEDED.md");
    assert!(marker.is_file(), "assignment SUPERSEDED.md missing");
    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert!(
        events.contains("\"kind\":\"worker.notice\"") && events.contains("superseded"),
        "{events}"
    );

    // Rebuild keeps inbox history on the worker view (WS-D6).
    let r = ws(&root, &["gate", "rebuild", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let w: Value = serde_json::from_str(
        &fs::read_to_string(root.join(".ws/gate/workers/grok-01.json")).unwrap(),
    )
    .unwrap();
    let inbox_arr = w["inbox"].as_array().cloned().unwrap_or_default();
    assert!(
        inbox_arr.iter().any(|n| n["kind"] == "superseded"),
        "worker inbox must rebuild: {w}"
    );
}

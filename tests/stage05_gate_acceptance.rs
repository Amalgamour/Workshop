//! Stage 0.5 acceptance: one repeatable trial of the Worldcraft gate loop.
//!
//! Drives Prime setup → issue → question → answer → return → check → reject →
//! redo → pause/resume → restart recovery, all via JSON CLI with stable exit
//! codes. No grep (Windows cmd-safe). Must pass twice from a clean folder.
//!
//! Traps folded in (Prima Dec 15 use test):
//! 1. check fail → exit 5 + JSON verdict
//! 2. (BOM/CRLF covered in chars unit tests + face-write --file normalize)
//! 3. this test runs under cargo test on windows-latest in CI
//! 6. grants use directory paths when using page engine (documented; gate uses book init)
//! 8. documented limits remain for page/pass engine (gate packs are separate)

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[path = "common/path_containment.rs"]
mod path_containment;
use path_containment::assert_assignment_dir_under_worker;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_ws")
}

static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn scratch() -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ws-stage05-{}-{}-{}",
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

fn expect_ok(r: &Run, ctx: &str) {
    assert_eq!(r.status, 0, "{ctx}: exit {} raw={}", r.status, r.raw);
    if !r.json.is_null() {
        assert_eq!(
            r.json["ok"], true,
            "{ctx}: expected ok=true got {}",
            r.json
        );
    }
}

fn git_cmd(root: &Path, args: &[&str]) -> String {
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

/// Pass 14: Did returns git-check commits + files_changed against the book repo.
fn seed_git_commits(root: &Path) -> (String, String, Vec<String>) {
    if !root.join(".git").exists() {
        git_cmd(root, &["init"]);
        git_cmd(root, &["config", "user.email", "stage05@test"]);
        git_cmd(root, &["config", "user.name", "stage05"]);
    }
    let o = Command::new("git")
        .current_dir(root)
        .args(["commit", "--allow-empty", "-m", "start"])
        .output()
        .expect("git empty commit");
    assert!(
        o.status.success(),
        "empty start commit: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    let start = git_cmd(root, &["rev-parse", "HEAD"]);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/p14_marker.rs"), "// pass14 marker\n").unwrap();
    git_cmd(root, &["add", "src/p14_marker.rs"]);
    git_cmd(root, &["commit", "-m", "p14 marker"]);
    let end = git_cmd(root, &["rev-parse", "HEAD"]);
    (start, end, vec!["src/p14_marker.rs".into()])
}

fn fill_did_git(body: &mut Value, start: &str, end: &str, files: &[String]) {
    body["starting_commit"] = Value::String(start.into());
    body["returning_commit"] = Value::String(end.into());
    body["files_changed"] = Value::Array(
        files
            .iter()
            .map(|f| Value::String(f.clone()))
            .collect(),
    );
    if body.get("performance").is_none() {
        body["performance"] = serde_json::json!({ "measurements": [], "notes": "" });
    }
    // Pass 19 / 7.6 + 7.7: Did requires non-empty explanation + why_approach.
    if body
        .get("explanation")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .is_empty()
    {
        body["explanation"] = Value::String("stage05 did explanation".into());
    }
    if body
        .get("why_approach")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .is_empty()
    {
        body["why_approach"] = Value::String("smallest correct approach".into());
    }
}

fn trial_once(root: &Path) {
    // --- Prime sets up book ---
    let r = ws(
        root,
        &[
            "init",
            "--project-name",
            "seqaddr-stage05",
            "--person",
            "codex-prime",
            "--prime",
            "codex-prime",
            "--title",
            "Stage 0.5 trial",
            "--grant",
            "src/",
            "--as",
            "codex-prime",
        ],
    );
    expect_ok(&r, "init");
    assert!(root.join(".ws/book.json").is_file());
    // Pass 14: seed git history so Did returns can pass commit/file checks.
    let (git_start, git_end, git_files) = seed_git_commits(root);

    // --- Register workers ---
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
        expect_ok(&r, &format!("register {id}"));
        // Pass 8 / Codex §4: register creates isolated worker layout.
        let layout = &r.json["data"]["layout"];
        assert_eq!(layout["worker_id"], id, "layout names worker: {layout}");
        let worker_root = root.join("workers").join(id);
        for dir in ["assignment", "build", "tests", "evidence", "return"] {
            assert!(
                worker_root.join(dir).is_dir(),
                "register {id}: missing workers/{id}/{dir}"
            );
        }
        let start = worker_root.join("START.md");
        assert!(start.is_file(), "register {id}: missing START.md");
        let start_txt = fs::read_to_string(&start).unwrap();
        assert!(
            start_txt.contains("software-enforced") && start_txt.contains("instruction"),
            "START.md must distinguish software vs instruction: {start_txt}"
        );
    }

    let r = ws(root, &["workers", "list", "--json"]);
    expect_ok(&r, "workers list");
    assert_eq!(r.json["data"]["workers"].as_array().unwrap().len(), 2);
    for w in r.json["data"]["workers"].as_array().unwrap() {
        assert_eq!(w["state"], "Available", "new worker starts Available: {w}");
        assert!(
            w.get("layout").is_some(),
            "worker view records layout (WS-D6): {w}"
        );
    }

    // Pass 3: re-register is already_done (6), not refused (3).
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
            "cli",
            "--capabilities",
            "builder",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 6, "re-register must exit already_done=6, got {} {}", r.status, r.raw);
    assert_eq!(r.json["ok"], false);
    assert_eq!(r.json["code"], "already_done");
    assert_eq!(r.json["exit_code"], 6);

    // Pass 3: Codex §3 lifecycle states as data + events (no process launch).
    let r = ws(
        root,
        &[
            "workers",
            "set-state",
            "--id",
            "grok-01",
            "--state",
            "Assigned",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "set-state Assigned");
    assert_eq!(r.json["data"]["state"], "Assigned");
    assert_eq!(r.json["data"]["from"], "Available");
    let r = ws(
        root,
        &[
            "workers",
            "set-state",
            "--id",
            "grok-01",
            "--state",
            "Assigned",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 6, "same state again is already_done=6, got {} {}", r.status, r.raw);
    assert_eq!(r.json["code"], "already_done");
    let r = ws(
        root,
        &[
            "workers",
            "set-state",
            "--id",
            "grok-01",
            "--state",
            "Running",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "set-state Running");
    let r = ws(
        root,
        &[
            "workers",
            "set-state",
            "--id",
            "grok-01",
            "--state",
            "NotARealState",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 4, "unknown state must exit invalid=4, got {} {}", r.status, r.raw);
    assert_eq!(r.json["code"], "invalid");
    // Leave builder Available before issue/pull (assignment events still drive pack state).
    let r = ws(
        root,
        &[
            "workers",
            "set-state",
            "--id",
            "grok-01",
            "--state",
            "Available",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "set-state back Available");
    let worker_view: Value = serde_json::from_str(
        &fs::read_to_string(root.join(".ws/gate/workers/grok-01.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(worker_view["state"], "Available");
    assert!(
        worker_view.get("model").is_some() && worker_view.get("provider").is_some(),
        "registry fields present: {worker_view}"
    );

    // --- Create + issue assignment (SeqAddr lattice point trial content) ---
    let r = ws(
        root,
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
            "Investigate lattice point A=1 B=0 Z=0; name the canonical prism owner.",
            "--reason",
            "Stage 0.5 management trial; spatial result already known.",
            "--items",
            "w01:find owner prism,w02:note six touching prisms,w03:write tiny test stub notes",
            "--predecessor",
            "none",
            "--acceptance",
            "Owner named; six neighbors listed; stub notes filled.",
            "--core-designs",
            "docs/design/cores/INDEX.md",
            "--return-route",
            "returns submit --id A001",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "packs create");
    assert_eq!(r.json["data"]["pack"]["predecessor"], "none");
    assert_eq!(
        r.json["data"]["pack"]["acceptance"],
        "Owner named; six neighbors listed; stub notes filled."
    );
    let pack_hash = r.json["data"]["pack"]["pack_hash"]
        .as_str()
        .unwrap()
        .to_string();

    // Pass 3: duplicate create → already_done=6 (not refused=3).
    let r = ws(
        root,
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
            "dup",
            "--items",
            "w01:x",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 6, "dup create must exit already_done=6, got {} {}", r.status, r.raw);
    assert_eq!(r.json["code"], "already_done");

    let r = ws(
        root,
        &["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    expect_ok(&r, "packs issue");

    // Pass 3: re-issue while Issued → already_done=6.
    let r = ws(
        root,
        &["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 6, "re-issue must exit already_done=6, got {} {}", r.status, r.raw);
    assert_eq!(r.json["code"], "already_done");
    assert_eq!(r.json["exit_code"], 6);

    // --- grok-01 pull (pack + empty RETURN) ---
    let r = ws(
        root,
        &["packs", "pull", "--id", "A001", "--as", "grok-01", "--json"],
    );
    expect_ok(&r, "packs pull");
    let ret_path = r.json["data"]["empty_return"].as_str().unwrap().to_string();
    assert!(Path::new(&ret_path).is_file(), "empty return missing");
    let empty: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    assert_eq!(empty["pack_hash"], pack_hash);
    assert!(empty["items"]["w01"].is_object());
    assert!(empty["items"]["w02"].is_object());
    assert!(empty["items"]["w03"].is_object());
    // Pass 14 / 7.14: empty RETURN carries performance measurements field.
    assert!(
        empty.get("performance").is_some(),
        "performance field required on empty RETURN: {empty}"
    );
    // Pass 5: empty RETURN leads with Did/Blocked/Need (choices array + text form).
    assert!(empty.get("disposition").is_some(), "disposition field required: {empty}");
    let choices = empty["disposition_choices"]
        .as_array()
        .expect("disposition_choices on empty RETURN");
    assert_eq!(
        choices
            .iter()
            .filter_map(|v| v.as_str())
            .collect::<Vec<_>>(),
        vec!["Did", "Blocked", "Need"],
        "disposition_choices must lead Did, Blocked, Need: {choices:?}"
    );
    let ret_txt = Path::new(&ret_path).with_extension("txt");
    assert!(ret_txt.is_file(), "RETURN.txt missing next to JSON form");
    let txt = fs::read_to_string(&ret_txt).unwrap();
    let first = txt
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("");
    assert!(
        first.starts_with("disposition:")
            && first.contains("Did")
            && first.contains("Blocked")
            && first.contains("Need"),
        "RETURN.txt must lead with disposition Did|Blocked|Need: {txt}"
    );
    // Assignment pack view carries Codex §5 completeness fields (M07 pin via pack_hash).
    let pack_file = r.json["data"]["pack_file"].as_str().unwrap();
    let pulled: Value = serde_json::from_str(&fs::read_to_string(pack_file).unwrap()).unwrap();
    for field in [
        "id",
        "issuer",
        "builder",
        "checker",
        "objective",
        "reason",
        "items",
        "pack_hash",
        "revision",
        "state",
        "predecessor",
        "acceptance",
        "core_designs",
        "return_route",
    ] {
        assert!(
            pulled.get(field).is_some(),
            "pulled PACK missing §5 field {field}: {pulled}"
        );
    }
    assert_eq!(pulled["pack_hash"], pack_hash, "M07: pull must pin exact pack_hash");

    // Pass 8 / Codex §4: pull uses the worker layout; workers stay isolated.
    let grok_root = root.join("workers/grok-01");
    let assign_a001 = grok_root.join("assignment/A001");
    assert!(assign_a001.is_dir(), "pull must use workers/grok-01/assignment/A001");
    assert!(assign_a001.join("PACK.json").is_file());
    assert!(grok_root.join("return/A001").is_dir(), "return/A001 for provenance");
    assert!(grok_root.join("evidence/A001").is_dir(), "evidence/A001 sandbox");
    assert!(grok_root.join("build").is_dir());
    assert!(grok_root.join("tests").is_dir());
    // Isolation: Claude must not share grok's assignment write path.
    assert!(
        !root.join("workers/claude-01/assignment/A001/PACK.json").is_file(),
        "checker must not receive builder assignment files on pull"
    );
    let layout = r.json["data"]["layout"]
        .as_object()
        .expect("pull returns layout");
    assert_eq!(layout.get("worker_id").and_then(|v| v.as_str()), Some("grok-01"));
    let assign_dir = r.json["data"]["assignment_dir"].as_str().unwrap_or("");
    assert_assignment_dir_under_worker(root, "grok-01", assign_dir, "A001");

    // --- Question + Prime answer ---
    let r = ws(
        root,
        &[
            "packs",
            "question",
            "--id",
            "A001",
            "--text",
            "Is the canonical owner the prism with the lowest index among the six?",
            "--as",
            "grok-01",
            "--json",
        ],
    );
    expect_ok(&r, "question");
    let qid = r.json["data"]["question"]["qid"]
        .as_str()
        .unwrap()
        .to_string();

    let r = ws(
        root,
        &[
            "packs",
            "answer",
            "--qid",
            &qid,
            "--text",
            "Use the documented owner from the SeqAddr lattice notes; do not invent an index rule.",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "answer");
    assert!(
        r.json["data"].get("answer").is_some() || r.json["data"].get("text").is_some() || r.json["data"].get("qid").is_some(),
        "answer must print a structured result: {}",
        r.json
    );
    let answer_event = r.json["data"]["event"].as_u64().unwrap_or(0);
    assert!(answer_event > 0, "answer must name its event n");

    // Pass 4: answer retry is already_done=6 and does not append a duplicate event.
    let events_before = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    let n_before = events_before.lines().filter(|l| !l.is_empty()).count();
    let r = ws(
        root,
        &[
            "packs",
            "answer",
            "--qid",
            &qid,
            "--text",
            "duplicate attempt",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 6, "re-answer must exit already_done=6, got {} {}", r.status, r.raw);
    assert_eq!(r.json["code"], "already_done");
    let events_after = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    let n_after = events_after.lines().filter(|l| !l.is_empty()).count();
    assert_eq!(n_after, n_before, "re-answer must not append a duplicate event");
    assert_eq!(events_after, events_before, "events.jsonl unchanged on idempotent answer");

    // Pass 4: events since checkpoint — only n > since.
    let checkpoint = answer_event;
    let r = ws(
        root,
        &["events", "list", "--since", &checkpoint.to_string(), "--json"],
    );
    expect_ok(&r, "events since answer");
    assert_eq!(r.json["data"]["since"], checkpoint);
    for ev in r.json["data"]["events"].as_array().unwrap() {
        assert!(
            ev["n"].as_u64().unwrap() > checkpoint,
            "events --since must omit n<=since: {ev}"
        );
    }

    // Pass 4: queued worker message (data only; no process wake) appears in the gate log.
    let r = ws(
        root,
        &[
            "workers",
            "message",
            "--id",
            "grok-01",
            "--text",
            "Prime note: lattice owner is documented; continue.",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "workers message");
    assert_eq!(r.json["data"]["to"], "grok-01");
    let msg_n = r.json["data"]["event"].as_u64().unwrap();
    let r = ws(
        root,
        &["events", "list", "--since", &(msg_n - 1).to_string(), "--json"],
    );
    expect_ok(&r, "events since message-1");
    let kinds: Vec<&str> = r.json["data"]["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|e| e["kind"].as_str())
        .collect();
    assert!(
        kinds.iter().any(|k| *k == "worker.message"),
        "message must be in events since checkpoint: {kinds:?}"
    );
    let r = ws(root, &["workers", "status", "--id", "grok-01", "--json"]);
    expect_ok(&r, "worker status after message");
    let msgs = r.json["data"]["messages"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(
        msgs.iter().any(|m| m["text"].as_str() == Some("Prime note: lattice owner is documented; continue.")),
        "worker view must show queued messages (rebuildable): {}",
        r.json
    );

    // Pack inspect still shows the answered question (discoverable; Codex §6).
    let r = ws(root, &["packs", "inspect", "--id", "A001", "--json"]);
    expect_ok(&r, "packs inspect after answer");
    let qs = r.json["data"]["questions"]
        .as_array()
        .expect("questions array on pack view");
    let q = qs.iter().find(|q| q["qid"] == qid).expect("qid present");
    assert!(
        !q["answer"].is_null(),
        "answered question must carry answer in pack view: {q}"
    );

    // --- Interrupted assignment: pause then resume ---
    let r = ws(
        root,
        &["packs", "pause", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    expect_ok(&r, "pause");
    let r = ws(
        root,
        &["packs", "pull", "--id", "A001", "--as", "grok-01", "--json"],
    );
    assert_ne!(r.status, 0, "pull while paused must refuse");
    let r = ws(
        root,
        &["packs", "resume", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    expect_ok(&r, "resume");

    // --- First return (will be rejected) ---
    let mut body = empty;
    body["disposition"] = Value::String("Did".into());
    body["explanation"] = Value::String("Owner is prism P-canonical; six neighbors noted.".into());
    body["why_approach"] = Value::String("smallest correct approach".into());
    body["items"]["w01"]["done"] = Value::Bool(true);
    body["items"]["w02"]["done"] = Value::Bool(true);
    body["items"]["w03"]["done"] = Value::Bool(false);
    body["items"]["w03"]["notes"] = Value::String("test stub deferred".into());
    fill_did_git(&mut body, &git_start, &git_end, &git_files);
    let bad_ret = root.join("workers/grok-01/assignment/A001/RETURN-1.json");
    fs::write(&bad_ret, serde_json::to_string_pretty(&body).unwrap()).unwrap();

    let r = ws(
        root,
        &[
            "returns",
            "submit",
            "--id",
            "A001",
            "--disposition",
            "Did",
            "--file",
            bad_ret.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    expect_ok(&r, "return 1");

    // --- Independent check (claude-01) fails ---
    let r = ws(
        root,
        &["checks", "assign", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    expect_ok(&r, "checks assign");
    let r = ws(
        root,
        &[
            "checks",
            "submit",
            "--id",
            "A001",
            "--outcome",
            "fail",
            "--note",
            "w03 not done; incomplete return",
            "--as",
            "claude-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 5, "trap1: check fail must exit 5, got {} {}", r.status, r.raw);
    assert_eq!(r.json["ok"], false);
    assert_eq!(r.json["data"]["check"]["outcome"], "fail");

    // --- Failed check must stand: no overwrite pass without a new return ---
    // (Independent finding @ workstation 36b6addb; gate must not repeat page-engine bug.)
    let r = ws(
        root,
        &["checks", "assign", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 3, "failed-check-stands must exit refused=3, got {} {}", r.status, r.raw);
    assert_eq!(r.json["code"], "refused");
    assert_eq!(r.json["exit_code"], 3);
    assert!(
        r.raw.contains("failed check stands") || r.json["error"].as_str().unwrap_or("").contains("failed check"),
        "assign-after-fail message: {}",
        r.raw
    );
    let r = ws(
        root,
        &[
            "checks",
            "submit",
            "--id",
            "A001",
            "--outcome",
            "pass",
            "--note",
            "overwrite attempt",
            "--as",
            "claude-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "overwrite pass must exit refused=3, got {} {}", r.status, r.raw);
    assert_ne!(r.status, 5, "overwrite pass must not look like a fresh check-fail");
    assert_ne!(r.status, 6, "overwrite pass is refused, not already_done");

    // --- Reject and redo ---
    let r = ws(
        root,
        &[
            "packs",
            "reject",
            "--id",
            "A001",
            "--why",
            "Incomplete w03; redo with test stub notes filled",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "reject");

    let r = ws(
        root,
        &["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    expect_ok(&r, "re-issue");
    let new_hash = r.json["data"]["pack"]["pack_hash"]
        .as_str()
        .unwrap()
        .to_string();
    assert_ne!(new_hash, pack_hash, "re-issue must bump pack hash/revision");

    let r = ws(
        root,
        &["packs", "pull", "--id", "A001", "--as", "grok-01", "--json"],
    );
    expect_ok(&r, "pull 2");
    let ret2_path = r.json["data"]["empty_return"].as_str().unwrap().to_string();
    let mut body2: Value = serde_json::from_str(&fs::read_to_string(&ret2_path).unwrap()).unwrap();
    body2["disposition"] = Value::String("Did".into());
    body2["explanation"] = Value::String("Complete: owner + six prisms + stub notes.".into());
    body2["why_approach"] = Value::String("smallest correct approach".into());
    body2["items"]["w01"]["done"] = Value::Bool(true);
    body2["items"]["w02"]["done"] = Value::Bool(true);
    body2["items"]["w03"]["done"] = Value::Bool(true);
    body2["items"]["w03"]["notes"] = Value::String("assert owner == documented".into());
    fill_did_git(&mut body2, &git_start, &git_end, &git_files);
    let good_ret = root.join("workers/grok-01/assignment/A001/RETURN-2.json");
    fs::write(&good_ret, serde_json::to_string_pretty(&body2).unwrap()).unwrap();

    let r = ws(
        root,
        &[
            "returns",
            "submit",
            "--id",
            "A001",
            "--disposition",
            "Did",
            "--file",
            good_ret.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    expect_ok(&r, "return 2");

    let r = ws(
        root,
        &["checks", "assign", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    expect_ok(&r, "checks assign 2");
    let r = ws(
        root,
        &[
            "checks",
            "submit",
            "--id",
            "A001",
            "--outcome",
            "pass",
            "--note",
            "Reproduced; counterexample nearby not required for this trial stub",
            "--as",
            "claude-01",
            "--json",
        ],
    );
    expect_ok(&r, "check pass");
    assert_eq!(r.json["data"]["check"]["outcome"], "pass");

    // Pass 3: already-passed check → already_done=6; builder checking own work → refused=3.
    let r = ws(
        root,
        &[
            "checks",
            "submit",
            "--id",
            "A001",
            "--outcome",
            "pass",
            "--note",
            "again",
            "--as",
            "claude-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 6, "already passed check must exit already_done=6, got {} {}", r.status, r.raw);
    assert_eq!(r.json["code"], "already_done");
    let r = ws(
        root,
        &[
            "checks",
            "submit",
            "--id",
            "A001",
            "--outcome",
            "pass",
            "--note",
            "builder cheat",
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "builder self-check must exit refused=3, got {} {}", r.status, r.raw);
    assert_eq!(r.json["code"], "refused");

    // --- Store survives "restart": reopen via projects status + handoff ---
    let r = ws(root, &["projects", "status", "--json"]);
    expect_ok(&r, "projects status after work");
    assert_eq!(r.json["data"]["workers"], 2);

    let r = ws(root, &["gate", "verify", "--json"]);
    expect_ok(&r, "gate verify");

    let r = ws(root, &["handoff", "export", "--json"]);
    expect_ok(&r, "handoff export");
    let packs = r.json["data"]["packs"].as_array().unwrap();
    assert_eq!(packs.len(), 1);
    assert_eq!(packs[0]["state"], "Checked");
    assert!(
        r.json["data"]["next_actions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["pack_id"] == "A001"),
        "fresh Prime must see next action for A001"
    );

    let r = ws(root, &["events", "list", "--since", "0", "--json"]);
    expect_ok(&r, "events list");
    assert!(r.json["data"]["events"].as_array().unwrap().len() >= 10);

    // --- Director t1007u: views rebuild from the gate log ---
    let gate = root.join(".ws/gate");
    let pack_before = fs::read_to_string(gate.join("packs/A001.json")).unwrap();
    let mut worker_before = vec![];
    for id in ["grok-01", "claude-01"] {
        worker_before.push((
            id.to_string(),
            fs::read_to_string(gate.join(format!("workers/{id}.json"))).unwrap(),
        ));
    }
    let meta_before: Value =
        serde_json::from_str(&fs::read_to_string(gate.join("meta.json")).unwrap()).unwrap();
    let events_before = fs::read_to_string(gate.join("events.jsonl")).unwrap();

    // Delete rebuildable views only; keep the official log.
    let _ = fs::remove_dir_all(gate.join("packs"));
    let _ = fs::remove_dir_all(gate.join("workers"));
    let _ = fs::remove_file(gate.join("meta.json"));
    assert!(gate.join("events.jsonl").is_file(), "events.jsonl must survive");
    assert_eq!(
        fs::read_to_string(gate.join("events.jsonl")).unwrap(),
        events_before,
        "events.jsonl must be unchanged by view delete"
    );

    let r = ws(root, &["gate", "rebuild", "--json"]);
    expect_ok(&r, "gate rebuild");
    assert_eq!(r.json["data"]["rebuilt"], true);
    assert_eq!(r.json["data"]["packs"], 1);
    assert_eq!(r.json["data"]["workers"], 2);

    let pack_after = fs::read_to_string(gate.join("packs/A001.json")).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&pack_before).unwrap(),
        serde_json::from_str::<Value>(&pack_after).unwrap(),
        "pack view must match after rebuild from log"
    );
    for (id, before) in &worker_before {
        let after = fs::read_to_string(gate.join(format!("workers/{id}.json"))).unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(before).unwrap(),
            serde_json::from_str::<Value>(&after).unwrap(),
            "worker {id} view must match after rebuild"
        );
    }
    let meta_after: Value =
        serde_json::from_str(&fs::read_to_string(gate.join("meta.json")).unwrap()).unwrap();
    assert_eq!(meta_before["next_event"], meta_after["next_event"]);
    assert_eq!(meta_before["next_qid"], meta_after["next_qid"]);
    assert_eq!(meta_before["project_name"], meta_after["project_name"]);

    let r = ws(root, &["gate", "verify", "--json"]);
    expect_ok(&r, "gate verify after rebuild");
    assert_eq!(r.json["data"]["views_match_log"], true);

    // Handoff still sees Checked after rebuild-only recovery.
    let r = ws(root, &["handoff", "export", "--json"]);
    expect_ok(&r, "handoff after rebuild");
    assert_eq!(r.json["data"]["packs"][0]["state"], "Checked");

    // --- Pass 5: predecessor + supersede ---
    let r = ws(
        root,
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
            "Follow-on: document prism adjacency rule.",
            "--reason",
            "Successor to A001 after check.",
            "--items",
            "w01:write adjacency note",
            "--predecessor",
            "A001",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "create successor with predecessor");
    assert_eq!(r.json["data"]["pack"]["predecessor"], "A001");
    let r = ws(
        root,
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
    expect_ok(&r, "supersede A001");
    assert_eq!(r.json["data"]["pack"]["state"], "Superseded");
    assert_eq!(r.json["data"]["pack"]["superseded_by"], "A002");
    assert_eq!(r.json["data"]["pack"]["superseded"], true);
    // Pull of superseded pack is refused.
    let r = ws(
        root,
        &["packs", "pull", "--id", "A001", "--as", "grok-01", "--json"],
    );
    assert_eq!(r.status, 3, "pull superseded must refuse, got {} {}", r.status, r.raw);
    // Idempotent supersede → already_done=6.
    let r = ws(
        root,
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
    assert_eq!(r.status, 6, "re-supersede must be already_done=6, got {} {}", r.status, r.raw);
    // Rebuild still restores superseded + successor predecessor.
    let r = ws(root, &["gate", "rebuild", "--json"]);
    expect_ok(&r, "rebuild after supersede");
    let a1: Value = serde_json::from_str(
        &fs::read_to_string(root.join(".ws/gate/packs/A001.json")).unwrap(),
    )
    .unwrap();
    let a2: Value = serde_json::from_str(
        &fs::read_to_string(root.join(".ws/gate/packs/A002.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(a1["state"], "Superseded");
    assert_eq!(a1["superseded_by"], "A002");
    assert_eq!(a2["predecessor"], "A001");

    // --- Pass 6: knowledge records link (Codex §8) ---
    // Compact record with the nine fields; links pack + core designs; rebuildable.
    let r = ws(
        root,
        &[
            "knowledge",
            "create",
            "--id",
            "K001",
            "--question",
            "How do adjacent prisms share an edge without doubling volume?",
            "--hypothesis",
            "Shared edge is counted once in the adjacency table.",
            "--experiment",
            "Pack A001 built a fixture of two unit prisms.",
            "--finding",
            "Shared edge appears once; volume sum is 2.",
            "--counterexample",
            "none",
            "--evidence",
            "checks pass on A001; fixture under tests/fixtures/",
            "--limitations",
            "Only axis-aligned prisms tried.",
            "--reusable",
            "Adjacency helper can pin core design WS-D6.",
            "--remaining",
            "Non-axis-aligned shared faces?",
            "--pack",
            "A001",
            "--core-designs",
            "docs/design/cores/WS-D6.md,docs/design/cores/M07.md",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "knowledge create K001");
    let rec = &r.json["data"]["record"];
    for key in [
        "question",
        "hypothesis",
        "experiment",
        "finding",
        "counterexample",
        "evidence",
        "limitations",
        "reusable_engineering",
        "remaining_questions",
    ] {
        assert!(
            rec.get(key).and_then(|v| v.as_str()).map(|s| !s.is_empty()) == Some(true),
            "knowledge record missing non-empty {key}: {rec}"
        );
    }
    assert_eq!(rec["pack_id"], "A001");
    let designs = rec["core_designs"].as_array().expect("core_designs array");
    assert_eq!(designs.len(), 2, "{designs:?}");
    assert!(designs.iter().any(|d| d == "docs/design/cores/WS-D6.md"));
    assert!(designs.iter().any(|d| d == "docs/design/cores/M07.md"));

    let r = ws(root, &["knowledge", "inspect", "--id", "K001", "--json"]);
    expect_ok(&r, "knowledge inspect");
    assert_eq!(r.json["data"]["record"]["id"], "K001");

    let r = ws(root, &["knowledge", "list", "--json"]);
    expect_ok(&r, "knowledge list");
    let listed = r.json["data"]["records"].as_array().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0]["id"], "K001");

    let r = ws(root, &["knowledge", "list", "--pack", "A001", "--json"]);
    expect_ok(&r, "knowledge list by pack");
    assert_eq!(r.json["data"]["records"].as_array().unwrap().len(), 1);

    let r = ws(
        root,
        &[
            "knowledge",
            "list",
            "--core-design",
            "docs/design/cores/WS-D6.md",
            "--json",
        ],
    );
    expect_ok(&r, "knowledge list by core design");
    assert_eq!(r.json["data"]["records"].as_array().unwrap().len(), 1);

    // Pack view carries the reverse link (discoverable from assignment).
    let a1: Value = serde_json::from_str(
        &fs::read_to_string(root.join(".ws/gate/packs/A001.json")).unwrap(),
    )
    .unwrap();
    let kids = a1["knowledge_ids"].as_array().expect("knowledge_ids on pack");
    assert!(kids.iter().any(|k| k == "K001"), "pack must link K001: {a1}");

    // Idempotent create → already_done=6.
    let r = ws(
        root,
        &[
            "knowledge",
            "create",
            "--id",
            "K001",
            "--question",
            "x",
            "--hypothesis",
            "y",
            "--experiment",
            "z",
            "--finding",
            "w",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(
        r.status, 6,
        "re-create knowledge must be already_done=6, got {} {}",
        r.status, r.raw
    );

    // Link an additional core design (and refuse duplicate link).
    let r = ws(
        root,
        &[
            "knowledge",
            "link",
            "--id",
            "K001",
            "--core-design",
            "docs/design/cores/INDEX.md",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "knowledge link core design");
    let designs = r.json["data"]["record"]["core_designs"]
        .as_array()
        .unwrap();
    assert_eq!(designs.len(), 3, "{designs:?}");
    let r = ws(
        root,
        &[
            "knowledge",
            "link",
            "--id",
            "K001",
            "--core-design",
            "docs/design/cores/INDEX.md",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(
        r.status, 6,
        "duplicate core-design link must be already_done=6, got {} {}",
        r.status, r.raw
    );

    // Views rebuild: wipe knowledge (+ packs/workers) and restore from log.
    let k_before = fs::read_to_string(root.join(".ws/gate/knowledge/K001.json")).unwrap();
    let a1_before = fs::read_to_string(root.join(".ws/gate/packs/A001.json")).unwrap();
    let _ = fs::remove_dir_all(root.join(".ws/gate/knowledge"));
    let _ = fs::remove_dir_all(root.join(".ws/gate/packs"));
    let _ = fs::remove_dir_all(root.join(".ws/gate/workers"));
    let _ = fs::remove_file(root.join(".ws/gate/meta.json"));
    let r = ws(root, &["gate", "rebuild", "--json"]);
    expect_ok(&r, "rebuild after knowledge");
    assert_eq!(r.json["data"]["knowledge"], 1);
    let k_after = fs::read_to_string(root.join(".ws/gate/knowledge/K001.json")).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&k_before).unwrap(),
        serde_json::from_str::<Value>(&k_after).unwrap(),
        "knowledge view must match after rebuild"
    );
    let a1_after = fs::read_to_string(root.join(".ws/gate/packs/A001.json")).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&a1_before).unwrap(),
        serde_json::from_str::<Value>(&a1_after).unwrap(),
        "pack knowledge_ids must survive rebuild"
    );

    let r = ws(root, &["handoff", "export", "--json"]);
    expect_ok(&r, "handoff includes knowledge");
    let kn = r.json["data"]["knowledge"].as_array().unwrap();
    assert_eq!(kn.len(), 1);
    assert_eq!(kn[0]["id"], "K001");

    // --- Pass 7: Director pause project + §10 oversight/cost hooks ---
    // Non-director cannot pause.
    let r = ws(
        root,
        &[
            "projects",
            "pause",
            "--why",
            "not the director",
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(
        r.status, 3,
        "non-director pause must refuse=3, got {} {}",
        r.status, r.raw
    );

    let r = ws(
        root,
        &[
            "projects",
            "pause",
            "--why",
            "Director holds outcomes; freeze new work (t-pass7)",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "Director project pause");
    assert_eq!(r.json["data"]["project"]["paused"], true);
    assert!(
        r.json["data"]["project"]["pause_why"]
            .as_str()
            .unwrap_or("")
            .contains("freeze new work"),
        "{}",
        r.json
    );

    // Idempotent pause → already_done=6.
    let r = ws(
        root,
        &[
            "projects",
            "pause",
            "--why",
            "again",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(
        r.status, 6,
        "re-pause must be already_done=6, got {} {}",
        r.status, r.raw
    );

    // New assigns / claims / passes refused with exit 3.
    let r = ws(
        root,
        &[
            "packs",
            "create",
            "--id",
            "A003",
            "--builder",
            "grok-01",
            "--checker",
            "claude-01",
            "--objective",
            "should refuse while paused",
            "--items",
            "w01:x",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "create while paused → 3: {}", r.raw);
    assert!(
        r.raw.to_ascii_lowercase().contains("paused"),
        "create refuse should name pause: {}",
        r.raw
    );

    let r = ws(
        root,
        &["packs", "issue", "--id", "A002", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 3, "issue (assign) while paused → 3: {}", r.raw);

    let r = ws(
        root,
        &["packs", "pull", "--id", "A002", "--as", "grok-01", "--json"],
    );
    assert_eq!(r.status, 3, "pull (claim) while paused → 3: {}", r.raw);

    // A001 is superseded/Checked — return submit on a live pack: use A002 after we would need
    // it claimed; while paused even returns on an open pack refuse.
    // Create a Returned pack before pause already exists as A001 Checked/Superseded.
    // Issue A002 was refused; pull refused. returns submit on A002 (Draft) still refused.
    let r = ws(
        root,
        &[
            "returns",
            "submit",
            "--id",
            "A002",
            "--disposition",
            "Did",
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "return (pass) while paused → 3: {}", r.raw);

    let r = ws(
        root,
        &["checks", "assign", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 3, "checks assign while paused → 3: {}", r.raw);

    // Resume requires --why; empty why invalid.
    let r = ws(
        root,
        &["projects", "resume", "--why", "", "--as", "codex-prime", "--json"],
    );
    assert_eq!(
        r.status, 4,
        "resume without why must be invalid=4, got {} {}",
        r.status, r.raw
    );

    let r = ws(
        root,
        &[
            "projects",
            "resume",
            "--why",
            "Director resumes: continue Stage 0.5 (t-pass7)",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "Director project resume");
    assert_eq!(r.json["data"]["project"]["paused"], false);
    assert!(
        r.json["data"]["project"]["last_resume_why"]
            .as_str()
            .unwrap_or("")
            .contains("continue Stage 0.5"),
        "{}",
        r.json
    );

    // Idempotent resume when not paused → 6.
    let r = ws(
        root,
        &[
            "projects",
            "resume",
            "--why",
            "already open",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(
        r.status, 6,
        "resume when not paused → already_done=6, got {} {}",
        r.status, r.raw
    );

    // After resume, new assign works.
    let r = ws(
        root,
        &[
            "packs",
            "create",
            "--id",
            "A003",
            "--builder",
            "grok-01",
            "--checker",
            "claude-01",
            "--objective",
            "Post-pause assign",
            "--items",
            "w01:note",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "create after resume");

    // §10 / Pass 17: set limits (Director); max_workers caps *running* workers
    // (registration itself is allowed; launch enforces the concurrent ceiling).
    let r = ws(
        root,
        &[
            "projects",
            "set-limits",
            "--max-workers",
            "2",
            "--max-failed-attempts",
            "3",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "set-limits");
    assert_eq!(r.json["data"]["project"]["limits"]["max_workers"], 2);
    assert_eq!(r.json["data"]["project"]["limits"]["max_failed_attempts"], 3);

    let r = ws(
        root,
        &[
            "workers",
            "register",
            "--id",
            "extra-01",
            "--model",
            "x",
            "--provider",
            "cli",
            "--capabilities",
            "builder",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(
        r.status, 0,
        "register over prior registered-count ceiling must be allowed (10.11=running), got {} {}",
        r.status, r.raw
    );

    // §10: cost/oversight inspect surface.
    let r = ws(root, &["projects", "cost", "--json"]);
    expect_ok(&r, "projects cost");
    assert!(r.json["data"]["cost"]["workers"].as_u64().unwrap() >= 2);
    assert!(r.json["data"]["cost"]["events"].as_u64().unwrap() >= 10);
    assert_eq!(r.json["data"]["cost"]["limits"]["max_workers"], 2);

    let r = ws(root, &["projects", "status", "--json"]);
    expect_ok(&r, "projects status shows pause hooks");
    assert_eq!(r.json["data"]["paused"], false);
    assert_eq!(r.json["data"]["limits"]["max_workers"], 2);

    // Change priority on a pack (Director oversight).
    let r = ws(
        root,
        &[
            "packs",
            "set-priority",
            "--id",
            "A003",
            "--priority",
            "high",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "set-priority");
    assert_eq!(r.json["data"]["pack"]["priority"], "high");

    // Pause again and prove rebuild restores project pause from the log.
    let r = ws(
        root,
        &[
            "projects",
            "pause",
            "--why",
            "rebuild check",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "pause before rebuild");
    let proj_before =
        fs::read_to_string(root.join(".ws/gate/project.json")).unwrap();
    let _ = fs::remove_file(root.join(".ws/gate/project.json"));
    let _ = fs::remove_dir_all(root.join(".ws/gate/packs"));
    let _ = fs::remove_dir_all(root.join(".ws/gate/workers"));
    let _ = fs::remove_dir_all(root.join(".ws/gate/knowledge"));
    let _ = fs::remove_file(root.join(".ws/gate/meta.json"));
    let r = ws(root, &["gate", "rebuild", "--json"]);
    expect_ok(&r, "rebuild after project pause");
    let proj_after = fs::read_to_string(root.join(".ws/gate/project.json")).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&proj_before).unwrap(),
        serde_json::from_str::<Value>(&proj_after).unwrap(),
        "project view must rebuild from log"
    );
    assert_eq!(
        serde_json::from_str::<Value>(&proj_after).unwrap()["paused"],
        true
    );

    let r = ws(root, &["handoff", "export", "--json"]);
    expect_ok(&r, "handoff includes project pause");
    assert_eq!(r.json["data"]["project"]["paused"], true);

    // --- Pass 8 close-out: layout survives rebuild; path guards; ensure-layout ---
    let w_before = fs::read_to_string(root.join(".ws/gate/workers/grok-01.json")).unwrap();
    let wj: Value = serde_json::from_str(&w_before).unwrap();
    assert!(
        wj["layout"]["dirs"].as_array().map(|a| a.len()).unwrap_or(0) >= 5,
        "worker view layout dirs: {wj}"
    );

    // Resume so cleanup / protected-path / path-guard checks can run (project was paused).
    let r = ws(
        root,
        &[
            "projects",
            "resume",
            "--why",
            "Pass 8 redo: protected paths, cleanup archive, provenance",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "resume for Pass 8 redo");

    // Cleanup archives (never deletes): workers/<id>/ → .ws/gate/archive/<id>/<ts>/
    let r = ws(
        root,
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
    expect_ok(&r, "workers cleanup archives");
    assert!(
        !root.join("workers/grok-01/START.md").is_file(),
        "cleanup must move the live tree aside"
    );
    let archive = r.json["data"]["archive_dir"].as_str().unwrap();
    assert!(
        Path::new(archive).join("START.md").is_file()
            || Path::new(archive).is_dir(),
        "archive must exist at {archive}"
    );
    assert!(
        archive.contains(".ws/gate/archive/grok-01/"),
        "archive under gate: {archive}"
    );
    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert!(
        events.contains("\"kind\":\"worker.cleanup\""),
        "cleanup must be logged: {events}"
    );

    // ensure-layout recreates a fresh tree after archive (failed experiments stay in archive).
    let r = ws(
        root,
        &["workers", "ensure-layout", "--id", "grok-01", "--json"],
    );
    expect_ok(&r, "workers ensure-layout after cleanup");
    assert!(root.join("workers/grok-01/START.md").is_file());
    for dir in ["assignment", "build", "tests", "evidence", "return"] {
        assert!(
            root.join("workers/grok-01").join(dir).is_dir(),
            "ensure-layout missing {dir}"
        );
    }
    let start_txt = fs::read_to_string(root.join("workers/grok-01/START.md")).unwrap();
    assert!(
        start_txt.contains("software-enforced")
            && start_txt.to_ascii_lowercase().contains("protected paths")
            && start_txt.contains(".ws/gate/archive/")
            && start_txt.to_ascii_lowercase().contains("never deletes")
            && !start_txt.contains("Do not silently change shared world rules"),
        "START.md must list protected-path/cleanup as software-enforced: {start_txt}"
    );

    // Software path guard: worker id cannot escape workers/.
    let r = ws(
        root,
        &[
            "workers",
            "register",
            "--id",
            "../evil",
            "--model",
            "x",
            "--provider",
            "cli",
            "--capabilities",
            "builder",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(
        r.status, 3,
        "path-escape worker id must refuse=3, got {} {}",
        r.status, r.raw
    );

    // Outside-tree return file is refused (software-enforced, not instruction).
    let outside = root.join("outside-RETURN.json");
    fs::write(&outside, r#"{"disposition":"Did"}"#).unwrap();
    let r = ws(
        root,
        &[
            "returns",
            "submit",
            "--id",
            "A003",
            "--disposition",
            "Did",
            "--file",
            outside.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(
        r.status, 3,
        "return --file outside worker tree must refuse=3, got {} {}",
        r.status, r.raw
    );
    assert!(
        r.raw.to_ascii_lowercase().contains("worker")
            || r.raw.to_ascii_lowercase().contains("layout")
            || r.raw.to_ascii_lowercase().contains("path"),
        "refuse should name worker/layout/path: {}",
        r.raw
    );

    // --- Protected paths: never silent (t1003u / §4) ---
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(root.join("docs/AXIOMS.md"), "axioms-v1\n").unwrap();
    fs::create_dir_all(root.join("tests/fixtures")).unwrap();
    fs::write(root.join("tests/fixtures/accept.txt"), "fixture-v1\n").unwrap();
    let r = ws(
        root,
        &[
            "projects",
            "set-protected-paths",
            "--paths",
            "docs/AXIOMS.md,tests/fixtures/accept.txt",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "set-protected-paths");
    assert_eq!(
        r.json["data"]["project"]["protected_paths"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    // Pack whose grant does NOT cover docs/ → silent change refused.
    let r = ws(
        root,
        &[
            "packs",
            "create",
            "--id",
            "A010",
            "--builder",
            "grok-01",
            "--checker",
            "claude-01",
            "--objective",
            "Touch only src",
            "--items",
            "w01:edit src",
            "--file-permissions",
            "src/",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "create A010");
    let r = ws(
        root,
        &["packs", "issue", "--id", "A010", "--as", "codex-prime", "--json"],
    );
    expect_ok(&r, "issue A010 snapshots protected hashes");
    let baseline = r.json["data"]["pack"]["protected_baseline"]
        .as_object()
        .expect("protected_baseline on issue");
    assert!(baseline.contains_key("docs/AXIOMS.md"), "{baseline:?}");
    let r = ws(
        root,
        &["packs", "pull", "--id", "A010", "--as", "grok-01", "--json"],
    );
    expect_ok(&r, "pull A010");
    fs::write(root.join("docs/AXIOMS.md"), "axioms-v2-silently\n").unwrap();
    let ret_path = root.join("workers/grok-01/assignment/A010/RETURN.json");
    let mut ret: Value =
        serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    ret["disposition"] = Value::String("Did".into());
    ret["items"]["w01"]["done"] = Value::Bool(true);
    fill_did_git(&mut ret, &git_start, &git_end, &git_files);
    fs::write(&ret_path, serde_json::to_string_pretty(&ret).unwrap()).unwrap();
    let r = ws(
        root,
        &[
            "returns",
            "submit",
            "--id",
            "A010",
            "--disposition",
            "Did",
            "--file",
            ret_path.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(
        r.status, 3,
        "ungranted protected change must refuse=3, got {} {}",
        r.status, r.raw
    );
    assert!(
        r.raw.contains("docs/AXIOMS.md") || r.json["error"].as_str().unwrap_or("").contains("docs/AXIOMS.md"),
        "refuse must name protected path: {}",
        r.raw
    );
    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert!(
        events.contains("\"kind\":\"return.protected_refuse\""),
        "protected refuse must be logged: {events}"
    );

    // Pack whose grant covers docs/ → accept and log protected-change (never silent).
    fs::write(root.join("docs/AXIOMS.md"), "axioms-v1\n").unwrap(); // restore baseline
    let r = ws(
        root,
        &[
            "packs",
            "create",
            "--id",
            "A011",
            "--builder",
            "grok-01",
            "--checker",
            "claude-01",
            "--objective",
            "May edit docs",
            "--items",
            "w01:update axioms",
            "--file-permissions",
            "docs/,src/",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "create A011");
    let r = ws(
        root,
        &["packs", "issue", "--id", "A011", "--as", "codex-prime", "--json"],
    );
    expect_ok(&r, "issue A011");
    let r = ws(
        root,
        &["packs", "pull", "--id", "A011", "--as", "grok-01", "--json"],
    );
    expect_ok(&r, "pull A011");
    fs::write(root.join("docs/AXIOMS.md"), "axioms-v2-granted\n").unwrap();
    let ret_path = root.join("workers/grok-01/assignment/A011/RETURN.json");
    let mut ret: Value =
        serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    ret["disposition"] = Value::String("Did".into());
    ret["items"]["w01"]["done"] = Value::Bool(true);
    fill_did_git(&mut ret, &git_start, &git_end, &git_files);
    fs::write(&ret_path, serde_json::to_string_pretty(&ret).unwrap()).unwrap();
    let r = ws(
        root,
        &[
            "returns",
            "submit",
            "--id",
            "A011",
            "--disposition",
            "Did",
            "--file",
            ret_path.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    expect_ok(&r, "return with granted protected change");
    let prot = r.json["data"]["return"]["protected_changes"]
        .as_array()
        .expect("protected_changes on return view");
    assert!(
        prot.iter().any(|c| c["path"] == "docs/AXIOMS.md"),
        "return view names protected change: {prot:?}"
    );
    assert!(
        r.json["data"]["return"]["content_hash"]
            .as_str()
            .map(|s| s.len() == 64)
            .unwrap_or(false),
        "return provenance content_hash: {}",
        r.json
    );
    assert_eq!(r.json["data"]["return"]["worker"], "grok-01");
    assert_eq!(r.json["data"]["return"]["pack_id"], "A011");
    assert!(
        r.json["data"]["return"]["event_seq"].as_u64().unwrap_or(0) >= 1,
        "return provenance event_seq: {}",
        r.json
    );
    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert!(
        events.contains("\"kind\":\"return.protected_change\""),
        "granted protected change must be logged: {events}"
    );
    assert!(
        events.contains("\"kind\":\"return.submit\"") && events.contains("\"content_hash\""),
        "return.submit must record content_hash provenance: {events}"
    );

    // Rebuild restores protected_paths on project view.
    let proj_before = fs::read_to_string(root.join(".ws/gate/project.json")).unwrap();
    let _ = fs::remove_file(root.join(".ws/gate/project.json"));
    let r = ws(root, &["gate", "rebuild", "--json"]);
    expect_ok(&r, "rebuild after protected paths");
    let proj_after = fs::read_to_string(root.join(".ws/gate/project.json")).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&proj_before).unwrap()["protected_paths"],
        serde_json::from_str::<Value>(&proj_after).unwrap()["protected_paths"],
        "protected_paths must rebuild from log"
    );

    // --- Pass 9: process launch / stop / resume (Codex §3) ---
    // Raise the Pass 7 max_workers=2 ceiling so shell-01 can register.
    let r = ws(
        root,
        &[
            "projects",
            "set-limits",
            "--max-workers",
            "3",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "raise max_workers for shell-01");

    fs::create_dir_all(root.join("bin")).unwrap();
    #[cfg(not(windows))]
    let script = {
        let p = root.join("bin/shell-worker.sh");
        fs::write(
            &p,
            "#!/bin/sh\n\
# Pass 9 acceptance worker: heartbeat until stopped.\n\
HB=\"${WS_WORKER_ROOT}/evidence/heartbeat\"\n\
mkdir -p \"$(dirname \"$HB\")\"\n\
while true; do\n\
  echo alive >> \"$HB\"\n\
  sleep 1\n\
done\n",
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
        let p = root.join("bin/shell-worker.cmd");
        fs::write(
            &p,
            "@echo off\r\n\
rem Pass 9 acceptance worker: heartbeat until stopped.\r\n\
set HB=%WS_WORKER_ROOT%\\evidence\\heartbeat\r\n\
if not exist \"%WS_WORKER_ROOT%\\evidence\" mkdir \"%WS_WORKER_ROOT%\\evidence\"\r\n\
:loop\r\n\
echo alive>>\"%HB%\"\r\n\
ping -n 2 127.0.0.1 >nul\r\n\
goto loop\r\n",
        )
        .unwrap();
        p
    };
    let script_s = script.to_str().unwrap();
    let r = ws(
        root,
        &[
            "workers",
            "register",
            "--id",
            "shell-01",
            "--model",
            "sh",
            "--provider",
            "cli",
            "--capabilities",
            "builder",
            "--executable",
            script_s,
            "--can-resume",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "register shell-01 with executable");
    assert_eq!(r.json["data"]["worker"]["executable"], script_s);
    assert_eq!(r.json["data"]["worker"]["can_resume"], true);

    // Director pause refuses launch (exit 3).
    let r = ws(
        root,
        &[
            "projects",
            "pause",
            "--why",
            "Pass 9: block launches while paused",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "pause before launch");
    let r = ws(
        root,
        &[
            "workers",
            "launch",
            "--id",
            "shell-01",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(
        r.status, 3,
        "launch while paused must refuse=3, got {} {}",
        r.status, r.raw
    );
    let r = ws(
        root,
        &[
            "projects",
            "resume",
            "--why",
            "Pass 9: continue process control",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "resume for launch");

    let r = ws(
        root,
        &[
            "workers",
            "launch",
            "--id",
            "shell-01",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "workers launch");
    let pid1 = r.json["data"]["pid"].as_u64().expect("pid on launch") as u32;
    assert!(pid1 > 1, "pid {pid1}");
    assert_eq!(r.json["data"]["worker"]["state"], "Running");
    assert_eq!(r.json["data"]["worker"]["pid"], pid1);

    // Idempotent launch while alive → already_done=6.
    let r = ws(
        root,
        &[
            "workers",
            "launch",
            "--id",
            "shell-01",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(
        r.status, 6,
        "re-launch while running must already_done=6, got {} {}",
        r.status, r.raw
    );

    // Heartbeat proves a real process (not state-only).
    let hb = root.join("workers/shell-01/evidence/heartbeat");
    let mut saw = false;
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(200));
        if hb.is_file() && fs::metadata(&hb).map(|m| m.len() > 0).unwrap_or(false) {
            saw = true;
            break;
        }
    }
    assert!(saw, "launched worker must write heartbeat under evidence/");

    // Survive ws restart: wipe views, rebuild from log; same pid, still Running, stop works.
    let _ = fs::remove_dir_all(root.join(".ws/gate/packs"));
    let _ = fs::remove_dir_all(root.join(".ws/gate/workers"));
    let _ = fs::remove_file(root.join(".ws/gate/project.json"));
    let _ = fs::remove_file(root.join(".ws/gate/meta.json"));
    let r = ws(root, &["gate", "rebuild", "--json"]);
    expect_ok(&r, "rebuild while process running");
    let r = ws(
        root,
        &["workers", "status", "--id", "shell-01", "--json"],
    );
    expect_ok(&r, "status after rebuild");
    assert_eq!(r.json["data"]["state"], "Running");
    assert_eq!(r.json["data"]["pid"], pid1);
    assert_eq!(
        r.json["data"]["process_alive"], true,
        "process must still be alive after ws restart: {}",
        r.json
    );

    let r = ws(
        root,
        &[
            "workers",
            "stop",
            "--id",
            "shell-01",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "workers stop after restart");
    assert_eq!(r.json["data"]["worker"]["state"], "Paused");
    assert_eq!(
        r.json["data"]["process_alive"], false,
        "stop must end the OS process: {}",
        r.json
    );

    // Idempotent stop → already_done=6.
    let r = ws(
        root,
        &[
            "workers",
            "stop",
            "--id",
            "shell-01",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(
        r.status, 6,
        "re-stop must already_done=6, got {} {}",
        r.status, r.raw
    );

    // Resume relaunches (can_resume); idempotent while alive.
    let r = ws(
        root,
        &[
            "workers",
            "resume",
            "--id",
            "shell-01",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "workers resume");
    let pid2 = r.json["data"]["pid"].as_u64().expect("pid on resume") as u32;
    assert!(pid2 > 1 && pid2 != pid1, "resume must spawn a new pid ({pid2} vs {pid1})");
    assert_eq!(r.json["data"]["worker"]["state"], "Running");

    let r = ws(
        root,
        &[
            "workers",
            "resume",
            "--id",
            "shell-01",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(
        r.status, 6,
        "re-resume while running must already_done=6, got {} {}",
        r.status, r.raw
    );

    // Resume refused while Director-paused.
    let r = ws(
        root,
        &[
            "workers",
            "stop",
            "--id",
            "shell-01",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "stop before pause-resume check");
    let r = ws(
        root,
        &[
            "projects",
            "pause",
            "--why",
            "Pass 9: block resume while paused",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "pause before resume");
    let r = ws(
        root,
        &[
            "workers",
            "resume",
            "--id",
            "shell-01",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(
        r.status, 3,
        "resume while paused must refuse=3, got {} {}",
        r.status, r.raw
    );
    let r = ws(
        root,
        &[
            "projects",
            "resume",
            "--why",
            "Pass 9: done",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    expect_ok(&r, "final project resume");

    // Process events are in the log (WS-D6).
    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert!(
        events.contains("\"kind\":\"worker.launch\"")
            && events.contains("\"kind\":\"worker.stop\"")
            && events.contains("\"kind\":\"worker.resume\""),
        "process lifecycle must be logged: {events}"
    );

    // Rebuild restores pid/state from log after stop (Paused, last pid).
    let w_before = fs::read_to_string(root.join(".ws/gate/workers/shell-01.json")).unwrap();
    let _ = fs::remove_file(root.join(".ws/gate/workers/shell-01.json"));
    let r = ws(root, &["gate", "rebuild", "--json"]);
    expect_ok(&r, "rebuild process view");
    let w_after = fs::read_to_string(root.join(".ws/gate/workers/shell-01.json")).unwrap();
    let wb: Value = serde_json::from_str(&w_before).unwrap();
    let wa: Value = serde_json::from_str(&w_after).unwrap();
    assert_eq!(wb["state"], wa["state"], "state rebuilds from log");
    assert_eq!(wb["pid"], wa["pid"], "pid rebuilds from log");
    assert_eq!(wb["executable"], wa["executable"]);
}

#[test]
fn stage05_gate_acceptance_twice_clean() {
    // Pass twice in a row from clean folders (Director stop rule for Pass 2).
    for i in 1..=2 {
        let root = scratch();
        trial_once(&root);
        // Prove persistence file still readable after process end.
        assert!(
            root.join(".ws/gate/events.jsonl").is_file(),
            "run {i}: events missing"
        );
        let _ = fs::remove_dir_all(&root);
    }
}

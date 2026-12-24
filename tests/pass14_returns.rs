//! Pass 14: returns integrity — refuse empty Did, git-check commits/files,
//! JSON-only (.txt → 4), performance field, collected evidence/process output.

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
        "ws-p14-{}-{}-{}",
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

/// Seed a tiny git history: empty start commit, then one file commit.
fn seed_git(root: &Path) -> (String, String, Vec<String>) {
    git(root, &["init"]);
    git(root, &["config", "user.email", "p14@test"]);
    git(root, &["config", "user.name", "p14"]);
    // Allow empty initial commit on newer git.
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
            "p14-ret",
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

fn issued(root: &Path, id: &str) {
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
            "pass 14",
            "--reason",
            "returns integrity",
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

fn write_return(root: &Path, pack: &str, name: &str, body: &Value) -> PathBuf {
    let p = root
        .join("workers/grok-01/assignment")
        .join(pack)
        .join(name);
    fs::write(&p, serde_json::to_string_pretty(body).unwrap()).unwrap();
    p
}

#[test]
fn did_with_every_item_done_false_is_refused_3() {
    let root = scratch();
    book(&root);
    let (_s, _e, _f) = seed_git(&root);
    issued(&root, "A001");
    let ret_path = root.join("workers/grok-01/assignment/A001/RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    body["disposition"] = json!("Did");
    // items stay done:false
    let path = write_return(&root, "A001", "empty-did.json", &body);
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
    assert_eq!(r.status, 3, "empty Did must refuse=3: {}", r.raw);
    assert!(
        r.json["error"]
            .as_str()
            .unwrap_or("")
            .contains("done:false"),
        "{}",
        r.json
    );
}

#[test]
fn txt_return_file_is_invalid_4() {
    let root = scratch();
    book(&root);
    issued(&root, "A001");
    let txt = root.join("workers/grok-01/assignment/A001/RETURN.txt");
    assert!(txt.is_file(), "pull writes RETURN.txt");
    let r = ws(
        &root,
        &[
            "returns",
            "submit",
            "--id",
            "A001",
            "--disposition",
            "Blocked",
            "--file",
            txt.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 4, ".txt must be invalid=4: {}", r.raw);
    assert_eq!(r.json["code"], "invalid", "{}", r.json);
}

#[test]
fn did_git_checks_commits_and_files_changed() {
    let root = scratch();
    book(&root);
    let (start, end, files) = seed_git(&root);
    issued(&root, "A001");
    let ret_path = root.join("workers/grok-01/assignment/A001/RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    body["disposition"] = json!("Did");
    body["items"]["w01"]["done"] = json!(true);
    body["starting_commit"] = json!(start);
    body["returning_commit"] = json!(end);
    body["files_changed"] = json!(["wrong.rs"]); // mismatch
    body["performance"] = json!({ "measurements": [], "notes": "" });
    body["explanation"] = json!("pass narrative explanation");
    body["why_approach"] = json!("smallest correct approach");
    let bad = write_return(&root, "A001", "bad-files.json", &body);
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
            bad.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "files_changed mismatch → 3: {}", r.raw);

    body["files_changed"] = json!(files);
    let good = write_return(&root, "A001", "good.json", &body);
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
            good.to_str().unwrap(),
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "git-checked Did: {}", r.raw);
    assert_eq!(r.json["data"]["return"]["git_check"]["ok"], true, "{}", r.json);
    assert!(
        r.json["data"]["return"]["body"]
            .get("performance")
            .is_some(),
        "performance field present: {}",
        r.json
    );
}

#[test]
fn did_missing_performance_is_invalid_4() {
    let root = scratch();
    book(&root);
    let (start, end, files) = seed_git(&root);
    issued(&root, "A001");
    let ret_path = root.join("workers/grok-01/assignment/A001/RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    body["disposition"] = json!("Did");
    body["items"]["w01"]["done"] = json!(true);
    body["starting_commit"] = json!(start);
    body["returning_commit"] = json!(end);
    body["files_changed"] = json!(files);
    body.as_object_mut().unwrap().remove("performance");
    let path = write_return(&root, "A001", "no-perf.json", &body);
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
    assert_eq!(r.status, 4, "missing performance → 4: {}", r.raw);
}

#[test]
fn submit_collects_evidence_and_process_output() {
    let root = scratch();
    book(&root);
    let (start, end, files) = seed_git(&root);
    issued(&root, "A001");
    let pack: Value = serde_json::from_str(
        &fs::read_to_string(root.join(".ws/gate/packs/A001.json")).unwrap(),
    )
    .unwrap();
    let rev = pack["revision"].as_u64().unwrap_or(1);
    let hash = pack["pack_hash"].as_str().unwrap_or("0");
    let short = &hash[..hash.len().min(8)];
    let ev_dir = root
        .join("workers/grok-01/evidence/A001")
        .join(format!("r{rev}-{short}"));
    fs::create_dir_all(&ev_dir).unwrap();
    fs::write(ev_dir.join("note.txt"), "saw it\n").unwrap();
    fs::write(
        root.join("workers/grok-01/process.stdout"),
        "hello from process\n",
    )
    .unwrap();
    let ret_path = root.join("workers/grok-01/assignment/A001/RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    body["disposition"] = json!("Did");
    body["items"]["w01"]["done"] = json!(true);
    body["starting_commit"] = json!(start);
    body["returning_commit"] = json!(end);
    body["files_changed"] = json!(files);
    body["performance"] = json!({ "measurements": ["t=1s"], "notes": "ok" });
    body["explanation"] = json!("pass narrative explanation");
    body["why_approach"] = json!("smallest correct approach");
    let path = write_return(&root, "A001", "with-ev.json", &body);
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
    assert_eq!(r.status, 0, "{}", r.raw);
    let ce = &r.json["data"]["return"]["collected_evidence"];
    assert!(
        ce["evidence_files"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f.as_str().unwrap_or("").contains("note.txt")),
        "{ce}"
    );
    assert!(
        ce["process_stdout_bytes"].as_u64().unwrap_or(0) > 0,
        "{ce}"
    );
    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert!(
        events.contains("collected_evidence") && events.contains("note.txt"),
        "{events}"
    );
}

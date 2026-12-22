//! Pass 20: Director-authorized defect fixes (11:00 AM CST Dec 16).
//! DEFECT 1: concurrent peer activity must not false-refuse returns.
//! DEFECT 2: repeat packs pull must not wipe a filled RETURN.json.
//! Existing Pass 16 isolation asserts stay unweakened (see pass16_isolation.rs).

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
        "ws-p20-{tag}-{}-{}-{}",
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
    git(root, &["config", "user.email", "p20@test"]);
    git(root, &["config", "user.name", "p20"]);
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

fn book_two_builders(root: &Path) {
    let r = ws(
        root,
        &[
            "init",
            "--project-name",
            "p20-defects",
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
    for (id, caps) in [
        ("builder-a", "builder"),
        ("builder-b", "builder"),
        ("claude-01", "checker"),
    ] {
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

fn create_issue_pull(root: &Path, id: &str, builder: &str) {
    let r = ws(
        root,
        &[
            "packs",
            "create",
            "--id",
            id,
            "--builder",
            builder,
            "--checker",
            "claude-01",
            "--objective",
            "pass 20 concurrent",
            "--reason",
            "defect fix",
            "--items",
            "w01:do it",
            "--file-permissions",
            "src/",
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
    let r = ws(
        root,
        &["packs", "pull", "--id", id, "--as", builder, "--json"],
    );
    assert_eq!(r.status, 0, "pull {id}: {}", r.raw);
}

fn write_evidence(root: &Path, builder: &str, pack: &str, name: &str) {
    // Legitimate concurrent work stays under evidence/<pack>/<scope>/ (W2).
    // Pass 20b: writes into a peer's build/ are cross-worker refusals even when
    // that peer is mid-assignment — do not use build/ here.
    let p: Value = serde_json::from_str(
        &fs::read_to_string(root.join(format!(".ws/gate/packs/{pack}.json"))).unwrap(),
    )
    .unwrap();
    let rev = p["revision"].as_u64().unwrap_or(1);
    let hash = p["pack_hash"].as_str().unwrap_or("0");
    let short = &hash[..hash.len().min(8)];
    let dir = root
        .join("workers")
        .join(builder)
        .join("evidence")
        .join(pack)
        .join(format!("r{rev}-{short}"));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(name), format!("evidence from {builder}\n")).unwrap();
}

fn submit_did(root: &Path, id: &str, builder: &str, start: &str, end: &str, files: &[String]) -> Run {
    let ret_path = root
        .join("workers")
        .join(builder)
        .join("assignment")
        .join(id)
        .join("RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    body["disposition"] = json!("Did");
    body["items"]["w01"]["done"] = json!(true);
    body["starting_commit"] = json!(start);
    body["returning_commit"] = json!(end);
    body["files_changed"] = json!(files);
    body["performance"] = json!({ "measurements": [], "notes": "" });
    body["explanation"] = json!("pass 20 narrative");
    body["why_approach"] = json!("smallest correct approach");
    let out = root
        .join("workers")
        .join(builder)
        .join("assignment")
        .join(id)
        .join("RETURN-did.json");
    fs::write(&out, serde_json::to_string_pretty(&body).unwrap()).unwrap();
    ws(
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
            builder,
            "--json",
        ],
    )
}

fn concurrent_both_submit(order_a_first: bool) {
    let tag = if order_a_first { "a-then-b" } else { "b-then-a" };
    let root = scratch(tag);
    book_two_builders(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull(&root, "A001", "builder-a");
    create_issue_pull(&root, "B001", "builder-b");
    // Concurrent evidence in each worker's own tree (peer activity after the other's pull).
    write_evidence(&root, "builder-a", "A001", "a.log");
    write_evidence(&root, "builder-b", "B001", "b.log");

    let (first_id, first_w, second_id, second_w) = if order_a_first {
        ("A001", "builder-a", "B001", "builder-b")
    } else {
        ("B001", "builder-b", "A001", "builder-a")
    };
    let r1 = submit_did(&root, first_id, first_w, &start, &end, &files);
    assert_eq!(
        r1.status, 0,
        "first submit ({first_w}) must succeed despite peer activity: {}",
        r1.raw
    );
    let r2 = submit_did(&root, second_id, second_w, &start, &end, &files);
    assert_eq!(
        r2.status, 0,
        "second submit ({second_w}) must succeed: {}",
        r2.raw
    );
}

#[test]
fn concurrent_workers_both_submit_a_then_b() {
    concurrent_both_submit(true);
}

#[test]
fn concurrent_workers_both_submit_b_then_a() {
    concurrent_both_submit(false);
}

#[test]
fn unauthorized_write_a_into_b_still_refused() {
    let root = scratch("a-into-b");
    book_two_builders(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull(&root, "A001", "builder-a");
    // Idle peer builder-b: no events as actor after A's pull.
    fs::create_dir_all(root.join("workers/builder-b/build")).unwrap();
    fs::write(
        root.join("workers/builder-b/build/stolen.rs"),
        "fn stolen() {}\n",
    )
    .unwrap();
    let r = submit_did(&root, "A001", "builder-a", &start, &end, &files);
    assert_eq!(r.status, 3, "A→B write must refuse=3: {}", r.raw);
    let err = format!("{}{}", r.json["error"], r.raw).to_ascii_lowercase();
    assert!(
        err.contains("builder-b") || err.contains("cross-worker"),
        "must name peer: {err}"
    );
}

#[test]
fn unauthorized_write_b_into_a_still_refused() {
    let root = scratch("b-into-a");
    book_two_builders(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull(&root, "B001", "builder-b");
    fs::create_dir_all(root.join("workers/builder-a/build")).unwrap();
    fs::write(
        root.join("workers/builder-a/build/stolen.rs"),
        "fn stolen() {}\n",
    )
    .unwrap();
    let r = submit_did(&root, "B001", "builder-b", &start, &end, &files);
    assert_eq!(r.status, 3, "B→A write must refuse=3: {}", r.raw);
    let err = format!("{}{}", r.json["error"], r.raw).to_ascii_lowercase();
    assert!(
        err.contains("builder-a") || err.contains("cross-worker"),
        "must name peer: {err}"
    );
}

#[test]
fn repeat_pull_preserves_filled_return_byte_identical() {
    let root = scratch("pull-preserve");
    book_two_builders(&root);
    create_issue_pull(&root, "A001", "builder-a");
    let ret_path = root.join("workers/builder-a/assignment/A001/RETURN.json");
    assert!(ret_path.is_file(), "first pull must write template");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    body["disposition"] = json!("Did");
    body["items"]["w01"]["done"] = json!(true);
    body["explanation"] = json!("filled by builder before second pull");
    body["why_approach"] = json!("keep my work");
    let filled = serde_json::to_string_pretty(&body).unwrap();
    fs::write(&ret_path, &filled).unwrap();
    let before = fs::read(&ret_path).unwrap();

    let r = ws(
        &root,
        &["packs", "pull", "--id", "A001", "--as", "builder-a", "--json"],
    );
    assert_eq!(r.status, 0, "repeat pull ok: {}", r.raw);
    assert_eq!(
        r.json["data"]["return_preserved"],
        true,
        "must report preserved: {}",
        r.json
    );
    let after = fs::read(&ret_path).unwrap();
    assert_eq!(
        before, after,
        "filled RETURN.json must be byte-identical after repeat pull"
    );
}

#[test]
fn repeat_pull_after_reissue_writes_fresh_return_template() {
    let root = scratch("pull-reissue");
    book_two_builders(&root);
    create_issue_pull(&root, "A001", "builder-a");
    let ret_path = root.join("workers/builder-a/assignment/A001/RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    let old_hash = body["pack_hash"].as_str().unwrap().to_string();
    body["disposition"] = json!("Did");
    body["explanation"] = json!("stale after re-issue");
    fs::write(&ret_path, serde_json::to_string_pretty(&body).unwrap()).unwrap();

    // Submit so reject/re-issue path is realistic, then reject + re-issue.
    body["items"]["w01"]["done"] = json!(true);
    body["performance"] = json!({ "measurements": [], "notes": "" });
    body["why_approach"] = json!("x");
    // Minimal Did without git — use Blocked to avoid git-check.
    body["disposition"] = json!("Blocked");
    body["blocked"] = json!("re-issue setup");
    let blocked = root.join("workers/builder-a/assignment/A001/RETURN-blocked.json");
    fs::write(&blocked, serde_json::to_string_pretty(&body).unwrap()).unwrap();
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
            blocked.to_str().unwrap(),
            "--as",
            "builder-a",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "blocked submit: {}", r.raw);
    let r = ws(
        &root,
        &[
            "packs",
            "reject",
            "--id",
            "A001",
            "--why",
            "retry",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "reject: {}", r.raw);
    let r = ws(
        &root,
        &["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "re-issue: {}", r.raw);
    let new_hash = r.json["data"]["pack"]["pack_hash"].as_str().unwrap().to_string();
    assert_ne!(new_hash, old_hash, "re-issue must bump hash");

    let r = ws(
        &root,
        &["packs", "pull", "--id", "A001", "--as", "builder-a", "--json"],
    );
    assert_eq!(r.status, 0, "pull after re-issue: {}", r.raw);
    assert_eq!(
        r.json["data"]["return_preserved"],
        false,
        "stale hash must not preserve: {}",
        r.json
    );
    let fresh: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    assert_eq!(
        fresh["pack_hash"].as_str(),
        Some(new_hash.as_str()),
        "fresh template must pin new hash: {fresh}"
    );
}

#[test]
fn first_pull_still_writes_empty_return_template() {
    let root = scratch("first-pull");
    book_two_builders(&root);
    let r = ws(
        &root,
        &[
            "packs",
            "create",
            "--id",
            "C001",
            "--builder",
            "builder-a",
            "--checker",
            "claude-01",
            "--objective",
            "template",
            "--reason",
            "first pull",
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
        &["packs", "issue", "--id", "C001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let ret_path = root.join("workers/builder-a/assignment/C001/RETURN.json");
    assert!(!ret_path.exists(), "no RETURN before pull");
    let r = ws(
        &root,
        &["packs", "pull", "--id", "C001", "--as", "builder-a", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["return_preserved"], false, "{}", r.json);
    let body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    assert!(
        body.get("disposition").is_some() || body.get("items").is_some(),
        "empty template shape: {body}"
    );
}

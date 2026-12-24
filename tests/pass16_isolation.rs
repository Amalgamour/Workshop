//! Pass 16: live cross-worker isolation, sparse-checkout safety,
//! file-permissions as may-touch, roles beyond labels.
//! Real tests — remove the feature and these fail.
//! ASSUME-GATE-WORKTREE-1: directory isolation; no git worktree add.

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
        "ws-p16-{}-{}-{}",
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
    git(root, &["config", "user.email", "p16@test"]);
    git(root, &["config", "user.name", "p16"]);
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
            "p16-iso",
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

fn create_issue_pull(root: &Path, id: &str, file_permissions: &str) {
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
        "pass 16",
        "--reason",
        "isolation",
        "--items",
        "w01:do it",
        "--non-git",
        "--as",
        "codex-prime",
        "--json",
    ];
    if !file_permissions.is_empty() {
        args.push("--file-permissions");
        args.push(file_permissions);
    }
    let r = ws(root, &args);
    assert_eq!(r.status, 0, "create: {}", r.raw);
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

fn submit_did(root: &Path, id: &str, start: &str, end: &str, files: &[String]) -> Run {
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
            "grok-01",
            "--json",
        ],
    )
}

#[test]
fn live_write_into_peer_worker_tree_is_refused_on_return() {
    let root = scratch();
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull(&root, "A001", "src/");
    // Live cross-worker write while assignment is open.
    fs::create_dir_all(root.join("workers/claude-01/build")).unwrap();
    fs::write(
        root.join("workers/claude-01/build/stolen.rs"),
        "fn stolen() {}\n",
    )
    .unwrap();
    let r = submit_did(&root, "A001", &start, &end, &files);
    assert_eq!(r.status, 3, "peer-tree write must refuse=3: {}", r.raw);
    assert!(
        r.json["error"]
            .as_str()
            .unwrap_or("")
            .to_ascii_lowercase()
            .contains("claude-01")
            || r.raw.to_ascii_lowercase().contains("claude-01")
            || r.raw.to_ascii_lowercase().contains("cross-worker"),
        "refuse must name peer worker: {}",
        r.raw
    );
}

#[test]
fn files_changed_under_peer_worker_is_refused() {
    let root = scratch();
    book(&root);
    let (_start, end, _files) = seed_git(&root);
    create_issue_pull(&root, "A001", "");
    // Claim a foreign worker path in files_changed (even if git would differ — check runs after git).
    // Use matching git files first, then add foreign path → git mismatch OR isolation.
    // Directly claim foreign path with empty git pair same commit + empty files plus foreign:
    let r = submit_did(
        &root,
        "A001",
        &end,
        &end,
        &["workers/claude-01/build/x.rs".into()],
    );
    assert_eq!(r.status, 3, "foreign workers/ path → 3: {}", r.raw);
    let err = format!("{}{}", r.json["error"], r.raw).to_ascii_lowercase();
    assert!(
        err.contains("cross-worker")
            || err.contains("claude-01")
            || err.contains("workers/")
            || err.contains("files_changed"),
        "{err}"
    );
}

#[test]
fn file_permissions_refuse_paths_outside_grant() {
    let root = scratch();
    book(&root);
    let (start, end, files) = seed_git(&root);
    // Grant only docs/ — src/a.rs is outside may-touch.
    create_issue_pull(&root, "A001", "docs/");
    let r = submit_did(&root, "A001", &start, &end, &files);
    assert_eq!(r.status, 3, "outside file-permissions → 3: {}", r.raw);
    assert!(
        r.raw.contains("src/a.rs")
            || r.json["error"]
                .as_str()
                .unwrap_or("")
                .contains("src/a.rs"),
        "must name ungated path: {}",
        r.raw
    );
}

#[test]
fn file_permissions_allow_granted_paths() {
    let root = scratch();
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull(&root, "A001", "src/");
    let r = submit_did(&root, "A001", &start, &end, &files);
    assert_eq!(r.status, 0, "granted path ok: {}", r.raw);
}

#[test]
fn checker_without_builder_cap_cannot_pull() {
    let root = scratch();
    book(&root);
    let r = ws(
        &root,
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
            "role",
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
        &["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    // claude-01 is checker-only — must not pull as builder.
    let r = ws(
        &root,
        &["packs", "pull", "--id", "A001", "--as", "claude-01", "--json"],
    );
    assert_eq!(r.status, 3, "checker pull → 3: {}", r.raw);
}

#[test]
fn builder_without_checker_cap_cannot_be_named_checker() {
    let root = scratch();
    book(&root);
    let r = ws(
        &root,
        &[
            "workers",
            "register",
            "--id",
            "build-only",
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
    assert_eq!(r.status, 0, "{}", r.raw);
    // Roles: create refuses a builder-only worker as checker.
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
            "build-only",
            "--objective",
            "bad roles",
            "--items",
            "w01:x",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "builder-only as checker → 3: {}", r.raw);
    assert!(
        r.raw.to_ascii_lowercase().contains("checker")
            || r.raw.to_ascii_lowercase().contains("capabilit"),
        "{}",
        r.raw
    );
}

#[test]
fn non_prime_cannot_create_pack() {
    let root = scratch();
    book(&root);
    let r = ws(
        &root,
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
            "x",
            "--items",
            "w01:x",
            "--non-git",
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "builder create pack → 3: {}", r.raw);
}

#[test]
fn sparse_checkout_survives_gate_ops_without_worktree() {
    let root = scratch();
    // Primary sparse checkout: only src/ is present.
    git(&root, &["init"]);
    git(&root, &["config", "user.email", "p16@test"]);
    git(&root, &["config", "user.name", "p16"]);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(root.join("src/keep.rs"), "keep\n").unwrap();
    fs::write(root.join("docs/hidden.md"), "hidden\n").unwrap();
    git(&root, &["add", "src/keep.rs", "docs/hidden.md"]);
    git(&root, &["commit", "-m", "both"]);
    // Enable sparse-checkout cone: only src/
    git(&root, &["sparse-checkout", "init", "--cone"]);
    git(&root, &["sparse-checkout", "set", "src"]);
    assert!(root.join("src/keep.rs").is_file());
    assert!(
        !root.join("docs/hidden.md").is_file(),
        "docs must be sparse-excluded before gate ops"
    );
    let sparse_before = fs::read_to_string(root.join(".git/info/sparse-checkout")).unwrap_or_default();
    let worktrees_before = git(&root, &["worktree", "list"]);

    book(&root);
    create_issue_pull(&root, "A001", "src/");

    let sparse_after = fs::read_to_string(root.join(".git/info/sparse-checkout")).unwrap_or_default();
    assert_eq!(
        sparse_before, sparse_after,
        "gate must not rewrite sparse-checkout"
    );
    assert!(
        !root.join("docs/hidden.md").is_file(),
        "gate must not expand sparse checkout to docs/"
    );
    let worktrees_after = git(&root, &["worktree", "list"]);
    assert_eq!(
        worktrees_before.lines().count(),
        worktrees_after.lines().count(),
        "ASSUME-GATE-WORKTREE-1: no new worktrees: before={worktrees_before} after={worktrees_after}"
    );
    assert!(
        !worktrees_after.contains("workers/"),
        "must not add worktrees under workers/: {worktrees_after}"
    );
}

#[test]
fn start_md_lists_cross_worker_as_software_enforced() {
    let root = scratch();
    book(&root);
    let start = fs::read_to_string(root.join("workers/grok-01/START.md")).unwrap();
    let soft = start
        .split("## instruction")
        .next()
        .unwrap_or(&start)
        .to_ascii_lowercase();
    assert!(
        soft.contains("software-enforced")
            && (soft.contains("cross-worker") || soft.contains("another worker")),
        "cross-worker isolation must be software-enforced: {start}"
    );
}

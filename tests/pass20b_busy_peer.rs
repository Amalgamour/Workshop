//! Pass 20b: close the busy-coworker write gap left by Pass 20.
//! An uncommitted write into an *active* peer's tree (open assignment / peer
//! events after the fence) must still be refused on return — not only idle peers.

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
        "ws-p20b-{tag}-{}-{}-{}",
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
    git(root, &["config", "user.email", "p20b@test"]);
    git(root, &["config", "user.name", "p20b"]);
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
            "p20b-busy",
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
            "pass 20b",
            "--reason",
            "busy peer gap",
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

fn write_own_evidence(root: &Path, builder: &str, pack: &str) {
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
    fs::write(dir.join("ok.log"), format!("own work {builder}\n")).unwrap();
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
    body["explanation"] = json!("pass 20b narrative");
    body["why_approach"] = json!("path attribution");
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

#[test]
fn busy_peer_uncommitted_write_a_into_b_refused() {
    let root = scratch("a-into-busy-b");
    book_two_builders(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull(&root, "A001", "builder-a");
    create_issue_pull(&root, "B001", "builder-b"); // B active (Claimed) with events after A's fence
    write_own_evidence(&root, "builder-b", "B001");
    // Uncommitted write by A into active B's build/ (not a B pull prefix).
    fs::create_dir_all(root.join("workers/builder-b/build")).unwrap();
    fs::write(
        root.join("workers/builder-b/build/stolen-by-a.rs"),
        "fn stolen() {}\n",
    )
    .unwrap();
    let r = submit_did(&root, "A001", "builder-a", &start, &end, &files);
    assert_eq!(r.status, 3, "A→busy B must refuse=3: {}", r.raw);
    let err = format!("{}{}", r.json["error"], r.raw).to_ascii_lowercase();
    assert!(
        err.contains("builder-b") || err.contains("cross-worker"),
        "must name peer: {err}"
    );
}

#[test]
fn busy_peer_uncommitted_write_b_into_a_refused() {
    let root = scratch("b-into-busy-a");
    book_two_builders(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull(&root, "A001", "builder-a");
    create_issue_pull(&root, "B001", "builder-b");
    write_own_evidence(&root, "builder-a", "A001");
    fs::create_dir_all(root.join("workers/builder-a/build")).unwrap();
    fs::write(
        root.join("workers/builder-a/build/stolen-by-b.rs"),
        "fn stolen() {}\n",
    )
    .unwrap();
    let r = submit_did(&root, "B001", "builder-b", &start, &end, &files);
    assert_eq!(r.status, 3, "B→busy A must refuse=3: {}", r.raw);
    let err = format!("{}{}", r.json["error"], r.raw).to_ascii_lowercase();
    assert!(
        err.contains("builder-a") || err.contains("cross-worker"),
        "must name peer: {err}"
    );
}

#[test]
fn concurrent_own_tree_only_still_submits_both_orders() {
    for a_first in [true, false] {
        let tag = if a_first { "own-a-first" } else { "own-b-first" };
        let root = scratch(tag);
        book_two_builders(&root);
        let (start, end, files) = seed_git(&root);
        create_issue_pull(&root, "A001", "builder-a");
        create_issue_pull(&root, "B001", "builder-b");
        write_own_evidence(&root, "builder-a", "A001");
        write_own_evidence(&root, "builder-b", "B001");
        let (first_id, first_w, second_id, second_w) = if a_first {
            ("A001", "builder-a", "B001", "builder-b")
        } else {
            ("B001", "builder-b", "A001", "builder-a")
        };
        let r1 = submit_did(&root, first_id, first_w, &start, &end, &files);
        assert_eq!(r1.status, 0, "first ({first_w}): {}", r1.raw);
        let r2 = submit_did(&root, second_id, second_w, &start, &end, &files);
        assert_eq!(r2.status, 0, "second ({second_w}): {}", r2.raw);
    }
}

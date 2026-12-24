//! W2 fix 2: resolvable --start + packs create --from-file.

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
    let raw = format!("{stdout}{stderr}");
    Run {
        status: o.status.code().unwrap_or(1),
        json: serde_json::from_str(&stdout).unwrap_or(Value::Null),
        raw,
    }
}

static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn scratch(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ws-w2-start-{tag}-{}-{}-{}",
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
            "w2start",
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
    for (id, caps) in [
        ("builder-a", "builder"),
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
        assert_eq!(r.status, 0, "{}", r.raw);
    }
}

fn seed_git(root: &Path) -> String {
    let g = |args: &[&str]| {
        let o = Command::new("git").current_dir(root).args(args).output().unwrap();
        assert!(o.status.success(), "{:?}", args);
        String::from_utf8_lossy(&o.stdout).trim().to_string()
    };
    g(&["init"]);
    g(&["config", "user.email", "w@t"]);
    g(&["config", "user.name", "w"]);
    let _ = Command::new("git")
        .current_dir(root)
        .args(["commit", "--allow-empty", "-m", "s"])
        .output();
    g(&["rev-parse", "HEAD"])
}

#[test]
fn missing_start_in_git_repo_is_refused() {
    let root = scratch("miss");
    book(&root);
    let _ = seed_git(&root);
    let r = ws(
        &root,
        &[
            "packs",
            "create",
            "--id",
            "A001",
            "--builder",
            "builder-a",
            "--checker",
            "claude-01",
            "--objective",
            "o",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "{}", r.raw);
    let err = format!("{}{}", r.json["error"], r.raw).to_ascii_lowercase();
    assert!(err.contains("missing --start") || err.contains("non-git"), "{err}");
}

#[test]
fn bad_start_is_refused() {
    let root = scratch("bad");
    book(&root);
    let _ = seed_git(&root);
    let r = ws(
        &root,
        &[
            "packs",
            "create",
            "--id",
            "A001",
            "--builder",
            "builder-a",
            "--checker",
            "claude-01",
            "--objective",
            "o",
            "--start",
            "not-a-real-rev-zzzz",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "{}", r.raw);
    let err = format!("{}{}", r.json["error"], r.raw).to_ascii_lowercase();
    assert!(err.contains("git commit not found") || err.contains("not-a-real"), "{err}");
}

#[test]
fn valid_start_records_resolved_sha() {
    let root = scratch("ok");
    book(&root);
    let head = seed_git(&root);
    let r = ws(
        &root,
        &[
            "packs",
            "create",
            "--id",
            "A001",
            "--builder",
            "builder-a",
            "--checker",
            "claude-01",
            "--objective",
            "o",
            "--start",
            "HEAD",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let start = r.json["data"]["pack"]["starting_revision"]
        .as_str()
        .unwrap_or("");
    assert_eq!(start, head, "must store full resolved SHA");
}

#[test]
fn non_git_allows_empty_start_in_git_workspace() {
    let root = scratch("ng");
    book(&root);
    let _ = seed_git(&root);
    let r = ws(
        &root,
        &[
            "packs",
            "create",
            "--id",
            "A001",
            "--builder",
            "builder-a",
            "--checker",
            "claude-01",
            "--objective",
            "o",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["pack"]["non_git"], true);
}

#[test]
fn from_file_valid_creates_pack() {
    let root = scratch("ffok");
    book(&root);
    let head = seed_git(&root);
    let path = root.join("brief.json");
    fs::write(
        &path,
        serde_json::to_string_pretty(&json!({
            "id": "B001",
            "builder": "builder-a",
            "checker": "claude-01",
            "objective": "from file",
            "reason": "w2",
            "items": "w01:x",
            "start": head,
            "core-designs": "Workstation Core",
            "failure-cases": "none",
            "stop-conditions": "done"
        }))
        .unwrap(),
    )
    .unwrap();
    let r = ws(
        &root,
        &[
            "packs",
            "create",
            "--from-file",
            path.to_str().unwrap(),
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["pack"]["id"], "B001");
    assert_eq!(r.json["data"]["pack"]["core_designs"], "Workstation Core");
    assert_eq!(r.json["data"]["pack"]["starting_revision"], head);
}

#[test]
fn from_file_unknown_key_refuses() {
    let root = scratch("ffbad");
    book(&root);
    let path = root.join("bad.json");
    fs::write(
        &path,
        r#"{"id":"X","builder":"builder-a","checker":"claude-01","objective":"o","typo_field":1}"#,
    )
    .unwrap();
    let r = ws(
        &root,
        &[
            "packs",
            "create",
            "--from-file",
            path.to_str().unwrap(),
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 4, "{}", r.raw);
    let err = format!("{}{}", r.json["error"], r.raw).to_ascii_lowercase();
    assert!(err.contains("unknown key") || err.contains("typo"), "{err}");
}

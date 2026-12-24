//! W2 fix 4–5: refusals.jsonl receipts + checks_assign authority.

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
        "ws-w2-ref-{tag}-{}-{}-{}",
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
            "w2ref",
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
        ("stranger", "builder"),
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

fn seed_git(root: &Path) -> (String, String, Vec<String>) {
    let g = |args: &[&str]| {
        let o = Command::new("git").current_dir(root).args(args).output().unwrap();
        assert!(o.status.success(), "{:?}", args);
        String::from_utf8_lossy(&o.stdout).trim().to_string()
    };
    g(&["init"]);
    g(&["config", "user.email", "r@t"]);
    g(&["config", "user.name", "r"]);
    let _ = Command::new("git")
        .current_dir(root)
        .args(["commit", "--allow-empty", "-m", "s"])
        .output();
    let start = g(&["rev-parse", "HEAD"]);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/a.rs"), "fn a(){}\n").unwrap();
    g(&["add", "src/a.rs"]);
    g(&["commit", "-m", "a"]);
    let end = g(&["rev-parse", "HEAD"]);
    (start, end, vec!["src/a.rs".into()])
}

fn create_issue_pull_return(root: &Path, start: &str, end: &str, files: &[String]) {
    let r = ws(
        root,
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
            "auth",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        root,
        &["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        root,
        &["packs", "pull", "--id", "A001", "--as", "builder-a", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let tip = root.join("workers/builder-a/assignment/A001/RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&tip).unwrap()).unwrap();
    body["disposition"] = json!("Did");
    body["items"]["w01"]["done"] = json!(true);
    body["starting_commit"] = json!(start);
    body["returning_commit"] = json!(end);
    body["files_changed"] = json!(files);
    body["performance"] = json!({ "measurements": [], "notes": "" });
    body["explanation"] = json!("w2");
    body["why_approach"] = json!("authority");
    let out = root.join("workers/builder-a/assignment/A001/RETURN-did.json");
    fs::write(&out, serde_json::to_string_pretty(&body).unwrap()).unwrap();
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
            out.to_str().unwrap(),
            "--as",
            "builder-a",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "submit: {}", r.raw);
}

#[test]
fn refusal_appends_refusals_jsonl_without_changing_message() {
    let root = scratch("recv");
    book(&root);
    let before = root.join(".ws/gate/refusals.jsonl");
    assert!(!before.is_file());
    // Unrelated builder tries to pull another's pack → refuse exit 3 + receipt.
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
            "x",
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
    let r = ws(
        &root,
        &["packs", "pull", "--id", "A001", "--as", "stranger", "--json"],
    );
    assert_eq!(r.status, 3, "{}", r.raw);
    let err = r.json["error"].as_str().unwrap_or("");
    assert!(
        err.contains("only builder") || err.contains("builder-a"),
        "{err}"
    );
    let text = fs::read_to_string(root.join(".ws/gate/refusals.jsonl")).unwrap();
    let last: Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
    assert_eq!(last["actor"], "stranger");
    assert_eq!(last["pack_id"], "A001");
    assert!(
        last["reason"].as_str().unwrap_or("").contains(err)
            || err.contains(last["reason"].as_str().unwrap_or("")),
        "receipt reason must match refusal text"
    );
    assert!(last["operation"].as_str().unwrap_or("").contains("packs"));
}

#[test]
fn checks_assign_designated_checker_and_prime_ok_stranger_refused() {
    let root = scratch("auth");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull_return(&root, &start, &end, &files);

    // Stranger refused; pack stays Returned; receipt written.
    let r = ws(
        &root,
        &["checks", "assign", "--id", "A001", "--as", "stranger", "--json"],
    );
    assert_eq!(r.status, 3, "{}", r.raw);
    let err = format!("{}{}", r.json["error"], r.raw).to_ascii_lowercase();
    assert!(
        err.contains("designated checker") || err.contains("refused"),
        "{err}"
    );
    let st = ws(&root, &["packs", "inspect", "--id", "A001", "--json"]);
    assert_eq!(st.json["data"]["state"], "Returned");
    let receipts = fs::read_to_string(root.join(".ws/gate/refusals.jsonl")).unwrap();
    assert!(receipts.contains("checks assign") || receipts.contains("stranger"));

    // Designated checker succeeds.
    let r = ws(
        &root,
        &["checks", "assign", "--id", "A001", "--as", "claude-01", "--json"],
    );
    assert_eq!(r.status, 0, "checker: {}", r.raw);
    let st = ws(&root, &["packs", "inspect", "--id", "A001", "--json"]);
    assert_eq!(st.json["data"]["state"], "Checking");
}

#[test]
fn checks_assign_prime_may_assign() {
    let root = scratch("prime");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull_return(&root, &start, &end, &files);
    let r = ws(
        &root,
        &["checks", "assign", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "prime: {}", r.raw);
    let st = ws(&root, &["packs", "inspect", "--id", "A001", "--json"]);
    assert_eq!(st.json["data"]["state"], "Checking", "{}", st.raw);
}

#[test]
fn refused_return_recorded_literal_still_in_tree() {
    // F-016: exact refusal text must remain byte-exact in the product source.
    let src = include_str!("../src/cmd.rs");
    assert!(
        src.contains("refused: return recorded"),
        "must keep exact refusal text"
    );
}

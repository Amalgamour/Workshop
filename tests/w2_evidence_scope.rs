//! W2 fix 3: revision/hash-scoped evidence + SHA-256; no r1→r2 bleed.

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

fn scratch() -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ws-w2-ev-{}-{}-{}",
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
            "w2ev",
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
    for (id, caps) in [("builder-a", "builder"), ("claude-01", "checker")] {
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
    g(&["config", "user.email", "e@t"]);
    g(&["config", "user.name", "e"]);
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

fn scope_of(root: &Path, id: &str) -> String {
    let p: Value = serde_json::from_str(
        &fs::read_to_string(root.join(format!(".ws/gate/packs/{id}.json"))).unwrap(),
    )
    .unwrap();
    let rev = p["revision"].as_u64().unwrap_or(1);
    let hash = p["pack_hash"].as_str().unwrap_or("0");
    let short = &hash[..hash.len().min(8)];
    format!("r{rev}-{short}")
}

fn submit_did(root: &Path, id: &str, start: &str, end: &str, files: &[String]) -> Run {
    let tip = root.join("workers/builder-a/assignment").join(id).join("RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&tip).unwrap()).unwrap();
    body["disposition"] = json!("Did");
    body["items"]["w01"]["done"] = json!(true);
    body["starting_commit"] = json!(start);
    body["returning_commit"] = json!(end);
    body["files_changed"] = json!(files);
    body["performance"] = json!({ "measurements": [], "notes": "" });
    body["explanation"] = json!("w2");
    body["why_approach"] = json!("scoped evidence");
    let out = root
        .join("workers/builder-a/assignment")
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
            "builder-a",
            "--json",
        ],
    )
}

#[test]
fn reissue_does_not_collect_r1_evidence_and_records_sha256() {
    let root = scratch();
    book(&root);
    let (start, end, files) = seed_git(&root);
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
            "ev",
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
        &["packs", "pull", "--id", "A001", "--as", "builder-a", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let scope1 = scope_of(&root, "A001");
    let ev1 = root
        .join("workers/builder-a/evidence/A001")
        .join(&scope1);
    fs::create_dir_all(&ev1).unwrap();
    fs::write(ev1.join("r1-only.log"), "stale from r1\n").unwrap();
    // Also plant a flat leftover (pre-scope layout) — must not bleed into r2.
    fs::write(
        root.join("workers/builder-a/evidence/A001/flat-r1.log"),
        "flat leftover\n",
    )
    .unwrap();

    let r = submit_did(&root, "A001", &start, &end, &files);
    assert_eq!(r.status, 0, "r1 submit: {}", r.raw);
    let digests = &r.json["data"]["return"]["collected_evidence"]["evidence_sha256"];
    assert!(
        digests.get(format!("workers/builder-a/evidence/A001/{scope1}/r1-only.log").as_str())
            .and_then(|v| v.as_str())
            .map(|s| s.len() == 64)
            .unwrap_or(false),
        "r1 digest missing: {digests}"
    );

    // Reject → reissue → pull r2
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
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        &root,
        &["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        &root,
        &["packs", "pull", "--id", "A001", "--as", "builder-a", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let scope2 = scope_of(&root, "A001");
    assert_ne!(scope1, scope2, "reissue must bump scope");
    let ev2 = root
        .join("workers/builder-a/evidence/A001")
        .join(&scope2);
    fs::create_dir_all(&ev2).unwrap();
    fs::write(ev2.join("r2-only.log"), "fresh r2\n").unwrap();

    let r = submit_did(&root, "A001", &start, &end, &files);
    assert_eq!(r.status, 0, "r2 submit: {}", r.raw);
    let files = r.json["data"]["return"]["collected_evidence"]["evidence_files"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let joined = files
        .iter()
        .filter_map(|v| v.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        !joined.contains("r1-only") && !joined.contains("flat-r1"),
        "r1 evidence must not bleed into r2: {joined}"
    );
    assert!(joined.contains("r2-only"), "r2 evidence missing: {joined}");
    let digests = &r.json["data"]["return"]["collected_evidence"]["evidence_sha256"];
    let key = format!("workers/builder-a/evidence/A001/{scope2}/r2-only.log");
    let sha = digests[&key].as_str().unwrap_or("");
    assert_eq!(sha.len(), 64, "sha256 for r2: {digests}");
}

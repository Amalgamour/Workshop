//! Practice job 3: concurrency holes on the gate-hardening branch.
//! 1) Pack-scoped allow-list — refuse A planting under B's evidence outside B's open pack dirs.
//! 2) Create-then-delete under peer build/ — stated limit (path-hash sees no net diff).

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
        "ws-hole-{tag}-{}-{}-{}",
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
            "holes",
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
    g(&["config", "user.email", "h@t"]);
    g(&["config", "user.name", "h"]);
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
            "holes",
            "--reason",
            "job3",
            "--items",
            "w01:x",
            "--file-permissions",
            "src/",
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
        &["packs", "pull", "--id", id, "--as", builder, "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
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
    body["explanation"] = json!("job3");
    body["why_approach"] = json!("pack-scoped");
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

/// Checker F-01 / Researcher NQ-2: A must not plant under B's evidence outside B's pack dirs.
#[test]
fn evidence_plant_outside_peer_open_pack_dir_is_refused() {
    let root = scratch("ev-plant");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull(&root, "A001", "builder-a");
    create_issue_pull(&root, "B001", "builder-b");
    // A plants under B's evidence root but NOT under B001/ (foreign path).
    fs::create_dir_all(root.join("workers/builder-b/evidence")).unwrap();
    fs::write(
        root.join("workers/builder-b/evidence/injected-by-a.log"),
        "forged\n",
    )
    .unwrap();
    let r = submit_did(&root, "A001", "builder-a", &start, &end, &files);
    assert_eq!(r.status, 3, "evidence plant must refuse=3: {}", r.raw);
    let err = format!("{}{}", r.json["error"], r.raw).to_ascii_lowercase();
    assert!(
        err.contains("cross-worker") || err.contains("builder-b"),
        "{err}"
    );
}

/// Pack-scoped still allows each peer's own evidence/<pack>/ concurrent work.
#[test]
fn own_pack_scoped_evidence_still_submits_both_orders() {
    let root = scratch("own-ev");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull(&root, "A001", "builder-a");
    create_issue_pull(&root, "B001", "builder-b");
    for (b, p) in [("builder-a", "A001"), ("builder-b", "B001")] {
        let pack: Value = serde_json::from_str(
            &fs::read_to_string(root.join(format!(".ws/gate/packs/{p}.json"))).unwrap(),
        )
        .unwrap();
        let rev = pack["revision"].as_u64().unwrap_or(1);
        let hash = pack["pack_hash"].as_str().unwrap_or("0");
        let short = &hash[..hash.len().min(8)];
        let d = root
            .join("workers")
            .join(b)
            .join("evidence")
            .join(p)
            .join(format!("r{rev}-{short}"));
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("ok.log"), format!("{b}\n")).unwrap();
    }
    let r1 = submit_did(&root, "A001", "builder-a", &start, &end, &files);
    assert_eq!(r1.status, 0, "A: {}", r1.raw);
    let r2 = submit_did(&root, "B001", "builder-b", &start, &end, &files);
    assert_eq!(r2.status, 0, "B: {}", r2.raw);
}

/// Hole 2: create-then-delete under peer build/ leaves no net path-hash diff.
/// Stated limit — append-only fence cannot see ephemeral files without live prevention
/// or a write-log event type (Director ruling). This test documents honest behavior.
#[test]
fn create_then_delete_under_peer_build_is_stated_limit_no_net_diff() {
    let root = scratch("create-del");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull(&root, "A001", "builder-a");
    create_issue_pull(&root, "B001", "builder-b");
    let ghost = root.join("workers/builder-b/build/ephemeral.rs");
    fs::create_dir_all(ghost.parent().unwrap()).unwrap();
    fs::write(&ghost, "temp\n").unwrap();
    fs::remove_file(&ghost).unwrap();
    // Net tree matches fence → submit accepts. Catching this needs live prevention
    // or per-write gate events (parked — not inventing a second SoT).
    let r = submit_did(&root, "A001", "builder-a", &start, &end, &files);
    assert_eq!(
        r.status, 0,
        "stated limit: create+delete leaves no fence diff, submit ok: {}",
        r.raw
    );
}

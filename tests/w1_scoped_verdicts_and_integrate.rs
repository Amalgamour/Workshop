//! W1 Phase 3: 6-fixture proving suite — scoped per-claim verdicts,
//! claim-gated Git-verified integrate, and evidence-only close.
//! Disposable books only; does not touch M07 fixtures or `.github`.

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
    Run {
        status: o.status.code().unwrap_or(1),
        json: serde_json::from_str(&stdout).unwrap_or(Value::Null),
        raw,
    }
}

static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn scratch(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ws-w1-{tag}-{}-{}-{}",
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
    git(root, &["config", "user.email", "w1@test"]);
    git(root, &["config", "user.name", "w1"]);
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
            "w1-scoped",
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
        assert_eq!(r.status, 0, "register {id}: {}", r.raw);
    }
}

fn create_issue_pull(
    root: &Path,
    id: &str,
    start: Option<&str>,
) {
    let mut args: Vec<&str> = vec![
        "packs",
        "create",
        "--id",
        id,
        "--builder",
        "builder-a",
        "--checker",
        "claude-01",
        "--objective",
        "w1 fixture",
        "--reason",
        "scoped verdicts trial",
        "--items",
        "w01:do it",
        "--as",
        "codex-prime",
        "--json",
    ];
    if let Some(s) = start {
        args.push("--start");
        args.push(s);
    } else {
        args.push("--non-git");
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
        &["packs", "pull", "--id", id, "--as", "builder-a", "--json"],
    );
    assert_eq!(r.status, 0, "pull: {}", r.raw);
}

fn submit_did(root: &Path, id: &str, start: &str, end: &str, files: &[String]) {
    let ret_path = root
        .join("workers/builder-a/assignment")
        .join(id)
        .join("RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&ret_path).unwrap()).unwrap();
    body["disposition"] = json!("Did");
    body["items"]["w01"]["done"] = json!(true);
    body["starting_commit"] = json!(start);
    body["returning_commit"] = json!(end);
    body["files_changed"] = json!(files);
    body["performance"] = json!({ "measurements": [], "notes": "" });
    body["explanation"] = json!("w1 narrative");
    body["why_approach"] = json!("smallest correct approach");
    let out = root
        .join("workers/builder-a/assignment")
        .join(id)
        .join("RETURN-did.json");
    fs::write(&out, serde_json::to_string_pretty(&body).unwrap()).unwrap();
    let r = ws(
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
    );
    assert_eq!(r.status, 0, "return: {}", r.raw);
}

fn pack_linkage(root: &Path, id: &str) -> (u64, String, u64) {
    let r = ws(root, &["packs", "inspect", "--id", id, "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let rev = r.json["data"]["revision"].as_u64().unwrap_or(1);
    let hash = r.json["data"]["pack_hash"]
        .as_str()
        .unwrap_or("")
        .to_string();
    let return_seq = r.json["data"]["returns"]
        .as_array()
        .map(|a| a.len() as u64)
        .unwrap_or(0);
    (rev, hash, return_seq)
}

fn write_claims(root: &Path, name: &str, body: &Value) -> PathBuf {
    let path = root.join(name);
    fs::write(&path, serde_json::to_string_pretty(body).unwrap()).unwrap();
    path
}

fn assign_and_submit_claims(
    root: &Path,
    id: &str,
    claims: &Value,
) -> Run {
    let r = ws(
        root,
        &["checks", "assign", "--id", id, "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "assign: {}", r.raw);
    let claims_path = write_claims(root, "claims.json", claims);
    ws(
        root,
        &[
            "checks",
            "submit",
            "--id",
            id,
            "--outcome",
            "pass",
            "--note",
            "w1",
            "--claims-file",
            claims_path.to_str().unwrap(),
            "--as",
            "claude-01",
            "--json",
        ],
    )
}

fn accept(root: &Path, id: &str) {
    let r = ws(
        root,
        &[
            "packs",
            "accept",
            "--id",
            id,
            "--note",
            "ok",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "accept: {}", r.raw);
    assert_eq!(r.json["data"]["state"], "Accepted", "{}", r.json);
}

fn refusals_contain(root: &Path, needle: &str) -> bool {
    let path = root.join(".ws/gate/refusals.jsonl");
    if !path.is_file() {
        return false;
    }
    fs::read_to_string(path).unwrap().contains(needle)
}

/// Fixture 1: pure verified → accept → Git-verified integrate records landed_commit + tree_hash.
#[test]
fn fixture1_verified_git_integrate_records_landed_and_tree() {
    let root = scratch("f1");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull(&root, "W001", Some(&start));
    submit_did(&root, "W001", &start, &end, &files);
    let (rev, hash, return_seq) = pack_linkage(&root, "W001");
    let claims = json!({
        "pack_id": "W001",
        "revision": rev,
        "pack_hash": hash,
        "return_seq": return_seq,
        "claims": [
            {
                "id": "geometry",
                "status": "verified",
                "release_critical": true,
                "methods_seen": ["replay", "independent"],
                "note": "First wall contact at 1000 cm"
            }
        ]
    });
    let r = assign_and_submit_claims(&root, "W001", &claims);
    assert_eq!(r.status, 0, "submit: {}", r.raw);
    assert_eq!(r.json["data"]["check"]["scope_status"], "verified", "{}", r.json);
    accept(&root, "W001");

    let r = ws(
        &root,
        &[
            "packs",
            "integrate",
            "--id",
            "W001",
            "--landed-commit",
            &end,
            "--base",
            &start,
            "--replay-note",
            "merged to trunk",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "integrate: {}", r.raw);
    assert_eq!(r.json["data"]["state"], "Integrated", "{}", r.json);
    let landed = r.json["data"]["landed_commit"].as_str().unwrap_or("");
    assert_eq!(landed, end, "landed_commit recorded: {}", r.json);
    let tree = r.json["data"]["tree_hash"].as_str().unwrap_or("");
    assert!(!tree.is_empty(), "tree_hash recorded: {}", r.json);
    let expect_tree = git(&root, &["rev-parse", &format!("{end}^{{tree}}")]);
    assert_eq!(tree, expect_tree);

    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert!(events.contains("\"kind\":\"pack.integrate\""), "{events}");
    assert!(events.contains("\"landed_commit\""), "{events}");
    assert!(events.contains("\"tree_hash\""), "{events}");

    assert_rebuild_and_views_match(&root);
}

/// Fixture 2: mixed verified+unproven → inspect mixed → integrate refused → evidence-only close ok.
#[test]
fn fixture2_mixed_blocks_integrate_evidence_only_closes() {
    let root = scratch("f2");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull(&root, "W002", Some(&start));
    submit_did(&root, "W002", &start, &end, &files);
    let (rev, hash, return_seq) = pack_linkage(&root, "W002");
    let claims = json!({
        "pack_id": "W002",
        "revision": rev,
        "pack_hash": hash,
        "return_seq": return_seq,
        "claims": [
            {"id": "geometry", "status": "verified", "release_critical": true},
            {
                "id": "recovery",
                "status": "unproven",
                "release_critical": true,
                "methods_required": ["transition", "restart"],
                "methods_seen": ["replay"],
                "note": "flag read without store rollback"
            }
        ]
    });
    let r = assign_and_submit_claims(&root, "W002", &claims);
    assert_eq!(r.status, 0, "submit: {}", r.raw);
    assert_eq!(r.json["data"]["check"]["scope_status"], "mixed", "{}", r.json);
    assert_eq!(r.json["data"]["check"]["claim_counts"]["verified"], 1);
    assert_eq!(r.json["data"]["check"]["claim_counts"]["unproven"], 1);

    let r = ws(root.as_path(), &["packs", "inspect", "--id", "W002", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["scope_status"], "mixed", "{}", r.json);
    assert_eq!(r.json["data"]["claim_counts"]["verified"], 1, "{}", r.json);
    assert_eq!(r.json["data"]["claim_counts"]["unproven"], 1, "{}", r.json);

    accept(&root, "W002");
    let r = ws(
        &root,
        &[
            "packs",
            "integrate",
            "--id",
            "W002",
            "--landed-commit",
            &end,
            "--base",
            &start,
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "integrate must refuse: {}", r.raw);
    assert!(
        r.raw.contains("release-critical") || r.json["error"].as_str().unwrap_or("").contains("release-critical"),
        "name claim gate: {}",
        r.raw
    );
    assert!(
        refusals_contain(&root, "release-critical"),
        "refusals.jsonl receipt missing"
    );
    let r = ws(root.as_path(), &["packs", "inspect", "--id", "W002", "--json"]);
    assert_eq!(r.json["data"]["state"], "Accepted", "must stay Accepted: {}", r.json);

    // Capture code accepted_baseline before evidence-only close.
    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let baseline_before = r.json["data"]["accepted_baseline"].clone();
    assert_eq!(baseline_before["state"], "Accepted", "{}", baseline_before);
    assert_eq!(baseline_before["pack_id"], "W002", "{}", baseline_before);

    let r = ws(
        &root,
        &[
            "packs",
            "close-evidence",
            "--id",
            "W002",
            "--note",
            "retain geometry finding only",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "close-evidence: {}", r.raw);
    assert_eq!(r.json["data"]["state"], "Retained", "{}", r.json);
    assert_eq!(r.json["data"]["evidence_only"], true, "{}", r.json);
    // Evidence-only must NOT overwrite the project's code accepted_baseline.
    assert_eq!(
        r.json["data"]["accepted_baseline"]["state"], "Accepted",
        "code baseline must stay Accepted, not Retained: {}",
        r.json
    );
    assert_ne!(
        r.json["data"]["accepted_baseline"]["state"], "Retained",
        "{}",
        r.json
    );
    let events = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert!(
        events.contains("\"kind\":\"pack.close_evidence\""),
        "distinct event: {events}"
    );
    assert!(
        !events.contains("\"kind\":\"pack.integrate\""),
        "must not write pack.integrate for evidence-only: {events}"
    );

    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(
        r.json["data"]["accepted_baseline"]["state"], "Accepted",
        "project accepted_baseline unchanged: {}",
        r.json
    );
    assert_eq!(
        r.json["data"]["accepted_baseline"]["pack_id"],
        baseline_before["pack_id"],
        "{}",
        r.json
    );

    assert_rebuild_and_views_match(&root);
    // After rebuild, code baseline still Accepted (not Retained).
    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(
        r.json["data"]["accepted_baseline"]["state"], "Accepted",
        "rebuild must not invent Retained code baseline: {}",
        r.json
    );
    let r = ws(root.as_path(), &["packs", "inspect", "--id", "W002", "--json"]);
    assert_eq!(r.json["data"]["state"], "Retained", "{}", r.json);
    assert_eq!(r.json["data"]["evidence_only"], true, "{}", r.json);
}

/// Fixture 3: contradicted release-critical → integrate refused with receipt.
#[test]
fn fixture3_contradicted_blocks_integrate() {
    let root = scratch("f3");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull(&root, "W003", Some(&start));
    submit_did(&root, "W003", &start, &end, &files);
    let (rev, hash, return_seq) = pack_linkage(&root, "W003");
    let claims = json!({
        "pack_id": "W003",
        "revision": rev,
        "pack_hash": hash,
        "return_seq": return_seq,
        "claims": [
            {"id": "safety", "status": "contradicted", "release_critical": true, "note": "counterexample"}
        ]
    });
    let r = assign_and_submit_claims(&root, "W003", &claims);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["check"]["scope_status"], "contradicted", "{}", r.json);
    accept(&root, "W003");
    let r = ws(
        &root,
        &[
            "packs",
            "integrate",
            "--id",
            "W003",
            "--landed-commit",
            &end,
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "must refuse: {}", r.raw);
    assert!(refusals_contain(&root, "release-critical"));
    let r = ws(root.as_path(), &["packs", "inspect", "--id", "W003", "--json"]);
    assert_eq!(r.json["data"]["state"], "Accepted", "{}", r.json);
}

/// Fixture 4: legacy binary pass (no claims) → scope unclassified.
#[test]
fn fixture4_legacy_binary_pass_scope_unclassified() {
    let root = scratch("f4");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull(&root, "W004", None);
    submit_did(&root, "W004", &start, &end, &files);
    let r = ws(
        &root,
        &["checks", "assign", "--id", "W004", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        &root,
        &[
            "checks",
            "submit",
            "--id",
            "W004",
            "--outcome",
            "pass",
            "--note",
            "legacy binary",
            "--as",
            "claude-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(
        r.json["data"]["check"]["scope_status"],
        "scope unclassified",
        "{}",
        r.json
    );
    let r = ws(root.as_path(), &["packs", "inspect", "--id", "W004", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(
        r.json["data"]["scope_status"],
        "scope unclassified",
        "{}",
        r.json
    );
    assert!(
        r.json["data"]["checks"][0].get("assessment").is_none(),
        "legacy check must not invent assessment: {}",
        r.json
    );
}

/// Fixture 5: mismatched linkage on claims → checks submit refused with receipt.
#[test]
fn fixture5_linkage_mismatch_refuses_submit() {
    let root = scratch("f5");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull(&root, "W005", None);
    submit_did(&root, "W005", &start, &end, &files);
    let (rev, hash, return_seq) = pack_linkage(&root, "W005");
    let r = ws(
        &root,
        &["checks", "assign", "--id", "W005", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);

    // pack_hash mismatch
    let bad = json!({
        "pack_id": "W005",
        "revision": rev,
        "pack_hash": "deadbeef_not_the_real_hash",
        "return_seq": return_seq,
        "claims": [{"id": "x", "status": "verified"}]
    });
    let path = write_claims(&root, "bad-hash.json", &bad);
    let r = ws(
        &root,
        &[
            "checks",
            "submit",
            "--id",
            "W005",
            "--outcome",
            "pass",
            "--claims-file",
            path.to_str().unwrap(),
            "--as",
            "claude-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "hash mismatch: {}", r.raw);
    assert!(
        r.raw.contains("pack_hash") || r.json["error"].as_str().unwrap_or("").contains("pack_hash"),
        "{}",
        r.raw
    );
    assert!(refusals_contain(&root, "pack_hash"));

    // revision mismatch
    let bad_rev = json!({
        "pack_id": "W005",
        "revision": rev + 99,
        "pack_hash": hash,
        "return_seq": return_seq,
        "claims": [{"claim": "y", "status": "verified"}]
    });
    let path = write_claims(&root, "bad-rev.json", &bad_rev);
    let r = ws(
        &root,
        &[
            "checks",
            "submit",
            "--id",
            "W005",
            "--outcome",
            "pass",
            "--claims-file",
            path.to_str().unwrap(),
            "--as",
            "claude-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "rev mismatch: {}", r.raw);
    assert!(refusals_contain(&root, "revision"));

    // return_seq mismatch
    let bad_seq = json!({
        "pack_id": "W005",
        "revision": rev,
        "pack_hash": hash,
        "return_seq": return_seq + 7,
        "claims": [{"id": "z", "status": "verified"}]
    });
    let path = write_claims(&root, "bad-seq.json", &bad_seq);
    let r = ws(
        &root,
        &[
            "checks",
            "submit",
            "--id",
            "W005",
            "--outcome",
            "pass",
            "--claims-file",
            path.to_str().unwrap(),
            "--as",
            "claude-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "seq mismatch: {}", r.raw);
    assert!(refusals_contain(&root, "return_seq"));

    // Pack still Checking (no successful submit).
    let r = ws(root.as_path(), &["packs", "inspect", "--id", "W005", "--json"]);
    assert_eq!(r.json["data"]["state"], "Checking", "{}", r.json);
}

/// Fixture 6: bogus / non-descendant landed commit → integrate refused; pack stays Accepted.
#[test]
fn fixture6_bogus_or_non_descendant_landed_refuses() {
    let root = scratch("f6");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull(&root, "W006", Some(&start));
    submit_did(&root, "W006", &start, &end, &files);
    let (rev, hash, return_seq) = pack_linkage(&root, "W006");
    let claims = json!({
        "pack_id": "W006",
        "revision": rev,
        "pack_hash": hash,
        "return_seq": return_seq,
        "claims": [{"id": "ok", "status": "verified"}]
    });
    let r = assign_and_submit_claims(&root, "W006", &claims);
    assert_eq!(r.status, 0, "{}", r.raw);
    accept(&root, "W006");

    // Bogus SHA
    let r = ws(
        &root,
        &[
            "packs",
            "integrate",
            "--id",
            "W006",
            "--landed-commit",
            "0000000000000000000000000000000000000000",
            "--base",
            &start,
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "bogus sha: {}", r.raw);
    assert!(refusals_contain(&root, "git commit not found") || refusals_contain(&root, "00000000"));

    // Non-descendant: orphan root commit that does not descend from start.
    let tip_before = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "--orphan", "orphan-w1"]);
    fs::write(root.join("orphan.txt"), "x\n").unwrap();
    git(&root, &["add", "orphan.txt"]);
    git(&root, &["commit", "-m", "orphan root"]);
    let orphan = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "-B", "w1-main", &tip_before]);

    let r = ws(
        &root,
        &[
            "packs",
            "integrate",
            "--id",
            "W006",
            "--landed-commit",
            &orphan,
            "--base",
            &start,
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "non-descendant: {}", r.raw);
    let err = format!("{}{}", r.json["error"], r.raw);
    assert!(
        err.contains("not a descendant") || err.contains("descendant"),
        "must name ancestry: {err}"
    );
    assert!(refusals_contain(&root, "descendant") || refusals_contain(&root, "landed"));

    let r = ws(root.as_path(), &["packs", "inspect", "--id", "W006", "--json"]);
    assert_eq!(
        r.json["data"]["state"], "Accepted",
        "must remain Accepted: {}",
        r.json
    );
}

fn assert_rebuild_and_views_match(root: &Path) {
    let gate = root.join(".ws/gate");
    let _ = fs::remove_dir_all(gate.join("packs"));
    let _ = fs::remove_dir_all(gate.join("workers"));
    let _ = fs::remove_file(gate.join("project.json"));
    let _ = fs::remove_file(gate.join("meta.json"));
    assert!(gate.join("events.jsonl").is_file());
    let r = ws(root, &["gate", "rebuild", "--json"]);
    assert_eq!(r.status, 0, "rebuild: {}", r.raw);
    let r = ws(root, &["gate", "verify", "--json"]);
    assert_eq!(r.status, 0, "verify: {}", r.raw);
    assert_eq!(
        r.json["data"]["views_match_log"], true,
        "WS-D6 views_match_log: {}",
        r.json
    );
}

fn to_accepted_verified(root: &Path, id: &str, start: &str, end: &str, files: &[String]) {
    create_issue_pull(root, id, Some(start));
    submit_did(root, id, start, end, files);
    let (rev, hash, return_seq) = pack_linkage(root, id);
    let claims = json!({
        "pack_id": id,
        "revision": rev,
        "pack_hash": hash,
        "return_seq": return_seq,
        "claims": [{"id": "geometry", "status": "verified"}]
    });
    let r = assign_and_submit_claims(root, id, &claims);
    assert_eq!(r.status, 0, "submit: {}", r.raw);
    accept(root, id);
}

/// Fix: landed_commit must contain returning_commit — base-as-landed and unrelated side branch refuse.
#[test]
fn fixture7_landed_must_contain_returning_commit() {
    let root = scratch("f7");
    book(&root);
    let (start, end, files) = seed_git(&root);
    to_accepted_verified(&root, "W007", &start, &end, &files);

    // Case A: --landed-commit <base> (empty of returned work) must refuse.
    let r = ws(
        &root,
        &[
            "packs",
            "integrate",
            "--id",
            "W007",
            "--landed-commit",
            &start,
            "--base",
            &start,
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "base-as-landed must refuse: {}", r.raw);
    let err = format!("{}{}", r.json["error"], r.raw);
    assert!(
        err.contains("returning_commit") || err.contains("does not contain"),
        "must name returning containment: {err}"
    );
    assert!(
        refusals_contain(&root, "returning_commit") || refusals_contain(&root, "does not contain"),
        "refusals receipt for base-as-landed"
    );

    // Case B: side-branch commit descended from base but not containing returning_commit.
    let tip = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "-B", "side-w1", &start]);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/side.rs"), "fn side() {}\n").unwrap();
    git(&root, &["add", "src/side.rs"]);
    git(&root, &["commit", "-m", "unrelated side"]);
    let side = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "-B", "w1-main", &tip]);

    let r = ws(
        &root,
        &[
            "packs",
            "integrate",
            "--id",
            "W007",
            "--landed-commit",
            &side,
            "--base",
            &start,
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "side-branch landed must refuse: {}", r.raw);
    let err = format!("{}{}", r.json["error"], r.raw);
    assert!(
        err.contains("returning_commit") || err.contains("does not contain"),
        "must name returning containment: {err}"
    );
    assert!(refusals_contain(&root, "returning_commit") || refusals_contain(&root, "does not contain"));

    let r = ws(root.as_path(), &["packs", "inspect", "--id", "W007", "--json"]);
    assert_eq!(r.json["data"]["state"], "Accepted", "must stay Accepted: {}", r.json);
}

/// Fix: require all 4 linkage fields, strict types, reject duplicate claim IDs.
#[test]
fn fixture8_claims_linkage_required_types_and_duplicate_ids() {
    let root = scratch("f8");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_issue_pull(&root, "W008", None);
    submit_did(&root, "W008", &start, &end, &files);
    let (rev, hash, return_seq) = pack_linkage(&root, "W008");
    let r = ws(
        &root,
        &["checks", "assign", "--id", "W008", "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);

    // Missing pack_id → exit 4 (schema).
    let missing = json!({
        "revision": rev,
        "pack_hash": hash,
        "return_seq": return_seq,
        "claims": [{"id": "x", "status": "verified"}]
    });
    let path = write_claims(&root, "missing-id.json", &missing);
    let r = ws(
        &root,
        &[
            "checks",
            "submit",
            "--id",
            "W008",
            "--outcome",
            "pass",
            "--claims-file",
            path.to_str().unwrap(),
            "--as",
            "claude-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 4, "missing pack_id → 4: {}", r.raw);
    assert!(
        r.raw.contains("pack_id") || r.json["error"].as_str().unwrap_or("").contains("pack_id"),
        "{}",
        r.raw
    );

    // Wrong-type pack_id (number) → exit 4.
    let bad_type = json!({
        "pack_id": 42,
        "revision": rev,
        "pack_hash": hash,
        "return_seq": return_seq,
        "claims": [{"id": "x", "status": "verified"}]
    });
    let path = write_claims(&root, "bad-type.json", &bad_type);
    let r = ws(
        &root,
        &[
            "checks",
            "submit",
            "--id",
            "W008",
            "--outcome",
            "pass",
            "--claims-file",
            path.to_str().unwrap(),
            "--as",
            "claude-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 4, "non-string pack_id → 4: {}", r.raw);
    assert!(
        r.raw.contains("pack_id") || r.json["error"].as_str().unwrap_or("").contains("pack_id"),
        "{}",
        r.raw
    );

    // Duplicate claim IDs → exit 4.
    let dup = json!({
        "pack_id": "W008",
        "revision": rev,
        "pack_hash": hash,
        "return_seq": return_seq,
        "claims": [
            {"id": "geometry", "status": "verified"},
            {"claim": "geometry", "status": "unproven"}
        ]
    });
    let path = write_claims(&root, "dup.json", &dup);
    let r = ws(
        &root,
        &[
            "checks",
            "submit",
            "--id",
            "W008",
            "--outcome",
            "pass",
            "--claims-file",
            path.to_str().unwrap(),
            "--as",
            "claude-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 4, "duplicate claim id → 4: {}", r.raw);
    assert!(
        r.raw.contains("duplicate") || r.json["error"].as_str().unwrap_or("").contains("duplicate"),
        "{}",
        r.raw
    );

    // Pack still Checking (no successful submit).
    let r = ws(root.as_path(), &["packs", "inspect", "--id", "W008", "--json"]);
    assert_eq!(r.json["data"]["state"], "Checking", "{}", r.json);
}

/// WS-D6: scoped verdicts + verified integrate rebuild cleanly with views_match_log.
#[test]
fn fixture9_wsd6_rebuild_after_verified_integrate() {
    let root = scratch("f9");
    book(&root);
    let (start, end, files) = seed_git(&root);
    to_accepted_verified(&root, "W009", &start, &end, &files);
    let r = ws(
        &root,
        &[
            "packs",
            "integrate",
            "--id",
            "W009",
            "--landed-commit",
            &end,
            "--base",
            &start,
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "integrate: {}", r.raw);
    assert_eq!(r.json["data"]["state"], "Integrated", "{}", r.json);

    assert_rebuild_and_views_match(&root);

    let r = ws(root.as_path(), &["packs", "inspect", "--id", "W009", "--json"]);
    assert_eq!(r.json["data"]["state"], "Integrated", "{}", r.json);
    assert_eq!(r.json["data"]["scope_status"], "verified", "{}", r.json);
    assert!(!r.json["data"]["landed_commit"].as_str().unwrap_or("").is_empty());
    assert!(!r.json["data"]["tree_hash"].as_str().unwrap_or("").is_empty());
    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(
        r.json["data"]["accepted_baseline"]["state"], "Integrated",
        "{}",
        r.json
    );
}

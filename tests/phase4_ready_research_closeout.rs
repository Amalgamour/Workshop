//! Phase 4: Catch 1 research baseline protection, ready-for-check,
//! Checking-before-review, --non-git integrate lockdown, W4b closeout.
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
        .expect("spawn");
    let stdout = String::from_utf8_lossy(&o.stdout).to_string();
    let stderr = String::from_utf8_lossy(&o.stderr).to_string();
    Run {
        status: o.status.code().unwrap_or(1),
        json: serde_json::from_str(&stdout).unwrap_or(Value::Null),
        raw: format!("{stdout}{stderr}"),
    }
}

static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn scratch(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ws-p4-{tag}-{}-{}-{}",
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
    git(root, &["config", "user.email", "p4@test"]);
    git(root, &["config", "user.name", "p4"]);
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
            "p4",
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
    for (id, caps) in [("builder-a", "builder"), ("check-1", "checker")] {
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

fn create_pack(root: &Path, id: &str, research: bool, start: Option<&str>) {
    let mut args = vec![
        "packs",
        "create",
        "--id",
        id,
        "--builder",
        "builder-a",
        "--checker",
        "check-1",
        "--objective",
        "p4",
        "--reason",
        "phase4",
        "--items",
        "w01:do it",
        "--as",
        "codex-prime",
        "--json",
    ];
    if research {
        args.push("--research");
    }
    if let Some(s) = start {
        args.push("--start");
        args.push(s);
    } else {
        args.push("--non-git");
    }
    let r = ws(root, &args);
    assert_eq!(r.status, 0, "create: {}", r.raw);
    if research {
        assert_eq!(r.json["data"]["pack"]["research"], true, "{}", r.json);
        assert_eq!(r.json["data"]["pack"]["kind"], "research", "{}", r.json);
    }
}

fn issue_pull_return(root: &Path, id: &str, start: &str, end: &str, files: &[String]) {
    let r = ws(
        root,
        &["packs", "issue", "--id", id, "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(
        root,
        &["packs", "pull", "--id", id, "--as", "builder-a", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let tip = root
        .join("workers/builder-a/assignment")
        .join(id)
        .join("RETURN.json");
    let mut body: Value = serde_json::from_str(&fs::read_to_string(&tip).unwrap()).unwrap();
    body["disposition"] = json!("Did");
    body["items"]["w01"]["done"] = json!(true);
    body["starting_commit"] = json!(start);
    body["returning_commit"] = json!(end);
    body["files_changed"] = json!(files);
    body["performance"] = json!({ "measurements": [], "notes": "" });
    body["explanation"] = json!("p4");
    body["why_approach"] = json!("phase4");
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
    (
        r.json["data"]["revision"].as_u64().unwrap_or(1),
        r.json["data"]["pack_hash"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        r.json["data"]["returns"]
            .as_array()
            .map(|a| a.len() as u64)
            .unwrap_or(0),
    )
}

fn check_pass(root: &Path, id: &str) {
    let r = ws(
        root,
        &["checks", "assign", "--id", id, "--as", "check-1", "--json"],
    );
    assert_eq!(r.status, 0, "assign: {}", r.raw);
    let (rev, hash, seq) = pack_linkage(root, id);
    let claims = json!({
        "pack_id": id,
        "revision": rev,
        "pack_hash": hash,
        "return_seq": seq,
        "claims": [{"id": "geometry", "status": "verified"}]
    });
    let path = root.join("claims.json");
    fs::write(&path, serde_json::to_string_pretty(&claims).unwrap()).unwrap();
    let r = ws(
        root,
        &[
            "checks",
            "submit",
            "--id",
            id,
            "--outcome",
            "pass",
            "--claims-file",
            path.to_str().unwrap(),
            "--as",
            "check-1",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "submit: {}", r.raw);
}

fn accept(root: &Path, id: &str) -> Run {
    ws(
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
    )
}

/// Catch 1: research accept + Retained preserve prior code accepted_baseline across rebuild/handoff.
#[test]
fn catch1_research_accept_retained_preserves_code_baseline() {
    let root = scratch("c1");
    book(&root);
    let (start, end, files) = seed_git(&root);

    // Engineering pack becomes the code baseline.
    create_pack(&root, "E001", false, Some(&start));
    issue_pull_return(&root, "E001", &start, &end, &files);
    check_pass(&root, "E001");
    let r = accept(&root, "E001");
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["skip_code_baseline"], false, "{}", r.json);
    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(r.json["data"]["accepted_baseline"]["pack_id"], "E001", "{}", r.json);
    let code_baseline = r.json["data"]["accepted_baseline"].clone();

    // Research pack: accept must NOT move code baseline; Retained keeps it.
    create_pack(&root, "R001", true, Some(&start));
    issue_pull_return(&root, "R001", &start, &end, &files);
    check_pass(&root, "R001");
    let r = accept(&root, "R001");
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["research"], true, "{}", r.json);
    assert_eq!(r.json["data"]["skip_code_baseline"], true, "{}", r.json);
    assert_eq!(
        r.json["data"]["accepted_baseline"]["pack_id"], "E001",
        "research accept must leave code baseline: {}",
        r.json
    );

    let r = ws(
        &root,
        &[
            "packs",
            "close-evidence",
            "--id",
            "R001",
            "--note",
            "retain finding",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["state"], "Retained", "{}", r.json);

    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(
        r.json["data"]["accepted_baseline"]["pack_id"],
        code_baseline["pack_id"],
        "{}",
        r.json
    );
    assert_eq!(r.json["data"]["accepted_baseline"]["state"], "Accepted", "{}", r.json);

    let r = ws(&root, &["handoff", "export", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(
        r.json["data"]["accepted_baseline"]["pack_id"], "E001",
        "handoff must show code baseline: {}",
        r.json
    );

    // Rebuild must preserve code baseline (not R001).
    let gate = root.join(".ws/gate");
    let _ = fs::remove_dir_all(gate.join("packs"));
    let _ = fs::remove_dir_all(gate.join("workers"));
    let _ = fs::remove_file(gate.join("project.json"));
    let _ = fs::remove_file(gate.join("meta.json"));
    let r = ws(&root, &["gate", "rebuild", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(&root, &["gate", "verify", "--json"]);
    assert_eq!(r.json["data"]["views_match_log"], true, "{}", r.json);
    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(
        r.json["data"]["accepted_baseline"]["pack_id"], "E001",
        "rebuild must keep code baseline: {}",
        r.json
    );
    let r = ws(root.as_path(), &["packs", "inspect", "--id", "R001", "--json"]);
    assert_eq!(r.json["data"]["state"], "Retained", "{}", r.json);
    assert_eq!(r.json["data"]["research"], true, "{}", r.json);
}

/// Catch 1 side-door: packs integrate on research pack must refuse (point to close-evidence).
#[test]
fn catch1_research_integrate_refused_points_to_close_evidence() {
    let root = scratch("c1-int");
    book(&root);
    let (start, end, files) = seed_git(&root);

    create_pack(&root, "E002", false, Some(&start));
    issue_pull_return(&root, "E002", &start, &end, &files);
    check_pass(&root, "E002");
    let r = accept(&root, "E002");
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(r.json["data"]["accepted_baseline"]["pack_id"], "E002", "{}", r.json);
    let code_baseline = r.json["data"]["accepted_baseline"].clone();

    create_pack(&root, "R002", true, Some(&start));
    issue_pull_return(&root, "R002", &start, &end, &files);
    check_pass(&root, "R002");
    let r = accept(&root, "R002");
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["skip_code_baseline"], true, "{}", r.json);

    // Side door: integrate must refuse research packs even with a valid landed commit.
    let r = ws(
        &root,
        &[
            "packs",
            "integrate",
            "--id",
            "R002",
            "--landed-commit",
            &end,
            "--base",
            &start,
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "research integrate must refuse: {}", r.raw);
    let err = format!("{}{}", r.json["error"], r.raw);
    assert!(
        err.contains("research") && err.contains("close-evidence"),
        "must name research + close-evidence: {err}"
    );
    let refusals = fs::read_to_string(root.join(".ws/gate/refusals.jsonl")).unwrap();
    assert!(
        refusals.contains("research") && refusals.contains("close-evidence"),
        "refusal receipt: {refusals}"
    );

    let r = ws(root.as_path(), &["packs", "inspect", "--id", "R002", "--json"]);
    assert_eq!(r.json["data"]["state"], "Accepted", "must stay Accepted: {}", r.json);

    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(
        r.json["data"]["accepted_baseline"]["pack_id"],
        code_baseline["pack_id"],
        "baseline unchanged: {}",
        r.json
    );

    // Rebuild must keep pack Accepted and code baseline E002.
    let gate = root.join(".ws/gate");
    let _ = fs::remove_dir_all(gate.join("packs"));
    let _ = fs::remove_dir_all(gate.join("workers"));
    let _ = fs::remove_file(gate.join("project.json"));
    let _ = fs::remove_file(gate.join("meta.json"));
    let r = ws(&root, &["gate", "rebuild", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(&root, &["projects", "status", "--json"]);
    assert_eq!(
        r.json["data"]["accepted_baseline"]["pack_id"], "E002",
        "rebuild baseline: {}",
        r.json
    );
    let r = ws(root.as_path(), &["packs", "inspect", "--id", "R002", "--json"]);
    assert_eq!(r.json["data"]["state"], "Accepted", "{}", r.json);
}

/// Ready-for-check lists Returned packs with next_actions wording; Checking before review.
#[test]
fn ready_for_check_and_checking_before_review() {
    let root = scratch("ready");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_pack(&root, "P1", false, Some(&start));
    issue_pull_return(&root, "P1", &start, &end, &files);

    let r = ws(&root, &["packs", "ready-for-check", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["count_ready"], 1, "{}", r.json);
    let ready = &r.json["data"]["ready"][0];
    assert_eq!(ready["pack_id"], "P1", "{}", r.json);
    assert_eq!(ready["readiness"], "ready", "{}", r.json);
    assert_eq!(ready["next_role"], "checker", "{}", r.json);
    assert_eq!(ready["checker"], "check-1", "{}", r.json);
    let next = ready["next"].as_str().unwrap_or("");
    assert!(
        next.contains("assign check") || next.contains("reject"),
        "reuse next_actions wording: {next}"
    );

    // Checking-before-review: submit while Returned must refuse.
    let (rev, hash, seq) = pack_linkage(&root, "P1");
    let claims = json!({
        "pack_id": "P1",
        "revision": rev,
        "pack_hash": hash,
        "return_seq": seq,
        "claims": [{"id": "x", "status": "verified"}]
    });
    let path = root.join("claims.json");
    fs::write(&path, serde_json::to_string_pretty(&claims).unwrap()).unwrap();
    let r = ws(
        &root,
        &[
            "checks",
            "submit",
            "--id",
            "P1",
            "--outcome",
            "pass",
            "--claims-file",
            path.to_str().unwrap(),
            "--as",
            "check-1",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "submit from Returned must refuse: {}", r.raw);
    assert!(
        r.raw.contains("Checking") || r.json["error"].as_str().unwrap_or("").contains("Checking"),
        "{}",
        r.raw
    );

    // After assign → Checking, ready moves to waiting; submit succeeds.
    let r = ws(
        &root,
        &["checks", "assign", "--id", "P1", "--as", "check-1", "--json"],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = ws(&root, &["packs", "ready-for-check", "--json"]);
    assert_eq!(r.json["data"]["count_ready"], 0, "{}", r.json);
    assert_eq!(r.json["data"]["waiting"][0]["pack_id"], "P1", "{}", r.json);
    assert!(
        r.json["data"]["waiting"][0]["next"]
            .as_str()
            .unwrap_or("")
            .contains("should submit"),
        "{}",
        r.json
    );
    let r = ws(
        &root,
        &[
            "checks",
            "submit",
            "--id",
            "P1",
            "--outcome",
            "pass",
            "--claims-file",
            path.to_str().unwrap(),
            "--as",
            "check-1",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "submit after Checking: {}", r.raw);
}

/// Phase 4: --non-git on packs integrate refused inside a Git workspace.
#[test]
fn nongit_integrate_refused_in_git_workspace() {
    let root = scratch("nongit");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_pack(&root, "G1", false, Some(&start));
    issue_pull_return(&root, "G1", &start, &end, &files);
    check_pass(&root, "G1");
    let r = accept(&root, "G1");
    assert_eq!(r.status, 0, "{}", r.raw);

    let r = ws(
        &root,
        &[
            "packs",
            "integrate",
            "--id",
            "G1",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 3, "must refuse --non-git in git repo: {}", r.raw);
    assert!(
        r.raw.contains("non-git") || r.json["error"].as_str().unwrap_or("").contains("non-git"),
        "{}",
        r.raw
    );
    let refusals = root.join(".ws/gate/refusals.jsonl");
    assert!(refusals.is_file());
    assert!(fs::read_to_string(&refusals).unwrap().contains("non-git"));
    let r = ws(root.as_path(), &["packs", "inspect", "--id", "G1", "--json"]);
    assert_eq!(r.json["data"]["state"], "Accepted", "{}", r.json);
}

/// W4b: closeout manifest includes verdicts, decisions route, cleanliness.
#[test]
fn w4b_closeout_manifest_and_cleanliness() {
    let root = scratch("w4b");
    book(&root);
    let (start, end, files) = seed_git(&root);
    create_pack(&root, "C1", false, Some(&start));
    issue_pull_return(&root, "C1", &start, &end, &files);
    check_pass(&root, "C1");
    let r = accept(&root, "C1");
    assert_eq!(r.status, 0, "{}", r.raw);

    let r = ws(
        &root,
        &[
            "knowledge",
            "create",
            "--id",
            "K1",
            "--question",
            "q",
            "--hypothesis",
            "h",
            "--experiment",
            "e",
            "--finding",
            "f",
            "--counterexample",
            "cx failed assumption",
            "--limitations",
            "lim",
            "--remaining",
            "rq",
            "--pack",
            "C1",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "knowledge: {}", r.raw);

    // Dirty-worktree assertion: untracked file must surface in cleanliness.
    let dirty_name = "w4b-dirty-marker.txt";
    fs::write(root.join(dirty_name), "intentional dirty for cleanliness proof\n").unwrap();

    let r = ws(
        &root,
        &[
            "handoff",
            "closeout",
            "--workbook",
            "repo:Workshop branch:work/cursor path:docs/",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "closeout: {}", r.raw);
    assert_eq!(r.json["data"]["kind"], "stage_closeout_manifest", "{}", r.json);
    assert!(
        r.json["data"]["tested_revisions"]
            .as_array()
            .map(|a| !a.is_empty())
            .unwrap_or(false),
        "{}",
        r.json
    );
    assert!(
        r.json["data"]["scoped_verdicts"]
            .as_array()
            .map(|a| !a.is_empty())
            .unwrap_or(false),
        "{}",
        r.json
    );
    assert_eq!(
        r.json["data"]["workbook_route"],
        "repo:Workshop branch:work/cursor path:docs/",
        "{}",
        r.json
    );
    assert!(
        r.json["data"]["counterexamples"]
            .as_array()
            .map(|a| !a.is_empty())
            .unwrap_or(false),
        "{}",
        r.json
    );
    assert_eq!(r.json["data"]["cleanliness"]["git_repo"], true, "{}", r.json);
    assert_eq!(
        r.json["data"]["cleanliness"]["clean"], false,
        "dirty worktree must report clean=false: {}",
        r.json
    );
    let dirty = r.json["data"]["cleanliness"]["dirty_paths"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(
        dirty.iter().any(|p| p.as_str().unwrap_or("").contains(dirty_name)),
        "dirty_paths must include {dirty_name}: {}",
        r.json
    );
    assert!(r.json["data"]["cleanliness"].get("branch").is_some(), "{}", r.json);
}

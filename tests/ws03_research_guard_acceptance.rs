//! WS03 Priority 2: binary acceptance for Catch-1 research baseline guard @ 16c945e4.
//! Drives the compiled `ws` binary through all four WS03 verification steps.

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
    Run {
        status: o.status.code().unwrap_or(1),
        json: serde_json::from_str(&stdout).unwrap_or(Value::Null),
        raw: format!("{stdout}{stderr}"),
    }
}

static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn scratch(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ws03-rg-{tag}-{}-{}-{}",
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
        "git {:?}: {}",
        args,
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn seed_git(root: &Path) -> (String, String, Vec<String>) {
    git(root, &["init"]);
    git(root, &["config", "user.email", "ws03@test"]);
    git(root, &["config", "user.name", "ws03"]);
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
            "ws03-research-guard",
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

fn create_code_pack(root: &Path, id: &str, start: &str) {
    let r = ws(
        root,
        &[
            "packs",
            "create",
            "--id",
            id,
            "--builder",
            "builder-a",
            "--checker",
            "claude-01",
            "--objective",
            "engineering",
            "--reason",
            "ws03",
            "--items",
            "w01:integrate",
            "--start",
            start,
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "create code {id}: {}", r.raw);
}

fn create_research_pack(root: &Path, id: &str, start: &str, spelling: &str) {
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
        "research spike",
        "--reason",
        "ws03",
        "--items",
        "w01:investigate",
        "--start",
        start,
    ];
    match spelling {
        "flag" => args.push("--research"),
        "kind" => {
            args.push("--kind");
            args.push("research");
        }
        other => panic!("unknown spelling {other}"),
    }
    args.extend(["--as", "codex-prime", "--json"]);
    let r = ws(root, &args);
    assert_eq!(r.status, 0, "create research {id} ({spelling}): {}", r.raw);
    assert_eq!(r.json["data"]["pack"]["research"], true, "{}", r.json);
    assert_eq!(r.json["data"]["pack"]["kind"], "research", "{}", r.json);
}

fn issue_pull_return(root: &Path, id: &str, start: &str, end: &str, files: &[String]) {
    let r = ws(
        root,
        &["packs", "issue", "--id", id, "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "issue {id}: {}", r.raw);
    let r = ws(
        root,
        &["packs", "pull", "--id", id, "--as", "builder-a", "--json"],
    );
    assert_eq!(r.status, 0, "pull {id}: {}", r.raw);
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
    body["explanation"] = json!("ws03");
    body["why_approach"] = json!("guard trial");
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
    assert_eq!(r.status, 0, "return {id}: {}", r.raw);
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

fn check_pass_with_claims(root: &Path, id: &str) {
    let r = ws(
        root,
        &["checks", "assign", "--id", id, "--as", "codex-prime", "--json"],
    );
    assert_eq!(r.status, 0, "assign {id}: {}", r.raw);
    assert_eq!(r.json["data"]["checker"], "claude-01", "{}", r.json);
    let (rev, hash, seq) = pack_linkage(root, id);
    let claims = json!({
        "pack_id": id,
        "revision": rev,
        "pack_hash": hash,
        "return_seq": seq,
        "claims": [{"id": "baseline-guard", "status": "verified"}]
    });
    let path = root.join(format!("claims-{id}.json"));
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
            "claude-01",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "check submit {id}: {}", r.raw);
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
            "ws03 accept",
            "--as",
            "codex-prime",
            "--json",
        ],
    )
}

fn integrate(root: &Path, id: &str, landed: &str, base: &str) -> Run {
    ws(
        root,
        &[
            "packs",
            "integrate",
            "--id",
            id,
            "--landed-commit",
            landed,
            "--base",
            base,
            "--replay-note",
            "ws03 integrate",
            "--as",
            "codex-prime",
            "--json",
        ],
    )
}

fn baseline(root: &Path) -> Value {
    let r = ws(root, &["projects", "status", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    r.json["data"]["accepted_baseline"].clone()
}

fn count_integrate_events(events: &str) -> usize {
    events
        .lines()
        .filter(|l| l.contains("\"kind\":\"pack.integrate\""))
        .count()
}

fn gate_rebuild_verify(root: &Path) {
    let gate = root.join(".ws/gate");
    let _ = fs::remove_dir_all(gate.join("packs"));
    let _ = fs::remove_dir_all(gate.join("workers"));
    let _ = fs::remove_file(gate.join("project.json"));
    let _ = fs::remove_file(gate.join("meta.json"));
    let r = ws(root, &["gate", "rebuild", "--json"]);
    assert_eq!(r.status, 0, "rebuild: {}", r.raw);
    let r = ws(root, &["gate", "verify", "--json"]);
    assert_eq!(r.json["data"]["views_match_log"], true, "{}", r.json);
}

#[test]
fn ws03_research_guard_full_binary_acceptance() {
    let root = scratch("full");
    book(&root);
    let (start, end, files) = seed_git(&root);

    // (1) Integrated code pack establishes accepted_baseline + HEAD witness.
    create_code_pack(&root, "CODE1", &start);
    issue_pull_return(&root, "CODE1", &start, &end, &files);
    check_pass_with_claims(&root, "CODE1");
    let r = accept(&root, "CODE1");
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["skip_code_baseline"], false, "{}", r.json);
    let r = integrate(&root, "CODE1", &end, &start);
    assert_eq!(r.status, 0, "integrate CODE1: {}", r.raw);
    assert_eq!(r.json["data"]["state"], "Integrated", "{}", r.json);
    let code_baseline = baseline(&root);
    assert_eq!(code_baseline["pack_id"], "CODE1", "{}", code_baseline);
    let head_after_code = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(head_after_code, end);

  // (2) Research packs: --research and --kind research; baseline unchanged after each accept.
    for (id, spelling) in [("R-FLAG", "flag"), ("R-KIND", "kind")] {
        create_research_pack(&root, id, &start, spelling);
        issue_pull_return(&root, id, &start, &end, &files);
        check_pass_with_claims(&root, id);
        let r = accept(&root, id);
        assert_eq!(r.status, 0, "accept {id}: {}", r.raw);
        assert_eq!(r.json["data"]["research"], true, "{}", r.json);
        assert_eq!(r.json["data"]["skip_code_baseline"], true, "{}", r.json);
        let now = baseline(&root);
        assert_eq!(
            now["pack_id"], code_baseline["pack_id"],
            "research accept must preserve code baseline: now={now} code={code_baseline}"
        );
        assert_eq!(
            now, code_baseline,
            "accepted_baseline must be identical after research {id}"
        );
    }

    // (3) Ordinary integrate on accepted research pack R-KIND must refuse (exit 3).
    let events_before = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    let integrate_before = count_integrate_events(&events_before);
    let r = integrate(&root, "R-KIND", &end, &start);
    assert_eq!(r.status, 3, "research integrate must refuse: {}", r.raw);
    let err = format!("{}{}", r.json["error"], r.raw);
    assert!(
        err.contains("research") && err.contains("close-evidence"),
        "refusal must direct to close-evidence: {err}"
    );
    let refusals = fs::read_to_string(root.join(".ws/gate/refusals.jsonl")).unwrap();
    assert!(
        refusals.contains("research") && refusals.contains("close-evidence"),
        "refusal receipt: {refusals}"
    );
    let events_after = fs::read_to_string(root.join(".ws/gate/events.jsonl")).unwrap();
    assert_eq!(
        count_integrate_events(&events_after),
        integrate_before,
        "no pack.integrate event on refused research integrate"
    );
    let r = ws(&root, &["packs", "inspect", "--id", "R-KIND", "--json"]);
    assert_eq!(r.json["data"]["state"], "Accepted", "{}", r.json);
    assert_eq!(baseline(&root), code_baseline);

    // (4) close-evidence → Retained; baseline survives rebuild, export, closeout.
    let r = ws(
        &root,
        &[
            "packs",
            "close-evidence",
            "--id",
            "R-KIND",
            "--note",
            "retain ws03 finding",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["state"], "Retained", "{}", r.json);
    assert_eq!(baseline(&root), code_baseline);

    gate_rebuild_verify(&root);
    assert_eq!(baseline(&root), code_baseline);
    let r = ws(&root, &["handoff", "export", "--json"]);
    assert_eq!(r.status, 0, "{}", r.raw);
    assert_eq!(r.json["data"]["accepted_baseline"]["pack_id"], "CODE1", "{}", r.json);
    let r = ws(
        &root,
        &[
            "handoff",
            "closeout",
            "--workbook",
            "repo:Workshop branch:work/cursor",
            "--json",
        ],
    );
    assert_eq!(r.status, 0, "closeout: {}", r.raw);
    assert_eq!(baseline(&root), code_baseline);

    // Legitimate code pack integration still works after research closeout.
    fs::write(root.join("src/b.rs"), "fn b() {}\n").unwrap();
    git(&root, &["add", "src/b.rs"]);
    git(&root, &["commit", "-m", "add b"]);
    let end2 = git(&root, &["rev-parse", "HEAD"]);
    create_code_pack(&root, "CODE2", &start);
    issue_pull_return(
        &root,
        "CODE2",
        &start,
        &end2,
        &["src/a.rs".into(), "src/b.rs".into()],
    );
    check_pass_with_claims(&root, "CODE2");
    let r = accept(&root, "CODE2");
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = integrate(&root, "CODE2", &end2, &start);
    assert_eq!(r.status, 0, "integrate CODE2: {}", r.raw);

    // Unrelated ancestry still fails integrate.
    let tip = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "--orphan", "orphan-ws03"]);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/orphan.rs"), "x\n").unwrap();
    git(&root, &["add", "src/orphan.rs"]);
    git(&root, &["commit", "-m", "orphan side"]);
    let orphan = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "-B", "ws03-main", &tip]);

    create_code_pack(&root, "CODE3", &start);
    issue_pull_return(
        &root,
        "CODE3",
        &start,
        &end2,
        &["src/a.rs".into(), "src/b.rs".into()],
    );
    check_pass_with_claims(&root, "CODE3");
    let r = accept(&root, "CODE3");
    assert_eq!(r.status, 0, "{}", r.raw);
    let r = integrate(&root, "CODE3", &orphan, &start);
    assert_eq!(r.status, 3, "unrelated ancestry: {}", r.raw);
    let err = format!("{}{}", r.json["error"], r.raw);
    assert!(
        err.contains("descendant") || err.contains("returning_commit") || err.contains("contain"),
        "must refuse bad ancestry: {err}"
    );
}
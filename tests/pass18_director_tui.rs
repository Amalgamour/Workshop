//! Pass 18: Director TUI views (Codex 10.1–10.4) on the guided session.
//! Views read the gate Store / event log (WS-D6); JSON CLI stays official.
//! Pass 17b: usage/paid markers follow Director Dec 16 rulings (not "not yet ruled").
//! Real tests — remove the feature and these fail.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use workstation::prompt::VecPrompt;
use workstation::session::{run_with, SessionOpts};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_ws")
}

static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn scratch() -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ws-p18-{}-{}-{}",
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

fn ws(root: &Path, args: &[&str]) -> (i32, String) {
    let o = Command::new(bin())
        .current_dir(root)
        .env("WORKSTATION_ROOT", root)
        .args(args)
        .output()
        .expect("spawn ws");
    let raw = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    (o.status.code().unwrap_or(1), raw)
}

fn seed_gate_book(root: &Path) {
    let (st, raw) = ws(
        root,
        &[
            "init",
            "--project-name",
            "p18-director",
            "--person",
            "codex-prime",
            "--prime",
            "codex-prime",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(st, 0, "init: {raw}");
    let (st, raw) = ws(
        root,
        &[
            "projects",
            "set-objective",
            "--text",
            "Stage 0.5 Director views",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(st, 0, "objective: {raw}");
    for (id, caps) in [("grok-01", "builder"), ("claude-01", "checker")] {
        let (st, raw) = ws(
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
        assert_eq!(st, 0, "register {id}: {raw}");
    }
    let (st, raw) = ws(
        root,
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
            "inspect me",
            "--reason",
            "pass 18",
            "--items",
            "w01:do the thing",
            "--non-git",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(st, 0, "create: {raw}");
    let (st, raw) = ws(
        root,
        &["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"],
    );
    assert_eq!(st, 0, "issue: {raw}");
    let (st, raw) = ws(
        root,
        &["packs", "pull", "--id", "A001", "--as", "grok-01", "--json"],
    );
    assert_eq!(st, 0, "pull: {raw}");
    let (st, raw) = ws(
        root,
        &[
            "packs",
            "question",
            "--id",
            "A001",
            "--text",
            "which prism owns the point?",
            "--as",
            "grok-01",
            "--json",
        ],
    );
    assert_eq!(st, 0, "question: {raw}");
    let qid = {
        let v: serde_json::Value = serde_json::from_str(
            raw.lines()
                .find(|l| l.trim_start().starts_with('{'))
                .unwrap_or("{}"),
        )
        .unwrap_or(serde_json::Value::Null);
        v["data"]["question"]["qid"]
            .as_str()
            .unwrap_or("Q0001")
            .to_string()
    };
    let (st, raw) = ws(
        root,
        &[
            "packs",
            "escalate",
            "--qid",
            &qid,
            "--why",
            "needs Matthew",
            "--as",
            "codex-prime",
            "--json",
        ],
    );
    assert_eq!(st, 0, "escalate: {raw}");
}

fn session_out(root: &Path, cmds: &[&str]) -> String {
    let mut lines = vec!["yes".to_string(), "no".to_string()];
    for c in cmds {
        lines.push((*c).to_string());
    }
    lines.push("quit".to_string());
    let mut pr = VecPrompt::new(lines);
    run_with(root, SessionOpts::default(), &mut pr).expect("session");
    pr.out.join("\n")
}

#[test]
fn show_projects_lists_active_project_and_workers() {
    let root = scratch();
    seed_gate_book(&root);
    let out = session_out(&root, &["show projects"]);
    assert!(
        out.to_ascii_lowercase().contains("director")
            || out.contains("p18-director")
            || out.contains("Stage 0.5"),
        "must show project: {out}"
    );
    assert!(
        out.contains("grok-01") && out.contains("claude-01"),
        "must list workers: {out}"
    );
    assert!(
        out.contains("not wired (Director ruling Dec 16)")
            || out.contains("deferred (Director ruling Dec 16)"),
        "usage/paid markers must follow Director Dec 16 ruling: {out}"
    );
}

#[test]
fn show_workers_is_director_active_workers_view() {
    let root = scratch();
    seed_gate_book(&root);
    let out = session_out(&root, &["show workers"]);
    assert!(out.contains("grok-01"), "{out}");
    assert!(
        out.to_ascii_lowercase().contains("builder")
            || out.to_ascii_lowercase().contains("capabilit"),
        "{out}"
    );
}

#[test]
fn show_assignment_inspects_pack() {
    let root = scratch();
    seed_gate_book(&root);
    let out = session_out(&root, &["show assignment A001"]);
    assert!(out.contains("A001"), "{out}");
    assert!(
        out.contains("inspect me") || out.contains("Issued") || out.contains("Claimed"),
        "must show assignment detail: {out}"
    );
    assert!(out.contains("grok-01") || out.contains("builder"), "{out}");
}

#[test]
fn show_questions_and_returns() {
    let root = scratch();
    seed_gate_book(&root);
    let out = session_out(&root, &["show questions", "show returns"]);
    assert!(
        out.contains("which prism owns the point?") || out.contains("Q000"),
        "must show question text: {out}"
    );
    // Returns list may be empty before a Did — view must still render.
    assert!(
        out.to_ascii_lowercase().contains("return"),
        "returns view must render: {out}"
    );
}

#[test]
fn show_decisions_reviews_open_escalations() {
    let root = scratch();
    seed_gate_book(&root);
    let out = session_out(&root, &["show decisions"]);
    assert!(
        out.contains("D000") || out.to_ascii_lowercase().contains("open"),
        "must review decisions: {out}"
    );
    assert!(
        out.contains("needs Matthew") || out.contains("prism") || out.contains("escalat"),
        "{out}"
    );
}

#[test]
fn director_overview_command() {
    let root = scratch();
    seed_gate_book(&root);
    let out = session_out(&root, &["director"]);
    assert!(
        out.contains("grok-01") || out.contains("A001") || out.contains("Stage 0.5"),
        "director overview: {out}"
    );
    assert!(
        out.contains("not wired (Director ruling Dec 16)")
            || out.contains("deferred (Director ruling Dec 16)"),
        "usage/paid markers must follow Director Dec 16 ruling: {out}"
    );
}

#[test]
fn help_lists_director_views() {
    let root = scratch();
    seed_gate_book(&root);
    let out = session_out(&root, &["help"]);
    let low = out.to_ascii_lowercase();
    assert!(low.contains("show projects") || low.contains("director"), "{out}");
    assert!(low.contains("show assignment") || low.contains("assignment"), "{out}");
    assert!(low.contains("show questions") || low.contains("questions"), "{out}");
    assert!(low.contains("show decisions") || low.contains("decisions"), "{out}");
}

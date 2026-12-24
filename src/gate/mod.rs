//! Worldcraft Stage 0.5 gate: Workstation as record and gate (Director Dec 15).
//! Matthew relays worker prompts for tomorrow (stopgap). Launch/stop of processes
//! is a later pass — worker *identities* and assignment state live here now.
//!
//! All commands accept `--json` for machine-readable output and use stable exit
//! codes via [`ExitCode`].

mod assignment_review;
mod store;

use crate::log::Res;
use crate::Args;
use serde_json::{json, Value};
use std::io::{self, Write};
use std::path::Path;
use std::process;

pub use assignment_review::{
    assignment_review, enrich_with_prior_response, format_human, CODE_GENERIC_WORKFLOW,
    CODE_REPEATED_ITEM, CODE_SHORT_LIST, SHORT_LIST_THRESHOLD,
};
pub use store::{
    provider_usage_hook, Store, PAID_LIMIT_DEFERRED, USAGE_NOT_WIRED,
};

/// Stable process exit codes for the gate (section 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ExitCode {
    Ok = 0,
    Error = 1,
    NotFound = 2,
    Refused = 3,
    Invalid = 4,
    /// Check / verification failed (trap 1: pass/fail in exit code).
    CheckFail = 5,
    /// Idempotent retry / already in that state (Pass 3; see EXIT-CODES.md).
    AlreadyDone = 6,
}

impl ExitCode {
    pub fn as_i32(self) -> i32 {
        self as i32
    }
}

pub fn is_gate_command(c: &str) -> bool {
    matches!(
        c,
        "workers"
            | "packs"
            | "projects"
            | "returns"
            | "checks"
            | "knowledge"
            | "events"
            | "handoff"
            | "gate"
            | "blockers"
            | "decisions"
            | "approvals"
    )
}

/// Run a gate command. On JSON mode, prints one JSON object to stdout.
/// Returns Ok(()) on success; Err strings are mapped by the caller to exit codes
/// when using [`run_gate_main`].
pub fn run(root: &Path, c: &str, a: &Args, who: &str) -> Result<(), (ExitCode, String)> {
    let want_json = a.flag("json").is_some();
    let result = dispatch(root, c, a, who);
    match result {
        Ok(data) => {
            // Trap 1: a completed check with outcome fail still returns structured
            // data, but exit code must be non-zero (CheckFail = 5).
            let check_fail = data
                .pointer("/check/outcome")
                .and_then(|v| v.as_str())
                == Some("fail");
            if check_fail {
                emit(
                    want_json,
                    false,
                    c,
                    data,
                    Some((&ExitCode::CheckFail, "check failed")),
                );
                Err((ExitCode::CheckFail, "check failed".into()))
            } else {
                emit(want_json, true, c, data, None);
                Ok(())
            }
        }
        Err((code, msg)) => {
            if code == ExitCode::Refused {
                let sub = a.pos.first().map(|s| s.as_str()).unwrap_or("");
                let pack_id = a.flag("id").or_else(|| a.flag("qid"));
                let _ = store::append_refusal_receipt(
                    root,
                    who,
                    &format!("{c} {sub}"),
                    pack_id,
                    &msg,
                );
            }
            emit(want_json, false, c, json!({}), Some((&code, &msg)));
            Err((code, msg))
        }
    }
}

fn emit(want_json: bool, ok: bool, command: &str, data: Value, err: Option<(&ExitCode, &str)>) {
    if want_json {
        let mut obj = json!({
            "ok": ok,
            "command": command,
            "data": data,
        });
        if let Some((code, msg)) = err {
            obj["error"] = json!(msg);
            obj["exit_code"] = json!(code.as_i32());
            obj["code"] = json!(match code {
                ExitCode::Ok => "ok",
                ExitCode::Error => "error",
                ExitCode::NotFound => "not_found",
                ExitCode::Refused => "refused",
                ExitCode::Invalid => "invalid",
                ExitCode::CheckFail => "check_fail",
                ExitCode::AlreadyDone => "already_done",
            });
        }
        println!("{}", serde_json::to_string_pretty(&obj).unwrap_or_else(|_| "{}".into()));
    } else if let Some((_, msg)) = err {
        let _ = writeln!(io::stderr(), "workstation: {msg}");
    } else if !data.is_null() {
        println!("{}", serde_json::to_string_pretty(&data).unwrap_or_else(|_| data.to_string()));
    }
}

fn need_who(who: &str) -> Result<(), (ExitCode, String)> {
    if who.is_empty() {
        Err((
            ExitCode::Invalid,
            "missing --as <name> (or WORKSTATION_AS)".into(),
        ))
    } else {
        Ok(())
    }
}

fn dispatch(root: &Path, c: &str, a: &Args, who: &str) -> Result<Value, (ExitCode, String)> {
    // W2: never silently ignore unknown --flags (false-success hazard).
    assert_known_gate_flags(c, a)?;
    let mut store = Store::open(root).map_err(|e| (ExitCode::Error, e))?;
    match c {
        "gate" => {
            let sub = a.pos.first().map(|s| s.as_str()).unwrap_or("status");
            match sub {
                "status" => Ok(store.project_status()),
                "verify" => store.verify().map(|v| v).map_err(|e| (ExitCode::Error, e)),
                // Director t1007u: wipe packs/workers/meta views and rebuild from events.jsonl.
                "rebuild" => store.rebuild_views().map_err(map_store_err),
                _ => Err((ExitCode::Invalid, format!("unknown gate subcommand: {sub}"))),
            }
        }
        "projects" => {
            let sub = a.pos.first().map(|s| s.as_str()).unwrap_or("status");
            match sub {
                "status" | "open" => Ok(store.project_status()),
                "cost" => Ok(store.project_cost()),
                // Pass 17b / 10.9: hand-record a cost into the gate log ledger.
                "cost-record" => {
                    need_who(who)?;
                    let amount = a.req_flag("amount")?;
                    let unit = a.req_flag("unit")?;
                    let why = a.req_flag("why")?;
                    let source = a.flag("source").unwrap_or("manual");
                    let worker = a.flag("worker");
                    store
                        .cost_record(who, amount, unit, why, source, worker)
                        .map_err(map_store_err)
                }
                "pause" => {
                    need_who(who)?;
                    let why = a.req_flag("why")?;
                    store.project_pause(who, why).map_err(map_store_err)
                }
                "resume" => {
                    need_who(who)?;
                    let why = a.req_flag("why")?;
                    store.project_resume(who, why).map_err(map_store_err)
                }
                "set-limits" => {
                    need_who(who)?;
                    let max_workers = a.flag("max-workers").and_then(|s| s.parse().ok());
                    let max_failed = a
                        .flag("max-failed-attempts")
                        .and_then(|s| s.parse().ok());
                    let max_auto_retries = a.flag("max-auto-retries").and_then(|s| s.parse().ok());
                    let max_events = a.flag("max-events").and_then(|s| s.parse().ok());
                    let require_approval = a.flag("require-approval");
                    store
                        .project_set_limits(
                            who,
                            max_workers,
                            max_failed,
                            max_auto_retries,
                            max_events,
                            require_approval,
                        )
                        .map_err(map_store_err)
                }
                "set-objective" => {
                    need_who(who)?;
                    let text = a.req_flag("text")?;
                    store
                        .project_set_objective(who, text)
                        .map_err(map_store_err)
                }
                "set-protected-paths" => {
                    need_who(who)?;
                    let paths = a.req_flag("paths")?;
                    store
                        .project_set_protected_paths(who, paths)
                        .map_err(map_store_err)
                }
                _ => Err((ExitCode::Invalid, format!("unknown projects subcommand: {sub}"))),
            }
        }
        "workers" => {
            let sub = a.pos.first().map(|s| s.as_str()).unwrap_or("list");
            match sub {
                "list" => Ok(store.workers_list()),
                "status" => {
                    let id = a.flag("id").or_else(|| a.pos.get(1).map(|s| s.as_str()));
                    store.workers_status(id).map_err(|e| (ExitCode::NotFound, e))
                }
                "register" => {
                    need_who(who)?;
                    let id = a
                        .flag("id")
                        .or_else(|| a.pos.get(1).map(|s| s.as_str()))
                        .ok_or((ExitCode::Invalid, "workers register needs --id".into()))?;
                    let model = a.flag("model").unwrap_or("unspecified");
                    let provider = a.flag("provider").unwrap_or("unspecified");
                    let caps = a.flag("capabilities").unwrap_or("builder");
                    let mut extra = json!({});
                    if let Some(v) = a.flag("executable") {
                        extra["executable"] = json!(v);
                    }
                    if let Some(v) = a.flag("version") {
                        extra["version"] = json!(v);
                    }
                    if let Some(v) = a.flag("cwd") {
                        extra["cwd"] = json!(v);
                    }
                    if let Some(v) = a.flag("branch") {
                        extra["branch"] = json!(v);
                    }
                    if a.flag("can-resume").is_some() {
                        extra["can_resume"] = json!(true);
                    }
                    if a.flag("needs-human").is_some() {
                        extra["needs_human"] = json!(true);
                    }
                    store
                        .workers_register(who, id, model, provider, caps, &extra)
                        .map_err(map_store_err)
                }
                "set-state" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let state = a.req_flag("state")?;
                    store
                        .workers_set_state(who, id, state)
                        .map_err(map_store_err)
                }
                "message" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let text = a.req_flag("text")?;
                    store
                        .workers_message(who, id, text)
                        .map_err(map_store_err)
                }
                "ensure-layout" => {
                    let id = a.req_flag("id")?;
                    store.workers_ensure_layout(id).map_err(map_store_err)
                }
                "cleanup" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    store.workers_cleanup(who, id).map_err(map_store_err)
                }
                // Pass 17 / 10.8: Director revokes capabilities.
                "revoke" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let caps = a.flag("capabilities").unwrap_or("*");
                    store.workers_revoke(who, id, caps).map_err(map_store_err)
                }
                // Codex §3 process control (Pass 9). `dispatch` aliases `launch`.
                // Pass 13: optional --pack pins which assignment is handed to the process.
                "launch" | "dispatch" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let pack = a.flag("pack");
                    store
                        .workers_launch(who, id, pack)
                        .map_err(map_store_err)
                }
                "stop" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    store.workers_stop(who, id).map_err(map_store_err)
                }
                // Pass 12 / Codex §2+§10: pause one worker with why (distinct from project pause).
                "pause" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let why = a.req_flag("why")?;
                    store.workers_pause(who, id, why).map_err(map_store_err)
                }
                "resume" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    store.workers_resume(who, id).map_err(map_store_err)
                }
                // Pass 12 / 2.4: surface registered capabilities.
                "capabilities" => {
                    let id = a.flag("id").or_else(|| a.pos.get(1).map(|s| s.as_str()));
                    store.workers_capabilities(id).map_err(map_store_err)
                }
                // Pass 17b / 10.9: worker reports a cost into the gate ledger.
                "cost-report" => {
                    need_who(who)?;
                    let amount = a.req_flag("amount")?;
                    let unit = a.req_flag("unit")?;
                    let why = a.req_flag("why")?;
                    store
                        .cost_record(who, amount, unit, why, "worker_report", Some(who))
                        .map_err(map_store_err)
                }
                _ => Err((ExitCode::Invalid, format!("unknown workers subcommand: {sub}"))),
            }
        }
        "packs" => {
            let sub = a.pos.first().map(|s| s.as_str()).ok_or((
                ExitCode::Invalid,
                "packs needs a subcommand (create|issue|pull|question|answer|escalate|pause|resume|reject|accept|integrate|close-evidence|ready-for-check|supersede|set-priority|inspect|validate|review|review-respond|versions)".into(),
            ))?;
            match sub {
                "create" => {
                    need_who(who)?;
                    let mut extra = json!({});
                    let mut id = a.flag("id").unwrap_or("").to_string();
                    let mut builder = a.flag("builder").unwrap_or("").to_string();
                    let mut checker = a.flag("checker").unwrap_or("").to_string();
                    let mut objective = a.flag("objective").unwrap_or("").to_string();
                    let mut reason = a.flag("reason").unwrap_or("").to_string();
                    let mut items = a
                        .flag("items")
                        .unwrap_or("w01:investigate")
                        .to_string();
                    if let Some(path) = a.flag("from-file") {
                        let loaded = load_pack_create_from_file(path)?;
                        if id.is_empty() {
                            id = loaded.id;
                        }
                        if builder.is_empty() {
                            builder = loaded.builder;
                        }
                        if checker.is_empty() {
                            checker = loaded.checker;
                        }
                        if objective.is_empty() {
                            objective = loaded.objective;
                        }
                        if reason.is_empty() {
                            reason = loaded.reason;
                        }
                        if a.flag("items").is_none() && !loaded.items.is_empty() {
                            items = loaded.items;
                        }
                        if let Some(obj) = loaded.extra.as_object() {
                            for (k, v) in obj {
                                extra[k] = v.clone();
                            }
                        }
                    }
                    if id.is_empty() {
                        return Err((ExitCode::Invalid, "missing --id (or from-file id)".into()));
                    }
                    if builder.is_empty() {
                        return Err((
                            ExitCode::Invalid,
                            "missing --builder (or from-file builder)".into(),
                        ));
                    }
                    if checker.is_empty() {
                        return Err((
                            ExitCode::Invalid,
                            "missing --checker (or from-file checker)".into(),
                        ));
                    }
                    if objective.is_empty() {
                        return Err((
                            ExitCode::Invalid,
                            "missing --objective (or from-file objective)".into(),
                        ));
                    }
                    for (flag, key) in [
                        ("predecessor", "predecessor"),
                        ("priority", "priority"),
                        ("acceptance", "acceptance"),
                        ("core-designs", "core_designs"),
                        ("governing-rules", "governing_rules"),
                        ("fixtures", "fixtures"),
                        ("required-outputs", "required_outputs"),
                        ("failure-cases", "failure_cases"),
                        ("stop-conditions", "stop_conditions"),
                        ("return-route", "return_route"),
                        ("branch", "branch"),
                        ("start", "starting_revision"),
                        ("file-permissions", "file_permissions"),
                    ] {
                        if let Some(v) = a.flag(flag) {
                            extra[key] = json!(v);
                        }
                    }
                    if a.flag("non-git").is_some() {
                        extra["non_git"] = json!(true);
                    }
                    if a.flag("research").is_some() {
                        extra["research"] = json!(true);
                        extra["kind"] = json!("research");
                    }
                    if let Some(k) = a.flag("kind") {
                        extra["kind"] = json!(k);
                        if k == "research" {
                            extra["research"] = json!(true);
                        }
                    }
                    store
                        .packs_create(
                            who, &id, &builder, &checker, &objective, &reason, &items, &extra,
                        )
                        .map_err(map_store_err)
                }
                "ready-for-check" => Ok(store.packs_ready_for_check()),
                "supersede" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let successor = a.req_flag("successor")?;
                    store
                        .packs_supersede(who, id, successor)
                        .map_err(map_store_err)
                }
                "issue" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    store.packs_issue(who, id).map_err(map_store_err)
                }
                "pull" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    store.packs_pull(root, who, id).map_err(map_store_err)
                }
                "question" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let text = a.req_flag("text")?;
                    store.packs_question(who, id, text).map_err(map_store_err)
                }
                "answer" => {
                    need_who(who)?;
                    let qid = a.req_flag("qid")?;
                    let text = a.req_flag("text")?;
                    store.packs_answer(who, qid, text).map_err(map_store_err)
                }
                // Pass 17 / 6.7: escalate unanswered question to Director (open decision).
                "escalate" => {
                    need_who(who)?;
                    let qid = a.req_flag("qid")?;
                    let why = a.req_flag("why")?;
                    store.packs_escalate(who, qid, why).map_err(map_store_err)
                }
                "pause" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    store.packs_pause(who, id).map_err(map_store_err)
                }
                "resume" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    store.packs_resume(who, id).map_err(map_store_err)
                }
                "inspect" | "list" => {
                    let id = a.flag("id");
                    // Pass 11: missing pack → exit 2 + ok:false (never ok:true with error body).
                    store.packs_inspect(id).map_err(map_store_err)
                }
                // Pass 12 / 2.8: validate pack shape before issue.
                "validate" => {
                    let id = a.req_flag("id")?;
                    store.packs_validate(id).map_err(map_store_err)
                }
                // WS04: read-only draft assignment review (L2 advisory; never writes).
                "review" => {
                    let id = a.req_flag("id")?;
                    let data = store.packs_review(id).map_err(map_store_err)?;
                    // Human text on stderr (Worldcraft helper shape); JSON keeps codes in data.
                    if a.flag("json").is_none() {
                        let human = format_human(&data["assignment_review"]);
                        if !human.is_empty() {
                            let _ = writeln!(io::stderr(), "{human}");
                        }
                    }
                    Ok(data)
                }
                // WS04: explicit Prime response — expand|split|retain + why (one event).
                "review-respond" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let decision = a.req_flag("decision")?;
                    let why = a.req_flag("why")?;
                    store
                        .packs_review_respond(who, id, decision, why)
                        .map_err(map_store_err)
                }
                // Pass 12 / 5.22: list old pack versions (revision history).
                "versions" | "history" => {
                    let id = a.req_flag("id")?;
                    store.packs_versions(id).map_err(map_store_err)
                }
                "reject" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let why = a.req_flag("why")?;
                    store.packs_reject(who, id, why).map_err(map_store_err)
                }
                // Pass 15 / 1.3: Prime accept (Checked → Accepted); never auto on return.
                "accept" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let note = a.flag("note").or_else(|| a.flag("why")).unwrap_or("");
                    store.packs_accept(who, id, note).map_err(map_store_err)
                }
                // Pass 15 / 1.3: Prime integrate (Accepted → Integrated).
                // W1: Git-verified integrate + optional --evidence-only close.
                "integrate" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let note = a.flag("note").or_else(|| a.flag("why")).unwrap_or("");
                    let evidence_only = a.flag("evidence-only").is_some()
                        || a.flag("evidence_only").is_some();
                    let opts = store::IntegrateOpts {
                        landed_commit: a.flag("landed-commit").or_else(|| a.flag("landed_commit")),
                        base: a.flag("base"),
                        repo: a.flag("repo"),
                        replay_note: a.flag("replay-note").or_else(|| a.flag("replay_note")),
                        non_git: a.flag("non-git").is_some() || a.flag("non_git").is_some(),
                        evidence_only,
                    };
                    store
                        .packs_integrate(who, id, note, opts)
                        .map_err(map_store_err)
                }
                // W1: distinct evidence-only close (Accepted → Retained).
                "close-evidence" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let note = a.flag("note").or_else(|| a.flag("why")).unwrap_or("");
                    store
                        .packs_close_evidence(who, id, note)
                        .map_err(map_store_err)
                }
                "set-priority" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let priority = a.req_flag("priority")?;
                    store
                        .packs_set_priority(who, id, priority)
                        .map_err(map_store_err)
                }
                _ => Err((ExitCode::Invalid, format!("unknown packs subcommand: {sub}"))),
            }
        }
        "returns" => {
            let sub = a.pos.first().map(|s| s.as_str()).unwrap_or("list");
            match sub {
                "list" => Ok(store.returns_list()),
                "inspect" => {
                    let id = a.req_flag("id")?;
                    store.returns_inspect(id).map_err(|e| (ExitCode::NotFound, e))
                }
                "submit" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let disposition = a.req_flag("disposition")?; // Did | Blocked | Need
                    let file = a.flag("file");
                    store
                        .returns_submit(who, id, disposition, file)
                        .map_err(map_store_err)
                }
                _ => Err((ExitCode::Invalid, format!("unknown returns subcommand: {sub}"))),
            }
        }
        "checks" => {
            let sub = a.pos.first().map(|s| s.as_str()).unwrap_or("list");
            match sub {
                "assign" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    store.checks_assign(who, id).map_err(map_store_err)
                }
                "submit" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let outcome = a.req_flag("outcome")?; // pass | fail
                    let note = a.flag("note").unwrap_or("");
                    let claims_file = a.flag("claims-file").or_else(|| a.flag("claims_file"));
                    store
                        .checks_submit(who, id, outcome, note, claims_file)
                        .map_err(map_store_err)
                }
                "inspect" => {
                    let id = a.req_flag("id")?;
                    store.checks_inspect(id).map_err(|e| (ExitCode::NotFound, e))
                }
                "list" => Ok(store.checks_list()),
                _ => Err((ExitCode::Invalid, format!("unknown checks subcommand: {sub}"))),
            }
        }
        "events" => {
            let sub = a.pos.first().map(|s| s.as_str()).unwrap_or("list");
            match sub {
                "list" => {
                    let since: u64 = a
                        .flag("since")
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(0);
                    Ok(store.events_list(since))
                }
                _ => Err((ExitCode::Invalid, format!("unknown events subcommand: {sub}"))),
            }
        }
        "knowledge" => {
            let sub = a.pos.first().map(|s| s.as_str()).ok_or((
                ExitCode::Invalid,
                "knowledge needs a subcommand (create|link|list|inspect)".into(),
            ))?;
            match sub {
                "create" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let question = a.req_flag("question")?;
                    let hypothesis = a.req_flag("hypothesis")?;
                    let experiment = a.req_flag("experiment")?;
                    let finding = a.req_flag("finding")?;
                    let mut extra = json!({});
                    for (flag, key) in [
                        ("counterexample", "counterexample"),
                        ("evidence", "evidence"),
                        ("limitations", "limitations"),
                        ("reusable", "reusable_engineering"),
                        ("remaining", "remaining_questions"),
                        ("pack", "pack_id"),
                    ] {
                        if let Some(v) = a.flag(flag) {
                            extra[key] = json!(v);
                        }
                    }
                    if let Some(raw) = a.flag("core-designs") {
                        let designs: Vec<Value> = raw
                            .split(',')
                            .map(|s| s.trim())
                            .filter(|s| !s.is_empty())
                            .map(|s| json!(s))
                            .collect();
                        extra["core_designs"] = json!(designs);
                    }
                    store
                        .knowledge_create(
                            who, id, question, hypothesis, experiment, finding, &extra,
                        )
                        .map_err(map_store_err)
                }
                "link" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    store
                        .knowledge_link(who, id, a.flag("core-design"), a.flag("pack"))
                        .map_err(map_store_err)
                }
                "inspect" => {
                    let id = a.req_flag("id")?;
                    store.knowledge_inspect(id).map_err(map_store_err)
                }
                "list" => Ok(store.knowledge_list(a.flag("pack"), a.flag("core-design"))),
                _ => Err((
                    ExitCode::Invalid,
                    format!("unknown knowledge subcommand: {sub}"),
                )),
            }
        }
        "handoff" => {
            let sub = a.pos.first().map(|s| s.as_str()).unwrap_or("export");
            match sub {
                "export" => Ok(store.handoff_export()),
                // Phase 4 / W4b: compact closeout manifest + cleanliness.
                "closeout" => {
                    let workbook = a.flag("workbook").or_else(|| a.flag("route"));
                    Ok(store.handoff_closeout(workbook))
                }
                _ => Err((ExitCode::Invalid, format!("unknown handoff subcommand: {sub}"))),
            }
        }
        // Pass 12 / 2.21: list open blockers (blocked packs/workers, unanswered questions, Need/Blocked returns).
        "blockers" => {
            let sub = a.pos.first().map(|s| s.as_str()).unwrap_or("list");
            match sub {
                "list" => Ok(store.blockers_list()),
                _ => Err((ExitCode::Invalid, format!("unknown blockers subcommand: {sub}"))),
            }
        }
        // Pass 17 / 9.8: decision record (escalations).
        "decisions" => {
            let sub = a.pos.first().map(|s| s.as_str()).unwrap_or("list");
            match sub {
                "list" => Ok(store.decisions_list()),
                "resolve" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let text = a.req_flag("text")?;
                    store.decisions_resolve(who, id, text).map_err(map_store_err)
                }
                _ => Err((ExitCode::Invalid, format!("unknown decisions subcommand: {sub}"))),
            }
        }
        // Pass 17 / 10.10: Director approval step.
        "approvals" => {
            let sub = a.pos.first().map(|s| s.as_str()).unwrap_or("list");
            match sub {
                "list" => Ok(store.approvals_list()),
                "request" => {
                    need_who(who)?;
                    let op = a.req_flag("op")?;
                    let target = a.req_flag("target")?;
                    let why = a.req_flag("why")?;
                    store
                        .approvals_request(who, op, target, why)
                        .map_err(map_store_err)
                }
                "grant" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    store.approvals_grant(who, id).map_err(map_store_err)
                }
                "deny" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    store.approvals_deny(who, id).map_err(map_store_err)
                }
                _ => Err((ExitCode::Invalid, format!("unknown approvals subcommand: {sub}"))),
            }
        }
        _ => Err((ExitCode::Invalid, format!("not a gate command: {c}"))),
    }
}

fn map_store_err(e: store::StoreErr) -> (ExitCode, String) {
    match e {
        store::StoreErr::NotFound(m) => (ExitCode::NotFound, m),
        store::StoreErr::Refused(m) => (ExitCode::Refused, m),
        store::StoreErr::AlreadyDone(m) => (ExitCode::AlreadyDone, m),
        store::StoreErr::Invalid(m) => (ExitCode::Invalid, m),
        store::StoreErr::Other(m) => (ExitCode::Error, m),
    }
}

struct PackCreateFile {
    id: String,
    builder: String,
    checker: String,
    objective: String,
    reason: String,
    items: String,
    extra: Value,
}

/// W2: strict schema for `packs create --from-file`.
fn load_pack_create_from_file(path: &str) -> Result<PackCreateFile, (ExitCode, String)> {
    let raw = std::fs::read_to_string(path).map_err(|e| {
        (
            ExitCode::Invalid,
            format!("--from-file read failed: {e}"),
        )
    })?;
    let v: Value = serde_json::from_str(&raw).map_err(|e| {
        (
            ExitCode::Invalid,
            format!("--from-file malformed JSON: {e}"),
        )
    })?;
    let obj = v.as_object().ok_or((
        ExitCode::Invalid,
        "--from-file must be a JSON object".into(),
    ))?;
    const ALLOWED: &[&str] = &[
        "id",
        "builder",
        "checker",
        "objective",
        "reason",
        "items",
        "predecessor",
        "priority",
        "acceptance",
        "core_designs",
        "core-designs",
        "governing_rules",
        "governing-rules",
        "fixtures",
        "required_outputs",
        "required-outputs",
        "failure_cases",
        "failure-cases",
        "stop_conditions",
        "stop-conditions",
        "return_route",
        "return-route",
        "branch",
        "start",
        "starting_revision",
        "file_permissions",
        "file-permissions",
        "non_git",
        "non-git",
        "research",
        "kind",
    ];
    for k in obj.keys() {
        if !ALLOWED.contains(&k.as_str()) {
            return Err((
                ExitCode::Invalid,
                format!("--from-file unknown key '{k}'"),
            ));
        }
    }
    let get = |k: &str| -> String {
        obj.get(k)
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string()
    };
    let mut extra = json!({});
    for (k, v) in obj {
        let mk: String = match k.as_str() {
            "core-designs" => "core_designs".into(),
            "governing-rules" => "governing_rules".into(),
            "required-outputs" => "required_outputs".into(),
            "failure-cases" => "failure_cases".into(),
            "stop-conditions" => "stop_conditions".into(),
            "return-route" => "return_route".into(),
            "file-permissions" => "file_permissions".into(),
            "start" | "starting_revision" => "starting_revision".into(),
            "non-git" | "non_git" => "non_git".into(),
            other => other.to_string(),
        };
        if matches!(
            mk.as_str(),
            "id" | "builder" | "checker" | "objective" | "reason" | "items"
        ) {
            continue;
        }
        if mk == "non_git" || mk == "research" {
            let truthy = match v {
                Value::Bool(b) => *b,
                Value::String(s) => s.is_empty() || s == "true" || s == "1",
                _ => false,
            };
            if mk == "research" && truthy {
                extra["kind"] = json!("research");
            }
            extra[mk] = json!(truthy);
        } else if let Some(s) = v.as_str() {
            if mk == "kind" && s == "research" {
                extra["research"] = json!(true);
            }
            extra[mk] = json!(s);
        } else {
            return Err((
                ExitCode::Invalid,
                format!("--from-file key '{k}' must be a string (or bool for non_git/research)"),
            ));
        }
    }
    let items = get("items");
    Ok(PackCreateFile {
        id: get("id"),
        builder: get("builder"),
        checker: get("checker"),
        objective: get("objective"),
        reason: get("reason"),
        items: if items.is_empty() {
            "w01:investigate".into()
        } else {
            items
        },
        extra,
    })
}

/// Global flags accepted on every gate command (parsed before dispatch).
const GATE_GLOBAL_FLAGS: &[&str] = &["as", "json"];

/// W2 / WS01: reject unrecognized `--flag`s with a non-zero exit (never silent 0).
fn assert_known_gate_flags(c: &str, a: &Args) -> Result<(), (ExitCode, String)> {
    let sub = a.pos.first().map(|s| s.as_str()).unwrap_or("");
    let allowed = gate_allowed_flags(c, sub);
    for name in a.flag_names() {
        if GATE_GLOBAL_FLAGS.contains(&name) || allowed.iter().any(|k| *k == name) {
            continue;
        }
        return Err((
            ExitCode::Invalid,
            format!("unknown flag --{name} for {c} {sub}; check spelling (flags are not silently ignored)"),
        ));
    }
    Ok(())
}

fn gate_allowed_flags(c: &str, sub: &str) -> &'static [&'static str] {
    match c {
        "gate" => match sub {
            "" | "status" | "verify" | "rebuild" => &[],
            _ => &[],
        },
        "projects" => match sub {
            "status" | "open" => &[],
            "cost-record" | "cost" => &["amount", "unit", "why", "source", "worker"],
            "pause" | "resume" => &["why"],
            "set-limits" => &[
                "max-workers",
                "max-failed-attempts",
                "max-auto-retries",
                "max-events",
                "require-approval",
            ],
            "set-objective" => &["text"],
            "protect" | "set-protected-paths" => &["paths"],
            _ => &[],
        },
        "workers" => match sub {
            "list" => &["id"],
            "register" => &[
                "id",
                "model",
                "provider",
                "capabilities",
                "executable",
                "version",
                "cwd",
                "branch",
                "can-resume",
                "needs-human",
            ],
            "set-state" => &["id", "state"],
            "message" => &["id", "text"],
            "ensure-layout" | "cleanup" | "capabilities" | "status" => &["id"],
            "revoke" => &["id", "capabilities"],
            "launch" | "dispatch" => &["id", "pack"],
            "stop" | "resume" => &["id"],
            "pause" => &["id", "why"],
            "cost-report" => &["amount", "unit", "why"],
            _ => &[],
        },
        "packs" => match sub {
            "create" => &[
                "id",
                "builder",
                "checker",
                "objective",
                "reason",
                "items",
                "predecessor",
                "priority",
                "acceptance",
                "core-designs",
                "governing-rules",
                "fixtures",
                "required-outputs",
                "failure-cases",
                "stop-conditions",
                "return-route",
                "branch",
                "start",
                "file-permissions",
                "non-git",
                "from-file",
                "research",
                "kind",
            ],
            "supersede" => &["id", "successor"],
            "issue" | "pull" | "pause" | "resume" | "validate" | "versions" | "history"
            | "review" => &["id"],
            "review-respond" => &["id", "decision", "why"],
            "question" => &["id", "text"],
            "answer" => &["qid", "text"],
            "escalate" => &["qid", "why"],
            "inspect" | "list" => &["id"],
            "ready-for-check" => &[],
            "reject" => &["id", "why"],
            "accept" => &["id", "note", "why"],
            "integrate" => &[
                "id",
                "note",
                "why",
                "landed-commit",
                "landed_commit",
                "base",
                "repo",
                "replay-note",
                "replay_note",
                "non-git",
                "non_git",
                "evidence-only",
                "evidence_only",
            ],
            "close-evidence" => &["id", "note", "why"],
            "set-priority" => &["id", "priority"],
            _ => &[],
        },
        "returns" => match sub {
            "list" => &[],
            "inspect" => &["id"],
            "submit" => &["id", "disposition", "file"],
            _ => &[],
        },
        "checks" => match sub {
            "list" => &[],
            "assign" | "inspect" => &["id"],
            "submit" => &["id", "outcome", "note", "claims-file", "claims_file"],
            _ => &[],
        },
        "events" => match sub {
            "list" => &["since"],
            _ => &[],
        },
        "knowledge" => match sub {
            "create" => &[
                "id",
                "question",
                "hypothesis",
                "experiment",
                "finding",
                "counterexample",
                "evidence",
                "limitations",
                "reusable",
                "remaining",
                "pack",
                "core-designs",
            ],
            "link" => &["id", "core-design", "pack"],
            "inspect" => &["id"],
            "list" => &["pack", "core-design"],
            _ => &[],
        },
        "handoff" => match sub {
            "export" => &[],
            "closeout" => &["workbook", "route"],
            _ => &[],
        },
        "blockers" => &[],
        "decisions" => match sub {
            "list" => &[],
            "resolve" => &["id", "text"],
            _ => &[],
        },
        "approvals" => match sub {
            "list" => &[],
            "request" => &["op", "target", "why"],
            "grant" | "deny" => &["id"],
            _ => &[],
        },
        _ => &[],
    }
}

trait ReqFlag {
    fn req_flag(&self, k: &str) -> Result<&str, (ExitCode, String)>;
}
impl ReqFlag for Args {
    fn req_flag(&self, k: &str) -> Result<&str, (ExitCode, String)> {
        self.flag(k)
            .filter(|v| !v.is_empty())
            .ok_or((ExitCode::Invalid, format!("missing --{k}")))
    }
}

/// Helper for main: map gate errors to process exit.
pub fn exit_on_err(r: Result<(), (ExitCode, String)>) -> Res<()> {
    match r {
        Ok(()) => Ok(()),
        Err((code, _msg)) => {
            // JSON/error already emitted inside run().
            process::exit(code.as_i32());
        }
    }
}

//! Worldcraft Stage 0.5 gate: Workstation as record and gate (Director Dec 15).
//! Matthew relays worker prompts for tomorrow (stopgap). Launch/stop of processes
//! is a later pass — worker *identities* and assignment state live here now.
//!
//! All commands accept `--json` for machine-readable output and use stable exit
//! codes via [`ExitCode`].

mod store;

use crate::log::Res;
use crate::Args;
use serde_json::{json, Value};
use std::io::{self, Write};
use std::path::Path;
use std::process;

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
                "packs needs a subcommand (create|issue|pull|question|answer|escalate|pause|resume|reject|accept|integrate|supersede|set-priority|inspect|validate|versions)".into(),
            ))?;
            match sub {
                "create" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let builder = a.req_flag("builder")?;
                    let checker = a.req_flag("checker")?;
                    let objective = a.req_flag("objective")?;
                    let reason = a.flag("reason").unwrap_or("");
                    let items = a.flag("items").unwrap_or("w01:investigate");
                    let mut extra = json!({});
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
                    store
                        .packs_create(who, id, builder, checker, objective, reason, items, &extra)
                        .map_err(map_store_err)
                }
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
                "integrate" => {
                    need_who(who)?;
                    let id = a.req_flag("id")?;
                    let note = a.flag("note").or_else(|| a.flag("why")).unwrap_or("");
                    store.packs_integrate(who, id, note).map_err(map_store_err)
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
                    store
                        .checks_submit(who, id, outcome, note)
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
            "protect" => &["paths"],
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
            ],
            "supersede" => &["id", "successor"],
            "issue" | "pull" | "pause" | "resume" | "validate" | "versions" | "history" => {
                &["id"]
            }
            "question" => &["id", "text"],
            "answer" => &["qid", "text"],
            "escalate" => &["qid", "why"],
            "inspect" | "list" => &["id"],
            "reject" => &["id", "why"],
            "accept" | "integrate" => &["id", "note", "why"],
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
            "submit" => &["id", "outcome", "note"],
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
        "handoff" => &[],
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

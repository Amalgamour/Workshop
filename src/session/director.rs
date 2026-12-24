//! Pass 18 / Codex §10.1–10.4: Director views inside the guided TUI.
//! Read-only renderings of the gate Store (events.jsonl is SoT; views rebuildable).
//! Pass 17b (Director Dec 16): usage shows `not wired (Director ruling Dec 16)`;
//! paid limit shows `deferred (Director ruling Dec 16)`; cost ledger totals when recorded.

use crate::gate::{Store, PAID_LIMIT_DEFERRED, USAGE_NOT_WIRED};
use crate::log::Res;
use serde_json::Value;
use std::path::Path;

/// Overview: active project + workers + open decisions + cost counts (10.1 + peek 10.4).
pub fn render_overview(root: &Path, actor: &str, role: &str) -> Res<String> {
    let store = Store::open(root)?;
    let st = store.project_status();
    let mut out = String::new();
    out.push_str(&format!("[{actor}/{role}] Director overview (gate views; JSON CLI is SoT)\n"));
    out.push_str(&format!(
        "Project: {}\n",
        st["project_name"].as_str().unwrap_or("?")
    ));
    out.push_str(&format!(
        "Objective: {}\n",
        st["objective"].as_str().unwrap_or("(unset)")
    ));
    out.push_str(&format!(
        "Director: {}  Prime: {}  Paused: {}\n",
        st["director"].as_str().unwrap_or(""),
        st["prime"].as_str().unwrap_or(""),
        st["paused"].as_bool().unwrap_or(false)
    ));
    out.push_str(&format!(
        "Workers registered: {}  running: {}\n",
        st["workers"].as_u64().unwrap_or(0),
        st["running_workers"].as_u64().unwrap_or(0)
    ));
    // Pass 19 / 10.12: surface repeated-failed-attempts limit on Director overview.
    out.push_str(&render_limits_line(&st));
    out.push_str(&render_workers_body(&store));
    out.push('\n');
    out.push_str(&render_pack_summaries(&st));
    out.push('\n');
    out.push_str(&render_open_decisions_body(&st));
    out.push('\n');
    out.push_str(&render_cost_marker(&st));
    out.push_str("Next: show workers | show assignment A001 | pause project <why> | priority A001 high\n");
    Ok(out)
}

pub fn render_projects(root: &Path, actor: &str, role: &str) -> Res<String> {
    render_overview(root, actor, role)
}

pub fn render_workers(root: &Path, actor: &str, role: &str) -> Res<String> {
    let store = Store::open(root)?;
    let mut out = String::new();
    out.push_str(&format!("[{actor}/{role}] Active workers (Codex 10.1)\n"));
    out.push_str(&render_workers_body(&store));
    out.push_str(&render_cost_marker(&store.project_status()));
    out.push_str("Next: show projects | show assignment <id>\n");
    Ok(out)
}

pub fn render_assignment(root: &Path, id: &str, actor: &str, role: &str) -> Res<String> {
    let store = Store::open(root)?;
    if id.is_empty() {
        // List all assignments.
        let packs = store.packs_inspect(None).map_err(|e| e.to_string())?;
        let mut out = String::new();
        out.push_str(&format!("[{actor}/{role}] Assignments (Codex 10.2)\n"));
        if let Some(arr) = packs["packs"].as_array() {
            if arr.is_empty() {
                out.push_str("(no packs)\n");
            }
            for p in arr {
                out.push_str(&format_pack_line(p));
            }
        }
        out.push_str("Next: show assignment A001\n");
        return Ok(out);
    }
    let pack = store.packs_inspect(Some(id)).map_err(|e| e.to_string())?;
    let mut out = String::new();
    out.push_str(&format!("[{actor}/{role}] Assignment {id} (Codex 10.2)\n"));
    out.push_str(&format!(
        "State: {}  Priority: {}\n",
        pack["state"].as_str().unwrap_or("?"),
        pack["priority"].as_str().unwrap_or("(none)")
    ));
    out.push_str(&format!(
        "Issuer: {}  Builder: {}  Checker: {}\n",
        pack["issuer"].as_str().unwrap_or(""),
        pack["builder"].as_str().unwrap_or(""),
        pack["checker"].as_str().unwrap_or("")
    ));
    out.push_str(&format!(
        "Objective: {}\n",
        pack["objective"].as_str().unwrap_or("")
    ));
    out.push_str(&format!(
        "Reason: {}\n",
        pack["reason"].as_str().unwrap_or("")
    ));
    out.push_str(&format!(
        "Revision: {}  Hash: {}\n",
        pack["revision"],
        pack["pack_hash"].as_str().unwrap_or("")
    ));
    if let Some(items) = pack["items"].as_object() {
        out.push_str("Items:\n");
        for (k, v) in items {
            let text = v["text"].as_str().or_else(|| v.as_str()).unwrap_or("");
            out.push_str(&format!("  {k}: {text}\n"));
        }
    } else if let Some(items) = pack["items"].as_array() {
        out.push_str("Items:\n");
        for v in items {
            let iid = v["id"].as_str().unwrap_or("?");
            // Prefer description (create stores this); text was a TUI mismatch — reported under WS04.
            let text = v["description"]
                .as_str()
                .or_else(|| v["text"].as_str())
                .unwrap_or("");
            out.push_str(&format!("  {iid}: {text}\n"));
        }
    }
    // WS04: show L2 assignment-review advisory when present (draft inspect).
    if let Some(adv) = pack.get("assignment_review") {
        if adv["triggered"].as_bool() == Some(true) {
            out.push_str("\n— Assignment review (L2 advisory) —\n");
            out.push_str(&crate::gate::format_human(adv));
            out.push_str(
                "Respond: packs review-respond --id <id> --decision expand|split|retain --why …\n",
            );
        }
    }
    let qn = pack["questions"]
        .as_array()
        .map(|a| a.len())
        .unwrap_or(0);
    let rn = pack["returns"].as_array().map(|a| a.len()).unwrap_or(0);
    out.push_str(&format!("Questions: {qn}  Returns: {rn}\n"));
    out.push_str("Next: show questions | show returns | show decisions\n");
    Ok(out)
}

pub fn render_questions(root: &Path, actor: &str, role: &str) -> Res<String> {
    let store = Store::open(root)?;
    let packs = store.packs_inspect(None).map_err(|e| e.to_string())?;
    let mut out = String::new();
    out.push_str(&format!("[{actor}/{role}] Questions (Codex 10.3)\n"));
    let mut n = 0usize;
    if let Some(arr) = packs["packs"].as_array() {
        for p in arr {
            let pid = p["id"].as_str().unwrap_or("");
            if let Some(qs) = p["questions"].as_array() {
                for q in qs {
                    n += 1;
                    let qid = q["qid"].as_str().unwrap_or("?");
                    let text = q["text"].as_str().unwrap_or("");
                    let answered = !q["answer"].is_null();
                    let escalated = q["escalated"].as_bool().unwrap_or(false);
                    let status = if answered {
                        "answered"
                    } else if escalated {
                        "escalated"
                    } else {
                        "open"
                    };
                    out.push_str(&format!("  {qid} [{status}] pack={pid}: {text}\n"));
                    if let Some(a) = q["answer"].as_object() {
                        out.push_str(&format!(
                            "    answer by {}: {}\n",
                            a.get("by").and_then(|v| v.as_str()).unwrap_or("?"),
                            a.get("text").and_then(|v| v.as_str()).unwrap_or("")
                        ));
                    }
                }
            }
        }
    }
    if n == 0 {
        out.push_str("(no questions)\n");
    }
    out.push_str("Next: show returns | show decisions | show assignment <id>\n");
    Ok(out)
}

pub fn render_returns(root: &Path, actor: &str, role: &str) -> Res<String> {
    let store = Store::open(root)?;
    let list = store.returns_list();
    let mut out = String::new();
    out.push_str(&format!("[{actor}/{role}] Returns (Codex 10.3)\n"));
    let mut n = 0usize;
    if let Some(arr) = list["returns"].as_array() {
        for r in arr {
            n += 1;
            let pid = r["pack_id"].as_str().or_else(|| r["id"].as_str()).unwrap_or("?");
            let disp = r["disposition"]
                .as_str()
                .or_else(|| r["body"]["disposition"].as_str())
                .unwrap_or("?");
            let worker = r["worker"].as_str().unwrap_or("");
            out.push_str(&format!("  pack={pid} disposition={disp} worker={worker}\n"));
        }
    }
    if n == 0 {
        out.push_str("(no returns yet)\n");
    }
    out.push_str("Next: show questions | show assignment <id>\n");
    Ok(out)
}

pub fn render_decisions(root: &Path, actor: &str, role: &str) -> Res<String> {
    let store = Store::open(root)?;
    let d = store.decisions_list();
    let mut out = String::new();
    out.push_str(&format!("[{actor}/{role}] Decisions (Codex 10.4)\n"));
    out.push_str("Open:\n");
    let open = d["open"].as_array().cloned().unwrap_or_default();
    if open.is_empty() {
        out.push_str("  (none)\n");
    } else {
        for x in &open {
            out.push_str(&format_decision_line(x));
        }
    }
    out.push_str("Resolved:\n");
    let resolved = d["resolved"].as_array().cloned().unwrap_or_default();
    if resolved.is_empty() {
        out.push_str("  (none)\n");
    } else {
        for x in &resolved {
            out.push_str(&format_decision_line(x));
        }
    }
    out.push_str("Next: decisions resolve --id D0001 --text T --as DIRECTOR (CLI)\n");
    Ok(out)
}

fn render_workers_body(store: &Store) -> String {
    let list = store.workers_list();
    let mut out = String::new();
    out.push_str("Workers:\n");
    let Some(arr) = list["workers"].as_array() else {
        out.push_str("  (none)\n");
        return out;
    };
    if arr.is_empty() {
        out.push_str("  (none)\n");
        return out;
    }
    for w in arr {
        let id = w["id"].as_str().unwrap_or("?");
        let state = w["state"].as_str().unwrap_or("?");
        let model = w["model"].as_str().unwrap_or("");
        let caps = w["capabilities"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|c| c.as_str())
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .unwrap_or_default();
        let pack = w["assigned_pack"].as_str().unwrap_or("");
        let needs_human = w["needs_human"].as_bool().unwrap_or(false);
        // Pass 17b / 3.13: usage hook marker (empty; Director ruling Dec 16).
        let usage = format!("usage={USAGE_NOT_WIRED}");
        // Pass 19 / 3.18: surface needs_human on Director worker list.
        out.push_str(&format!(
            "  {id}  state={state}  model={model}  caps=[{caps}]  pack={pack}  needs_human={needs_human}  {usage}\n"
        ));
    }
    out
}

fn render_limits_line(st: &Value) -> String {
    let limits = &st["limits"];
    format!(
        "Limits: max_workers={}  max_failed_attempts={}  max_auto_retries={}  max_events={}\n",
        limits["max_workers"].as_u64().unwrap_or(0),
        limits["max_failed_attempts"].as_u64().unwrap_or(0),
        limits["max_auto_retries"].as_u64().unwrap_or(0),
        limits["max_events"].as_u64().unwrap_or(0),
    )
}

/// Pass 19 / 10.6: Director pauses the entire project from the guided TUI.
pub fn pause_project(root: &Path, actor: &str, why: &str) -> Res<String> {
    let mut store = Store::open(root)?;
    match store.project_pause(actor, why) {
        Ok(_) => Ok(format!(
            "[{actor}] project paused. why={why}. Next: resume project <why> | director"
        )),
        Err(e) => Ok(format!("[{actor}] refused: {e}. Accepted form: pause project <why>")),
    }
}

/// Pass 19 / 10.6: Director resumes the entire project from the guided TUI.
pub fn resume_project(root: &Path, actor: &str, why: &str) -> Res<String> {
    let mut store = Store::open(root)?;
    match store.project_resume(actor, why) {
        Ok(_) => Ok(format!(
            "[{actor}] project resumed. why={why}. Next: director | show workers"
        )),
        Err(e) => Ok(format!("[{actor}] refused: {e}. Accepted form: resume project <why>")),
    }
}

/// Pass 19 / 10.7: Director changes pack priority from the guided TUI.
pub fn set_priority(root: &Path, actor: &str, id: &str, priority: &str) -> Res<String> {
    let mut store = Store::open(root)?;
    match store.packs_set_priority(actor, id, priority) {
        Ok(_) => Ok(format!(
            "[{actor}] priority {id} → {priority}. Next: show assignment {id}"
        )),
        Err(e) => Ok(format!(
            "[{actor}] refused: {e}. Accepted form: priority <pack-id> <level>"
        )),
    }
}

fn render_pack_summaries(st: &Value) -> String {
    let mut out = String::new();
    out.push_str("Assignments:\n");
    let Some(arr) = st["pack_summaries"].as_array() else {
        out.push_str("  (none)\n");
        return out;
    };
    if arr.is_empty() {
        out.push_str("  (none)\n");
        return out;
    }
    for p in arr {
        out.push_str(&format_pack_line(p));
    }
    out
}

fn format_pack_line(p: &Value) -> String {
    format!(
        "  {}  state={}  builder={}  checker={}  priority={}\n",
        p["id"].as_str().unwrap_or("?"),
        p["state"].as_str().unwrap_or("?"),
        p["builder"].as_str().unwrap_or(""),
        p["checker"].as_str().unwrap_or(""),
        p["priority"].as_str().unwrap_or(""),
    )
}

fn render_open_decisions_body(st: &Value) -> String {
    let mut out = String::new();
    out.push_str("Open decisions:\n");
    let Some(arr) = st["open_decisions"].as_array() else {
        out.push_str("  (none)\n");
        return out;
    };
    if arr.is_empty() {
        out.push_str("  (none)\n");
        return out;
    }
    for d in arr {
        out.push_str(&format_decision_line(d));
    }
    out
}

fn format_decision_line(d: &Value) -> String {
    format!(
        "  {}  status={}  qid={}  pack={}  why={}\n",
        d["id"].as_str().unwrap_or("?"),
        d["status"].as_str().unwrap_or("?"),
        d["qid"].as_str().unwrap_or(""),
        d["pack_id"].as_str().unwrap_or(""),
        d["why"].as_str().unwrap_or(""),
    )
}

fn render_cost_marker(st: &Value) -> String {
    let cost = &st["cost"];
    let ledger = &cost["ledger"];
    let entry_count = ledger["entry_count"].as_u64().unwrap_or(0);
    let totals = ledger["totals"]
        .as_object()
        .map(|m| {
            m.iter()
                .map(|(u, v)| format!("{u}={}", v))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "(none)".into());
    format!(
        "Cost counts: workers={} packs={} events={} failed_checks={}\n\
         Cost ledger: entries={entry_count} totals=[{totals}]\n\
         Paid API limit: {PAID_LIMIT_DEFERRED}\n\
         Provider usage: {USAGE_NOT_WIRED}\n",
        cost["workers"].as_u64().unwrap_or(0),
        cost["packs"].as_u64().unwrap_or(0),
        cost["events"].as_u64().unwrap_or(0),
        cost["failed_checks"].as_u64().unwrap_or(0),
    )
}

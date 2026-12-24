//! Append-only event log is the sole official gate record (Director t1007u).
//!
//! `.ws/gate/events.jsonl` — source of truth.
//! `.ws/gate/packs/*.json`, `workers/*.json`, `knowledge/*.json`, `project.json`, `meta.json` — rebuildable views.
//! Worker trees under `workers/<id>/` (Codex §4) are working copies for pull
//! (PACK/RETURN/evidence), not a second control-plane record. Layout paths are
//! recorded on the worker view and rebuildable from the log (WS-D6).
//! ASSUME-GATE-WORKTREE-1: Stage 0.5 uses directory isolation under workers/, not
//! `git worktree add`, so the primary sparse checkout is not expanded.

use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

const GATE_DIR: &str = ".ws/gate";
const EVENTS: &str = "events.jsonl";
const META: &str = "meta.json";
/// W2: append-only refusal attempt receipts (audit evidence beside events.jsonl; not a work list).
const REFUSALS: &str = "refusals.jsonl";

/// Pass 17b / Q-USAGE (3.13): Director ruling Dec 16 — empty hook, not a live provider meter.
pub const USAGE_NOT_WIRED: &str = "not wired (Director ruling Dec 16)";
/// Pass 17b / Q-PAID (10.16): Director ruling Dec 16 — no paid limit enforcement.
pub const PAID_LIMIT_DEFERRED: &str = "deferred (Director ruling Dec 16)";

/// Pass 17b / 3.13: defined provider-usage hook. Wired into status/limits/TUI; records nothing yet.
pub fn provider_usage_hook(worker_id: Option<&str>) -> Value {
    json!({
        "hook": "provider_usage",
        "wired": true,
        "recording": false,
        "status": USAGE_NOT_WIRED,
        "worker_id": worker_id,
        "entries": [],
    })
}

#[derive(Debug)]
pub enum StoreErr {
    NotFound(String),
    Refused(String),
    /// Idempotent retry — entity already in the requested state (exit 6).
    AlreadyDone(String),
    Invalid(String),
    /// Another command holds this project (exit 7, JSON code `busy`).
    Busy(String),
    Other(String),
}

/// W1: options for `packs integrate` / evidence-only close.
#[derive(Debug, Default, Clone, Copy)]
pub struct IntegrateOpts<'a> {
    pub landed_commit: Option<&'a str>,
    pub base: Option<&'a str>,
    pub repo: Option<&'a str>,
    pub replay_note: Option<&'a str>,
    pub non_git: bool,
    pub evidence_only: bool,
}

/// Codex §3 suggested worker operational states (process control: launch/stop/resume).
pub const WORKER_STATES: &[&str] = &[
    "Available",
    "Assigned",
    "Starting",
    "Running",
    "Waiting for input",
    "Blocked",
    "Returned",
    "Failed",
    "Paused",
    "Usage limited",
    "Unavailable",
];

/// Codex §4 worker directory layout (under `workers/<id>/`).
pub const WORKER_LAYOUT_DIRS: &[&str] = &["assignment", "build", "tests", "evidence", "return"];

type SRes<T> = Result<T, StoreErr>;

pub struct Store {
    root: PathBuf,
    events: Vec<Value>,
    packs: BTreeMap<String, Value>,
    workers: BTreeMap<String, Value>,
    knowledge: BTreeMap<String, Value>,
    project: Value,
    meta: Value,
    /// Held until this Store is dropped so a second command cannot write views.
    _lock: super::project_lock::ProjectLock,
}

impl Store {
    pub fn open(root: &Path) -> Result<Self, StoreErr> {
        // Apply, check, authorize before any view rewrite. Read-looking commands
        // still write views on open, so they take the same lock.
        let lock = super::project_lock::ProjectLock::try_acquire(root)?;
        let gate = root.join(GATE_DIR);
        fs::create_dir_all(&gate).map_err(|e| StoreErr::Other(e.to_string()))?;
        fs::create_dir_all(gate.join("packs")).map_err(|e| StoreErr::Other(e.to_string()))?;
        fs::create_dir_all(gate.join("workers")).map_err(|e| StoreErr::Other(e.to_string()))?;
        fs::create_dir_all(gate.join("knowledge")).map_err(|e| StoreErr::Other(e.to_string()))?;
        let events = read_events(&gate.join(EVENTS)).map_err(StoreErr::Other)?;
        // Practice gate-hardening: refuse before rewriting views when the SoT looks
        // truncated, sequence-broken, or meta-deflated (Checker F-01/F-03/G-01..G-03).
        // Pass A: exact one-behind + whole last line is recoverable (not a refuse).
        let recover = check_meta_vs_log(&gate, &events).map_err(StoreErr::Other)?;
        assert_event_sequence(&events).map_err(StoreErr::Other)?;
        assert_views_not_ahead_of_log(&gate, &events).map_err(StoreErr::Other)?;
        let mut store = Store {
            root: root.to_path_buf(),
            events,
            packs: BTreeMap::new(),
            workers: BTreeMap::new(),
            knowledge: BTreeMap::new(),
            project: default_project(),
            meta: json!({}),
            _lock: lock,
        };
        store.replay().map_err(|e| StoreErr::Other(format_replay_err(&e)))?;
        // A2.3: append the recovery record before writing the aligned index, so a stop
        // between "aligned meta on disk" and "recovery line" cannot hide the recovery.
        // `append` ends with write_views (meta last).
        if let MetaLogCheck::RecoverOneBehind {
            meta_next,
            log_next,
        } = recover
        {
            store.append(
                "gate.meta_recovered",
                "workstation",
                json!({
                    "reason": "meta.next_event exactly one behind a whole valid last events.jsonl line",
                    "previous_next_event": meta_next,
                    "aligned_next_event": log_next,
                }),
            )?;
        } else {
            store.write_views()?;
        }
        Ok(store)
    }

    fn gate(&self) -> PathBuf {
        self.root.join(GATE_DIR)
    }

    /// Replay events.jsonl into in-memory packs/workers/meta. Views are not read.
    fn replay(&mut self) -> SRes<()> {
        self.packs.clear();
        self.workers.clear();
        self.knowledge.clear();
        self.project = default_project();
        let project_name = book_project_name(&self.root).unwrap_or_else(|| "unnamed".into());
        let created = self
            .events
            .first()
            .and_then(|e| e["unix"].as_u64())
            .unwrap_or_else(now_unix);
        let mut next_qid = 1u64;
        for ev in &self.events {
            apply_event(
                &mut self.packs,
                &mut self.workers,
                &mut self.knowledge,
                &mut self.project,
                &mut next_qid,
                ev,
            )?;
        }
        let next_event = self
            .events
            .last()
            .and_then(|e| e["n"].as_u64())
            .unwrap_or(0)
            + 1;
        self.meta = json!({
            "version": 1,
            "created_unix": created,
            "project_name": project_name,
            "next_event": next_event,
            "next_qid": next_qid,
            "paused": self.project["paused"],
            "limits": self.project["limits"].clone(),
        });
        Ok(())
    }

    /// Delete pack/worker/meta views and rebuild them from events.jsonl only.
    pub fn rebuild_views(&mut self) -> SRes<Value> {
        let gate = self.gate();
        // Re-read events first; refuse before wiping views if the log looks truncated
        // (F-03) or unreplayable (F-04).
        let events = read_events(&gate.join(EVENTS)).map_err(StoreErr::Other)?;
        let recover = check_meta_vs_log(&gate, &events).map_err(StoreErr::Other)?;
        assert_event_sequence(&events).map_err(StoreErr::Other)?;
        assert_views_not_ahead_of_log(&gate, &events).map_err(StoreErr::Other)?;
        dry_replay_events(&events).map_err(|e| StoreErr::Other(format_replay_err(&e)))?;
        let _ = fs::remove_dir_all(gate.join("packs"));
        let _ = fs::remove_dir_all(gate.join("workers"));
        let _ = fs::remove_dir_all(gate.join("knowledge"));
        let _ = fs::remove_file(gate.join("project.json"));
        let _ = fs::remove_file(gate.join(META));
        fs::create_dir_all(gate.join("packs")).map_err(|e| StoreErr::Other(e.to_string()))?;
        fs::create_dir_all(gate.join("workers")).map_err(|e| StoreErr::Other(e.to_string()))?;
        fs::create_dir_all(gate.join("knowledge")).map_err(|e| StoreErr::Other(e.to_string()))?;
        self.events = events;
        self.replay()?;
        // A2.3: same order as open — recovery append (includes write_views) before a
        // bare aligned meta write that could land without a record.
        if let MetaLogCheck::RecoverOneBehind {
            meta_next,
            log_next,
        } = recover
        {
            self.append(
                "gate.meta_recovered",
                "workstation",
                json!({
                    "reason": "meta.next_event exactly one behind a whole valid last events.jsonl line",
                    "previous_next_event": meta_next,
                    "aligned_next_event": log_next,
                    "via": "rebuild",
                }),
            )?;
        } else {
            self.write_views()?;
        }
        Ok(json!({
            "ok": true,
            "rebuilt": true,
            "events": self.events.len(),
            "packs": self.packs.len(),
            "workers": self.workers.len(),
            "knowledge": self.knowledge.len(),
            "project_paused": self.project["paused"],
            "next_event": self.meta["next_event"],
            "next_qid": self.meta["next_qid"],
        }))
    }

    fn write_views(&self) -> SRes<()> {
        let gate = self.gate();
        fs::create_dir_all(gate.join("packs")).map_err(|e| StoreErr::Other(e.to_string()))?;
        fs::create_dir_all(gate.join("workers")).map_err(|e| StoreErr::Other(e.to_string()))?;
        fs::create_dir_all(gate.join("knowledge")).map_err(|e| StoreErr::Other(e.to_string()))?;
        // Clear stale view files so deletes in the log stay honest after rebuild.
        clear_json_dir(&gate.join("packs"))?;
        clear_json_dir(&gate.join("workers"))?;
        clear_json_dir(&gate.join("knowledge"))?;
        for (id, pack) in &self.packs {
            write_json(&gate.join("packs").join(format!("{id}.json")), pack)
                .map_err(StoreErr::Other)?;
        }
        for (id, w) in &self.workers {
            write_json(&gate.join("workers").join(format!("{id}.json")), w)
                .map_err(StoreErr::Other)?;
        }
        for (id, k) in &self.knowledge {
            write_json(&gate.join("knowledge").join(format!("{id}.json")), k)
                .map_err(StoreErr::Other)?;
        }
        write_json(&gate.join("project.json"), &self.project).map_err(StoreErr::Other)?;
        // Pass A: meta.json only via temp + rename (never in-place truncate of the live file).
        write_meta_atomic(&gate.join(META), &self.meta).map_err(StoreErr::Other)?;
        Ok(())
    }

    fn append(&mut self, kind: &str, actor: &str, body: Value) -> SRes<Value> {
        // Pass 17 / 10.15: resource use proxy — refuse mutations at max_events
        // (set-limits / resume always allowed so the Director can raise the ceiling).
        // Recovery records must always be writable even at the ceiling.
        if kind != "project.set_limits" && kind != "project.resume" && kind != "gate.meta_recovered"
        {
            let max_ev = self.project["limits"]["max_events"].as_u64().unwrap_or(0);
            if max_ev > 0 && self.events.len() as u64 >= max_ev {
                return Err(StoreErr::Refused(format!(
                    "max_events resource limit {max_ev} reached; Director must raise the limit"
                )));
            }
        }
        let n = self.meta["next_event"].as_u64().unwrap_or(1);
        let ev = json!({
            "n": n,
            "unix": now_unix(),
            "kind": kind,
            "actor": actor,
            "body": body,
        });
        let gate = self.gate();
        let path = gate.join(EVENTS);
        // A2.1: never append onto a last line that lacks a trailing newline — that joins
        // two JSON objects on one line and ruins the SoT. If the last line is whole JSON,
        // add the missing newline first; if it is not whole, refuse and leave every byte.
        ensure_events_trailing_newline(&path)?;
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| StoreErr::Other(e.to_string()))?;
        let line = serde_json::to_string(&ev).map_err(|e| StoreErr::Other(e.to_string()))?;
        // One write for line+newline (same pattern as page log); then ask the OS to flush
        // the log before meta/views advance (Pass A power-cut ordering).
        let mut rec = String::with_capacity(line.len() + 1);
        rec.push_str(&line);
        rec.push('\n');
        f.write_all(rec.as_bytes())
            .map_err(|e| StoreErr::Other(e.to_string()))?;
        f.sync_all()
            .map_err(|e| StoreErr::Other(format!("events.jsonl sync_all: {e}")))?;
        drop(f);
        crate::log::sync_dir(&gate).map_err(StoreErr::Other)?;
        // Apply this event into memory (same path rebuild uses).
        let mut next_qid = self.meta["next_qid"].as_u64().unwrap_or(1);
        apply_event(
            &mut self.packs,
            &mut self.workers,
            &mut self.knowledge,
            &mut self.project,
            &mut next_qid,
            &ev,
        )?;
        self.events.push(ev.clone());
        self.meta["next_event"] = json!(n + 1);
        self.meta["next_qid"] = json!(next_qid);
        self.meta["paused"] = self.project["paused"].clone();
        self.meta["limits"] = self.project["limits"].clone();
        self.write_views()?;
        Ok(ev)
    }

    fn load_pack(&self, id: &str) -> SRes<Value> {
        self.packs
            .get(id)
            .cloned()
            .ok_or_else(|| StoreErr::NotFound(format!("pack not found: {id}")))
    }

    fn load_worker(&self, id: &str) -> SRes<Value> {
        self.workers
            .get(id)
            .cloned()
            .ok_or_else(|| StoreErr::NotFound(format!("worker not found: {id}")))
    }

    pub fn verify(&self) -> Result<Value, String> {
        let n = self.events.len();
        assert_event_sequence(&self.events)?;
        // Views must match a fresh replay of the log.
        let mut packs = BTreeMap::new();
        let mut workers = BTreeMap::new();
        let mut knowledge = BTreeMap::new();
        let mut project = default_project();
        let mut next_qid = 1u64;
        for ev in &self.events {
            apply_event(
                &mut packs,
                &mut workers,
                &mut knowledge,
                &mut project,
                &mut next_qid,
                ev,
            )
            .map_err(|e| e.to_string())?;
        }
        if packs != self.packs {
            return Err("pack views diverge from events.jsonl; run gate rebuild".into());
        }
        if workers != self.workers {
            return Err("worker views diverge from events.jsonl; run gate rebuild".into());
        }
        if knowledge != self.knowledge {
            return Err("knowledge views diverge from events.jsonl; run gate rebuild".into());
        }
        if project != self.project {
            return Err("project view diverges from events.jsonl; run gate rebuild".into());
        }
        Ok(json!({
            "ok": true,
            "events": n,
            "next_event": self.meta["next_event"],
            "project_name": self.meta["project_name"],
            "views_match_log": true,
        }))
    }

    pub fn project_status(&self) -> Value {
        let open_decisions: Vec<Value> = self
            .project
            .get("decisions")
            .and_then(|d| d.as_array())
            .map(|a| {
                a.iter()
                    .filter(|d| d["status"].as_str() == Some("open"))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        let running = self.count_running_workers();
        json!({
            "project_name": self.meta["project_name"],
            "director": book_director(&self.root).unwrap_or_default(),
            "prime": book_prime(&self.root).unwrap_or_default(),
            // Pass 17 / 9.3: current project objective for a replacement Prime.
            "objective": self.project.get("objective").cloned().unwrap_or(json!("")),
            "paused": self.project["paused"],
            "pause_why": self.project["pause_why"],
            "paused_by": self.project["paused_by"],
            "protected_paths": self.project["protected_paths"].clone(),
            "limits": self.project["limits"].clone(),
            // Pass 15 / 9.2: accepted baseline for a replacement Prime.
            "accepted_baseline": self.project.get("accepted_baseline").cloned().unwrap_or(Value::Null),
            // Pass 17 / 9.8: open decisions (escalations awaiting Director).
            "open_decisions": open_decisions,
            "workers": self.workers.len(),
            "running_workers": running,
            "packs": self.packs.len(),
            "knowledge": self.knowledge.len(),
            "events": self.events.len(),
            "worker_ids": self.workers.keys().cloned().collect::<Vec<_>>(),
            "pack_summaries": self.packs.values().map(|p| json!({
                "id": p["id"],
                "state": p["state"],
                "builder": p["builder"],
                "checker": p["checker"],
                "priority": p["priority"],
            })).collect::<Vec<_>>(),
            "cost": self.cost_summary(),
            // Pass 17b / 3.13: usage hook on project status (limits surface).
            "provider_usage": provider_usage_hook(None),
        })
    }

    fn count_running_workers(&self) -> u64 {
        self.workers
            .values()
            .filter(|w| {
                if w["state"].as_str() != Some("Running") {
                    return false;
                }
                let pid = w["pid"].as_u64().unwrap_or(0) as u32;
                pid > 0 && process_alive(pid)
            })
            .count() as u64
    }

    fn cost_summary(&self) -> Value {
        let mut failed_checks = 0u64;
        for p in self.packs.values() {
            if let Some(arr) = p["checks"].as_array() {
                failed_checks += arr
                    .iter()
                    .filter(|c| c["outcome"].as_str() == Some("fail"))
                    .count() as u64;
            }
        }
        let ledger = self.project.get("cost_ledger").cloned().unwrap_or_else(|| {
            json!({ "entries": [], "totals": {}, "entry_count": 0 })
        });
        // Pass 17b / 3.13: usage hook is consulted wherever cost/limits surface.
        let usage = provider_usage_hook(None);
        json!({
            "workers": self.workers.len() as u64,
            "packs": self.packs.len() as u64,
            "knowledge": self.knowledge.len() as u64,
            "events": self.events.len() as u64,
            "failed_checks": failed_checks,
            "limits": self.project["limits"].clone(),
            // Pass 17b / 10.9: append-only cost ledger totals (gate log SoT).
            "ledger": ledger,
            "provider_usage": usage,
            // Pass 17b / 10.16: no paid limit — never refuse on cost.
            "paid_limit": PAID_LIMIT_DEFERRED,
            "note": "ASSUME-GATE-COST-1 + Director Dec 16: counts + recorded ledger; paid API limit deferred; provider usage hook empty.",
        })
    }

    pub fn project_cost(&self) -> Value {
        json!({ "cost": self.cost_summary(), "project": self.project.clone() })
    }

    /// Pass 17b / 10.9: append a cost record to the gate log (hand or worker report).
    /// Never refuses work for exceeding a paid budget (10.16 deferred).
    pub fn cost_record(
        &mut self,
        actor: &str,
        amount: &str,
        unit: &str,
        why: &str,
        source: &str,
        worker_id: Option<&str>,
    ) -> SRes<Value> {
        let amount = amount.trim();
        let unit = unit.trim();
        let why = why.trim();
        let source = source.trim();
        if amount.is_empty() {
            return Err(StoreErr::Invalid(
                "cost-record needs non-empty --amount".into(),
            ));
        }
        if unit.is_empty() {
            return Err(StoreErr::Invalid("cost-record needs non-empty --unit".into()));
        }
        if why.is_empty() {
            return Err(StoreErr::Invalid("cost-record needs non-empty --why".into()));
        }
        if source != "manual" && source != "worker_report" {
            return Err(StoreErr::Invalid(
                "cost-record --source must be manual or worker_report".into(),
            ));
        }
        if let Some(id) = worker_id {
            let _ = self.load_worker(id)?;
        }
        // Amount stored as string + parsed f64 when possible (display/totals).
        let amount_num = amount.parse::<f64>().ok();
        let mut body = json!({
            "amount": amount,
            "amount_num": amount_num,
            "unit": unit,
            "why": why,
            "source": source,
        });
        if let Some(id) = worker_id {
            body["worker_id"] = json!(id);
        }
        let ev = self.append("cost.record", actor, body)?;
        Ok(json!({
            "event": ev["n"],
            "cost": self.cost_summary(),
            "paid_limit": PAID_LIMIT_DEFERRED,
        }))
    }

    fn ensure_project_active(&self) -> SRes<()> {
        if self.project["paused"].as_bool() == Some(true) {
            let why = self.project["pause_why"].as_str().unwrap_or("");
            let by = self.project["paused_by"].as_str().unwrap_or("Director");
            return Err(StoreErr::Refused(format!(
                "project is paused by Director ({by}); resume with --why first ({why})"
            )));
        }
        Ok(())
    }

    fn require_director(&self, who: &str) -> SRes<()> {
        let director = book_director(&self.root).ok_or_else(|| {
            StoreErr::Refused("no Director recorded for this book (init person/director)".into())
        })?;
        if who != director {
            return Err(StoreErr::Refused(format!(
                "only Director ({director}) may do this, not {who}"
            )));
        }
        Ok(())
    }

    /// Level 0 Director pause: stop new assigns, claims and passes (Codex §10).
    pub fn project_pause(&mut self, actor: &str, why: &str) -> SRes<Value> {
        self.require_director(actor)?;
        if why.trim().is_empty() {
            return Err(StoreErr::Invalid("projects pause needs non-empty --why".into()));
        }
        if self.project["paused"].as_bool() == Some(true) {
            return Err(StoreErr::AlreadyDone("project already paused".into()));
        }
        let ev = self.append(
            "project.pause",
            actor,
            json!({ "why": why, "director": actor }),
        )?;
        Ok(json!({
            "project": self.project.clone(),
            "event": ev["n"],
        }))
    }

    pub fn project_resume(&mut self, actor: &str, why: &str) -> SRes<Value> {
        self.require_director(actor)?;
        if why.trim().is_empty() {
            return Err(StoreErr::Invalid("projects resume needs non-empty --why".into()));
        }
        if self.project["paused"].as_bool() != Some(true) {
            return Err(StoreErr::AlreadyDone("project is not paused".into()));
        }
        let ev = self.append(
            "project.resume",
            actor,
            json!({ "why": why, "director": actor }),
        )?;
        Ok(json!({
            "project": self.project.clone(),
            "event": ev["n"],
        }))
    }

    pub fn project_set_limits(
        &mut self,
        actor: &str,
        max_workers: Option<u64>,
        max_failed_attempts: Option<u64>,
        max_auto_retries: Option<u64>,
        max_events: Option<u64>,
        require_approval: Option<&str>,
    ) -> SRes<Value> {
        self.require_director(actor)?;
        if max_workers.is_none()
            && max_failed_attempts.is_none()
            && max_auto_retries.is_none()
            && max_events.is_none()
            && require_approval.is_none()
        {
            return Err(StoreErr::Invalid(
                "projects set-limits needs --max-workers, --max-failed-attempts, --max-auto-retries, --max-events, and/or --require-approval".into(),
            ));
        }
        let mut body = json!({ "director": actor });
        if let Some(n) = max_workers {
            body["max_workers"] = json!(n);
        }
        if let Some(n) = max_failed_attempts {
            body["max_failed_attempts"] = json!(n);
        }
        if let Some(n) = max_auto_retries {
            body["max_auto_retries"] = json!(n);
        }
        if let Some(n) = max_events {
            body["max_events"] = json!(n);
        }
        if let Some(s) = require_approval {
            body["require_approval"] = json!(s);
        }
        let ev = self.append("project.set_limits", actor, body)?;
        // Pass 17b / 3.13: usage hook consulted on the limits path.
        Ok(json!({
            "project": self.project.clone(),
            "event": ev["n"],
            "provider_usage": provider_usage_hook(None),
        }))
    }

    /// Pass 17 / 9.3: set the current project objective (Prime or Director).
    pub fn project_set_objective(&mut self, actor: &str, text: &str) -> SRes<Value> {
        if text.trim().is_empty() {
            return Err(StoreErr::Invalid(
                "projects set-objective needs non-empty --text".into(),
            ));
        }
        // Director or Prime may set it.
        if self.require_director(actor).is_err() {
            self.require_prime_actor(actor)?;
        }
        let ev = self.append(
            "project.set_objective",
            actor,
            json!({ "text": text, "by": actor }),
        )?;
        Ok(json!({
            "objective": text,
            "project": self.project.clone(),
            "event": ev["n"],
        }))
    }

    /// Declare project protected paths (world rules, acceptance fixtures). Director only.
    /// Recorded in the log; hashed at pack issue; rechecked on return (never silent).
    pub fn project_set_protected_paths(&mut self, actor: &str, paths_csv: &str) -> SRes<Value> {
        self.require_director(actor)?;
        let mut paths: Vec<String> = Vec::new();
        for raw in paths_csv.split(',') {
            let p = raw.trim();
            if p.is_empty() {
                continue;
            }
            if p.contains('\0') || p.contains("..") || Path::new(p).is_absolute() {
                return Err(StoreErr::Refused(format!(
                    "protected path '{p}' refused (no absolute, .., or null)"
                )));
            }
            let norm = p.trim_start_matches("./").to_string();
            if !paths.iter().any(|x| x == &norm) {
                paths.push(norm);
            }
        }
        paths.sort();
        let ev = self.append(
            "project.set_protected_paths",
            actor,
            json!({ "director": actor, "paths": paths }),
        )?;
        Ok(json!({ "project": self.project.clone(), "event": ev["n"] }))
    }

    pub fn packs_set_priority(&mut self, actor: &str, id: &str, priority: &str) -> SRes<Value> {
        self.require_director(actor)?;
        if priority.trim().is_empty() {
            return Err(StoreErr::Invalid("packs set-priority needs non-empty --priority".into()));
        }
        let _ = self.load_pack(id)?;
        let ev = self.append(
            "pack.set_priority",
            actor,
            json!({ "id": id, "priority": priority }),
        )?;
        let pack = self.load_pack(id)?;
        Ok(json!({ "pack": pack, "event": ev["n"] }))
    }

    pub fn workers_list(&self) -> Value {
        json!({ "workers": self.workers.values().cloned().collect::<Vec<_>>() })
    }

    /// Pass 12 / 2.4: list capabilities for one worker or all.
    pub fn workers_capabilities(&self, id: Option<&str>) -> SRes<Value> {
        match id {
            Some(id) => {
                let w = self.load_worker(id)?;
                Ok(json!({
                    "id": id,
                    "capabilities": w["capabilities"].clone(),
                    "model": w["model"].clone(),
                    "provider": w["provider"].clone(),
                }))
            }
            None => {
                let rows: Vec<Value> = self
                    .workers
                    .values()
                    .map(|w| {
                        json!({
                            "id": w["id"],
                            "capabilities": w["capabilities"],
                            "model": w["model"],
                            "provider": w["provider"],
                        })
                    })
                    .collect();
                Ok(json!({ "workers": rows }))
            }
        }
    }

    /// Pass 12 / 2.14+10.5: pause one worker with why. Stops a live process; already Paused → 6.
    /// Allowed while the project is Director-paused (same as stop).
    pub fn workers_pause(&mut self, actor: &str, id: &str, why: &str) -> SRes<Value> {
        validate_worker_id(id)?;
        if why.trim().is_empty() {
            return Err(StoreErr::Invalid(
                "workers pause needs non-empty --why".into(),
            ));
        }
        let _ = self.reconcile_worker_exits(actor)?;
        let w = self.load_worker(id)?;
        let state = w["state"].as_str().unwrap_or("");
        let pid = w["pid"].as_u64().unwrap_or(0) as u32;
        let alive = process_alive(pid);
        if state == "Paused" && !alive {
            return Err(StoreErr::AlreadyDone(format!(
                "worker {id} already paused"
            )));
        }
        let cwd = worker_cwd(&self.root, id, &w);
        let launched = w["last_launch_unix"].as_u64();
        let orphans = live_our_worker_pids(id, &cwd);
        if alive && !process_is_our_worker(pid, id, &cwd, launched) {
            let _ = self.append(
                "worker.stale_pid",
                actor,
                json!({
                    "id": id,
                    "foreign_pid": pid,
                    "from": state,
                    "state": "Paused",
                    "why": "recorded pid is alive but is not this worker's process (pid may have been reused); foreign process left alone; cleared stale pid",
                }),
            )?;
            return Err(StoreErr::Refused(format!(
                "worker {id} pid {pid} is alive but is not this worker's process (pid may have been reused); refuse to pause foreign process; cleared stale pid so worker is not stuck"
            )));
        }
        if alive || !orphans.is_empty() {
            stop_all_our_worker_processes(pid, id, &cwd)?;
            if process_alive(pid) || !live_our_worker_pids(id, &cwd).is_empty() {
                return Err(StoreErr::Other(format!(
                    "worker {id} still has live processes after pause stop; refuse to record Paused"
                )));
            }
        }
        let prev = state.to_string();
        let ev = self.append(
            "worker.pause",
            actor,
            json!({
                "id": id,
                "pid": pid,
                "from": prev,
                "state": "Paused",
                "why": why,
                "was_alive": alive,
            }),
        )?;
        let w = self.load_worker(id)?;
        Ok(json!({
            "worker": w,
            "pid": pid,
            "process_alive": process_alive(pid),
            "why": why,
            "event": ev["n"],
        }))
    }

    pub fn workers_status(&mut self, id: Option<&str>) -> Result<Value, String> {
        // Pass 11: dead process while "Running" → worker.exit + state follows.
        self.reconcile_worker_exits("system")
            .map_err(|e| format!("{e:?}"))?;
        match id {
            Some(id) => {
                let mut w = self.load_worker(id).map_err(|e| format!("{e:?}"))?;
                let pid = w["pid"].as_u64().unwrap_or(0) as u32;
                if let Some(obj) = w.as_object_mut() {
                    obj.insert("process_alive".into(), json!(process_alive(pid)));
                    // Pass 17b / 3.13: usage hook called on every worker status.
                    obj.insert("usage".into(), provider_usage_hook(Some(id)));
                }
                Ok(w)
            }
            None => {
                let mut list = self.workers_list();
                if let Some(arr) = list["workers"].as_array_mut() {
                    for w in arr.iter_mut() {
                        let wid = w["id"].as_str().unwrap_or("").to_string();
                        if let Some(obj) = w.as_object_mut() {
                            obj.insert("usage".into(), provider_usage_hook(Some(&wid)));
                        }
                    }
                }
                // Also expose the hook at the list root so callers see it was invoked.
                if let Some(obj) = list.as_object_mut() {
                    obj.insert("provider_usage".into(), provider_usage_hook(None));
                }
                Ok(list)
            }
        }
    }

    /// When a launched process has exited, append `worker.exit` and move state off Running.
    pub fn reconcile_worker_exits(&mut self, actor: &str) -> SRes<Vec<String>> {
        let mut exited = Vec::new();
        let ids: Vec<String> = self.workers.keys().cloned().collect();
        for id in ids {
            let w = match self.workers.get(&id) {
                Some(w) => w.clone(),
                None => continue,
            };
            let state = w["state"].as_str().unwrap_or("");
            if state != "Running" && state != "Starting" {
                continue;
            }
            let pid = w["pid"].as_u64().unwrap_or(0) as u32;
            // Pass 13: pull/answer may set Running as assignment state with no OS
            // process (pid 0). Only reconcile real launches (pid > 0).
            if pid == 0 {
                continue;
            }
            if process_alive(pid) {
                continue;
            }
            let cwd = worker_cwd(&self.root, &id, &w);
            // Gap 2: wrapper dead but real worker still live — do not mark Failed yet.
            if !live_our_worker_pids(&id, &cwd).is_empty() {
                continue;
            }
            let exit_code = read_worker_exit_code(&cwd);
            let _ = self.append(
                "worker.exit",
                actor,
                json!({
                    "id": id,
                    "pid": pid,
                    "exit_code": exit_code,
                    "from": state,
                    "state": "Failed",
                }),
            )?;
            exited.push(id);
        }
        Ok(exited)
    }

    pub fn workers_register(
        &mut self,
        actor: &str,
        id: &str,
        model: &str,
        provider: &str,
        caps: &str,
        extra: &Value,
    ) -> SRes<Value> {
        validate_worker_id(id)?;
        // Pass 17 / 10.14: registered workers may not create workers (recursive).
        if self.workers.contains_key(actor) {
            return Err(StoreErr::Refused(format!(
                "recursive worker creation refused: worker {actor} may not register workers"
            )));
        }
        // Pass 17 / 10.11: max_workers counts *running* workers (enforced at launch),
        // not registered count.
        if self.workers.contains_key(id) {
            return Err(StoreErr::AlreadyDone(format!("worker already registered: {id}")));
        }
        self.consume_approval_if_required("register", id)?;
        let capabilities: Vec<String> = caps
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let mut body = json!({
            "id": id,
            "model": model,
            "provider": provider,
            "capabilities": capabilities,
            "state": "Available",
        });
        // Codex §3 registry fields (optional; data only — no process launch).
        for key in [
            "executable",
            "version",
            "cwd",
            "branch",
            "can_resume",
            "needs_human",
        ] {
            if let Some(v) = extra.get(key) {
                if !v.is_null() {
                    body[key] = v.clone();
                }
            }
        }
        let layout = ensure_worker_layout(&self.root, id)?;
        body["layout"] = layout.clone();
        let ev = self.append("worker.register", actor, body)?;
        let w = self.load_worker(id)?;
        Ok(json!({
            "worker": w,
            "layout": layout,
            "event": ev["n"],
            "states": WORKER_STATES
        }))
    }

    /// Recreate the on-disk Codex §4 layout from the recorded worker view (WS-D6).
    pub fn workers_ensure_layout(&mut self, id: &str) -> SRes<Value> {
        validate_worker_id(id)?;
        let _ = self.load_worker(id)?;
        let layout = ensure_worker_layout(&self.root, id)?;
        if let Some(w) = self.workers.get_mut(id) {
            w["layout"] = layout.clone();
        }
        self.write_views()?;
        Ok(json!({ "worker_id": id, "layout": layout, "ensured": true }))
    }

    /// Move `workers/<id>/` to `.ws/gate/archive/<id>/<timestamp>/` (never delete).
    /// Failed experiments stay recoverable; accepted work remains in the gate log.
    pub fn workers_cleanup(&mut self, actor: &str, id: &str) -> SRes<Value> {
        validate_worker_id(id)?;
        let _ = self.load_worker(id)?;
        let director = book_director(&self.root);
        if actor != id && director.as_deref() != Some(actor) {
            return Err(StoreErr::Refused(format!(
                "only Director or worker {id} may cleanup workers/{id}/"
            )));
        }
        let src = worker_tree_root(&self.root, id);
        if !src.exists() {
            return Err(StoreErr::AlreadyDone(format!(
                "workers/{id}/ already absent (nothing to archive)"
            )));
        }
        let stamp = now_stamp();
        let dest_rel = format!("{GATE_DIR}/archive/{id}/{stamp}");
        let dest = self.root.join(&dest_rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| StoreErr::Other(e.to_string()))?;
        }
        fs::rename(&src, &dest).map_err(|e| {
            StoreErr::Other(format!(
                "cleanup archive rename workers/{id}/ → {dest_rel} failed: {e}"
            ))
        })?;
        let ev = self.append(
            "worker.cleanup",
            actor,
            json!({
                "id": id,
                "from": format!("workers/{id}"),
                "archive_dir": dest_rel,
            }),
        )?;
        let archive_abs = dest.display().to_string();
        Ok(json!({
            "worker_id": id,
            "archive_dir": archive_abs,
            "archive_rel": dest_rel,
            "event": ev["n"],
        }))
    }

    /// Record a lifecycle state change (Codex §3). Data-only; prefer launch/stop/resume for processes.
    pub fn workers_set_state(&mut self, actor: &str, id: &str, state: &str) -> SRes<Value> {
        if !WORKER_STATES.contains(&state) {
            return Err(StoreErr::Invalid(format!(
                "unknown worker state '{state}'; want one of: {}",
                WORKER_STATES.join(", ")
            )));
        }
        let w = self.load_worker(id)?;
        let prev = w["state"].as_str().unwrap_or("").to_string();
        if prev == state {
            return Err(StoreErr::AlreadyDone(format!(
                "worker {id} already in state {state}"
            )));
        }
        let ev = self.append(
            "worker.state",
            actor,
            json!({"id": id, "state": state, "from": prev}),
        )?;
        let w = self.load_worker(id)?;
        Ok(json!({ "worker": w, "event": ev["n"], "from": prev, "state": state }))
    }

    /// Launch the worker's OS process (Codex §3). Refuses while Director-paused.
    /// Pass 13: hands the assigned (or `--pack`) prompt/pack into the process via
    /// env + PROMPT.md; records Starting→Running from lifecycle events (not set-state).
    pub fn workers_launch(
        &mut self,
        actor: &str,
        id: &str,
        pack_override: Option<&str>,
    ) -> SRes<Value> {
        self.ensure_project_active()?;
        validate_worker_id(id)?;
        let _ = self.reconcile_worker_exits(actor)?;
        let w = self.load_worker(id)?;
        let pid = w["pid"].as_u64().unwrap_or(0) as u32;
        if w["state"].as_str() == Some("Running") && process_alive(pid) {
            return Err(StoreErr::AlreadyDone(format!(
                "worker {id} already running (pid {pid})"
            )));
        }
        // Pass 17b / 3.13: usage hook is consulted on the limits path (records nothing).
        let _usage_on_limits = provider_usage_hook(Some(id));
        let _ = _usage_on_limits;
        // Pass 17 / 10.11: concurrent = running processes.
        let max_w = self.project["limits"]["max_workers"].as_u64().unwrap_or(0);
        if max_w > 0 {
            let running = self.count_running_workers();
            if running >= max_w {
                return Err(StoreErr::Refused(format!(
                    "max_workers limit {max_w} reached ({running} running); Director must raise the limit or stop a worker"
                )));
            }
        }
        // Pass 17 / 10.13: automatic retry budget after Failed exits.
        let max_retries = self.project["limits"]["max_auto_retries"]
            .as_u64()
            .unwrap_or(0);
        let retries = w["auto_retry_count"].as_u64().unwrap_or(0);
        let prev_failed = w["state"].as_str() == Some("Failed");
        if max_retries > 0 && prev_failed && retries >= max_retries {
            return Err(StoreErr::Refused(format!(
                "worker {id} hit max_auto_retries ({max_retries}); Director must raise the limit"
            )));
        }
        self.consume_approval_if_required("launch", id)?;
        let exe = w["executable"].as_str().unwrap_or("").to_string();
        if exe.trim().is_empty() {
            return Err(StoreErr::Refused(format!(
                "worker {id} has no executable; register with --executable"
            )));
        }
        let _ = ensure_worker_layout(&self.root, id)?;
        let cwd = worker_cwd(&self.root, id, &w);
        let pack_id = resolve_launch_pack(&w, pack_override)?;
        if let Some(p) = pack_override {
            if !self.packs.contains_key(p) {
                return Err(StoreErr::NotFound(format!("pack not found: {p}")));
            }
        }
        let handoff = prepare_worker_handoff(&self.root, id, &pack_id, self.packs.get(&pack_id))?;
        let session = write_worker_session(&self.root, id, &pack_id, "launch", false)?;
        let prev = w["state"].as_str().unwrap_or("").to_string();
        // Event-driven Starting (3.4/3.10/3.15) before the OS process is up.
        if prev != "Starting" {
            let _ = self.append(
                "worker.state",
                actor,
                json!({ "id": id, "state": "Starting", "from": prev, "why": "launch" }),
            )?;
        }
        let new_pid = spawn_worker_process(
            &exe,
            &cwd,
            id,
            &self.root,
            SpawnOpts {
                mode: "launch",
                pack_id: &pack_id,
                pack_file: handoff.pack_file.as_deref(),
                prompt_file: Some(handoff.prompt_file.as_str()),
                session_file: Some(session.path.as_str()),
                append_logs: false,
            },
        )?;
        let next_retries = if prev_failed { retries.saturating_add(1) } else { retries };
        let ev = self.append(
            "worker.launch",
            actor,
            json!({
                "id": id,
                "pid": new_pid,
                "executable": exe,
                "cwd": cwd.strip_prefix(&self.root).unwrap_or(&cwd).display().to_string(),
                "from": "Starting",
                "state": "Running",
                "mode": "launch",
                "pack_id": pack_id,
                "prompt_file": handoff.prompt_rel,
                "pack_file": handoff.pack_rel,
                "session_id": session.session_id,
                "session_file": session.rel,
                "auto_retry_count": next_retries,
            }),
        )?;
        let w = self.load_worker(id)?;
        Ok(json!({
            "worker": w,
            "pid": new_pid,
            "process_alive": process_alive(new_pid),
            "pack_id": pack_id,
            "prompt_file": handoff.prompt_file,
            "pack_file": handoff.pack_file,
            "session_id": session.session_id,
            "mode": "launch",
            "event": ev["n"],
        }))
    }

    /// Stop the worker's OS process. Idempotent when already stopped (exit 6).
    /// Allowed while Director-paused so processes can be halted under a pause.
    /// Pass C: only stop a process that is really ours (pid reuse check). If stop
    /// cannot be completed, refuse and do **not** record Paused.
    pub fn workers_stop(&mut self, actor: &str, id: &str) -> SRes<Value> {
        validate_worker_id(id)?;
        let w = self.load_worker(id)?;
        let pid = w["pid"].as_u64().unwrap_or(0) as u32;
        let state = w["state"].as_str().unwrap_or("");
        let cwd = worker_cwd(&self.root, id, &w);
        let launched = w["last_launch_unix"].as_u64();
        let alive = process_alive(pid);
        let orphans = live_our_worker_pids(id, &cwd);
        if !alive && orphans.is_empty() && state != "Running" && state != "Starting" {
            return Err(StoreErr::AlreadyDone(format!(
                "worker {id} already stopped (state {state})"
            )));
        }
        // Gap 3: saved pid belongs to another program — never kill it; clear stale
        // bookmark so the worker is not stuck Running with a foreign pid.
        if alive && !process_is_our_worker(pid, id, &cwd, launched) {
            let _ = self.append(
                "worker.stale_pid",
                actor,
                json!({
                    "id": id,
                    "foreign_pid": pid,
                    "from": state,
                    "state": "Paused",
                    "why": "recorded pid is alive but is not this worker's process (pid may have been reused); foreign process left alone; cleared stale pid",
                }),
            )?;
            return Err(StoreErr::Refused(format!(
                "worker {id} pid {pid} is alive but is not this worker's process (pid may have been reused); refuse to stop foreign process; cleared stale pid so worker is not stuck"
            )));
        }
        // Gap 2: wrapper may be dead while real worker (orphan) still writes.
        // Gap 1: older non-pgid launches — stop_all walks descendants.
        if alive || !orphans.is_empty() {
            stop_all_our_worker_processes(pid, id, &cwd)?;
            if process_alive(pid) || !live_our_worker_pids(id, &cwd).is_empty() {
                return Err(StoreErr::Other(format!(
                    "worker {id} still has live processes after stop; refuse to record Paused"
                )));
            }
        }
        let prev = state.to_string();
        let ev = self.append(
            "worker.stop",
            actor,
            json!({
                "id": id,
                "pid": pid,
                "from": prev,
                "state": "Paused",
                "was_alive": alive,
            }),
        )?;
        let w = self.load_worker(id)?;
        Ok(json!({
            "worker": w,
            "pid": pid,
            "process_alive": process_alive(pid),
            "event": ev["n"],
        }))
    }

    /// Resume a stopped worker process (requires can_resume). Refuses while paused.
    /// Pass 13 / 3.14: continues the same session (WS_MODE=resume, same session_id)
    /// rather than starting a fresh script identity.
    pub fn workers_resume(&mut self, actor: &str, id: &str) -> SRes<Value> {
        self.ensure_project_active()?;
        validate_worker_id(id)?;
        let _ = self.reconcile_worker_exits(actor)?;
        let w = self.load_worker(id)?;
        let pid = w["pid"].as_u64().unwrap_or(0) as u32;
        if w["state"].as_str() == Some("Running") && process_alive(pid) {
            return Err(StoreErr::AlreadyDone(format!(
                "worker {id} already running (pid {pid})"
            )));
        }
        if w["can_resume"].as_bool() != Some(true) {
            return Err(StoreErr::Refused(format!(
                "worker {id} cannot resume (register with --can-resume)"
            )));
        }
        let exe = w["executable"].as_str().unwrap_or("").to_string();
        if exe.trim().is_empty() {
            return Err(StoreErr::Refused(format!(
                "worker {id} has no executable; cannot resume"
            )));
        }
        let _ = ensure_worker_layout(&self.root, id)?;
        let cwd = worker_cwd(&self.root, id, &w);
        let pack_id = resolve_launch_pack(&w, None).unwrap_or_default();
        let handoff = prepare_worker_handoff(&self.root, id, &pack_id, self.packs.get(&pack_id))?;
        let session = write_worker_session(&self.root, id, &pack_id, "resume", true)?;
        let prev = w["state"].as_str().unwrap_or("").to_string();
        if prev != "Starting" {
            let _ = self.append(
                "worker.state",
                actor,
                json!({ "id": id, "state": "Starting", "from": prev, "why": "resume" }),
            )?;
        }
        let new_pid = spawn_worker_process(
            &exe,
            &cwd,
            id,
            &self.root,
            SpawnOpts {
                mode: "resume",
                pack_id: &pack_id,
                pack_file: handoff.pack_file.as_deref(),
                prompt_file: Some(handoff.prompt_file.as_str()),
                session_file: Some(session.path.as_str()),
                append_logs: true,
            },
        )?;
        let ev = self.append(
            "worker.resume",
            actor,
            json!({
                "id": id,
                "pid": new_pid,
                "executable": exe,
                "cwd": cwd.strip_prefix(&self.root).unwrap_or(&cwd).display().to_string(),
                "from": "Starting",
                "state": "Running",
                "mode": "resume",
                "pack_id": pack_id,
                "prompt_file": handoff.prompt_rel,
                "pack_file": handoff.pack_rel,
                "session_id": session.session_id,
                "session_file": session.rel,
                "resume_count": session.resume_count,
            }),
        )?;
        let w = self.load_worker(id)?;
        Ok(json!({
            "worker": w,
            "pid": new_pid,
            "process_alive": process_alive(new_pid),
            "pack_id": pack_id,
            "prompt_file": handoff.prompt_file,
            "session_id": session.session_id,
            "resume_count": session.resume_count,
            "mode": "resume",
            "event": ev["n"],
        }))
    }

    pub fn packs_create(
        &mut self,
        actor: &str,
        id: &str,
        builder: &str,
        checker: &str,
        objective: &str,
        reason: &str,
        items_raw: &str,
        extra: &Value,
    ) -> SRes<Value> {
        self.ensure_project_active()?;
        // Pass 16 / 1.4: only Prime (or recorded book prime) creates packs.
        self.require_prime_actor(actor)?;
        if self.packs.contains_key(id) {
            return Err(StoreErr::AlreadyDone(format!("pack already exists: {id}")));
        }
        let _ = self.load_worker(builder)?;
        let _ = self.load_worker(checker)?;
        if builder == checker {
            return Err(StoreErr::Refused(
                "builder and checker must be different workers".into(),
            ));
        }
        // Roles: named builder/checker must carry the matching capability.
        self.require_worker_capability(builder, "builder")?;
        self.require_worker_capability(checker, "checker")?;
        let items = parse_items(items_raw)?;
        let project = book_project_name(&self.root).unwrap_or_else(|| "unnamed".into());
        let non_git = extra["non_git"].as_bool() == Some(true)
            || extra["non_git"].as_str() == Some("true")
            || extra["non_git"].as_str() == Some("");
        let research = pack_is_research_extra(extra);
        let kind = if research {
            "research"
        } else {
            extra["kind"].as_str().unwrap_or("engineering")
        };
        let start_in = extra["starting_revision"].as_str().unwrap_or("").trim();
        let starting_revision =
            resolve_pack_start(&self.root, start_in, non_git, /*explicit*/ !start_in.is_empty())?;
        // Codex §5 assignment fields (defaults empty; present so PACK is complete).
        let mut pack = json!({
            "id": id,
            "project": project,
            "revision": 1,
            "issuer": actor,
            "builder": builder,
            "checker": checker,
            "priority": extra["priority"].as_str().unwrap_or(""),
            "starting_revision": starting_revision,
            "non_git": non_git,
            "research": research,
            "kind": kind,
            "predecessor": extra["predecessor"].as_str().unwrap_or("none"),
            "branch": extra["branch"].as_str().unwrap_or(""),
            "file_permissions": extra["file_permissions"].as_str().unwrap_or(""),
            "objective": objective,
            "reason": reason,
            "core_designs": extra["core_designs"].as_str().unwrap_or(""),
            "governing_rules": extra["governing_rules"].as_str().unwrap_or(""),
            "fixtures": extra["fixtures"].as_str().unwrap_or(""),
            "required_outputs": extra["required_outputs"].as_str().unwrap_or(""),
            "acceptance": extra["acceptance"].as_str().unwrap_or(""),
            "failure_cases": extra["failure_cases"].as_str().unwrap_or(""),
            "stop_conditions": extra["stop_conditions"].as_str().unwrap_or(""),
            "return_route": extra["return_route"].as_str().unwrap_or(""),
            "items": items,
            "state": "Draft",
            "questions": [],
            "returns": [],
            "checks": [],
            "paused": false,
            "superseded": false,
            "superseded_by": Value::Null,
            "knowledge_ids": [],
            "pack_hash": "",
            "protected_baseline": {},
        });
        let hash = hash_pack(&pack);
        pack["pack_hash"] = json!(hash);
        let mut body = pack.clone();
        body.as_object_mut().map(|m| {
            m.remove("questions");
            m.remove("returns");
            m.remove("checks");
            m.remove("paused");
            m.remove("state");
            m.remove("knowledge_ids");
        });
        let ev = self.append("pack.create", actor, body)?;
        let pack = self.load_pack(id)?;
        Ok(json!({ "pack": pack, "event": ev["n"] }))
    }

    /// Mark a pack superseded by a successor (Codex §5 / §7). Log is SoT.
    /// Pass 13 / 5.25: notify the builder via inbox drop + worker.notice event
    /// so a running (or later resumed) worker can see the pack was superseded.
    pub fn packs_supersede(&mut self, actor: &str, id: &str, successor: &str) -> SRes<Value> {
        let pack = self.load_pack(id)?;
        if pack["state"].as_str() == Some("Superseded") || pack["superseded"].as_bool() == Some(true)
        {
            return Err(StoreErr::AlreadyDone(format!("pack {id} already superseded")));
        }
        let _ = self.load_pack(successor)?;
        if id == successor {
            return Err(StoreErr::Invalid(
                "packs supersede: --id and --successor must differ".into(),
            ));
        }
        let builder = pack["builder"].as_str().unwrap_or("").to_string();
        let ev = self.append(
            "pack.supersede",
            actor,
            json!({ "id": id, "successor": successor, "notify": builder }),
        )?;
        let notice = if !builder.is_empty() && self.workers.contains_key(&builder) {
            let path = write_worker_inbox(
                &self.root,
                &builder,
                &format!("supersede-{id}.json"),
                &json!({
                    "kind": "superseded",
                    "pack_id": id,
                    "successor": successor,
                    "event": ev["n"],
                }),
            )?;
            // Assignment working copy marker (when the pack was pulled).
            let assign = self
                .root
                .join("workers")
                .join(&builder)
                .join("assignment")
                .join(id);
            if assign.is_dir() {
                let _ = fs::write(
                    assign.join("SUPERSEDED.md"),
                    format!(
                        "# Pack {id} superseded\n\nSuccessor: {successor}\nDo not continue this pack; pull the successor.\n"
                    ),
                );
            }
            let notice_ev = self.append(
                "worker.notice",
                actor,
                json!({
                    "to": builder,
                    "kind": "superseded",
                    "pack_id": id,
                    "successor": successor,
                    "inbox": path.rel,
                }),
            )?;
            Some(json!({
                "to": builder,
                "inbox": path.path,
                "event": notice_ev["n"],
            }))
        } else {
            None
        };
        let pack = self.load_pack(id)?;
        Ok(json!({
            "pack": pack,
            "successor": successor,
            "event": ev["n"],
            "notice": notice,
        }))
    }

    pub fn packs_issue(&mut self, actor: &str, id: &str) -> SRes<Value> {
        self.ensure_project_active()?;
        // Pass 16 / 1.4: Prime issues assignments.
        self.require_prime_actor(actor)?;
        let pack = self.load_pack(id)?;
        assert_pack_start_ok(&self.root, &pack)?;
        let state = pack["state"].as_str().unwrap_or("");
        if state == "Issued" {
            return Err(StoreErr::AlreadyDone(format!("pack {id} already issued")));
        }
        if state != "Draft" && state != "Rejected" {
            return Err(StoreErr::Refused(format!(
                "pack {id} state is {state}; issue only from Draft or Rejected"
            )));
        }
        let mut revision = pack["revision"].as_u64().unwrap_or(1);
        let mut pack_hash = pack["pack_hash"].clone();
        if state == "Rejected" {
            revision += 1;
            let mut for_hash = pack.clone();
            for_hash["revision"] = json!(revision);
            pack_hash = json!(hash_pack(&for_hash));
        }
        // Snapshot protected-path content hashes at assign (never silent later).
        let protected_baseline = snapshot_protected_baseline(&self.root, &self.project);
        let ev = self.append(
            "pack.issue",
            actor,
            json!({
                "id": id,
                "revision": revision,
                "pack_hash": pack_hash,
                "builder": pack["builder"],
                "protected_baseline": protected_baseline,
            }),
        )?;
        let pack = self.load_pack(id)?;
        Ok(json!({ "pack": pack, "event": ev["n"] }))
    }

    pub fn packs_pull(&mut self, root: &Path, actor: &str, id: &str) -> SRes<Value> {
        self.ensure_project_active()?;
        let pack = self.load_pack(id)?;
        let builder = pack["builder"].as_str().unwrap_or("");
        if actor != builder {
            return Err(StoreErr::Refused(format!(
                "only builder {builder} may pull pack {id}"
            )));
        }
        // Pass 16 / 1.4: pull requires builder capability (roles are software-checked).
        self.require_worker_capability(actor, "builder")?;
        let state = pack["state"].as_str().unwrap_or("");
        if !matches!(state, "Issued" | "Claimed" | "Running" | "Blocked") {
            return Err(StoreErr::Refused(format!(
                "pack {id} state is {state}; pull needs Issued/Claimed/Running/Blocked"
            )));
        }
        if pack["paused"].as_bool() == Some(true) {
            return Err(StoreErr::Refused(format!("pack {id} is paused; resume first")));
        }
        if pack["state"].as_str() == Some("Superseded") || pack["superseded"].as_bool() == Some(true)
        {
            return Err(StoreErr::Refused(format!(
                "pack {id} is superseded; pull the successor instead"
            )));
        }

        validate_worker_id(actor)?;
        let layout = ensure_worker_layout(root, actor)?;
        // W2: revision + short pack_hash scope so Reject→reissue cannot absorb r1 leftovers.
        let scope = pack_scope_key(&pack);
        let work_dir = root
            .join("workers")
            .join(actor)
            .join("assignment")
            .join(id)
            .join(&scope);
        fs::create_dir_all(&work_dir).map_err(|e| StoreErr::Other(e.to_string()))?;
        fs::create_dir_all(work_dir.join("evidence")).map_err(|e| StoreErr::Other(e.to_string()))?;
        // Codex §4 sibling folders for provenance and experiment isolation.
        let return_dir = root
            .join("workers")
            .join(actor)
            .join("return")
            .join(id)
            .join(&scope);
        let evidence_dir = root
            .join("workers")
            .join(actor)
            .join("evidence")
            .join(id)
            .join(&scope);
        fs::create_dir_all(&return_dir).map_err(|e| StoreErr::Other(e.to_string()))?;
        fs::create_dir_all(&evidence_dir).map_err(|e| StoreErr::Other(e.to_string()))?;
        // Compatibility tip for tooling/tests: mirror current RETURN under assignment/<id>/.
        let tip_assign = root.join("workers").join(actor).join("assignment").join(id);
        fs::create_dir_all(&tip_assign).map_err(|e| StoreErr::Other(e.to_string()))?;

        let assignment_dir = work_dir
            .strip_prefix(root)
            .unwrap_or(&work_dir)
            .display()
            .to_string();
        let ret_rel = work_dir
            .join("RETURN.json")
            .strip_prefix(root)
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| work_dir.join("RETURN.json").display().to_string());
        let return_dir_rel = return_dir
            .strip_prefix(root)
            .unwrap_or(&return_dir)
            .display()
            .to_string();
        let evidence_dir_rel = evidence_dir
            .strip_prefix(root)
            .unwrap_or(&evidence_dir)
            .display()
            .to_string();

        // Pass 16 + Pass 20: snapshot peer worker trees at pull. Attribution at return
        // uses the gate log (WS-D6): peer-authored events after this fence are activity,
        // not an unauthorized write by the submitting worker.
        let isolation_fence = snapshot_peer_worker_trees(root, actor);
        let ev = self.append(
            "pack.pull",
            actor,
            json!({
                "id": id,
                "revision": pack["revision"],
                "pack_hash": pack["pack_hash"],
                "assignment_dir": assignment_dir,
                "return_form": ret_rel,
                "return_dir": return_dir_rel,
                "evidence_dir": evidence_dir_rel,
                "layout": layout,
                "isolation_fence": isolation_fence,
            }),
        )?;

        // Working copies for the builder (not gate control-plane views).
        let pack_now = self.load_pack(id)?;
        let pack_path = work_dir.join("PACK.json");
        write_json(&pack_path, &pack_now).map_err(StoreErr::Other)?;
        let empty = empty_return_form(&pack_now);
        let ret_path = work_dir.join("RETURN.json");
        // Pass 20 / DEFECT 2: keep a filled RETURN on repeat pull (preserve bytes)
        // when it still pins the current pack_hash. Re-issue bumps pack_hash → fresh
        // template (M07). Choice: preserve over confirm — safer on a non-interactive CLI.
        let cur_hash = pack_now["pack_hash"].as_str();
        let ret_preserved = preserve_existing_return_form(&ret_path, &empty, cur_hash)?;
        let ret_txt = work_dir.join("RETURN.txt");
        if ret_preserved {
            // leave RETURN.txt as-is when JSON was preserved
        } else {
            fs::write(&ret_txt, empty_return_text(&pack_now))
                .map_err(|e| StoreErr::Other(e.to_string()))?;
        }
        // Mirror under return/<pack>/ — same preserve rule.
        let mirror_json = return_dir.join("RETURN.json");
        let mirror_preserved = preserve_existing_return_form(&mirror_json, &empty, cur_hash)?;
        let mirror_txt = return_dir.join("RETURN.txt");
        if !mirror_preserved {
            fs::write(&mirror_txt, empty_return_text(&pack_now))
                .map_err(|e| StoreErr::Other(e.to_string()))?;
        }
        // Tip mirrors (unscoped assignment/<id>/) track the current scope.
        // When RETURN was preserved in-scope, leave tip RETURN alone if it already
        // matches this pack_hash (Pass 20 repeat-pull byte identity).
        let tip_pack = tip_assign.join("PACK.json");
        let tip_ret = tip_assign.join("RETURN.json");
        let tip_txt = tip_assign.join("RETURN.txt");
        let _ = fs::copy(&pack_path, &tip_pack);
        let tip_ok = preserve_existing_return_form(&tip_ret, &empty, cur_hash)?;
        if !tip_ok {
            let _ = fs::copy(&ret_path, &tip_ret);
            if ret_txt.is_file() {
                let _ = fs::copy(&ret_txt, &tip_txt);
            } else {
                let _ = fs::write(&tip_txt, empty_return_text(&pack_now));
            }
        }

        Ok(json!({
            "pack_id": id,
            "revision": pack_now["revision"],
            "pack_hash": pack_now["pack_hash"],
            "scope": scope,
            "assignment_dir": work_dir.display().to_string(),
            "assignment_tip": tip_assign.display().to_string(),
            "pack_file": pack_path.display().to_string(),
            "empty_return": ret_path.display().to_string(),
            "empty_return_text": ret_txt.display().to_string(),
            "return_dir": return_dir.display().to_string(),
            "evidence_dir": evidence_dir.display().to_string(),
            "layout": layout,
            "return_preserved": ret_preserved,
            "event": ev["n"],
            "isolation_fence_n": ev["n"],
        }))
    }

    pub fn packs_question(&mut self, actor: &str, id: &str, text: &str) -> SRes<Value> {
        let pack = self.load_pack(id)?;
        let builder = pack["builder"].as_str().unwrap_or("");
        if actor != builder {
            return Err(StoreErr::Refused("only the builder may ask on this pack".into()));
        }
        let qn = self.meta["next_qid"].as_u64().unwrap_or(1);
        let qid = format!("Q{qn:04}");
        let ev = self.append(
            "pack.question",
            actor,
            json!({"qid": qid, "pack_id": id, "text": text}),
        )?;
        let pack = self.load_pack(id)?;
        let q = pack["questions"]
            .as_array()
            .and_then(|a| a.last())
            .cloned()
            .unwrap_or(Value::Null);
        Ok(json!({ "question": q, "event": ev["n"] }))
    }

    pub fn packs_answer(&mut self, actor: &str, qid: &str, text: &str) -> SRes<Value> {
        let mut found: Option<String> = None;
        for (pid, p) in &self.packs {
            if let Some(arr) = p["questions"].as_array() {
                if arr.iter().any(|q| q["qid"].as_str() == Some(qid)) {
                    found = Some(pid.clone());
                    break;
                }
            }
        }
        let pack_id = found.ok_or_else(|| StoreErr::NotFound(format!("question not found: {qid}")))?;
        let pack = self.load_pack(&pack_id)?;
        if let Some(arr) = pack["questions"].as_array() {
            for q in arr {
                if q["qid"].as_str() == Some(qid) && !q["answer"].is_null() {
                    return Err(StoreErr::AlreadyDone(format!("question {qid} already answered")));
                }
            }
        }
        let ev = self.append(
            "pack.answer",
            actor,
            json!({"qid": qid, "pack_id": pack_id, "text": text}),
        )?;
        // Pass 13 / 6.9: queue a wake so the builder receives the answer
        // (file inbox + worker.wake event; Codex allows queued messages when
        // auto process wake is unavailable).
        let builder = self
            .load_pack(&pack_id)?
            .get("builder")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let mut wake = Value::Null;
        if !builder.is_empty() && self.workers.contains_key(&builder) {
            let inbox = write_worker_inbox(
                &self.root,
                &builder,
                &format!("answer-{qid}.json"),
                &json!({
                    "kind": "answer",
                    "qid": qid,
                    "pack_id": pack_id,
                    "text": text,
                    "by": actor,
                    "event": ev["n"],
                }),
            )?;
            let wake_ev = self.append(
                "worker.wake",
                actor,
                json!({
                    "to": builder,
                    "reason": "answer",
                    "qid": qid,
                    "pack_id": pack_id,
                    "inbox": inbox.rel,
                }),
            )?;
            wake = json!({
                "to": builder,
                "inbox": inbox.path,
                "event": wake_ev["n"],
                "queued": true,
            });
        }
        // Pass 4: answer prints a structured result (not silence).
        Ok(json!({
            "qid": qid,
            "pack_id": pack_id,
            "text": text,
            "answer": { "by": actor, "text": text },
            "wake": wake,
            "event": ev["n"],
        }))
    }

    /// Queue a message to a worker (Codex §6 / §2). Data + event only — no process wake.
    pub fn workers_message(&mut self, actor: &str, to: &str, text: &str) -> SRes<Value> {
        let _ = self.load_worker(to)?;
        let text = text.trim();
        if text.is_empty() {
            return Err(StoreErr::Invalid("workers message needs non-blank --text".into()));
        }
        let ev = self.append(
            "worker.message",
            actor,
            json!({"to": to, "text": text}),
        )?;
        Ok(json!({
            "to": to,
            "text": text,
            "from": actor,
            "event": ev["n"],
        }))
    }

    pub fn packs_pause(&mut self, actor: &str, id: &str) -> SRes<Value> {
        let _ = self.load_pack(id)?;
        let ev = self.append("pack.pause", actor, json!({"id": id}))?;
        Ok(json!({ "id": id, "paused": true, "event": ev["n"] }))
    }

    pub fn packs_resume(&mut self, actor: &str, id: &str) -> SRes<Value> {
        let pack = self.load_pack(id)?;
        if pack["paused"].as_bool() != Some(true) {
            return Err(StoreErr::Refused(format!("pack {id} is not paused")));
        }
        let ev = self.append("pack.resume", actor, json!({"id": id}))?;
        let pack = self.load_pack(id)?;
        Ok(json!({ "id": id, "paused": false, "state": pack["state"], "event": ev["n"] }))
    }

    pub fn packs_inspect(&self, id: Option<&str>) -> SRes<Value> {
        match id {
            Some(id) => {
                let mut pack = self.load_pack(id)?;
                enrich_pack_check_scope(&mut pack);
                Ok(pack)
            }
            None => {
                let packs: Vec<_> = self
                    .packs
                    .values()
                    .map(|p| {
                        let mut p = p.clone();
                        enrich_pack_check_scope(&mut p);
                        p
                    })
                    .collect();
                Ok(json!({ "packs": packs }))
            }
        }
    }

    /// Pass 12 / 2.8: validate pack has the Codex §5 fields needed to issue.
    pub fn packs_validate(&self, id: &str) -> SRes<Value> {
        let pack = self.load_pack(id)?;
        let mut issues: Vec<String> = Vec::new();
        let need_str = |key: &str, label: &str| {
            let v = pack[key].as_str().unwrap_or("").trim();
            if v.is_empty() {
                Some(format!("missing {label}"))
            } else {
                None
            }
        };
        for (key, label) in [
            ("objective", "objective"),
            // Pass 19 / 5.12: reason for the objective is required for a fresh worker.
            ("reason", "reason"),
            ("builder", "builder"),
            ("checker", "checker"),
            ("issuer", "issuer"),
        ] {
            if let Some(msg) = need_str(key, label) {
                issues.push(msg);
            }
        }
        let items = pack["items"].as_array().cloned().unwrap_or_default();
        if items.is_empty() {
            issues.push("missing items (at least one work item)".into());
        }
        if pack["builder"] == pack["checker"]
            && pack["builder"].as_str().unwrap_or("").is_empty() == false
        {
            issues.push("builder and checker must differ".into());
        }
        // W2: resolvable --start when the workspace is a Git repo (unless non_git).
        if let Err(e) = assert_pack_start_ok(&self.root, &pack) {
            issues.push(e.to_string());
        }
        let valid = issues.is_empty();
        if !valid {
            return Err(StoreErr::Invalid(format!(
                "pack {id} invalid: {}",
                issues.join("; ")
            )));
        }
        Ok(json!({
            "id": id,
            "valid": true,
            "issues": issues,
            "state": pack["state"],
            "revision": pack["revision"],
            "pack_hash": pack["pack_hash"],
        }))
    }

    /// Pass 12 / 5.22: list pack revision history (create + each issue).
    pub fn packs_versions(&self, id: &str) -> SRes<Value> {
        let pack = self.load_pack(id)?;
        let versions = pack["versions"].as_array().cloned().unwrap_or_default();
        Ok(json!({
            "id": id,
            "current_revision": pack["revision"],
            "pack_hash": pack["pack_hash"],
            "versions": versions,
        }))
    }

    /// Pass 12 / 2.21: open blockers across packs, workers, questions, returns.
    pub fn blockers_list(&self) -> Value {
        let mut blockers: Vec<Value> = Vec::new();
        for p in self.packs.values() {
            let id = p["id"].as_str().unwrap_or("");
            let state = p["state"].as_str().unwrap_or("");
            if state == "Blocked" || p["paused"].as_bool() == Some(true) {
                blockers.push(json!({
                    "kind": "pack",
                    "id": id,
                    "state": state,
                    "paused": p["paused"],
                    "why": if p["paused"].as_bool() == Some(true) { "pack paused" } else { "pack Blocked" },
                }));
            }
            if let Some(qs) = p["questions"].as_array() {
                for q in qs {
                    let unanswered = q.get("answer").map(|a| a.is_null()).unwrap_or(true)
                        || q["answer"].as_str().map(|s| s.is_empty()).unwrap_or(false);
                    if unanswered {
                        blockers.push(json!({
                            "kind": "question",
                            "pack_id": id,
                            "qid": q["qid"],
                            "text": q["text"],
                            "why": "unanswered question",
                        }));
                    }
                }
            }
            if let Some(rets) = p["returns"].as_array() {
                if let Some(last) = rets.last() {
                    let disp = last["disposition"].as_str().unwrap_or("");
                    if disp == "Blocked" || disp == "Need" {
                        blockers.push(json!({
                            "kind": "return",
                            "pack_id": id,
                            "disposition": disp,
                            "why": format!("latest return disposition {disp}"),
                        }));
                    }
                }
            }
        }
        for w in self.workers.values() {
            let state = w["state"].as_str().unwrap_or("");
            if matches!(state, "Blocked" | "Waiting for input" | "Usage limited") {
                blockers.push(json!({
                    "kind": "worker",
                    "id": w["id"],
                    "state": state,
                    "why": format!("worker state {state}"),
                }));
            }
        }
        json!({ "blockers": blockers, "count": blockers.len() })
    }

    pub fn packs_reject(&mut self, actor: &str, id: &str, why: &str) -> SRes<Value> {
        let pack = self.load_pack(id)?;
        let state = pack["state"].as_str().unwrap_or("");
        if state != "Returned" && state != "Checked" && state != "Checking" {
            return Err(StoreErr::Refused(format!(
                "pack {id} state is {state}; reject after a return/check"
            )));
        }
        let ev = self.append("pack.reject", actor, json!({"id": id, "why": why}))?;
        Ok(json!({ "id": id, "state": "Rejected", "event": ev["n"] }))
    }

    /// Pass 15 / Codex 1.3 + 7.21: Prime accepts a Checked pack (never auto on return).
    /// Catch 1 (WS02 §8 / Director Dec 21): research packs never move the code
    /// `project.accepted_baseline`.
    pub fn packs_accept(&mut self, actor: &str, id: &str, note: &str) -> SRes<Value> {
        self.ensure_project_active()?;
        let pack = self.load_pack(id)?;
        self.require_prime_or_issuer(actor, &pack)?;
        let state = pack["state"].as_str().unwrap_or("");
        if state == "Accepted" || state == "Integrated" {
            return Err(StoreErr::AlreadyDone(format!(
                "pack {id} already {state}"
            )));
        }
        if state != "Checked" {
            return Err(StoreErr::Refused(format!(
                "pack {id} state is {state}; accept only after Checked (independent check pass)"
            )));
        }
        let research = pack_is_research(&pack);
        let baseline = accepted_baseline_from_pack(&pack, "Accepted", actor, note);
        let ev = self.append(
            "pack.accept",
            actor,
            json!({
                "id": id,
                "note": note,
                "baseline": baseline,
                "research": research,
                "skip_code_baseline": research,
            }),
        )?;
        Ok(json!({
            "id": id,
            "state": "Accepted",
            "research": research,
            "skip_code_baseline": research,
            "accepted_baseline": self.project["accepted_baseline"].clone(),
            "event": ev["n"],
        }))
    }

    /// Phase 4: read-only readiness list (WS02 Area 1 / WS01 ready-for-check).
    /// Reuses `next_actions` wording for the next responsible role/actor.
    pub fn packs_ready_for_check(&self) -> Value {
        let mut ready = Vec::new();
        let mut waiting = Vec::new();
        let mut blocked = Vec::new();
        let mut other = Vec::new();
        let actions = next_actions(self);
        let action_for = |pack_id: &str| -> String {
            actions
                .iter()
                .find(|a| a["pack_id"].as_str() == Some(pack_id))
                .and_then(|a| a["next"].as_str())
                .unwrap_or("")
                .to_string()
        };
        for p in self.packs.values() {
            let id = p["id"].as_str().unwrap_or("").to_string();
            let state = p["state"].as_str().unwrap_or("").to_string();
            let checker = p["checker"].as_str().unwrap_or("").to_string();
            let revision = p["revision"].clone();
            let pack_hash = p["pack_hash"].clone();
            let return_seq = p["returns"].as_array().map(|a| a.len()).unwrap_or(0);
            let next = action_for(&id);
            let row = json!({
                "pack_id": id,
                "state": state,
                "checker": checker,
                "revision": revision,
                "pack_hash": pack_hash,
                "return_seq": return_seq,
                "next": next,
                "research": pack_is_research(p),
            });
            match state.as_str() {
                "Returned" if failed_check_blocks_assign(p).is_none() => {
                    let mut r = row;
                    r["readiness"] = json!("ready");
                    r["next_role"] = json!("checker");
                    ready.push(r);
                }
                "Returned" => {
                    let mut r = row;
                    r["readiness"] = json!("blocked");
                    r["next_role"] = json!("prime");
                    r["why"] = json!(failed_check_blocks_assign(p).unwrap_or_default());
                    blocked.push(r);
                }
                "Checking" => {
                    let mut r = row;
                    r["readiness"] = json!("waiting");
                    r["next_role"] = json!("checker");
                    waiting.push(r);
                }
                "Blocked" => {
                    let mut r = row;
                    r["readiness"] = json!("blocked");
                    r["next_role"] = json!("prime");
                    blocked.push(r);
                }
                _ => {
                    let mut r = row;
                    r["readiness"] = json!("other");
                    other.push(r);
                }
            }
        }
        json!({
            "ready": ready,
            "waiting": waiting,
            "blocked": blocked,
            "other": other,
            "count_ready": ready.len(),
            "next_actions": actions,
        })
    }

    /// Pass 15 / Codex 1.3 + 7.21: Prime integrates an Accepted pack into engineering.
    /// W1: Git-verified integrate options (CLI: --landed-commit/--base/--repo/--replay-note/--non-git).
    pub fn packs_integrate(
        &mut self,
        actor: &str,
        id: &str,
        note: &str,
        opts: IntegrateOpts<'_>,
    ) -> SRes<Value> {
        self.ensure_project_active()?;
        let pack = self.load_pack(id)?;
        self.require_prime_or_issuer(actor, &pack)?;
        let state = pack["state"].as_str().unwrap_or("");
        if state == "Integrated" {
            return Err(StoreErr::AlreadyDone(format!(
                "pack {id} already Integrated"
            )));
        }
        if state == "Retained" {
            return Err(StoreErr::AlreadyDone(format!(
                "pack {id} already closed evidence-only (Retained)"
            )));
        }
        if state != "Accepted" {
            return Err(StoreErr::Refused(format!(
                "pack {id} state is {state}; integrate only after Accepted"
            )));
        }

        // Evidence-only close: retain findings without claiming code landed.
        // Does NOT overwrite project.accepted_baseline (that is the code baseline).
        if opts.evidence_only {
            let baseline = accepted_baseline_from_pack(&pack, "Retained", actor, note);
            let ev = self.append(
                "pack.close_evidence",
                actor,
                json!({
                    "id": id,
                    "note": note,
                    "evidence_only": true,
                    "retained_baseline": baseline,
                }),
            )?;
            return Ok(json!({
                "id": id,
                "state": "Retained",
                "evidence_only": true,
                // Unchanged project code baseline (may still be a prior Accepted/Integrated).
                "accepted_baseline": self.project["accepted_baseline"].clone(),
                "retained_baseline": baseline,
                "event": ev["n"],
            }));
        }

        // Catch 1 side-door: research packs must not integrate (would move code baseline).
        // Use packs close-evidence / --evidence-only instead.
        if pack_is_research(&pack) {
            return Err(StoreErr::Refused(format!(
                "pack {id} is research; packs integrate refused — use packs close-evidence (or integrate --evidence-only)"
            )));
        }

        // Claim gating: release-critical contradicted/unproven blocks integrate.
        if let Some(reason) = release_critical_blocks_integrate(&pack) {
            return Err(StoreErr::Refused(reason));
        }

        let repo_path = opts
            .repo
            .map(PathBuf::from)
            .unwrap_or_else(|| self.root.clone());
        let mut git_meta = json!({});
        let non_git = opts.non_git;
        // Phase 4: refuse --non-git inside a real Git workspace (no silent bypass).
        if non_git && is_git_repo(&repo_path) {
            return Err(StoreErr::Refused(
                "packs integrate --non-git refused in a Git workspace; pass --landed-commit <sha> (or use a non-git book)"
                    .into(),
            ));
        }
        if is_git_repo(&repo_path) && !non_git {
            let landed = opts.landed_commit.ok_or_else(|| {
                StoreErr::Refused(
                    "packs integrate requires --landed-commit <sha> in a Git workspace (or pass --non-git)"
                        .into(),
                )
            })?;
            let landed_full = git_rev_parse(&repo_path, landed)?;
            let base_raw = opts
                .base
                .map(|s| s.to_string())
                .or_else(|| {
                    pack["starting_revision"]
                        .as_str()
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                });
            let mut base_full = String::new();
            if let Some(base) = base_raw.as_deref() {
                base_full = git_rev_parse(&repo_path, base)?;
                if !git_is_ancestor(&repo_path, &base_full, &landed_full)? {
                    return Err(StoreErr::Refused(format!(
                        "landed commit {landed_full} is not a descendant of base {base_full}"
                    )));
                }
            }
            // Substantive: landed must contain the builder's returned work when present.
            let mut returning_full = String::new();
            if let Some(returning) = latest_returning_commit(&pack) {
                returning_full = git_rev_parse(&repo_path, &returning)?;
                if !git_is_ancestor(&repo_path, &returning_full, &landed_full)? {
                    return Err(StoreErr::Refused(format!(
                        "landed commit {landed_full} does not contain returning_commit {returning_full}"
                    )));
                }
            }
            let tree_hash = git_rev_parse_tree(&repo_path, &landed_full)?;
            git_meta = json!({
                "landed_commit": landed_full,
                "base_commit": if base_full.is_empty() { Value::Null } else { json!(base_full) },
                "tree_hash": tree_hash,
                "repo": repo_path.display().to_string(),
                "replay_note": opts.replay_note.unwrap_or(""),
                "returning_commit": if returning_full.is_empty() {
                    Value::Null
                } else {
                    json!(returning_full)
                },
            });
        } else if let Some(landed) = opts.landed_commit {
            // Optional: record provided SHA without Git verification when --non-git.
            git_meta = json!({
                "landed_commit": landed,
                "base_commit": opts.base.unwrap_or(""),
                "tree_hash": Value::Null,
                "repo": repo_path.display().to_string(),
                "replay_note": opts.replay_note.unwrap_or(""),
                "non_git": true,
            });
        }

        let baseline = accepted_baseline_from_pack(&pack, "Integrated", actor, note);
        let mut body = json!({
            "id": id,
            "note": note,
            "baseline": baseline,
            "evidence_only": false,
        });
        if let Some(obj) = body.as_object_mut() {
            for (k, v) in git_meta.as_object().cloned().unwrap_or_default() {
                obj.insert(k, v);
            }
        }
        let ev = self.append("pack.integrate", actor, body)?;
        Ok(json!({
            "id": id,
            "state": "Integrated",
            "accepted_baseline": self.project["accepted_baseline"].clone(),
            "landed_commit": git_meta.get("landed_commit").cloned().unwrap_or(Value::Null),
            "tree_hash": git_meta.get("tree_hash").cloned().unwrap_or(Value::Null),
            "event": ev["n"],
        }))
    }

    /// W1: evidence-only close (Accepted → Retained) without claiming a merge.
    pub fn packs_close_evidence(&mut self, actor: &str, id: &str, note: &str) -> SRes<Value> {
        self.packs_integrate(
            actor,
            id,
            note,
            IntegrateOpts {
                landed_commit: None,
                base: None,
                repo: None,
                replay_note: None,
                non_git: true,
                evidence_only: true,
            },
        )
    }

    fn require_prime_or_issuer(&self, actor: &str, pack: &Value) -> SRes<()> {
        let issuer = pack["issuer"].as_str().unwrap_or("");
        if actor == issuer {
            return Ok(());
        }
        if let Some(prime) = book_prime(&self.root) {
            if actor == prime {
                return Ok(());
            }
        }
        Err(StoreErr::Refused(format!(
            "only Prime ({}) or pack issuer ({issuer}) may accept/integrate, not {actor}",
            book_prime(&self.root).unwrap_or_else(|| "unset".into())
        )))
    }

    /// Pass 16 / 1.4: actor must be book Prime.
    fn require_prime_actor(&self, actor: &str) -> SRes<()> {
        let prime = book_prime(&self.root).unwrap_or_default();
        if !prime.is_empty() && actor == prime {
            return Ok(());
        }
        // Fall back: Director recorded as person may act as Prime when prime unset.
        let director = book_director(&self.root).unwrap_or_default();
        if prime.is_empty() && !director.is_empty() && actor == director {
            return Ok(());
        }
        Err(StoreErr::Refused(format!(
            "only Prime ({}) may do this, not {actor}",
            if prime.is_empty() { director } else { prime }
        )))
    }

    /// Pass 16 / 1.4: worker must advertise the named capability.
    fn require_worker_capability(&self, worker_id: &str, need: &str) -> SRes<()> {
        let w = self.load_worker(worker_id)?;
        let caps = w["capabilities"].as_array().cloned().unwrap_or_default();
        let ok = caps.iter().any(|c| c.as_str() == Some(need));
        if ok {
            return Ok(());
        }
        Err(StoreErr::Refused(format!(
            "worker {worker_id} lacks capability '{need}' (roles are software-enforced)"
        )))
    }

    pub fn returns_list(&self) -> Value {
        let mut out = vec![];
        for p in self.packs.values() {
            if let Some(arr) = p["returns"].as_array() {
                for r in arr {
                    let mut row = r.clone();
                    if let Some(obj) = row.as_object_mut() {
                        obj.insert("pack_id".into(), p["id"].clone());
                    }
                    out.push(row);
                }
            }
        }
        json!({ "returns": out })
    }

    pub fn returns_inspect(&self, id: &str) -> Result<Value, String> {
        let pack = self.load_pack(id).map_err(|e| format!("{e:?}"))?;
        let arr = pack["returns"].as_array().cloned().unwrap_or_default();
        arr.last()
            .cloned()
            .ok_or_else(|| format!("no returns for pack {id}"))
    }

    pub fn returns_submit(
        &mut self,
        actor: &str,
        id: &str,
        disposition: &str,
        file: Option<&str>,
    ) -> SRes<Value> {
        self.ensure_project_active()?;
        let disp = match disposition {
            "Did" | "Blocked" | "Need" => disposition,
            _ => {
                return Err(StoreErr::Invalid(
                    "disposition must be Did, Blocked, or Need".into(),
                ))
            }
        };
        let pack = self.load_pack(id)?;
        let builder = pack["builder"].as_str().unwrap_or("");
        if actor != builder {
            return Err(StoreErr::Refused("only the builder may submit a return".into()));
        }
        // Pass 16 / 1.4: return submit requires builder capability.
        self.require_worker_capability(actor, "builder")?;
        if pack["paused"].as_bool() == Some(true) {
            return Err(StoreErr::Refused("pack is paused".into()));
        }
        let body = if let Some(path) = file {
            // Pass 14 / 7.26: return file must be JSON (.txt → invalid 4).
            let p = Path::new(path);
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if ext == "txt" || (ext != "json" && ext != "jsonl") {
                return Err(StoreErr::Invalid(format!(
                    "return --file must be JSON (.json); got .{ext} (path {path})"
                )));
            }
            // Codex §4 software guard: return files must live under this worker's tree.
            require_path_under_worker(&self.root, builder, p)?;
            let t = fs::read_to_string(path).map_err(|e| StoreErr::Other(e.to_string()))?;
            serde_json::from_str(&t).map_err(|e| StoreErr::Invalid(format!("return file JSON: {e}")))?
        } else {
            empty_return_form(&pack)
        };
        let pinned = pack["pack_hash"].clone();
        let ret_body_hash = body.get("pack_hash").cloned().unwrap_or(Value::Null);
        if !ret_body_hash.is_null() && ret_body_hash != pinned {
            return Err(StoreErr::Refused(format!(
                "return pack_hash does not match issued pack (got {ret_body_hash}, want {pinned})"
            )));
        }

        // Pass 14 / 9.15: Did with every item done:false is refused (empty return).
        if disp == "Did" {
            if let Some(items) = body["items"].as_object() {
                if !items.is_empty()
                    && items.values().all(|it| it["done"].as_bool() != Some(true))
                {
                    return Err(StoreErr::Refused(
                        "Did return refused: every item is done:false (empty return)".into(),
                    ));
                }
            }
        }

        let claimed_files: Vec<String> = body["files_changed"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(|s| s.replace('\\', "/")))
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();

        // Pass 14 / 7.3–7.5 + 9.9: Did returns must carry git-checked commits + files.
        // Practice F-02 (recommended option b): keep git-check order, but when the
        // claimed set already names a peer workers/<other>/ path, surface the
        // cross-worker refusal text instead of only a git mismatch.
        let git_check = if disp == "Did" {
            match verify_return_git(&self.root, &body) {
                Ok(v) => Some(v),
                Err(e) => {
                    if let Err(cross) = refuse_cross_worker_paths(builder, &claimed_files) {
                        return Err(cross);
                    }
                    return Err(e);
                }
            }
        } else {
            None
        };

        // Pass 14 / 7.14: performance field required on Did (may be empty object).
        if disp == "Did" && body.get("performance").is_none() {
            return Err(StoreErr::Invalid(
                "Did return needs a performance field (object; measurements may be empty)".into(),
            ));
        }

        // Pass 19 / 7.6 + 7.7: Did must carry implementation explanation + why_approach.
        if disp == "Did" {
            let explanation = body["explanation"].as_str().unwrap_or("").trim();
            if explanation.is_empty() {
                return Err(StoreErr::Invalid(
                    "Did return needs a non-empty explanation".into(),
                ));
            }
            let why = body["why_approach"].as_str().unwrap_or("").trim();
            if why.is_empty() {
                return Err(StoreErr::Invalid(
                    "Did return needs a non-empty why_approach".into(),
                ));
            }
        }

        // Pass 16 / 4.x + 10.17: refuse paths under another worker's tree.
        refuse_cross_worker_paths(builder, &claimed_files)?;

        // Pass 16 / 5.10: file-permissions is may-touch for Did files_changed (when set).
        let grants = pack["file_permissions"].as_str().unwrap_or("");
        if disp == "Did" && !grants.trim().is_empty() {
            let mut outside = Vec::new();
            for p in &claimed_files {
                if !grant_covers(grants, p) {
                    outside.push(p.clone());
                }
            }
            if !outside.is_empty() {
                return Err(StoreErr::Refused(format!(
                    "files_changed outside file-permissions grant ({grants}): {}",
                    outside.join(", ")
                )));
            }
        }

        // Pass 16 + Pass 20: live isolation with actor attribution from the gate log.
        verify_isolation_fence(
            &self.root,
            builder,
            &pack,
            &self.events,
            &self.packs,
        )?;

        // Protected paths: recheck hashes vs assign baseline. Never silent.
        let (protected_changes, ungranted) =
            diff_protected_baseline(&self.root, &pack, grants);
        if !ungranted.is_empty() {
            let paths_msg = ungranted.join(", ");
            let _ = self.append(
                "return.protected_refuse",
                actor,
                json!({
                    "pack_id": id,
                    "worker": actor,
                    "paths": ungranted,
                    "changes": protected_changes,
                }),
            );
            return Err(StoreErr::Refused(format!(
                "protected path(s) changed without grant: {paths_msg}"
            )));
        }
        if !protected_changes.is_empty() {
            let _ = self.append(
                "return.protected_change",
                actor,
                json!({
                    "pack_id": id,
                    "worker": actor,
                    "changes": protected_changes.clone(),
                }),
            );
        }

        // Pass 14 / 2.32 + W2: collect revision/hash-scoped evidence + SHA-256 digests.
        let collected_evidence = collect_return_evidence(&self.root, builder, &pack);

        let content_hash = hash_json(&body);
        let predecessor = pack["predecessor"].clone();
        // Pass 11: identical retry is already_done=6 (no duplicate return.submit).
        if let Some(arr) = pack["returns"].as_array() {
            if let Some(prev) = arr.last() {
                let same_hash = prev["content_hash"].as_str() == Some(content_hash.as_str());
                let same_disp = prev["disposition"].as_str() == Some(disp);
                let same_rev = prev["pack_revision"] == pack["revision"];
                if same_hash && same_disp && same_rev {
                    return Err(StoreErr::AlreadyDone(format!(
                        "return already submitted for pack {id} (content_hash {content_hash})"
                    )));
                }
            }
        }
        let ev = self.append(
            "return.submit",
            actor,
            json!({
                "pack_id": id,
                "disposition": disp,
                "pack_revision": pack["revision"],
                "pack_hash": pinned,
                "body": body,
                "worker": actor,
                "content_hash": content_hash,
                "predecessor": predecessor,
                "protected_changes": protected_changes,
                "git_check": git_check,
                "collected_evidence": collected_evidence,
            }),
        )?;
        // Pass 17b / 10.9: optional cost on a return becomes a worker_report ledger entry.
        // Never refuses the return or later work (10.16 deferred — no paid limit).
        if let Some(cost) = body.get("cost") {
            let amount = cost["amount"]
                .as_str()
                .map(|s| s.to_string())
                .or_else(|| cost["amount"].as_f64().map(|n| n.to_string()))
                .unwrap_or_default();
            let unit = cost["unit"].as_str().unwrap_or("").to_string();
            let why = cost["why"]
                .as_str()
                .unwrap_or("cost reported on return")
                .to_string();
            if !amount.is_empty() && !unit.is_empty() {
                let _ = self.cost_record(
                    actor,
                    &amount,
                    &unit,
                    &why,
                    "worker_report",
                    Some(actor),
                )?;
            }
        }
        let pack = self.load_pack(id)?;
        let ret = pack["returns"]
            .as_array()
            .and_then(|a| a.last())
            .cloned()
            .unwrap_or(Value::Null);
        // Provenance copy under workers/<builder>/return/<pack>/<scope>/ (working tree; log is SoT).
        let _ = ensure_worker_layout(&self.root, builder);
        let scope = pack_scope_key(&pack);
        let prov_dir = self
            .root
            .join("workers")
            .join(builder)
            .join("return")
            .join(id)
            .join(&scope);
        let _ = fs::create_dir_all(&prov_dir);
        let _ = write_json(&prov_dir.join("RETURN.submitted.json"), &ret);
        Ok(json!({ "return": ret, "event": ev["n"] }))
    }

    pub fn checks_assign(&mut self, actor: &str, id: &str) -> SRes<Value> {
        self.ensure_project_active()?;
        let pack = self.load_pack(id)?;
        if pack["state"].as_str() != Some("Returned") {
            return Err(StoreErr::Refused(format!(
                "pack {id} state is {}; checks assign needs Returned",
                pack["state"]
            )));
        }
        let checker = pack["checker"].as_str().unwrap_or("").to_string();
        // W2 / Worldcraft Prime: only designated checker or Prime/Director may assign.
        let prime = book_prime(&self.root).unwrap_or_default();
        let director = book_director(&self.root).unwrap_or_default();
        let allowed = actor == checker
            || (!prime.is_empty() && actor == prime)
            || (!director.is_empty() && actor == director);
        if !allowed {
            return Err(StoreErr::Refused(format!(
                "checks assign refused: only designated checker ({checker}) or Prime/Director may assign, not {actor}"
            )));
        }
        let max_fail = self.project["limits"]["max_failed_attempts"]
            .as_u64()
            .unwrap_or(0);
        if max_fail > 0 {
            let fails = pack["checks"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter(|c| c["outcome"].as_str() == Some("fail"))
                        .count() as u64
                })
                .unwrap_or(0);
            if fails >= max_fail {
                return Err(StoreErr::Refused(format!(
                    "pack {id} hit max_failed_attempts ({max_fail}); Director must raise the limit or supersede"
                )));
            }
        }
        // Independent finding @ workstation 36b6addb: a FAILED check must stand
        // until a new return/revision — do not let the same checker assign again
        // and overwrite with pass.
        if let Some(reason) = failed_check_blocks_assign(&pack) {
            return Err(StoreErr::Refused(reason));
        }
        let ev = self.append(
            "check.assign",
            actor,
            json!({"pack_id": id, "checker": checker}),
        )?;
        Ok(json!({ "pack_id": id, "checker": checker, "event": ev["n"] }))
    }

    pub fn checks_submit(
        &mut self,
        actor: &str,
        id: &str,
        outcome: &str,
        note: &str,
        claims_file: Option<&str>,
    ) -> SRes<Value> {
        let outcome = match outcome {
            "pass" | "fail" => outcome,
            _ => return Err(StoreErr::Invalid("outcome must be pass or fail".into())),
        };
        let pack = self.load_pack(id)?;
        let checker = pack["checker"].as_str().unwrap_or("");
        if actor != checker {
            return Err(StoreErr::Refused("only the assigned checker may submit".into()));
        }
        // Pass 16 / 1.4: check submit requires checker capability.
        self.require_worker_capability(actor, "checker")?;
        if pack["builder"].as_str() == Some(actor) {
            return Err(StoreErr::Refused("builder cannot check their own pack".into()));
        }
        let state = pack["state"].as_str().unwrap_or("");
        if state == "Checked" {
            return Err(StoreErr::AlreadyDone(format!(
                "pack {id} already passed its check"
            )));
        }
        if state != "Checking" {
            return Err(StoreErr::Refused(format!(
                "pack {id} state is {state}; need Checking"
            )));
        }
        // A prior failed check on this revision still stands if somehow Checking
        // without a newer return (defense in depth with checks_assign).
        if let Some(reason) = failed_check_blocks_assign(&pack) {
            return Err(StoreErr::Refused(reason));
        }
        let return_seq = pack["returns"].as_array().map(|a| a.len()).unwrap_or(0);
        let revision = pack["revision"].clone();
        let pack_hash = pack["pack_hash"].clone();
        let assessment = match claims_file {
            Some(path) => {
                let parsed = load_claims_assessment(path)?;
                validate_assessment_linkage(&parsed, id, &revision, &pack_hash, return_seq)?;
                Some(bind_assessment(parsed, id, &revision, &pack_hash, return_seq))
            }
            None => None,
        };
        let mut body = json!({
            "pack_id": id,
            "outcome": outcome,
            "note": note,
            "pack_hash": pack_hash,
            "return_seq": return_seq,
            "revision": revision,
        });
        if let Some(a) = assessment {
            body["assessment"] = a;
        }
        let ev = self.append("check.submit", actor, body)?;
        let pack = self.load_pack(id)?;
        let chk = pack["checks"]
            .as_array()
            .and_then(|a| a.last())
            .cloned()
            .unwrap_or(Value::Null);
        Ok(json!({ "check": chk, "pack_state": pack["state"], "event": ev["n"] }))
    }

    pub fn checks_inspect(&self, id: &str) -> Result<Value, String> {
        let pack = self.load_pack(id).map_err(|e| format!("{e:?}"))?;
        Ok(json!({ "pack_id": id, "checks": pack["checks"] }))
    }

    pub fn checks_list(&self) -> Value {
        let mut out = vec![];
        for p in self.packs.values() {
            if let Some(arr) = p["checks"].as_array() {
                for c in arr {
                    let mut row = c.clone();
                    if let Some(obj) = row.as_object_mut() {
                        obj.insert("pack_id".into(), p["id"].clone());
                    }
                    out.push(row);
                }
            }
        }
        json!({ "checks": out })
    }

    pub fn events_list(&self, since: u64) -> Value {
        let evs: Vec<_> = self
            .events
            .iter()
            .filter(|e| e["n"].as_u64().unwrap_or(0) > since)
            .cloned()
            .collect();
        json!({ "since": since, "events": evs })
    }


    /// Codex §8: compact knowledge record linked to packs and/or core designs.
    pub fn knowledge_create(
        &mut self,
        actor: &str,
        id: &str,
        question: &str,
        hypothesis: &str,
        experiment: &str,
        finding: &str,
        extra: &Value,
    ) -> SRes<Value> {
        if self.knowledge.contains_key(id) {
            return Err(StoreErr::AlreadyDone(format!("knowledge already exists: {id}")));
        }
        for (label, v) in [
            ("question", question),
            ("hypothesis", hypothesis),
            ("experiment", experiment),
            ("finding", finding),
        ] {
            if v.trim().is_empty() {
                return Err(StoreErr::Invalid(format!(
                    "knowledge create needs non-empty --{label}"
                )));
            }
        }
        let pack_id = extra["pack_id"].as_str().unwrap_or("").to_string();
        if !pack_id.is_empty() {
            let _ = self.load_pack(&pack_id)?;
        }
        let designs = extra["core_designs"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let body = json!({
            "id": id,
            "question": question,
            "hypothesis": hypothesis,
            "experiment": experiment,
            "finding": finding,
            "counterexample": extra["counterexample"].as_str().unwrap_or(""),
            "evidence": extra["evidence"].as_str().unwrap_or(""),
            "limitations": extra["limitations"].as_str().unwrap_or(""),
            "reusable_engineering": extra["reusable_engineering"].as_str().unwrap_or(""),
            "remaining_questions": extra["remaining_questions"].as_str().unwrap_or(""),
            "pack_id": pack_id,
            "core_designs": designs,
        });
        let ev = self.append("knowledge.create", actor, body)?;
        let record = self
            .knowledge
            .get(id)
            .cloned()
            .ok_or_else(|| StoreErr::Other(format!("knowledge missing after create: {id}")))?;
        Ok(json!({ "record": record, "event": ev["n"] }))
    }

    pub fn knowledge_link(
        &mut self,
        actor: &str,
        id: &str,
        core_design: Option<&str>,
        pack_id: Option<&str>,
    ) -> SRes<Value> {
        let rec = self
            .knowledge
            .get(id)
            .cloned()
            .ok_or_else(|| StoreErr::NotFound(format!("knowledge not found: {id}")))?;
        if core_design.is_none() && pack_id.is_none() {
            return Err(StoreErr::Invalid(
                "knowledge link needs --core-design and/or --pack".into(),
            ));
        }
        let mut body = json!({ "id": id });
        if let Some(d) = core_design {
            if d.trim().is_empty() {
                return Err(StoreErr::Invalid("knowledge link --core-design is empty".into()));
            }
            let designs = rec["core_designs"].as_array().cloned().unwrap_or_default();
            if designs.iter().any(|x| x.as_str() == Some(d)) {
                return Err(StoreErr::AlreadyDone(format!(
                    "knowledge {id} already links core design {d}"
                )));
            }
            body["core_design"] = json!(d);
        }
        if let Some(p) = pack_id {
            if p.trim().is_empty() {
                return Err(StoreErr::Invalid("knowledge link --pack is empty".into()));
            }
            let _ = self.load_pack(p)?;
            if rec["pack_id"].as_str() == Some(p) {
                return Err(StoreErr::AlreadyDone(format!(
                    "knowledge {id} already links pack {p}"
                )));
            }
            body["pack_id"] = json!(p);
        }
        let ev = self.append("knowledge.link", actor, body)?;
        let record = self
            .knowledge
            .get(id)
            .cloned()
            .ok_or_else(|| StoreErr::Other(format!("knowledge missing after link: {id}")))?;
        Ok(json!({ "record": record, "event": ev["n"] }))
    }

    pub fn knowledge_inspect(&self, id: &str) -> SRes<Value> {
        let record = self
            .knowledge
            .get(id)
            .cloned()
            .ok_or_else(|| StoreErr::NotFound(format!("knowledge not found: {id}")))?;
        Ok(json!({ "record": record }))
    }

    pub fn knowledge_list(&self, pack: Option<&str>, core_design: Option<&str>) -> Value {
        let mut out: Vec<Value> = self.knowledge.values().cloned().collect();
        if let Some(p) = pack {
            out.retain(|r| r["pack_id"].as_str() == Some(p));
        }
        if let Some(d) = core_design {
            out.retain(|r| {
                r["core_designs"]
                    .as_array()
                    .map(|a| a.iter().any(|x| x.as_str() == Some(d)))
                    .unwrap_or(false)
            });
        }
        json!({ "records": out })
    }

    pub fn handoff_export(&self) -> Value {
        json!({
            "project": self.project_status(),
            "project_view": self.project.clone(),
            // Pass 15 / 9.2: replacement Prime can establish the accepted baseline.
            "accepted_baseline": self.project.get("accepted_baseline").cloned().unwrap_or(Value::Null),
            // Pass 17 / 9.3 + 9.8.
            "objective": self.project.get("objective").cloned().unwrap_or(json!("")),
            "open_decisions": self
                .project
                .get("decisions")
                .and_then(|d| d.as_array())
                .map(|a| {
                    a.iter()
                        .filter(|d| d["status"].as_str() == Some("open"))
                        .cloned()
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default(),
            "workers": self.workers.values().cloned().collect::<Vec<_>>(),
            "packs": self.packs.values().cloned().collect::<Vec<_>>(),
            "knowledge": self.knowledge.values().cloned().collect::<Vec<_>>(),
            "cost": self.cost_summary(),
            "events_count": self.events.len(),
            "next_actions": next_actions(self),
            "ready_for_check": self.packs_ready_for_check(),
            "assumptions": [
                "ASSUME-GATE-1 (closed Pass 9): Workstation launches/stops/resumes worker processes (§3); Matthew relay is no longer required for process control.",
                "ASSUME-GATE-2: Worker identities act via CLI --as; process pid/state are recorded in the gate log and rebuildable.",
                "ASSUME-GATE-RECORD: Official gate state is .ws/gate/events.jsonl; packs/workers/meta are rebuildable views (Director t1007u).",
                "ASSUME-GATE-WORKTREE-1: Stage 0.5 isolates workers under workers/<id>/ directories; does not run git worktree add (protects sparse primary checkout).",
            ],
        })
    }

    /// Phase 4 / W4b: compact stage closeout manifest + worktree/branch cleanliness.
    pub fn handoff_closeout(&self, workbook: Option<&str>) -> Value {
        let mut tested_revisions = Vec::new();
        let mut scoped_verdicts = Vec::new();
        for p in self.packs.values() {
            let id = p["id"].as_str().unwrap_or("");
            let kind = p["kind"]
                .as_str()
                .unwrap_or(if pack_is_research(p) {
                    "research"
                } else {
                    "engineering"
                })
                .to_string();
            tested_revisions.push(json!({
                "pack_id": id,
                "revision": p["revision"],
                "pack_hash": p["pack_hash"],
                "state": p["state"],
                "kind": kind,
                "starting_revision": p["starting_revision"],
                "landed_commit": p.get("landed_commit").cloned().unwrap_or(Value::Null),
                "returning_commit": p["returns"]
                    .as_array()
                    .and_then(|a| a.last())
                    .and_then(|r| r.pointer("/body/returning_commit").cloned())
                    .unwrap_or(Value::Null),
            }));
            if let Some(chk) = p["checks"].as_array().and_then(|a| a.last()) {
                scoped_verdicts.push(json!({
                    "pack_id": id,
                    "outcome": chk["outcome"],
                    "scope_status": chk.get("scope_status").cloned().unwrap_or(json!("scope unclassified")),
                    "claim_counts": chk.get("claim_counts").cloned().unwrap_or(Value::Null),
                    "assessment": chk.get("assessment").cloned().unwrap_or(Value::Null),
                }));
            }
        }
        let decisions = self
            .project
            .get("decisions")
            .cloned()
            .unwrap_or(json!([]));
        let mut counterexamples = Vec::new();
        let mut failed_assumptions = Vec::new();
        let mut unresolved = Vec::new();
        for rec in self.knowledge.values() {
            let cx = rec["counterexample"].as_str().unwrap_or("").trim();
            if !cx.is_empty() {
                counterexamples.push(json!({
                    "knowledge_id": rec["id"],
                    "counterexample": cx,
                    "pack_id": rec["pack_id"],
                }));
            }
            let lim = rec["limitations"].as_str().unwrap_or("").trim();
            if !lim.is_empty() {
                failed_assumptions.push(json!({
                    "knowledge_id": rec["id"],
                    "limitations": lim,
                    "pack_id": rec["pack_id"],
                }));
            }
            let rem = rec["remaining_questions"].as_str().unwrap_or("").trim();
            if !rem.is_empty() {
                unresolved.push(json!({
                    "knowledge_id": rec["id"],
                    "remaining_questions": rem,
                    "pack_id": rec["pack_id"],
                }));
            }
        }
        let supersedes: Vec<Value> = self
            .packs
            .values()
            .filter(|p| p["superseded"].as_bool() == Some(true) || p["state"].as_str() == Some("Superseded"))
            .map(|p| {
                json!({
                    "pack_id": p["id"],
                    "superseded_by": p["superseded_by"],
                })
            })
            .collect();
        let cleanliness = worktree_branch_cleanliness(&self.root);
        let git_head = if is_git_repo(&self.root) {
            git_rev_parse(&self.root, "HEAD").unwrap_or_default()
        } else {
            String::new()
        };
        let branch = git_current_branch(&self.root).unwrap_or_default();
        let workbook_route = workbook.map(|s| s.to_string()).unwrap_or_else(|| {
            format!(
                "repo:local branch:{} commit:{} path:.ws/gate/",
                if branch.is_empty() { "?" } else { &branch },
                if git_head.is_empty() { "?" } else { &git_head }
            )
        });
        json!({
            "kind": "stage_closeout_manifest",
            "tested_revisions": tested_revisions,
            "scoped_verdicts": scoped_verdicts,
            "decision_chain": decisions,
            "counterexamples": counterexamples,
            "failed_assumptions": failed_assumptions,
            "unresolved_disagreements": unresolved,
            "supersedes": supersedes,
            "accepted_baseline": self.project.get("accepted_baseline").cloned().unwrap_or(Value::Null),
            "workbook_route": workbook_route,
            "cleanliness": cleanliness,
            "events_count": self.events.len(),
            "next_actions": next_actions(self),
        })
    }

    /// Pass 17 / 6.7: Prime escalates an unanswered question to the Director.
    pub fn packs_escalate(&mut self, actor: &str, qid: &str, why: &str) -> SRes<Value> {
        if why.trim().is_empty() {
            return Err(StoreErr::Invalid(
                "packs escalate needs non-empty --why".into(),
            ));
        }
        // Prime or Director may escalate; builders may not.
        if self.require_director(actor).is_err() {
            self.require_prime_actor(actor)?;
        }
        let mut found: Option<(String, Value)> = None;
        for (pid, p) in &self.packs {
            if let Some(arr) = p["questions"].as_array() {
                if let Some(q) = arr.iter().find(|q| q["qid"].as_str() == Some(qid)) {
                    found = Some((pid.clone(), q.clone()));
                    break;
                }
            }
        }
        let (pack_id, q) =
            found.ok_or_else(|| StoreErr::NotFound(format!("question not found: {qid}")))?;
        if !q["answer"].is_null() {
            return Err(StoreErr::AlreadyDone(format!(
                "question {qid} already answered"
            )));
        }
        if q["escalated"].as_bool() == Some(true) {
            return Err(StoreErr::AlreadyDone(format!(
                "question {qid} already escalated"
            )));
        }
        let n = self
            .project
            .get("decisions")
            .and_then(|d| d.as_array())
            .map(|a| a.len() as u64)
            .unwrap_or(0)
            + 1;
        let decision_id = format!("D{n:04}");
        let ev = self.append(
            "pack.escalate",
            actor,
            json!({
                "qid": qid,
                "pack_id": pack_id,
                "why": why,
                "decision_id": decision_id,
            }),
        )?;
        let decision = self
            .project
            .get("decisions")
            .and_then(|d| d.as_array())
            .and_then(|a| a.iter().find(|d| d["id"].as_str() == Some(decision_id.as_str())))
            .cloned()
            .unwrap_or(json!({
                "id": decision_id,
                "status": "open",
                "qid": qid,
                "pack_id": pack_id,
                "why": why,
            }));
        Ok(json!({
            "decision": decision,
            "qid": qid,
            "pack_id": pack_id,
            "event": ev["n"],
        }))
    }

    /// Pass 17 / 9.8: list decisions (open + resolved).
    pub fn decisions_list(&self) -> Value {
        let all = self
            .project
            .get("decisions")
            .and_then(|d| d.as_array())
            .cloned()
            .unwrap_or_default();
        let open: Vec<Value> = all
            .iter()
            .filter(|d| d["status"].as_str() == Some("open"))
            .cloned()
            .collect();
        let resolved: Vec<Value> = all
            .iter()
            .filter(|d| d["status"].as_str() == Some("resolved"))
            .cloned()
            .collect();
        json!({ "open": open, "resolved": resolved, "all": all })
    }

    /// Pass 17 / 9.8: Director resolves an open decision (and answers linked question).
    pub fn decisions_resolve(&mut self, actor: &str, id: &str, text: &str) -> SRes<Value> {
        self.require_director(actor)?;
        if text.trim().is_empty() {
            return Err(StoreErr::Invalid(
                "decisions resolve needs non-empty --text".into(),
            ));
        }
        let decision = self
            .project
            .get("decisions")
            .and_then(|d| d.as_array())
            .and_then(|a| a.iter().find(|d| d["id"].as_str() == Some(id)))
            .cloned()
            .ok_or_else(|| StoreErr::NotFound(format!("decision not found: {id}")))?;
        if decision["status"].as_str() == Some("resolved") {
            return Err(StoreErr::AlreadyDone(format!(
                "decision {id} already resolved"
            )));
        }
        let ev = self.append(
            "decision.resolve",
            actor,
            json!({ "id": id, "text": text }),
        )?;
        // If linked to a question, answer it so the builder can continue.
        let mut answer = Value::Null;
        if let Some(qid) = decision["qid"].as_str() {
            if !qid.is_empty() {
                match self.packs_answer(actor, qid, text) {
                    Ok(a) => answer = a,
                    Err(StoreErr::AlreadyDone(_)) => {}
                    Err(e) => return Err(e),
                }
            }
        }
        Ok(json!({
            "decision_id": id,
            "text": text,
            "answer": answer,
            "event": ev["n"],
        }))
    }

    /// Pass 17 / 10.10: request Director approval for an operation.
    pub fn approvals_request(
        &mut self,
        actor: &str,
        op: &str,
        target: &str,
        why: &str,
    ) -> SRes<Value> {
        if op.trim().is_empty() || target.trim().is_empty() {
            return Err(StoreErr::Invalid(
                "approvals request needs --op and --target".into(),
            ));
        }
        if why.trim().is_empty() {
            return Err(StoreErr::Invalid(
                "approvals request needs non-empty --why".into(),
            ));
        }
        let n = self
            .project
            .get("approvals")
            .and_then(|a| a.as_array())
            .map(|a| a.len() as u64)
            .unwrap_or(0)
            + 1;
        let id = format!("APR{n:04}");
        let ev = self.append(
            "approval.request",
            actor,
            json!({ "id": id, "op": op, "target": target, "why": why }),
        )?;
        let approval = self
            .project
            .get("approvals")
            .and_then(|a| a.as_array())
            .and_then(|a| a.iter().find(|x| x["id"].as_str() == Some(id.as_str())))
            .cloned()
            .unwrap_or(json!({
                "id": id,
                "op": op,
                "target": target,
                "status": "pending",
            }));
        Ok(json!({ "approval": approval, "event": ev["n"] }))
    }

    pub fn approvals_grant(&mut self, actor: &str, id: &str) -> SRes<Value> {
        self.require_director(actor)?;
        let a = self
            .project
            .get("approvals")
            .and_then(|a| a.as_array())
            .and_then(|a| a.iter().find(|x| x["id"].as_str() == Some(id)))
            .cloned()
            .ok_or_else(|| StoreErr::NotFound(format!("approval not found: {id}")))?;
        match a["status"].as_str() {
            Some("granted") | Some("consumed") => {
                return Err(StoreErr::AlreadyDone(format!(
                    "approval {id} already {}",
                    a["status"]
                )));
            }
            Some("denied") => {
                return Err(StoreErr::Refused(format!(
                    "approval {id} was denied; request a new one"
                )));
            }
            _ => {}
        }
        let ev = self.append("approval.grant", actor, json!({ "id": id }))?;
        Ok(json!({ "approval_id": id, "status": "granted", "event": ev["n"] }))
    }

    pub fn approvals_deny(&mut self, actor: &str, id: &str) -> SRes<Value> {
        self.require_director(actor)?;
        let a = self
            .project
            .get("approvals")
            .and_then(|a| a.as_array())
            .and_then(|a| a.iter().find(|x| x["id"].as_str() == Some(id)))
            .cloned()
            .ok_or_else(|| StoreErr::NotFound(format!("approval not found: {id}")))?;
        if a["status"].as_str() == Some("denied") {
            return Err(StoreErr::AlreadyDone(format!(
                "approval {id} already denied"
            )));
        }
        if a["status"].as_str() == Some("consumed") {
            return Err(StoreErr::Refused(format!(
                "approval {id} already consumed"
            )));
        }
        let ev = self.append("approval.deny", actor, json!({ "id": id }))?;
        Ok(json!({ "approval_id": id, "status": "denied", "event": ev["n"] }))
    }

    pub fn approvals_list(&self) -> Value {
        let all = self
            .project
            .get("approvals")
            .and_then(|a| a.as_array())
            .cloned()
            .unwrap_or_default();
        json!({ "approvals": all })
    }

    /// Pass 17 / 10.8: Director revokes capabilities from a worker.
    pub fn workers_revoke(
        &mut self,
        actor: &str,
        id: &str,
        caps_csv: &str,
    ) -> SRes<Value> {
        self.require_director(actor)?;
        validate_worker_id(id)?;
        let w = self.load_worker(id)?;
        let mut caps: Vec<String> = w["capabilities"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|c| c.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        let revoke: Vec<String> = if caps_csv.trim().is_empty() || caps_csv.trim() == "*" {
            caps.clone()
        } else {
            caps_csv
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        };
        caps.retain(|c| !revoke.iter().any(|r| r == c));
        let ev = self.append(
            "worker.revoke",
            actor,
            json!({
                "id": id,
                "revoked": revoke,
                "capabilities": caps,
            }),
        )?;
        let w = self.load_worker(id)?;
        Ok(json!({ "worker": w, "event": ev["n"] }))
    }

    /// If `op` is in require_approval, consume one granted approval for op+target.
    fn consume_approval_if_required(&mut self, op: &str, target: &str) -> SRes<()> {
        let req = self.project["limits"]["require_approval"]
            .as_str()
            .unwrap_or("");
        let needed = req
            .split(',')
            .map(|s| s.trim())
            .any(|s| !s.is_empty() && s == op);
        if !needed {
            return Ok(());
        }
        let aid = self
            .project
            .get("approvals")
            .and_then(|a| a.as_array())
            .and_then(|arr| {
                arr.iter().find_map(|a| {
                    if a["status"].as_str() == Some("granted")
                        && a["op"].as_str() == Some(op)
                        && a["target"].as_str() == Some(target)
                    {
                        a["id"].as_str().map(|s| s.to_string())
                    } else {
                        None
                    }
                })
            });
        let Some(aid) = aid else {
            return Err(StoreErr::Refused(format!(
                "approval required for {op} on {target}; request and grant first"
            )));
        };
        let _ = self.append(
            "approval.consume",
            "gate",
            json!({ "id": aid, "op": op, "target": target }),
        )?;
        Ok(())
    }
}

/// Apply one event into pack/worker maps. Deterministic: uses event.unix for stamps.
fn apply_event(
    packs: &mut BTreeMap<String, Value>,
    workers: &mut BTreeMap<String, Value>,
    knowledge: &mut BTreeMap<String, Value>,
    project: &mut Value,
    next_qid: &mut u64,
    ev: &Value,
) -> SRes<()> {
    let kind = ev["kind"].as_str().unwrap_or("");
    let actor = ev["actor"].as_str().unwrap_or("");
    let unix = ev["unix"].as_u64().unwrap_or(0);
    let body = &ev["body"];
    match kind {
        "worker.register" => {
            let id = body["id"].as_str().unwrap_or("").to_string();
            let caps = body["capabilities"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            let mut w = json!({
                "id": id,
                "model": body["model"],
                "provider": body["provider"],
                "capabilities": caps,
                "state": body["state"].as_str().unwrap_or("Available"),
                "assigned_pack": Value::Null,
                "pid": Value::Null,
                "last_activity_unix": unix,
                "outstanding_questions": [],
                "messages": [],
            });
            for key in [
                "executable",
                "version",
                "cwd",
                "branch",
                "can_resume",
                "needs_human",
                "layout",
            ] {
                if let Some(v) = body.get(key) {
                    if !v.is_null() {
                        w[key] = v.clone();
                    }
                }
            }
            workers.insert(id, w);
        }
        "worker.state" => {
            let id = body["id"].as_str().unwrap_or("");
            let state = body["state"].as_str().unwrap_or("Available");
            let w = workers
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("worker.state missing worker {id}")))?;
            w["state"] = json!(state);
            w["last_activity_unix"] = json!(unix);
        }
        "worker.launch" | "worker.resume" => {
            let id = body["id"].as_str().unwrap_or("");
            let w = workers
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("{} missing worker {id}", kind)))?;
            w["state"] = json!(body["state"].as_str().unwrap_or("Running"));
            w["pid"] = body["pid"].clone();
            if let Some(exe) = body["executable"].as_str() {
                w["executable"] = json!(exe);
            }
            if let Some(cwd) = body["cwd"].as_str() {
                w["cwd"] = json!(cwd);
            }
            if let Some(pack_id) = body.get("pack_id") {
                if !pack_id.as_str().unwrap_or("").is_empty() {
                    w["assigned_pack"] = pack_id.clone();
                }
            }
            if let Some(sid) = body.get("session_id") {
                w["session_id"] = sid.clone();
            }
            if let Some(mode) = body.get("mode") {
                w["last_mode"] = mode.clone();
            }
            if let Some(n) = body.get("resume_count") {
                w["resume_count"] = n.clone();
            }
            if let Some(n) = body.get("auto_retry_count") {
                w["auto_retry_count"] = n.clone();
            }
            w["last_launch_unix"] = json!(unix);
            w["last_activity_unix"] = json!(unix);
            w["process_kind"] = json!(kind);
        }
        "worker.notice" | "worker.wake" => {
            let to = body["to"].as_str().unwrap_or("");
            if let Some(w) = workers.get_mut(to) {
                let mut inbox = w["inbox"].as_array().cloned().unwrap_or_default();
                inbox.push(json!({
                    "kind": body["kind"].as_str().or_else(|| body["reason"].as_str()).unwrap_or(kind),
                    "body": body,
                    "unix": unix,
                    "n": ev["n"],
                }));
                w["inbox"] = json!(inbox);
                w["last_activity_unix"] = json!(unix);
            }
        }
        "worker.stop" => {
            let id = body["id"].as_str().unwrap_or("");
            let w = workers
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("worker.stop missing worker {id}")))?;
            w["state"] = json!(body["state"].as_str().unwrap_or("Paused"));
            // Keep last pid for provenance; process is not alive after stop.
            if let Some(pid) = body.get("pid") {
                w["pid"] = pid.clone();
            }
            w["last_stop_unix"] = json!(unix);
            w["last_activity_unix"] = json!(unix);
            w["process_kind"] = json!("worker.stop");
        }
        "worker.stale_pid" => {
            // Pass C gap 3: recorded pid is foreign — clear bookmark, do not kill.
            let id = body["id"].as_str().unwrap_or("");
            let w = workers
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("worker.stale_pid missing worker {id}")))?;
            w["state"] = json!(body["state"].as_str().unwrap_or("Paused"));
            w["pid"] = Value::Null;
            w["stale_foreign_pid"] = body["foreign_pid"].clone();
            w["stale_pid_why"] = body["why"].clone();
            w["last_stop_unix"] = json!(unix);
            w["last_activity_unix"] = json!(unix);
            w["process_kind"] = json!("worker.stale_pid");
        }
        "worker.exit" => {
            let id = body["id"].as_str().unwrap_or("");
            let w = workers
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("worker.exit missing worker {id}")))?;
            w["state"] = json!(body["state"].as_str().unwrap_or("Failed"));
            if let Some(pid) = body.get("pid") {
                w["pid"] = pid.clone();
            }
            w["exit_code"] = body["exit_code"].clone();
            w["last_exit_unix"] = json!(unix);
            w["last_activity_unix"] = json!(unix);
            w["process_kind"] = json!("worker.exit");
            w["process_alive"] = json!(false);
        }
        "worker.pause" => {
            let id = body["id"].as_str().unwrap_or("");
            let w = workers
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("worker.pause missing worker {id}")))?;
            w["state"] = json!(body["state"].as_str().unwrap_or("Paused"));
            if let Some(pid) = body.get("pid") {
                w["pid"] = pid.clone();
            }
            w["pause_why"] = body["why"].clone();
            w["last_pause_unix"] = json!(unix);
            w["last_activity_unix"] = json!(unix);
            w["process_kind"] = json!("worker.pause");
        }
        "worker.message" => {
            let to = body["to"].as_str().unwrap_or("");
            let w = workers
                .get_mut(to)
                .ok_or_else(|| StoreErr::Other(format!("worker.message missing worker {to}")))?;
            let mut msgs = w["messages"].as_array().cloned().unwrap_or_default();
            msgs.push(json!({
                "from": actor,
                "text": body["text"],
                "unix": unix,
                "n": ev["n"],
            }));
            w["messages"] = json!(msgs);
            w["last_activity_unix"] = json!(unix);
        }
        "pack.create" => {
            let id = body["id"].as_str().unwrap_or("").to_string();
            let rev = body["revision"].clone();
            let hash = body["pack_hash"].clone();
            let research = body["research"].as_bool().unwrap_or(false)
                || body["kind"].as_str() == Some("research");
            let kind = body["kind"]
                .as_str()
                .unwrap_or(if research { "research" } else { "engineering" })
                .to_string();
            let mut pack = json!({
                "id": id.clone(),
                "project": body["project"].as_str().unwrap_or(""),
                "revision": rev.clone(),
                "issuer": body["issuer"],
                "builder": body["builder"],
                "checker": body["checker"],
                "priority": body["priority"].as_str().unwrap_or(""),
                "starting_revision": body["starting_revision"].as_str().unwrap_or(""),
                "non_git": body["non_git"].as_bool().unwrap_or(false),
                "predecessor": body["predecessor"].as_str().unwrap_or("none"),
                "branch": body["branch"].as_str().unwrap_or(""),
                "file_permissions": body["file_permissions"].as_str().unwrap_or(""),
                "objective": body["objective"],
                "reason": body["reason"],
                "core_designs": body["core_designs"].as_str().unwrap_or(""),
                "governing_rules": body["governing_rules"].as_str().unwrap_or(""),
                "fixtures": body["fixtures"].as_str().unwrap_or(""),
                "required_outputs": body["required_outputs"].as_str().unwrap_or(""),
                "acceptance": body["acceptance"].as_str().unwrap_or(""),
                "failure_cases": body["failure_cases"].as_str().unwrap_or(""),
                "stop_conditions": body["stop_conditions"].as_str().unwrap_or(""),
                "return_route": body["return_route"].as_str().unwrap_or(""),
                "items": body["items"],
                "state": "Draft",
                "questions": [],
                "returns": [],
                "checks": [],
                "paused": false,
                "superseded": false,
                "superseded_by": Value::Null,
                "knowledge_ids": [],
                "pack_hash": hash.clone(),
                "protected_baseline": {},
                // Pass 12 / 5.22: revision history rebuilds from the log (WS-D6).
                "versions": [{
                    "revision": rev,
                    "pack_hash": hash,
                    "kind": "create",
                    "event": ev["n"],
                    "unix": unix,
                }],
            });
            if let Some(obj) = pack.as_object_mut() {
                obj.insert("research".into(), json!(research));
                obj.insert("kind".into(), json!(kind));
            }
            packs.insert(id, pack);
        }
        "pack.supersede" => {
            let id = body["id"].as_str().unwrap_or("");
            let successor = body["successor"].as_str().unwrap_or("");
            let pack = packs
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("pack.supersede missing pack {id}")))?;
            pack["state"] = json!("Superseded");
            pack["superseded"] = json!(true);
            pack["superseded_by"] = json!(successor);
            if let Some(succ) = packs.get_mut(successor) {
                if succ["predecessor"].as_str().unwrap_or("none") == "none"
                    || succ["predecessor"].as_str().unwrap_or("").is_empty()
                {
                    succ["predecessor"] = json!(id);
                }
            }
        }
        "pack.issue" => {
            let id = body["id"].as_str().unwrap_or("");
            if id.is_empty() {
                return Err(StoreErr::Other(format!(
                    "malformed event n={}: pack.issue body.id missing; repair events.jsonl",
                    ev["n"]
                )));
            }
            let pack = packs.get_mut(id).ok_or_else(|| {
                StoreErr::Other(format!(
                    "malformed event n={}: pack.issue references unknown pack '{id}'; repair events.jsonl",
                    ev["n"]
                ))
            })?;
            pack["revision"] = body["revision"].clone();
            pack["pack_hash"] = body["pack_hash"].clone();
            pack["state"] = json!("Issued");
            pack["paused"] = json!(false);
            if let Some(baseline) = body.get("protected_baseline") {
                pack["protected_baseline"] = baseline.clone();
            } else if pack.get("protected_baseline").is_none() {
                pack["protected_baseline"] = json!({});
            }
            let mut versions = pack["versions"].as_array().cloned().unwrap_or_default();
            versions.push(json!({
                "revision": body["revision"],
                "pack_hash": body["pack_hash"],
                "kind": "issue",
                "event": ev["n"],
                "unix": unix,
            }));
            pack["versions"] = json!(versions);
            let builder = pack["builder"].as_str().unwrap_or("").to_string();
            if let Some(w) = workers.get_mut(&builder) {
                w["state"] = json!("Assigned");
                w["assigned_pack"] = json!(id);
                w["last_activity_unix"] = json!(unix);
            }
        }
        "pack.pull" => {
            let id = body["id"].as_str().unwrap_or("");
            let pack = packs
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("pack.pull missing pack {id}")))?;
            pack["state"] = json!("Claimed");
            // Pass 16: peer-tree fence for live cross-worker write detection.
            if let Some(fence) = body.get("isolation_fence") {
                pack["isolation_fence"] = fence.clone();
            }
            // Pass 20: fence event n — peer activity after this is attributed via the log.
            pack["isolation_fence_n"] = json!(ev["n"]);
            if let Some(w) = workers.get_mut(actor) {
                w["state"] = json!("Running");
                w["last_activity_unix"] = json!(unix);
            }
        }
        "pack.question" => {
            let id = body["pack_id"].as_str().unwrap_or("");
            let qid = body["qid"].as_str().unwrap_or("").to_string();
            // Keep next_qid ahead of any QNNNN seen in the log.
            if let Some(rest) = qid.strip_prefix('Q') {
                if let Ok(n) = rest.parse::<u64>() {
                    if n >= *next_qid {
                        *next_qid = n + 1;
                    }
                }
            }
            let q = json!({
                "qid": qid,
                "pack_id": id,
                "from": actor,
                "text": body["text"],
                "answer": Value::Null,
                "unix": unix,
            });
            let pack = packs
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("pack.question missing pack {id}")))?;
            let mut qs = pack["questions"].as_array().cloned().unwrap_or_default();
            qs.push(q);
            pack["questions"] = json!(qs);
            pack["state"] = json!("Blocked");
            if let Some(w) = workers.get_mut(actor) {
                // Pass 19 / 3.18: waiting on input requires human intervention.
                w["state"] = json!("Waiting for input");
                w["needs_human"] = json!(true);
                let mut oq = w["outstanding_questions"].as_array().cloned().unwrap_or_default();
                oq.push(json!(qid));
                w["outstanding_questions"] = json!(oq);
                w["last_activity_unix"] = json!(unix);
            }
        }
        "pack.answer" => {
            let id = body["pack_id"].as_str().unwrap_or("");
            let qid = body["qid"].as_str().unwrap_or("");
            let pack = packs
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("pack.answer missing pack {id}")))?;
            let mut qs = pack["questions"].as_array().cloned().unwrap_or_default();
            for q in &mut qs {
                if q["qid"].as_str() == Some(qid) {
                    q["answer"] = json!({ "by": actor, "text": body["text"], "unix": unix });
                }
            }
            pack["questions"] = json!(qs);
            pack["state"] = json!("Running");
            let builder = pack["builder"].as_str().unwrap_or("").to_string();
            if let Some(w) = workers.get_mut(&builder) {
                // Pass 19 / 3.18: answer clears the human-intervention flag.
                w["state"] = json!("Running");
                w["needs_human"] = json!(false);
                let oq: Vec<Value> = w["outstanding_questions"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|x| x.as_str() != Some(qid))
                    .collect();
                w["outstanding_questions"] = json!(oq);
                w["last_activity_unix"] = json!(unix);
            }
        }
        "pack.pause" => {
            let id = body["id"].as_str().unwrap_or("");
            let pack = packs
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("pack.pause missing pack {id}")))?;
            pack["paused"] = json!(true);
            let builder = pack["builder"].as_str().unwrap_or("").to_string();
            if let Some(w) = workers.get_mut(&builder) {
                w["state"] = json!("Paused");
                w["last_activity_unix"] = json!(unix);
            }
        }
        "pack.resume" => {
            let id = body["id"].as_str().unwrap_or("");
            let pack = packs
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("pack.resume missing pack {id}")))?;
            pack["paused"] = json!(false);
            if pack["state"].as_str() == Some("Blocked") {
                let unanswered = pack["questions"]
                    .as_array()
                    .map(|a| a.iter().any(|q| q["answer"].is_null()))
                    .unwrap_or(false);
                if !unanswered {
                    pack["state"] = json!("Running");
                }
            } else if matches!(
                pack["state"].as_str(),
                Some("Issued") | Some("Claimed") | Some("Paused")
            ) {
                pack["state"] = json!("Running");
            }
            let builder = pack["builder"].as_str().unwrap_or("").to_string();
            if let Some(w) = workers.get_mut(&builder) {
                w["state"] = json!("Running");
                w["last_activity_unix"] = json!(unix);
            }
        }
        "pack.reject" => {
            let id = body["id"].as_str().unwrap_or("");
            let pack = packs
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("pack.reject missing pack {id}")))?;
            pack["state"] = json!("Rejected");
            pack["reject_why"] = body["why"].clone();
            let builder = pack["builder"].as_str().unwrap_or("").to_string();
            if let Some(w) = workers.get_mut(&builder) {
                w["state"] = json!("Available");
                w["assigned_pack"] = Value::Null;
                w["last_activity_unix"] = json!(unix);
            }
        }
        // Pass 15: Checked → Accepted; project.accepted_baseline is the rebuildable view (WS-D6).
        // Catch 1: research packs skip moving the code accepted_baseline.
        "pack.accept" => {
            let id = body["id"].as_str().unwrap_or("");
            let research_from_body = body["research"].as_bool() == Some(true)
                || body["skip_code_baseline"].as_bool() == Some(true);
            let research_from_pack = packs
                .get(id)
                .map(pack_is_research)
                .unwrap_or(false);
            let research = research_from_body || research_from_pack;
            let pack = packs
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("pack.accept missing pack {id}")))?;
            pack["state"] = json!("Accepted");
            pack["accept_note"] = body.get("note").cloned().unwrap_or(json!(""));
            pack["accepted_by"] = json!(actor);
            pack["accepted_unix"] = json!(unix);
            if research {
                pack["research"] = json!(true);
                pack["kind"] = json!("research");
            }
            let builder = pack["builder"].as_str().unwrap_or("").to_string();
            if let Some(w) = workers.get_mut(&builder) {
                if w["assigned_pack"].as_str() == Some(id) {
                    w["state"] = json!("Available");
                    w["assigned_pack"] = Value::Null;
                    w["last_activity_unix"] = json!(unix);
                }
            }
            let mut baseline = body
                .get("baseline")
                .cloned()
                .unwrap_or_else(|| json!({ "pack_id": id, "state": "Accepted" }));
            if let Some(obj) = baseline.as_object_mut() {
                obj.insert("state".into(), json!("Accepted"));
                obj.insert("accepted_by".into(), json!(actor));
                obj.insert("accepted_unix".into(), json!(unix));
                if research {
                    obj.insert("research".into(), json!(true));
                    obj.insert("skip_code_baseline".into(), json!(true));
                }
            }
            // Always record on the pack; only engineering packs move the project code baseline.
            pack["accept_baseline"] = baseline.clone();
            if !research {
                project["accepted_baseline"] = baseline;
            }
        }
        // Pass 15: Accepted → Integrated.
        "pack.integrate" => {
            let id = body["id"].as_str().unwrap_or("");
            let pack = packs
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("pack.integrate missing pack {id}")))?;
            pack["state"] = json!("Integrated");
            pack["integrate_note"] = body.get("note").cloned().unwrap_or(json!(""));
            pack["integrated_by"] = json!(actor);
            pack["integrated_unix"] = json!(unix);
            pack["evidence_only"] = json!(false);
            if let Some(v) = body.get("landed_commit") {
                pack["landed_commit"] = v.clone();
            }
            if let Some(v) = body.get("base_commit") {
                pack["base_commit"] = v.clone();
            }
            if let Some(v) = body.get("tree_hash") {
                pack["tree_hash"] = v.clone();
            }
            if let Some(v) = body.get("repo") {
                pack["integrate_repo"] = v.clone();
            }
            if let Some(v) = body.get("replay_note") {
                pack["replay_note"] = v.clone();
            }
            let mut baseline = body
                .get("baseline")
                .cloned()
                .unwrap_or_else(|| json!({ "pack_id": id, "state": "Integrated" }));
            if let Some(obj) = baseline.as_object_mut() {
                obj.insert("state".into(), json!("Integrated"));
                obj.insert("integrated_by".into(), json!(actor));
                obj.insert("integrated_unix".into(), json!(unix));
                if let Some(v) = body.get("landed_commit") {
                    obj.insert("landed_commit".into(), v.clone());
                }
                if let Some(v) = body.get("tree_hash") {
                    obj.insert("tree_hash".into(), v.clone());
                }
            }
            project["accepted_baseline"] = baseline;
        }
        // W1: Accepted → Retained (evidence-only; never confused with Integrated).
        // Do NOT overwrite project.accepted_baseline — that remains the code baseline.
        "pack.close_evidence" => {
            let id = body["id"].as_str().unwrap_or("");
            let pack = packs
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("pack.close_evidence missing pack {id}")))?;
            pack["state"] = json!("Retained");
            pack["evidence_only"] = json!(true);
            pack["integrate_note"] = body.get("note").cloned().unwrap_or(json!(""));
            pack["retained_by"] = json!(actor);
            pack["retained_unix"] = json!(unix);
            let mut baseline = body
                .get("retained_baseline")
                .or_else(|| body.get("baseline"))
                .cloned()
                .unwrap_or_else(|| json!({ "pack_id": id, "state": "Retained" }));
            if let Some(obj) = baseline.as_object_mut() {
                obj.insert("state".into(), json!("Retained"));
                obj.insert("evidence_only".into(), json!(true));
                obj.insert("retained_by".into(), json!(actor));
                obj.insert("retained_unix".into(), json!(unix));
            }
            pack["retained_baseline"] = baseline;
            // Intentionally leave project["accepted_baseline"] unchanged.
        }
        "return.submit" => {
            let id = body["pack_id"].as_str().unwrap_or("");
            let worker = body["worker"]
                .as_str()
                .unwrap_or(actor)
                .to_string();
            let ret = json!({
                "pack_id": id,
                "disposition": body["disposition"],
                "by": actor,
                "worker": worker,
                "unix": unix,
                "event_seq": ev["n"],
                "pack_revision": body["pack_revision"],
                "pack_hash": body["pack_hash"],
                "content_hash": body.get("content_hash").cloned().unwrap_or(Value::Null),
                "predecessor": body.get("predecessor").cloned().unwrap_or(json!("none")),
                "protected_changes": body.get("protected_changes").cloned().unwrap_or(json!([])),
                "git_check": body.get("git_check").cloned().unwrap_or(Value::Null),
                "collected_evidence": body.get("collected_evidence").cloned().unwrap_or(json!({})),
                "body": body["body"],
            });
            let pack = packs
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("return.submit missing pack {id}")))?;
            let mut returns = pack["returns"].as_array().cloned().unwrap_or_default();
            returns.push(ret);
            pack["returns"] = json!(returns);
            pack["state"] = json!("Returned");
            if let Some(w) = workers.get_mut(actor) {
                w["state"] = json!("Returned");
                w["last_activity_unix"] = json!(unix);
            }
        }
        "return.protected_refuse" => {
            // Audit only — pack state unchanged; change was refused.
        }
        "return.protected_change" => {
            // Audit only — accepted protected change is also on return.submit.
        }
        "check.assign" => {
            let id = body["pack_id"].as_str().unwrap_or("");
            let checker = body["checker"].as_str().unwrap_or("").to_string();
            let pack = packs
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("check.assign missing pack {id}")))?;
            pack["state"] = json!("Checking");
            if let Some(w) = workers.get_mut(&checker) {
                w["state"] = json!("Assigned");
                w["assigned_pack"] = json!(id);
                w["last_activity_unix"] = json!(unix);
            }
        }
        "check.submit" => {
            let id = body["pack_id"].as_str().unwrap_or("");
            let outcome = body["outcome"].as_str().unwrap_or("");
            let return_seq = body["return_seq"]
                .as_u64()
                .or_else(|| {
                    // Older events without return_seq: fall back to current return count.
                    packs
                        .get(id)
                        .and_then(|p| p["returns"].as_array())
                        .map(|a| a.len() as u64)
                })
                .unwrap_or(0);
            let mut chk = json!({
                "by": actor,
                "outcome": outcome,
                "note": body["note"],
                "unix": unix,
                "pack_hash": body["pack_hash"],
                "return_seq": return_seq,
            });
            if let Some(rev) = body.get("revision") {
                chk["revision"] = rev.clone();
            }
            if let Some(assessment) = body.get("assessment") {
                let (scope_status, claim_counts) = scope_status_from_assessment(assessment);
                chk["assessment"] = assessment.clone();
                chk["scope_status"] = json!(scope_status);
                chk["claim_counts"] = claim_counts;
            } else {
                // Legacy binary pass/fail — no per-claim assessment.
                chk["scope_status"] = json!("scope unclassified");
            }
            let pack = packs
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("check.submit missing pack {id}")))?;
            let mut checks = pack["checks"].as_array().cloned().unwrap_or_default();
            checks.push(chk);
            pack["checks"] = json!(checks);
            pack["state"] = json!(if outcome == "pass" { "Checked" } else { "Returned" });
            if let Some(w) = workers.get_mut(actor) {
                w["state"] = json!("Available");
                w["assigned_pack"] = Value::Null;
                w["last_activity_unix"] = json!(unix);
            }
        }
        "project.pause" => {
            project["paused"] = json!(true);
            project["pause_why"] = json!(body["why"].as_str().unwrap_or(""));
            project["paused_by"] = json!(body["director"].as_str().unwrap_or(actor));
            project["paused_unix"] = json!(unix);
        }
        "project.resume" => {
            project["paused"] = json!(false);
            project["last_resume_why"] = json!(body["why"].as_str().unwrap_or(""));
            project["last_resume_by"] = json!(body["director"].as_str().unwrap_or(actor));
            project["pause_why"] = json!("");
            project["paused_by"] = Value::Null;
            project["paused_unix"] = Value::Null;
        }
        "project.set_limits" => {
            if let Some(n) = body["max_workers"].as_u64() {
                project["limits"]["max_workers"] = json!(n);
            }
            if let Some(n) = body["max_failed_attempts"].as_u64() {
                project["limits"]["max_failed_attempts"] = json!(n);
            }
            if let Some(n) = body["max_auto_retries"].as_u64() {
                project["limits"]["max_auto_retries"] = json!(n);
            }
            if let Some(n) = body["max_events"].as_u64() {
                project["limits"]["max_events"] = json!(n);
            }
            if let Some(s) = body["require_approval"].as_str() {
                project["limits"]["require_approval"] = json!(s);
            }
        }
        "project.set_objective" => {
            project["objective"] = json!(body["text"].as_str().unwrap_or(""));
        }
        "project.set_protected_paths" => {
            let paths = body["paths"].as_array().cloned().unwrap_or_default();
            project["protected_paths"] = json!(paths);
        }
        // Pass 17b / 10.9: append-only cost ledger (WS-D6). Never gates work (10.16 deferred).
        "cost.record" => {
            if project.get("cost_ledger").is_none() {
                project["cost_ledger"] = json!({
                    "entries": [],
                    "totals": {},
                    "entry_count": 0
                });
            }
            let mut entries = project["cost_ledger"]["entries"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            let entry = json!({
                "n": ev["n"],
                "unix": unix,
                "actor": actor,
                "amount": body["amount"],
                "amount_num": body["amount_num"],
                "unit": body["unit"],
                "why": body["why"],
                "source": body["source"],
                "worker_id": body.get("worker_id").cloned().unwrap_or(Value::Null),
            });
            entries.push(entry);
            let mut totals = serde_json::Map::new();
            for e in &entries {
                let unit = e["unit"].as_str().unwrap_or("").to_string();
                if unit.is_empty() {
                    continue;
                }
                let add = e["amount_num"].as_f64().unwrap_or(0.0);
                let cur = totals.get(&unit).and_then(|v| v.as_f64()).unwrap_or(0.0);
                totals.insert(unit, json!(cur + add));
            }
            let count = entries.len() as u64;
            project["cost_ledger"] = json!({
                "entries": entries,
                "totals": totals,
                "entry_count": count,
            });
        }
        "pack.escalate" => {
            let did = body["decision_id"].as_str().unwrap_or("").to_string();
            let mut decisions = project["decisions"].as_array().cloned().unwrap_or_default();
            decisions.push(json!({
                "id": did,
                "kind": "escalation",
                "status": "open",
                "qid": body["qid"],
                "pack_id": body["pack_id"],
                "why": body["why"],
                "by": actor,
                "unix": unix,
            }));
            project["decisions"] = json!(decisions);
            // Mark the question as escalated on the pack view.
            let pack_id = body["pack_id"].as_str().unwrap_or("");
            let qid = body["qid"].as_str().unwrap_or("");
            if let Some(pack) = packs.get_mut(pack_id) {
                if let Some(arr) = pack["questions"].as_array_mut() {
                    for q in arr.iter_mut() {
                        if q["qid"].as_str() == Some(qid) {
                            q["escalated"] = json!(true);
                            q["escalation_decision"] = json!(did);
                        }
                    }
                }
            }
        }
        "decision.resolve" => {
            let did = body["id"].as_str().unwrap_or("");
            if let Some(arr) = project["decisions"].as_array_mut() {
                for d in arr.iter_mut() {
                    if d["id"].as_str() == Some(did) {
                        d["status"] = json!("resolved");
                        d["resolution"] = json!({
                            "by": actor,
                            "text": body["text"],
                            "unix": unix,
                        });
                    }
                }
            }
        }
        "approval.request" => {
            let mut approvals = project["approvals"].as_array().cloned().unwrap_or_default();
            approvals.push(json!({
                "id": body["id"],
                "op": body["op"],
                "target": body["target"],
                "why": body["why"],
                "status": "pending",
                "by": actor,
                "unix": unix,
            }));
            project["approvals"] = json!(approvals);
        }
        "approval.grant" => {
            let aid = body["id"].as_str().unwrap_or("");
            if let Some(arr) = project["approvals"].as_array_mut() {
                for a in arr.iter_mut() {
                    if a["id"].as_str() == Some(aid) {
                        a["status"] = json!("granted");
                        a["granted_by"] = json!(actor);
                        a["granted_unix"] = json!(unix);
                    }
                }
            }
        }
        "approval.deny" => {
            let aid = body["id"].as_str().unwrap_or("");
            if let Some(arr) = project["approvals"].as_array_mut() {
                for a in arr.iter_mut() {
                    if a["id"].as_str() == Some(aid) {
                        a["status"] = json!("denied");
                        a["denied_by"] = json!(actor);
                        a["denied_unix"] = json!(unix);
                    }
                }
            }
        }
        "approval.consume" => {
            let aid = body["id"].as_str().unwrap_or("");
            if let Some(arr) = project["approvals"].as_array_mut() {
                for a in arr.iter_mut() {
                    if a["id"].as_str() == Some(aid) {
                        a["status"] = json!("consumed");
                        a["consumed_unix"] = json!(unix);
                    }
                }
            }
        }
        "worker.revoke" => {
            let id = body["id"].as_str().unwrap_or("");
            if let Some(w) = workers.get_mut(id) {
                if let Some(caps) = body.get("capabilities") {
                    w["capabilities"] = caps.clone();
                }
                w["last_activity_unix"] = json!(unix);
            }
        }
        "worker.cleanup" => {
            let id = body["id"].as_str().unwrap_or("");
            if let Some(w) = workers.get_mut(id) {
                w["last_archive_dir"] = body["archive_dir"].clone();
                w["last_cleanup_unix"] = json!(unix);
                w["last_activity_unix"] = json!(unix);
            }
        }
        "pack.set_priority" => {
            let id = body["id"].as_str().unwrap_or("");
            let pack = packs
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("pack.set_priority missing pack {id}")))?;
            pack["priority"] = json!(body["priority"].as_str().unwrap_or(""));
        }
        "knowledge.create" => {
            let id = body["id"].as_str().unwrap_or("").to_string();
            let designs = body["core_designs"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            let pack_id = body["pack_id"].as_str().unwrap_or("").to_string();
            knowledge.insert(
                id.clone(),
                json!({
                    "id": id.clone(),
                    "question": body["question"].as_str().unwrap_or(""),
                    "hypothesis": body["hypothesis"].as_str().unwrap_or(""),
                    "experiment": body["experiment"].as_str().unwrap_or(""),
                    "finding": body["finding"].as_str().unwrap_or(""),
                    "counterexample": body["counterexample"].as_str().unwrap_or(""),
                    "evidence": body["evidence"].as_str().unwrap_or(""),
                    "limitations": body["limitations"].as_str().unwrap_or(""),
                    "reusable_engineering": body["reusable_engineering"].as_str().unwrap_or(""),
                    "remaining_questions": body["remaining_questions"].as_str().unwrap_or(""),
                    "pack_id": pack_id.clone(),
                    "core_designs": designs,
                    "created_by": actor,
                    "created_unix": unix,
                }),
            );
            if !pack_id.is_empty() {
                if let Some(pack) = packs.get_mut(&pack_id) {
                    let mut kids = pack["knowledge_ids"].as_array().cloned().unwrap_or_default();
                    if !kids.iter().any(|k| k.as_str() == Some(id.as_str())) {
                        kids.push(json!(id));
                        pack["knowledge_ids"] = json!(kids);
                    }
                }
            }
        }
        "knowledge.link" => {
            let id = body["id"].as_str().unwrap_or("");
            let rec = knowledge
                .get_mut(id)
                .ok_or_else(|| StoreErr::Other(format!("knowledge.link missing {id}")))?;
            if let Some(design) = body["core_design"].as_str() {
                let mut designs = rec["core_designs"].as_array().cloned().unwrap_or_default();
                if !designs.iter().any(|d| d.as_str() == Some(design)) {
                    designs.push(json!(design));
                    rec["core_designs"] = json!(designs);
                }
            }
            if let Some(pack_id) = body["pack_id"].as_str() {
                if !pack_id.is_empty() {
                    rec["pack_id"] = json!(pack_id);
                    if let Some(pack) = packs.get_mut(pack_id) {
                        let mut kids = pack["knowledge_ids"].as_array().cloned().unwrap_or_default();
                        if !kids.iter().any(|k| k.as_str() == Some(id)) {
                            kids.push(json!(id));
                            pack["knowledge_ids"] = json!(kids);
                        }
                    }
                }
            }
        }
        // Pass A: audit-only recovery record — SoT already holds the recovered event line.
        "gate.meta_recovered" => {}
        other => {
            return Err(StoreErr::Other(format!("unknown event kind in log: {other}")));
        }
    }
    Ok(())
}

fn next_actions(store: &Store) -> Vec<Value> {
    let mut out = vec![];
    for p in store.packs.values() {
        let id = p["id"].as_str().unwrap_or("");
        let state = p["state"].as_str().unwrap_or("");
        let msg = match state {
            "Draft" => {
                let pred = p["predecessor"].as_str().unwrap_or("none");
                if pred != "none" && !pred.is_empty() {
                    format!("issue pack {id} (predecessor {pred})")
                } else {
                    format!("issue pack {id}")
                }
            }
            "Issued" => format!("builder {} should pull pack {id}", p["builder"]),
            "Blocked" => format!("Prime should answer open questions on {id}"),
            "Returned" => {
                if failed_check_blocks_assign(p).is_some() {
                    format!("failed check stands on {id}; new return or reject before re-check")
                } else {
                    format!("assign check on {id} or reject")
                }
            }
            "Checking" => format!("checker {} should submit", p["checker"]),
            "Checked" => format!("Prime may accept pack {id}"),
            "Accepted" => {
                if pack_is_research(p) {
                    format!("Prime may close-evidence (retain) research pack {id}")
                } else {
                    format!("Prime may integrate pack {id}")
                }
            }
            "Retained" => format!("research pack {id} retained (evidence-only; not code baseline)"),
            "Rejected" => format!("re-issue pack {id} after fixes"),
            "Superseded" => format!(
                "pack {id} superseded by {}; use the successor",
                p["superseded_by"].as_str().unwrap_or("?")
            ),
            _ => continue,
        };
        out.push(json!({"pack_id": id, "state": state, "next": msg}));
    }
    out
}

fn pack_is_research(pack: &Value) -> bool {
    pack["research"].as_bool() == Some(true) || pack["kind"].as_str() == Some("research")
}

fn pack_is_research_extra(extra: &Value) -> bool {
    extra["research"].as_bool() == Some(true)
        || extra["research"].as_str() == Some("true")
        || extra["research"].as_str() == Some("")
        || extra["kind"].as_str() == Some("research")
}

/// True when the latest check is a fail and no newer return exists yet.
/// Uses return_seq (count of returns at check time), not wall-clock seconds —
/// same-second return+check must not look like a new return.
fn failed_check_blocks_assign(pack: &Value) -> Option<String> {
    let checks = pack["checks"].as_array()?;
    let last = checks.last()?;
    if last["outcome"].as_str() != Some("fail") {
        return None;
    }
    let at_fail = last["return_seq"].as_u64().unwrap_or(0) as usize;
    let n_returns = pack["returns"].as_array().map(|a| a.len()).unwrap_or(0);
    if n_returns > at_fail {
        return None;
    }
    let id = pack["id"].as_str().unwrap_or("?");
    Some(format!(
        "failed check stands on pack {id} until a new return (or reject/re-issue)"
    ))
}

fn empty_return_text(pack: &Value) -> String {
    let mut o = String::new();
    o.push_str("disposition: <Did | Blocked | Need>\n");
    o.push_str(&format!("pack_id: {}\n", pack["id"].as_str().unwrap_or("")));
    o.push_str(&format!(
        "pack_revision: {}\n",
        pack["revision"].as_u64().unwrap_or(0)
    ));
    o.push_str(&format!(
        "pack_hash: {}\n",
        pack["pack_hash"].as_str().unwrap_or("")
    ));
    o.push_str("starting_commit: \n");
    o.push_str("returning_commit: \n");
    o.push_str("files_changed: \n");
    o.push_str("explanation: \n");
    o.push_str("why_approach: \n");
    o.push_str("tests: \n");
    o.push_str("commands: \n");
    o.push_str("expected: \n");
    o.push_str("observed: \n");
    o.push_str("failed_tests: \n");
    o.push_str("negative_controls: \n");
    o.push_str("performance.measurements: \n");
    o.push_str("performance.notes: \n");
    o.push_str("evidence: \n");
    o.push_str("limitations: \n");
    o.push_str("discoveries: \n");
    o.push_str("recommendations: \n");
    if let Some(items) = pack["items"].as_array() {
        for it in items {
            let wid = it["id"].as_str().unwrap_or("w??");
            o.push_str(&format!("{wid}.done: false\n"));
            o.push_str(&format!("{wid}.notes: \n"));
        }
    }
    o
}

fn empty_return_form(pack: &Value) -> Value {
    let mut item_results = Map::new();
    if let Some(items) = pack["items"].as_array() {
        for it in items {
            let wid = it["id"].as_str().unwrap_or("w??");
            item_results.insert(
                wid.to_string(),
                json!({
                    "done": false,
                    "notes": "",
                    "evidence": [],
                }),
            );
        }
    }
    // Pass 5: form leads with Did/Blocked/Need (Codex §7); pack_hash pins M07 version.
    let mut form = Map::new();
    form.insert("disposition".into(), json!(""));
    form.insert(
        "disposition_choices".into(),
        json!(["Did", "Blocked", "Need"]),
    );
    form.insert("pack_id".into(), pack["id"].clone());
    form.insert("pack_revision".into(), pack["revision"].clone());
    form.insert("pack_hash".into(), pack["pack_hash"].clone());
    form.insert("starting_commit".into(), json!(""));
    form.insert("returning_commit".into(), json!(""));
    form.insert("files_changed".into(), json!([]));
    form.insert("explanation".into(), json!(""));
    form.insert("why_approach".into(), json!(""));
    form.insert("tests".into(), json!([]));
    form.insert("commands".into(), json!([]));
    form.insert("expected".into(), json!(""));
    form.insert("observed".into(), json!(""));
    form.insert("failed_tests".into(), json!([]));
    form.insert("negative_controls".into(), json!(""));
    // Pass 14 / 7.14: performance measurements field (Codex §7).
    form.insert(
        "performance".into(),
        json!({ "measurements": [], "notes": "" }),
    );
    form.insert("evidence".into(), json!([]));
    form.insert("limitations".into(), json!(""));
    form.insert("discoveries".into(), json!(""));
    form.insert("recommendations".into(), json!(""));
    form.insert("items".into(), json!(item_results));
    Value::Object(form)
}

/// W1: allowed top-level keys for `--claims-file`.
const CLAIMS_FILE_KEYS: &[&str] = &[
    "pack_id",
    "revision",
    "pack_hash",
    "return_seq",
    "claims",
];

/// W1: allowed keys on each claim entry.
const CLAIM_ENTRY_KEYS: &[&str] = &[
    "id",
    "claim",
    "status",
    "release_critical",
    "methods_required",
    "methods_seen",
    "evidence",
    "note",
];

const CLAIM_STATUSES: &[&str] = &["verified", "contradicted", "unproven", "out_of_scope"];

/// W1: load and strictly validate a per-claim assessment JSON file.
fn load_claims_assessment(path: &str) -> SRes<Value> {
    let raw = fs::read_to_string(path).map_err(|e| {
        StoreErr::Invalid(format!("--claims-file read failed: {e}"))
    })?;
    let v: Value = serde_json::from_str(&raw).map_err(|e| {
        StoreErr::Invalid(format!("--claims-file malformed JSON: {e}"))
    })?;
    let obj = v.as_object().ok_or_else(|| {
        StoreErr::Invalid("--claims-file must be a JSON object".into())
    })?;
    for k in obj.keys() {
        if !CLAIMS_FILE_KEYS.contains(&k.as_str()) {
            return Err(StoreErr::Invalid(format!(
                "--claims-file unknown key '{k}'"
            )));
        }
    }
    // Require all 4 linkage fields with strict types (exit 4 on schema errors).
    let pack_id = match obj.get("pack_id") {
        None => {
            return Err(StoreErr::Invalid(
                "--claims-file missing required linkage field 'pack_id'".into(),
            ));
        }
        Some(Value::String(s)) if !s.is_empty() => s.clone(),
        Some(Value::String(_)) => {
            return Err(StoreErr::Invalid(
                "--claims-file 'pack_id' must be a non-empty string".into(),
            ));
        }
        Some(_) => {
            return Err(StoreErr::Invalid(
                "--claims-file 'pack_id' must be a string".into(),
            ));
        }
    };
    let revision = match obj.get("revision") {
        None => {
            return Err(StoreErr::Invalid(
                "--claims-file missing required linkage field 'revision'".into(),
            ));
        }
        Some(v) => v
            .as_u64()
            .or_else(|| v.as_i64().and_then(|n| if n >= 0 { Some(n as u64) } else { None }))
            .ok_or_else(|| {
                StoreErr::Invalid("--claims-file 'revision' must be a non-negative integer".into())
            })?,
    };
    let pack_hash = match obj.get("pack_hash") {
        None => {
            return Err(StoreErr::Invalid(
                "--claims-file missing required linkage field 'pack_hash'".into(),
            ));
        }
        Some(Value::String(s)) if !s.is_empty() => s.clone(),
        Some(Value::String(_)) => {
            return Err(StoreErr::Invalid(
                "--claims-file 'pack_hash' must be a non-empty string".into(),
            ));
        }
        Some(_) => {
            return Err(StoreErr::Invalid(
                "--claims-file 'pack_hash' must be a string".into(),
            ));
        }
    };
    let return_seq = match obj.get("return_seq") {
        None => {
            return Err(StoreErr::Invalid(
                "--claims-file missing required linkage field 'return_seq'".into(),
            ));
        }
        Some(v) => v
            .as_u64()
            .or_else(|| v.as_i64().and_then(|n| if n >= 0 { Some(n as u64) } else { None }))
            .ok_or_else(|| {
                StoreErr::Invalid(
                    "--claims-file 'return_seq' must be a non-negative integer".into(),
                )
            })?,
    };

    let claims = obj.get("claims").ok_or_else(|| {
        StoreErr::Invalid("--claims-file missing required 'claims' array".into())
    })?;
    let arr = claims.as_array().ok_or_else(|| {
        StoreErr::Invalid("--claims-file 'claims' must be an array".into())
    })?;
    if arr.is_empty() {
        return Err(StoreErr::Invalid(
            "--claims-file 'claims' must not be empty".into(),
        ));
    }
    let mut normalized = Vec::with_capacity(arr.len());
    let mut seen_ids = std::collections::BTreeSet::new();
    for (i, claim) in arr.iter().enumerate() {
        let cobj = claim.as_object().ok_or_else(|| {
            StoreErr::Invalid(format!("--claims-file claims[{i}] must be an object"))
        })?;
        for k in cobj.keys() {
            if !CLAIM_ENTRY_KEYS.contains(&k.as_str()) {
                return Err(StoreErr::Invalid(format!(
                    "--claims-file claims[{i}] unknown key '{k}'"
                )));
            }
        }
        let id = cobj
            .get("id")
            .or_else(|| cobj.get("claim"))
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                StoreErr::Invalid(format!(
                    "--claims-file claims[{i}] requires non-empty 'id' or 'claim'"
                ))
            })?;
        if !seen_ids.insert(id.clone()) {
            return Err(StoreErr::Invalid(format!(
                "--claims-file duplicate claim id '{id}'"
            )));
        }
        let status = cobj
            .get("status")
            .and_then(|v| v.as_str())
            .ok_or_else(|| {
                StoreErr::Invalid(format!("--claims-file claims[{i}] missing 'status'"))
            })?;
        if !CLAIM_STATUSES.contains(&status) {
            return Err(StoreErr::Invalid(format!(
                "--claims-file claims[{i}] unknown status '{status}' (want verified|contradicted|unproven|out_of_scope)"
            )));
        }
        let release_critical = match cobj.get("release_critical") {
            None => true,
            Some(Value::Bool(b)) => *b,
            Some(_) => {
                return Err(StoreErr::Invalid(format!(
                    "--claims-file claims[{i}] 'release_critical' must be a bool"
                )));
            }
        };
        let methods_required = optional_string_array(cobj.get("methods_required"), i, "methods_required")?;
        let methods_seen = optional_string_array(cobj.get("methods_seen"), i, "methods_seen")?;
        let mut entry = json!({
            "id": id,
            "status": status,
            "release_critical": release_critical,
        });
        if let Some(v) = methods_required {
            entry["methods_required"] = v;
        }
        if let Some(v) = methods_seen {
            entry["methods_seen"] = v;
        }
        if let Some(ev) = cobj.get("evidence") {
            entry["evidence"] = ev.clone();
        }
        if let Some(n) = cobj.get("note") {
            if !n.is_string() && !n.is_null() {
                return Err(StoreErr::Invalid(format!(
                    "--claims-file claims[{i}] 'note' must be a string"
                )));
            }
            entry["note"] = n.clone();
        }
        normalized.push(entry);
    }
    Ok(json!({
        "pack_id": pack_id,
        "revision": revision,
        "pack_hash": pack_hash,
        "return_seq": return_seq,
        "claims": normalized,
    }))
}

fn optional_string_array(v: Option<&Value>, i: usize, field: &str) -> SRes<Option<Value>> {
    match v {
        None => Ok(None),
        Some(Value::Array(a)) => {
            for (j, item) in a.iter().enumerate() {
                if !item.is_string() {
                    return Err(StoreErr::Invalid(format!(
                        "--claims-file claims[{i}] '{field}[{j}]' must be a string"
                    )));
                }
            }
            Ok(Some(Value::Array(a.clone())))
        }
        Some(_) => Err(StoreErr::Invalid(format!(
            "--claims-file claims[{i}] '{field}' must be an array of strings"
        ))),
    }
}

/// W1: refuse (exit 3) when any required linkage field value mismatches the current pack.
fn validate_assessment_linkage(
    assessment: &Value,
    pack_id: &str,
    revision: &Value,
    pack_hash: &Value,
    return_seq: usize,
) -> SRes<()> {
    let got_id = assessment["pack_id"].as_str().unwrap_or("");
    if got_id != pack_id {
        return Err(StoreErr::Refused(format!(
            "claims linkage pack_id mismatch (got {got_id}, want {pack_id})"
        )));
    }
    if &assessment["revision"] != revision {
        return Err(StoreErr::Refused(format!(
            "claims linkage revision mismatch (got {}, want {revision})",
            assessment["revision"]
        )));
    }
    if &assessment["pack_hash"] != pack_hash {
        return Err(StoreErr::Refused(format!(
            "claims linkage pack_hash mismatch (got {}, want {pack_hash})",
            assessment["pack_hash"]
        )));
    }
    let got_seq = assessment["return_seq"].as_u64().unwrap_or(u64::MAX);
    if got_seq != return_seq as u64 {
        return Err(StoreErr::Refused(format!(
            "claims linkage return_seq mismatch (got {got_seq}, want {return_seq})"
        )));
    }
    Ok(())
}

/// Latest return body's returning_commit when non-empty (builder's returned tip).
fn latest_returning_commit(pack: &Value) -> Option<String> {
    let last = pack["returns"].as_array()?.last()?;
    let from_body = last
        .pointer("/body/returning_commit")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    if from_body.is_some() {
        return from_body;
    }
    last.pointer("/git_check/returning_commit")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn bind_assessment(
    mut assessment: Value,
    pack_id: &str,
    revision: &Value,
    pack_hash: &Value,
    return_seq: usize,
) -> Value {
    assessment["pack_id"] = json!(pack_id);
    assessment["revision"] = revision.clone();
    assessment["pack_hash"] = pack_hash.clone();
    assessment["return_seq"] = json!(return_seq);
    assessment
}

fn claim_counts_from_assessment(assessment: &Value) -> Value {
    let mut verified = 0u64;
    let mut contradicted = 0u64;
    let mut unproven = 0u64;
    let mut out_of_scope = 0u64;
    if let Some(arr) = assessment["claims"].as_array() {
        for c in arr {
            match c["status"].as_str().unwrap_or("") {
                "verified" => verified += 1,
                "contradicted" => contradicted += 1,
                "unproven" => unproven += 1,
                "out_of_scope" => out_of_scope += 1,
                _ => {}
            }
        }
    }
    json!({
        "verified": verified,
        "contradicted": contradicted,
        "unproven": unproven,
        "out_of_scope": out_of_scope,
    })
}

fn scope_status_from_counts(counts: &Value) -> &'static str {
    let verified = counts["verified"].as_u64().unwrap_or(0);
    let contradicted = counts["contradicted"].as_u64().unwrap_or(0);
    let unproven = counts["unproven"].as_u64().unwrap_or(0);
    let out_of_scope = counts["out_of_scope"].as_u64().unwrap_or(0);
    if contradicted > 0 && (verified > 0 || unproven > 0) {
        "mixed"
    } else if contradicted > 0 {
        "contradicted"
    } else if unproven > 0 && verified > 0 {
        "mixed"
    } else if unproven > 0 {
        "unproven"
    } else if verified > 0 {
        "verified"
    } else if out_of_scope > 0 {
        "out_of_scope"
    } else {
        "scope unclassified"
    }
}

fn scope_status_from_assessment(assessment: &Value) -> (String, Value) {
    let counts = claim_counts_from_assessment(assessment);
    let status = scope_status_from_counts(&counts).to_string();
    (status, counts)
}

/// W1: refuse integrate when any release-critical claim is contradicted or unproven.
fn release_critical_blocks_integrate(pack: &Value) -> Option<String> {
    let chk = pack["checks"].as_array()?.last()?;
    let claims = chk.pointer("/assessment/claims")?.as_array()?;
    let mut blockers: Vec<String> = Vec::new();
    for c in claims {
        let critical = c["release_critical"].as_bool().unwrap_or(true);
        if !critical {
            continue;
        }
        let status = c["status"].as_str().unwrap_or("");
        if status == "contradicted" || status == "unproven" {
            let id = c["id"].as_str().unwrap_or("?");
            blockers.push(format!("{id}={status}"));
        }
    }
    if blockers.is_empty() {
        None
    } else {
        let pack_id = pack["id"].as_str().unwrap_or("?");
        Some(format!(
            "pack {pack_id} integrate held — release-critical claim(s) not clear: {}",
            blockers.join(", ")
        ))
    }
}

fn git_is_ancestor(root: &Path, ancestor: &str, tip: &str) -> SRes<bool> {
    let out = Command::new("git")
        .args([
            "-C",
            &root.display().to_string(),
            "merge-base",
            "--is-ancestor",
            ancestor,
            tip,
        ])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| StoreErr::Other(format!("git merge-base failed: {e}")))?;
    // exit 0 = ancestor; exit 1 = not ancestor; other = error
    match out.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(StoreErr::Other(format!(
            "git merge-base --is-ancestor failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))),
    }
}

fn git_current_branch(root: &Path) -> Option<String> {
    if !is_git_repo(root) {
        return None;
    }
    let out = Command::new("git")
        .args(["-C", &root.display().to_string(), "branch", "--show-current"])
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

/// Phase 4 / W4b: worktree + branch cleanliness snapshot (read-only; never mutates).
fn worktree_branch_cleanliness(root: &Path) -> Value {
    if !is_git_repo(root) {
        return json!({
            "git_repo": false,
            "clean": true,
            "branch": Value::Null,
            "head": Value::Null,
            "dirty_paths": [],
            "note": "non-git book",
        });
    }
    let branch = git_current_branch(root).unwrap_or_default();
    let head = git_rev_parse(root, "HEAD").unwrap_or_default();
    let porcelain = Command::new("git")
        .args([
            "-C",
            &root.display().to_string(),
            "status",
            "--porcelain",
        ])
        .stdin(Stdio::null())
        .output()
        .ok();
    let mut dirty_paths = Vec::new();
    if let Some(out) = porcelain {
        if out.status.success() {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                let path = line.get(3..).unwrap_or(line).trim();
                if !path.is_empty() {
                    dirty_paths.push(json!(path));
                }
            }
        }
    }
    json!({
        "git_repo": true,
        "clean": dirty_paths.is_empty(),
        "branch": if branch.is_empty() { Value::Null } else { json!(branch) },
        "head": if head.is_empty() { Value::Null } else { json!(head) },
        "dirty_paths": dirty_paths,
    })
}

fn enrich_pack_check_scope(pack: &mut Value) {
    let Some(checks) = pack.get_mut("checks").and_then(|c| c.as_array_mut()) else {
        return;
    };
    for chk in checks {
        if chk.get("scope_status").is_some() {
            continue;
        }
        if let Some(assessment) = chk.get("assessment").cloned() {
            let (scope_status, claim_counts) = scope_status_from_assessment(&assessment);
            chk["scope_status"] = json!(scope_status);
            if chk.get("claim_counts").is_none() {
                chk["claim_counts"] = claim_counts;
            }
        } else {
            chk["scope_status"] = json!("scope unclassified");
        }
    }
    // Surface latest check scope on the pack for Director inspect convenience.
    let (scope_status, claim_counts) = pack["checks"]
        .as_array()
        .and_then(|a| a.last())
        .map(|last| {
            (
                last.get("scope_status").cloned(),
                last.get("claim_counts").cloned(),
            )
        })
        .unwrap_or((None, None));
    if let Some(ss) = scope_status {
        pack["scope_status"] = ss;
    }
    if let Some(cc) = claim_counts {
        pack["claim_counts"] = cc;
    }
}

/// Pass 14: verify starting/returning commits and files_changed against git.
fn verify_return_git(root: &Path, body: &Value) -> SRes<Value> {
    let start = body["starting_commit"].as_str().unwrap_or("").trim();
    let end = body["returning_commit"].as_str().unwrap_or("").trim();
    if start.is_empty() || end.is_empty() {
        return Err(StoreErr::Refused(
            "Did return needs starting_commit and returning_commit (git-checked)".into(),
        ));
    }
    if !root.join(".git").exists() {
        return Err(StoreErr::Refused(
            "Did return git-check failed: book is not a git repository".into(),
        ));
    }
    let start_full = git_rev_parse(root, start)?;
    let end_full = git_rev_parse(root, end)?;
    let claimed: Vec<String> = body["files_changed"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(|s| s.replace('\\', "/")))
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let actual = git_diff_names(root, &start_full, &end_full)?;
    let mut claimed_sorted = claimed.clone();
    claimed_sorted.sort();
    let mut actual_sorted = actual.clone();
    actual_sorted.sort();
    if claimed_sorted != actual_sorted {
        return Err(StoreErr::Refused(format!(
            "files_changed does not match git diff {start}..{end}: claimed={claimed_sorted:?} git={actual_sorted:?}"
        )));
    }
    Ok(json!({
        "starting_commit": start_full,
        "returning_commit": end_full,
        "files_changed": actual_sorted,
        "ok": true,
    }))
}

fn git_rev_parse(root: &Path, rev: &str) -> SRes<String> {
    let out = Command::new("git")
        .args(["-C", &root.display().to_string(), "rev-parse", "--verify", &format!("{rev}^{{commit}}")])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| StoreErr::Other(format!("git rev-parse failed: {e}")))?;
    if !out.status.success() {
        return Err(StoreErr::Refused(format!(
            "git commit not found: {rev} ({})",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn git_rev_parse_tree(root: &Path, commit: &str) -> SRes<String> {
    let out = Command::new("git")
        .args([
            "-C",
            &root.display().to_string(),
            "rev-parse",
            "--verify",
            &format!("{commit}^{{tree}}"),
        ])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| StoreErr::Other(format!("git rev-parse tree failed: {e}")))?;
    if !out.status.success() {
        return Err(StoreErr::Refused(format!(
            "git tree not found for commit {commit} ({})",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn is_git_repo(root: &Path) -> bool {
    root.join(".git").exists()
}

/// W2: append one refusal receipt to `.ws/gate/refusals.jsonl` (append-only; WS-D6).
pub fn append_refusal_receipt(
    root: &Path,
    actor: &str,
    operation: &str,
    pack_id: Option<&str>,
    reason: &str,
) -> Result<(), String> {
    let gate = root.join(GATE_DIR);
    fs::create_dir_all(&gate).map_err(|e| e.to_string())?;
    let path = gate.join(REFUSALS);
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| e.to_string())?;
    let row = json!({
        "unix": now_unix(),
        "actor": actor,
        "operation": operation,
        "pack_id": pack_id.unwrap_or(""),
        "reason": reason,
    });
    let line = serde_json::to_string(&row).map_err(|e| e.to_string())?;
    writeln!(f, "{line}").map_err(|e| e.to_string())?;
    Ok(())
}

/// W2: resolve `--start` against Git when required.
/// - Git workspace + no `--non-git`: `--start` required and must `rev-parse`.
/// - Explicit `--start` always must resolve (even with `--non-git`).
/// - Non-git workspace with empty start: allowed (empty string).
fn resolve_pack_start(root: &Path, start: &str, non_git: bool, explicit: bool) -> SRes<String> {
    let start = start.trim();
    if !start.is_empty() {
        return git_rev_parse(root, start);
    }
    if explicit {
        // empty explicit should not happen; treat as missing
    }
    if is_git_repo(root) && !non_git {
        return Err(StoreErr::Refused(
            "missing --start <git-rev> (workspace is a Git repo); pass a resolvable revision or --non-git"
                .into(),
        ));
    }
    Ok(String::new())
}

fn assert_pack_start_ok(root: &Path, pack: &Value) -> SRes<()> {
    let non_git = pack["non_git"].as_bool() == Some(true);
    let start = pack["starting_revision"].as_str().unwrap_or("").trim();
    if !start.is_empty() {
        let _ = git_rev_parse(root, start)?;
        return Ok(());
    }
    if is_git_repo(root) && !non_git {
        return Err(StoreErr::Refused(
            "pack starting_revision is empty in a Git workspace; set --start at create or use --non-git"
                .into(),
        ));
    }
    Ok(())
}

fn git_diff_names(root: &Path, a: &str, b: &str) -> SRes<Vec<String>> {
    let root_s = root.display().to_string();
    let out = if a == b {
        Command::new("git")
            .args([
                "-C",
                &root_s,
                "diff-tree",
                "--no-commit-id",
                "--name-only",
                "-r",
                b,
            ])
            .stdin(Stdio::null())
            .output()
    } else {
        Command::new("git")
            .args(["-C", &root_s, "diff", "--name-only", a, b])
            .stdin(Stdio::null())
            .output()
    }
    .map_err(|e| StoreErr::Other(format!("git diff failed: {e}")))?;
    if !out.status.success() {
        return Err(StoreErr::Refused(format!(
            "git diff failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    let mut names: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.trim().replace('\\', "/"))
        .filter(|l| !l.is_empty())
        .collect();
    names.sort();
    names.dedup();
    Ok(names)
}

fn pack_scope_key(pack: &Value) -> String {
    let rev = pack["revision"].as_u64().unwrap_or(1);
    let hash = pack["pack_hash"].as_str().unwrap_or("0");
    let short = if hash.len() >= 8 { &hash[..8] } else { hash };
    format!("r{rev}-{short}")
}

fn file_sha256_hex(path: &Path) -> Option<String> {
    use sha2::{Digest, Sha256};
    let bytes = fs::read(path).ok()?;
    let mut h = Sha256::new();
    h.update(&bytes);
    Some(format!("{:x}", h.finalize()))
}

/// Pass 14 / 2.32 + W2: scoped evidence dir + SHA-256 digests (legacy flat fallback).
fn collect_return_evidence(root: &Path, worker: &str, pack: &Value) -> Value {
    let worker_root = root.join("workers").join(worker);
    let pack_id = pack["id"].as_str().unwrap_or("");
    let scope = pack_scope_key(pack);
    let scoped = worker_root
        .join("evidence")
        .join(pack_id)
        .join(&scope);
    let legacy = worker_root.join("evidence").join(pack_id);
    // Prefer scoped dir when present; otherwise legacy flat evidence/<id>/ (old books).
    let evidence_dir = if scoped.is_dir() {
        scoped
    } else {
        legacy
    };
    let mut files = Vec::new();
    let mut digests = Map::new();
    if evidence_dir.is_dir() {
        if let Ok(rd) = fs::read_dir(&evidence_dir) {
            for ent in rd.flatten() {
                let p = ent.path();
                if p.is_file() {
                    let rel = p
                        .strip_prefix(root)
                        .unwrap_or(&p)
                        .display()
                        .to_string()
                        .replace('\\', "/");
                    if let Some(sha) = file_sha256_hex(&p) {
                        digests.insert(rel.clone(), json!(sha));
                    }
                    files.push(rel);
                }
            }
        }
    }
    files.sort();
    let stdout = worker_root.join("process.stdout");
    let stderr = worker_root.join("process.stderr");
    let stdout_bytes = fs::metadata(&stdout).map(|m| m.len()).unwrap_or(0);
    let stderr_bytes = fs::metadata(&stderr).map(|m| m.len()).unwrap_or(0);
    json!({
        "evidence_dir": evidence_dir
            .strip_prefix(root)
            .unwrap_or(&evidence_dir)
            .display()
            .to_string()
            .replace('\\', "/"),
        "evidence_scope": scope,
        "evidence_files": files,
        "evidence_sha256": digests,
        "process_stdout": if stdout.is_file() {
            stdout.strip_prefix(root).unwrap_or(&stdout).display().to_string().replace('\\', "/")
        } else {
            String::new()
        },
        "process_stderr": if stderr.is_file() {
            stderr.strip_prefix(root).unwrap_or(&stderr).display().to_string().replace('\\', "/")
        } else {
            String::new()
        },
        "process_stdout_bytes": stdout_bytes,
        "process_stderr_bytes": stderr_bytes,
    })
}

fn parse_items(raw: &str) -> SRes<Vec<Value>> {
    let mut out = vec![];
    for part in raw.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (id, desc) = match part.split_once(':') {
            Some((i, d)) => (i.trim(), d.trim()),
            None => (part, ""),
        };
        if !id.starts_with('w') {
            return Err(StoreErr::Invalid(format!(
                "item id must look like w01 (got {id})"
            )));
        }
        out.push(json!({ "id": id, "description": desc }));
    }
    if out.is_empty() {
        return Err(StoreErr::Invalid("packs create needs at least one --items entry".into()));
    }
    Ok(out)
}

fn hash_pack(pack: &Value) -> String {
    // M07: pin the exact pack version — include Codex §5 identity fields.
    let slice = json!({
        "id": pack["id"],
        "revision": pack["revision"],
        "issuer": pack["issuer"],
        "builder": pack["builder"],
        "checker": pack["checker"],
        "objective": pack["objective"],
        "reason": pack["reason"],
        "items": pack["items"],
        "predecessor": pack["predecessor"],
        "acceptance": pack["acceptance"],
        "core_designs": pack["core_designs"],
        "starting_revision": pack["starting_revision"],
        "branch": pack["branch"],
        "file_permissions": pack["file_permissions"],
        "return_route": pack["return_route"],
    });
    hash_json(&slice)
}

fn hash_json(v: &Value) -> String {
    use sha2::{Digest, Sha256};
    let bytes = serde_json::to_vec(v).unwrap_or_default();
    let mut h = Sha256::new();
    h.update(&bytes);
    format!("{:x}", h.finalize())
}

fn hash_file_rel(root: &Path, rel: &str) -> String {
    use sha2::{Digest, Sha256};
    let p = root.join(rel);
    if !p.is_file() {
        return "missing".into();
    }
    let bytes = fs::read(&p).unwrap_or_default();
    let mut h = Sha256::new();
    h.update(&bytes);
    format!("{:x}", h.finalize())
}

fn snapshot_protected_baseline(root: &Path, project: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    let Some(arr) = project["protected_paths"].as_array() else {
        return out;
    };
    for p in arr {
        let Some(rel) = p.as_str() else { continue };
        if rel.is_empty() {
            continue;
        }
        out.insert(rel.to_string(), json!(hash_file_rel(root, rel)));
    }
    out
}

/// Compare current protected-path hashes to the pack's assign baseline.
/// Returns (all changes, paths changed without grant coverage).
fn diff_protected_baseline(
    root: &Path,
    pack: &Value,
    grants: &str,
) -> (Vec<Value>, Vec<String>) {
    let mut changes = Vec::new();
    let mut ungranted = Vec::new();
    let Some(baseline) = pack["protected_baseline"].as_object() else {
        return (changes, ungranted);
    };
    for (path, old_v) in baseline {
        let old = old_v.as_str().unwrap_or("missing");
        let new = hash_file_rel(root, path);
        if new == old {
            continue;
        }
        changes.push(json!({
            "path": path,
            "from": old,
            "to": new,
        }));
        if !grant_covers(grants, path) {
            ungranted.push(path.clone());
        }
    }
    (changes, ungranted)
}

fn grant_covers(file_permissions: &str, path: &str) -> bool {
    for entry in file_permissions
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
    {
        let entry = entry.trim_end_matches('/');
        if path == entry || path.starts_with(&format!("{entry}/")) {
            return true;
        }
    }
    false
}


fn validate_worker_id(id: &str) -> SRes<()> {
    if id.is_empty()
        || id.contains('/')
        || id.contains('\\')
        || id.contains("..")
        || id.contains('\0')
        || id == "."
        || id == ".."
    {
        return Err(StoreErr::Refused(format!(
            "worker id '{id}' is not allowed under workers/ (path escape refused)"
        )));
    }
    Ok(())
}

fn worker_cwd(root: &Path, id: &str, w: &Value) -> PathBuf {
    if let Some(cwd) = w["cwd"].as_str() {
        if !cwd.is_empty() {
            let p = if Path::new(cwd).is_absolute() {
                PathBuf::from(cwd)
            } else {
                root.join(cwd)
            };
            if p.is_dir() {
                return p;
            }
        }
    }
    worker_tree_root(root, id)
}

fn strip_verbatim_path_str(raw: &str) -> String {
    let t = raw.trim();
    if let Some(r) = t.strip_prefix(r"\\?\") {
        return r.to_string();
    }
    if let Some(r) = t.strip_prefix("//?/") {
        return r.to_string();
    }
    t.to_string()
}

#[cfg(windows)]
fn canonical_worker_path(p: &Path) -> PathBuf {
    let c = p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    PathBuf::from(strip_verbatim_path_str(&c.display().to_string()))
}

#[cfg(not(windows))]
fn process_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    // Zombies still accept kill -0 but are not running — treat as dead so a
    // forgotten Child handle cannot block stop/Paused forever.
    if let Ok(stat) = fs::read_to_string(format!("/proc/{pid}/stat")) {
        if let Some(after) = stat.find(") ").map(|i| &stat[i + 2..]) {
            if after.starts_with('Z') {
                return false;
            }
        }
    }
    // POSIX probe: kill -0. Linux/sh target (t1006u).
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(windows)]
fn process_alive(pid: u32) -> bool {
    use std::ffi::c_void;
    if pid == 0 {
        return false;
    }
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const STILL_ACTIVE: u32 = 259;
    unsafe extern "system" {
        fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: i32, dwProcessId: u32) -> *mut c_void;
        fn GetExitCodeProcess(hProcess: *mut c_void, lpExitCode: *mut u32) -> i32;
        fn CloseHandle(hObject: *mut c_void) -> i32;
    }
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return false;
        }
        let mut code: u32 = 0;
        let ok = GetExitCodeProcess(h, &mut code);
        let _ = CloseHandle(h);
        ok != 0 && code == STILL_ACTIVE
    }
}

struct SpawnOpts<'a> {
    mode: &'a str,
    pack_id: &'a str,
    pack_file: Option<&'a str>,
    prompt_file: Option<&'a str>,
    session_file: Option<&'a str>,
    append_logs: bool,
}

#[cfg(windows)]
fn windows_disable_stdio_inherit() {
    use std::ffi::c_void;
    const HANDLE_FLAG_INHERIT: u32 = 1;
    const STD_INPUT_HANDLE: u32 = 0xFFFFFFF6;
    const STD_OUTPUT_HANDLE: u32 = 0xFFFFFFF5;
    const STD_ERROR_HANDLE: u32 = 0xFFFFFFF4;
    const INVALID_HANDLE: *mut c_void = -1isize as *mut c_void;
    unsafe extern "system" {
        fn GetStdHandle(nStdHandle: u32) -> *mut c_void;
        fn SetHandleInformation(hObject: *mut c_void, dwMask: u32, dwFlags: u32) -> i32;
    }
    unsafe {
        for h in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
            let handle = GetStdHandle(h);
            if !handle.is_null() && handle != INVALID_HANDLE {
                let _ = SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0);
            }
        }
    }
}

#[cfg(windows)]
fn env_path_string(p: &Path) -> String {
    strip_verbatim_path_str(&p.display().to_string())
}

/// Path strings embedded in generated `.ws-run.cmd` for `cmd.exe` (backslashes only).
#[cfg(windows)]
fn windows_cmd_script_path(raw: &str) -> String {
    strip_verbatim_path_str(raw).replace('/', "\\")
}

#[cfg(windows)]
fn windows_worker_command(
    abs_cwd: &Path,
    exe: &str,
    pack_id: &str,
    exit_path: &Path,
) -> SRes<Command> {
    let exit_s = windows_cmd_script_path(&env_path_string(exit_path));
    let exe_s = windows_cmd_script_path(exe);
    let ext = Path::new(exe)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let pack_arg = if pack_id.is_empty() {
        String::new()
    } else {
        format!(" \"{pack_id}\"")
    };
    let trailer = format!(
        "set \"WS_EC=%ERRORLEVEL%\"\r\n\
>\"{exit_s}\" echo %WS_EC%\r\n\
exit /b %WS_EC%\r\n"
    );
    if ext.as_str() == "sh" {
        let inner = format!(
            "\"{exe_s}\"{pack_arg}; ec=$?; echo $ec>\"{exit_s}\"; exit $ec"
        );
        let mut c = Command::new("sh");
        c.args(["-c", &inner]);
        return Ok(c);
    }
    let body = match ext.as_str() {
        "cmd" | "bat" => format!(
            "@echo off\r\n\
call \"{exe_s}\"{pack_arg}\r\n\
{trailer}"
        ),
        "ps1" => format!(
            "@echo off\r\n\
powershell -NoProfile -ExecutionPolicy Bypass -File \"{exe_s}\"{pack_arg}\r\n\
{trailer}"
        ),
        _ => format!(
            "@echo off\r\n\
\"{exe_s}\"{pack_arg}\r\n\
{trailer}"
        ),
    };
    let wrapper_path = abs_cwd.join(".ws-run.cmd");
    fs::write(&wrapper_path, body).map_err(|e| StoreErr::Other(e.to_string()))?;
    let wrapper_arg = env_path_string(&wrapper_path);
    let mut c = Command::new("cmd");
    c.args(["/D", "/Q", "/C"]).arg(wrapper_arg);
    Ok(c)
}

fn spawn_worker_process(
    exe: &str,
    cwd: &Path,
    id: &str,
    root: &Path,
    opts: SpawnOpts<'_>,
) -> SRes<u32> {
    fs::create_dir_all(cwd).map_err(|e| StoreErr::Other(e.to_string()))?;
    // Pass 11: WS_WORKER_ROOT must be absolute — process cwd is already the worker folder.
    #[cfg(windows)]
    let abs_cwd = canonical_worker_path(cwd);
    #[cfg(windows)]
    let abs_root = canonical_worker_path(root);
    #[cfg(not(windows))]
    let abs_cwd = cwd
        .canonicalize()
        .unwrap_or_else(|_| cwd.to_path_buf());
    #[cfg(not(windows))]
    let abs_root = root
        .canonicalize()
        .unwrap_or_else(|_| root.to_path_buf());
    let stdout_path = abs_cwd.join("process.stdout");
    let stderr_path = abs_cwd.join("process.stderr");
    let stdout = if opts.append_logs {
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&stdout_path)
            .map_err(|e| StoreErr::Other(e.to_string()))?
    } else {
        fs::File::create(&stdout_path).map_err(|e| StoreErr::Other(e.to_string()))?
    };
    let stderr = if opts.append_logs {
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&stderr_path)
            .map_err(|e| StoreErr::Other(e.to_string()))?
    } else {
        fs::File::create(&stderr_path).map_err(|e| StoreErr::Other(e.to_string()))?
    };

    // Wrap so the child's exit code is recorded under the worker tree (Pass 11 worker.exit).
    let exit_path = abs_cwd.join(".ws-exit-code");
    let _ = fs::remove_file(&exit_path);

    #[cfg(not(windows))]
    let mut cmd = {
        let wrap = format!(
            "\"$0\" \"$@\"; ec=$?; echo \"$ec\" > \"{exit}\"; exit \"$ec\"",
            exit = exit_path.display()
        );
        // Linux/sh: always run through `sh` so scripts need no +x bit quirks.
        // Pass C: new process group so stop can signal the whole tree (wrapper + real worker).
        let mut c = Command::new("sh");
        c.arg("-c").arg(&wrap).arg(exe);
        if !opts.pack_id.is_empty() {
            c.arg(opts.pack_id);
        }
        {
            use std::os::unix::process::CommandExt;
            unsafe {
                c.pre_exec(|| {
                    // setpgid(0,0) → child's pgid = its pid (new group leader).
                    if setpgid_raw(0, 0) != 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
        }
        c
    };

    #[cfg(windows)]
    {
        windows_disable_stdio_inherit();
    }

    #[cfg(windows)]
    let mut cmd = windows_worker_command(&abs_cwd, exe, opts.pack_id, &exit_path)?;

    // Pass 19 / 10.18: scrub parent env so credentials/tokens do not leak into workers.
    let path = std::env::var("PATH").unwrap_or_else(|_| {
        #[cfg(windows)]
        {
            String::new()
        }
        #[cfg(not(windows))]
        {
            "/usr/bin:/bin".into()
        }
    });
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_default();
    let lang = std::env::var("LANG").unwrap_or_else(|_| "C".into());
    let lc_all = std::env::var("LC_ALL").unwrap_or_default();
    let tz = std::env::var("TZ").unwrap_or_default();

    #[cfg(windows)]
    let (cwd_str, root_str) = (env_path_string(&abs_cwd), env_path_string(&abs_root));
    #[cfg(not(windows))]
    let (cwd_str, root_str) = (
        abs_cwd.display().to_string(),
        abs_root.display().to_string(),
    );

    cmd.current_dir(&abs_cwd)
        .env_clear()
        .env("PATH", path)
        .env("HOME", home)
        .env("LANG", lang)
        .env("WORKSTATION_ROOT", &root_str)
        .env("WS_WORKER_ID", id)
        .env("WS_WORKER_ROOT", &cwd_str)
        .env("WS_MODE", opts.mode)
        .env("WS_PACK_ID", opts.pack_id)
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr));

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        cmd.creation_flags(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP);
    }

    if !lc_all.is_empty() {
        cmd.env("LC_ALL", lc_all);
    }
    if !tz.is_empty() {
        cmd.env("TZ", tz);
    }
    if let Some(p) = opts.pack_file {
        #[cfg(windows)]
        cmd.env("WS_PACK_FILE", strip_verbatim_path_str(p));
        #[cfg(not(windows))]
        cmd.env("WS_PACK_FILE", p);
    }
    if let Some(p) = opts.prompt_file {
        #[cfg(windows)]
        cmd.env("WS_PROMPT_FILE", strip_verbatim_path_str(p));
        #[cfg(not(windows))]
        cmd.env("WS_PROMPT_FILE", p);
    }
    if let Some(p) = opts.session_file {
        #[cfg(windows)]
        cmd.env("WS_SESSION_FILE", strip_verbatim_path_str(p));
        #[cfg(not(windows))]
        cmd.env("WS_SESSION_FILE", p);
    }

    let child = cmd.spawn().map_err(|e| {
        StoreErr::Other(format!(
            "failed to launch worker {id} executable '{exe}': {e}"
        ))
    })?;
    let pid = child.id();
    // Pass C gaps: durable ownership record so a reused pid cannot be mistaken for ours.
    write_worker_ownership(&abs_cwd, id, pid);
    std::mem::forget(child);
    Ok(pid)
}

struct HandoffPaths {
    prompt_file: String,
    prompt_rel: String,
    pack_file: Option<String>,
    pack_rel: Option<String>,
}

struct SessionInfo {
    session_id: String,
    path: String,
    rel: String,
    resume_count: u64,
}

struct InboxPath {
    path: String,
    rel: String,
}

fn resolve_launch_pack(w: &Value, pack_override: Option<&str>) -> SRes<String> {
    if let Some(p) = pack_override {
        let p = p.trim();
        if p.is_empty() {
            return Err(StoreErr::Invalid("workers launch --pack must be non-empty".into()));
        }
        return Ok(p.to_string());
    }
    Ok(w["assigned_pack"].as_str().unwrap_or("").to_string())
}

/// Pass 13: write PROMPT.md (and ensure PACK.json path) so launch/resume hand the assignment in.
fn prepare_worker_handoff(
    root: &Path,
    worker_id: &str,
    pack_id: &str,
    pack: Option<&Value>,
) -> SRes<HandoffPaths> {
    let base = worker_tree_root(root, worker_id);
    fs::create_dir_all(&base).map_err(|e| StoreErr::Other(e.to_string()))?;
    let prompt_path = base.join("PROMPT.md");
    let (objective, reason, revision, hash) = if let Some(p) = pack {
        (
            p["objective"].as_str().unwrap_or("").to_string(),
            p["reason"].as_str().unwrap_or("").to_string(),
            p["revision"].clone(),
            p["pack_hash"].as_str().unwrap_or("").to_string(),
        )
    } else if !pack_id.is_empty() {
        (
            format!("(pack {pack_id} not in gate views yet)"),
            String::new(),
            json!(null),
            String::new(),
        )
    } else {
        (
            "(no pack assigned — register/issue/pull a pack, or pass --pack)".into(),
            String::new(),
            json!(null),
            String::new(),
        )
    };
    let body = format!(
        "# Worker prompt\n\n\
Worker: {worker_id}\n\
Pack: {pack_id}\n\
Revision: {revision}\n\
Pack hash: {hash}\n\n\
## Objective\n\n{objective}\n\n\
## Reason\n\n{reason}\n\n\
Read `assignment/{pack_id}/PACK.json` when present. File returns under `return/`.\n\
Check `inbox/` for supersede notices and answer wakes (Pass 13).\n"
    );
    fs::write(&prompt_path, body).map_err(|e| StoreErr::Other(e.to_string()))?;

    let mut pack_file = None;
    let mut pack_rel = None;
    if !pack_id.is_empty() {
        let assign = base.join("assignment").join(pack_id);
        let pack_json = assign.join("PACK.json");
        if let Some(p) = pack {
            fs::create_dir_all(&assign).map_err(|e| StoreErr::Other(e.to_string()))?;
            if !pack_json.is_file() {
                write_json(&pack_json, p).map_err(StoreErr::Other)?;
            }
        }
        if pack_json.is_file() {
            let abs = pack_json
                .canonicalize()
                .unwrap_or_else(|_| pack_json.clone());
            pack_rel = Some(
                pack_json
                    .strip_prefix(root)
                    .unwrap_or(&pack_json)
                    .display()
                    .to_string(),
            );
            pack_file = Some(abs.display().to_string());
        }
    }
    let prompt_abs = prompt_path
        .canonicalize()
        .unwrap_or_else(|_| prompt_path.clone());
    let prompt_rel = prompt_path
        .strip_prefix(root)
        .unwrap_or(&prompt_path)
        .display()
        .to_string();
    Ok(HandoffPaths {
        prompt_file: prompt_abs.display().to_string(),
        prompt_rel,
        pack_file,
        pack_rel,
    })
}

fn write_worker_session(
    root: &Path,
    worker_id: &str,
    pack_id: &str,
    mode: &str,
    resume: bool,
) -> SRes<SessionInfo> {
    let base = worker_tree_root(root, worker_id);
    fs::create_dir_all(&base).map_err(|e| StoreErr::Other(e.to_string()))?;
    let path = base.join("session.json");
    let mut session = if path.is_file() {
        serde_json::from_str(&fs::read_to_string(&path).unwrap_or_default()).unwrap_or(json!({}))
    } else {
        json!({})
    };
    let session_id = if resume {
        session["session_id"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("sess-{}-{}", worker_id, now_unix()))
    } else {
        format!("sess-{}-{}", worker_id, now_unix())
    };
    let resume_count = if resume {
        session["resume_count"].as_u64().unwrap_or(0) + 1
    } else {
        0
    };
    session["session_id"] = json!(session_id);
    session["worker_id"] = json!(worker_id);
    session["pack_id"] = json!(pack_id);
    session["mode"] = json!(mode);
    session["resume_count"] = json!(resume_count);
    session["updated_unix"] = json!(now_unix());
    write_json(&path, &session).map_err(StoreErr::Other)?;
    let abs = path.canonicalize().unwrap_or_else(|_| path.clone());
    let rel = path
        .strip_prefix(root)
        .unwrap_or(&path)
        .display()
        .to_string();
    Ok(SessionInfo {
        session_id: session["session_id"].as_str().unwrap_or("").to_string(),
        path: abs.display().to_string(),
        rel,
        resume_count,
    })
}

fn write_worker_inbox(
    root: &Path,
    worker_id: &str,
    filename: &str,
    body: &Value,
) -> SRes<InboxPath> {
    validate_worker_id(worker_id)?;
    let dir = worker_tree_root(root, worker_id).join("inbox");
    fs::create_dir_all(&dir).map_err(|e| StoreErr::Other(e.to_string()))?;
    let path = dir.join(filename);
    write_json(&path, body).map_err(StoreErr::Other)?;
    let abs = path.canonicalize().unwrap_or_else(|_| path.clone());
    let rel = path
        .strip_prefix(root)
        .unwrap_or(&path)
        .display()
        .to_string();
    Ok(InboxPath {
        path: abs.display().to_string(),
        rel,
    })
}

fn read_worker_exit_code(cwd: &Path) -> i32 {
    let path = cwd.join(".ws-exit-code");
    fs::read_to_string(&path)
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(-1)
}

#[cfg(unix)]
fn setpgid_raw(pid: i32, pgid: i32) -> i32 {
    unsafe extern "C" {
        fn setpgid(pid: i32, pgid: i32) -> i32;
    }
    unsafe { setpgid(pid, pgid) }
}

#[cfg(unix)]
fn kill_raw(pid: i32, sig: i32) -> i32 {
    unsafe extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }
    unsafe { kill(pid, sig) }
}

fn ownership_path(worker_cwd: &Path) -> PathBuf {
    worker_cwd.join(".ws-ownership.json")
}

fn write_worker_ownership(worker_cwd: &Path, worker_id: &str, pid: u32) {
    let create_unix = {
        #[cfg(windows)]
        {
            windows_process_create_unix(pid).unwrap_or_else(now_unix)
        }
        #[cfg(not(windows))]
        {
            now_unix()
        }
    };
    let body = json!({
        "pid": pid,
        "worker_id": worker_id,
        "create_unix": create_unix,
    });
    let _ = fs::write(
        ownership_path(worker_cwd),
        serde_json::to_vec_pretty(&body).unwrap_or_default(),
    );
}

fn read_worker_ownership(worker_cwd: &Path) -> Option<Value> {
    let raw = fs::read_to_string(ownership_path(worker_cwd)).ok()?;
    serde_json::from_str(&raw).ok()
}

/// Pass C: confirm a live pid still belongs to this worker (not a reused pid).
/// Fail closed: if we cannot prove ownership, return false.
#[cfg(not(windows))]
fn process_is_our_worker(
    pid: u32,
    worker_id: &str,
    worker_root: &Path,
    _launched_unix: Option<u64>,
) -> bool {
    if pid == 0 || !process_alive(pid) {
        return false;
    }
    // Ownership file: pid match is necessary but not sufficient (reuse).
    if let Some(own) = read_worker_ownership(worker_root) {
        if own["pid"].as_u64().unwrap_or(0) as u32 != pid {
            return false;
        }
        if own["worker_id"].as_str() != Some(worker_id) {
            return false;
        }
    }
    // Positive proof: environ carries our WS_WORKER_* markers.
    linux_environ_is_our_worker(pid, worker_id, worker_root)
}

#[cfg(not(windows))]
fn linux_environ_is_our_worker(pid: u32, worker_id: &str, worker_root: &Path) -> bool {
    let env = match fs::read(format!("/proc/{pid}/environ")) {
        Ok(b) => b,
        Err(_) => return false,
    };
    let want_id = format!("WS_WORKER_ID={worker_id}");
    let abs_root = worker_root
        .canonicalize()
        .unwrap_or_else(|_| worker_root.to_path_buf());
    let mut has_id = false;
    let mut has_root = false;
    for ent in env.split(|b| *b == 0) {
        if ent == want_id.as_bytes() {
            has_id = true;
        }
        if let Some(val) = ent.strip_prefix(b"WS_WORKER_ROOT=") {
            let val_s = std::str::from_utf8(val).unwrap_or("");
            let val_path = Path::new(val_s);
            if val_path == worker_root
                || val_path.canonicalize().ok().as_ref() == Some(&abs_root)
            {
                has_root = true;
            }
        }
    }
    has_id && has_root
}

#[cfg(windows)]
fn process_is_our_worker(
    pid: u32,
    worker_id: &str,
    worker_root: &Path,
    _launched_unix: Option<u64>,
) -> bool {
    if pid == 0 || !process_alive(pid) {
        return false;
    }
    // Fail closed without an ownership record written at spawn.
    let Some(own) = read_worker_ownership(worker_root) else {
        return false;
    };
    if own["worker_id"].as_str() != Some(worker_id) {
        return false;
    }
    if own["pid"].as_u64().unwrap_or(0) as u32 != pid {
        return false;
    }
    let Some(created) = windows_process_create_unix(pid) else {
        return false;
    };
    let recorded = own["create_unix"].as_u64().unwrap_or(0);
    // Tight window: reused pids get a new create time.
    if recorded == 0 || created.abs_diff(recorded) > 2 {
        return false;
    }
    true
}

#[cfg(windows)]
fn windows_process_create_unix(pid: u32) -> Option<u64> {
    use std::ffi::c_void;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    unsafe extern "system" {
        fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: i32, dwProcessId: u32) -> *mut c_void;
        fn CloseHandle(hObject: *mut c_void) -> i32;
        fn GetProcessTimes(
            hProcess: *mut c_void,
            lpCreationTime: *mut u64,
            lpExitTime: *mut u64,
            lpKernelTime: *mut u64,
            lpUserTime: *mut u64,
        ) -> i32;
    }
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut create = 0u64;
        let mut exit = 0u64;
        let mut kernel = 0u64;
        let mut user = 0u64;
        let ok = GetProcessTimes(h, &mut create, &mut exit, &mut kernel, &mut user);
        CloseHandle(h);
        if ok == 0 || create == 0 {
            return None;
        }
        // FILETIME is 100ns since 1601-01-01. Convert to Unix seconds.
        let unix = create.saturating_sub(116_444_736_000_000_000) / 10_000_000;
        Some(unix)
    }
}

/// True if any process still has process-group id == `pgid` (Linux /proc).
#[cfg(not(windows))]
fn process_group_live(pgid: u32) -> bool {
    if pgid == 0 {
        return false;
    }
    let Ok(rd) = fs::read_dir("/proc") else {
        return process_alive(pgid);
    };
    for e in rd.flatten() {
        let name = e.file_name();
        let Some(s) = name.to_str() else { continue };
        if !s.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let Ok(cand) = s.parse::<u32>() else { continue };
        // /proc/pid/stat: pgid is field 5 after the comm in parens.
        let Ok(stat) = fs::read_to_string(format!("/proc/{cand}/stat")) else {
            continue;
        };
        let Some(after) = stat.find(") ").map(|i| &stat[i + 2..]) else {
            continue;
        };
        // fields: state ppid pgrp ...
        let mut parts = after.split_whitespace();
        let _state = parts.next();
        let _ppid = parts.next();
        if parts.next().and_then(|x| x.parse::<u32>().ok()) == Some(pgid) {
            return true;
        }
    }
    false
}

/// Direct children of `pid` (Linux /proc ppid walk).
#[cfg(not(windows))]
fn child_pids(pid: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir("/proc") else {
        return out;
    };
    for e in rd.flatten() {
        let name = e.file_name();
        let Some(s) = name.to_str() else { continue };
        let Ok(cand) = s.parse::<u32>() else { continue };
        let Ok(stat) = fs::read_to_string(format!("/proc/{cand}/stat")) else {
            continue;
        };
        let Some(after) = stat.find(") ").map(|i| &stat[i + 2..]) else {
            continue;
        };
        let mut parts = after.split_whitespace();
        let _state = parts.next();
        if parts.next().and_then(|x| x.parse::<u32>().ok()) == Some(pid) {
            out.push(cand);
        }
    }
    out
}

/// All live pids that still carry this worker's environ markers (orphans after wrapper death).
#[cfg(not(windows))]
fn live_our_worker_pids(worker_id: &str, worker_root: &Path) -> Vec<u32> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir("/proc") else {
        return out;
    };
    for e in rd.flatten() {
        let name = e.file_name();
        let Some(s) = name.to_str() else { continue };
        let Ok(cand) = s.parse::<u32>() else { continue };
        if !process_alive(cand) {
            continue;
        }
        if linux_environ_is_our_worker(cand, worker_id, worker_root) {
            out.push(cand);
        }
    }
    out
}

#[cfg(windows)]
fn live_our_worker_pids(worker_id: &str, worker_root: &Path) -> Vec<u32> {
    // Windows: ownership file + create-time is the proof; if that pid is live and ours, return it.
    let Some(own) = read_worker_ownership(worker_root) else {
        return Vec::new();
    };
    let pid = own["pid"].as_u64().unwrap_or(0) as u32;
    if process_is_our_worker(pid, worker_id, worker_root, None) {
        vec![pid]
    } else {
        Vec::new()
    }
}

#[cfg(not(windows))]
fn stop_worker_process(pid: u32) -> SRes<()> {
    if pid == 0 {
        return Ok(());
    }
    // Pass C: signal the whole process group (negative pgid) when the wrapper is
    // group leader (setpgid at spawn). Also always kill the pid itself and
    // re-scan children each round — older launches without setpgid must still
    // stop. Reparented orphans (ppid→1 after wrapper death) are swept by
    // stop_all_our_worker_processes via environ markers.
    const SIGTERM: i32 = 15;
    const SIGKILL: i32 = 9;
    let kill_tree = |sig: i32| {
        let pg = -(pid as i32);
        let _ = kill_raw(pg, sig);
        let _ = kill_raw(pid as i32, sig);
        for c in child_pids(pid) {
            let _ = kill_raw(-(c as i32), sig);
            let _ = kill_raw(c as i32, sig);
            for g in child_pids(c) {
                let _ = kill_raw(g as i32, sig);
            }
        }
    };
    kill_tree(SIGTERM);
    for _ in 0..10 {
        kill_tree(SIGTERM);
        if !process_alive(pid) && !process_group_live(pid) {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    for _ in 0..20 {
        kill_tree(SIGKILL);
        if !process_alive(pid) && !process_group_live(pid) {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    if process_alive(pid) || process_group_live(pid) {
        return Err(StoreErr::Other(format!(
            "failed to stop process tree pid {pid}"
        )));
    }
    Ok(())
}

#[cfg(windows)]
fn stop_worker_process(pid: u32) -> SRes<()> {
    if pid == 0 {
        return Ok(());
    }
    if !process_alive(pid) {
        return Ok(());
    }
    let _ = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    for _ in 0..40 {
        if !process_alive(pid) {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    if process_alive(pid) {
        return Err(StoreErr::Other(format!(
            "failed to stop process pid {pid}"
        )));
    }
    Ok(())
}

/// Stop every live process that still belongs to this worker (saved pid + orphans).
fn stop_all_our_worker_processes(
    saved_pid: u32,
    worker_id: &str,
    worker_root: &Path,
) -> SRes<()> {
    // Loop: killing a shell can leave a just-spawned sleep grandchild; re-scan.
    for _ in 0..40 {
        if saved_pid > 0 && process_alive(saved_pid) {
            let _ = stop_worker_process(saved_pid);
        }
        let orphans = live_our_worker_pids(worker_id, worker_root);
        for opid in &orphans {
            if *opid != saved_pid {
                let _ = stop_worker_process(*opid);
            }
        }
        let still = live_our_worker_pids(worker_id, worker_root);
        if still.is_empty() && !(saved_pid > 0 && process_alive(saved_pid)) {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let still = live_our_worker_pids(worker_id, worker_root);
    Err(StoreErr::Other(format!(
        "worker {worker_id} still has live process(es) after stop: saved={saved_pid} orphans={still:?}"
    )))
}

fn worker_tree_root(root: &Path, id: &str) -> PathBuf {
    root.join("workers").join(id)
}

fn ensure_worker_layout(root: &Path, id: &str) -> SRes<Value> {
    validate_worker_id(id)?;
    let base = worker_tree_root(root, id);
    fs::create_dir_all(&base).map_err(|e| StoreErr::Other(e.to_string()))?;
    for d in WORKER_LAYOUT_DIRS {
        fs::create_dir_all(base.join(d)).map_err(|e| StoreErr::Other(e.to_string()))?;
    }
    let start = base.join("START.md");
    if !start.is_file() {
        fs::write(&start, worker_start_md(id)).map_err(|e| StoreErr::Other(e.to_string()))?;
    }
    let rel = base
        .strip_prefix(root)
        .unwrap_or(&base)
        .display()
        .to_string();
    Ok(json!({
        "worker_id": id,
        "root": rel,
        "dirs": WORKER_LAYOUT_DIRS,
        "start": format!("{rel}/START.md"),
        "software_enforced": [
            "worker id cannot contain path separators or ..",
            "return --file must be under workers/<id>/",
            "cross-worker: unattributed path changes under a peer tree refuse return (exit 3); peer pull/return/open packs allow only pack-scoped assignment/return/evidence dirs; files_changed under workers/<other>/ refused",
            "file-permissions (when set) is may-touch for Did files_changed",
            "roles: builder/checker capabilities required for pull/return/check; Prime creates/issues/accepts",
            "protected paths: hashed at assign; ungranted change refuses return (exit 3) and is logged; granted change logs protected-change",
            "workers cleanup archives under .ws/gate/archive/<id>/<ts>/ (never deletes)",
            "gate log (.ws/gate/events.jsonl) is official; worker tree is not a second SoT",
            "ASSUME-GATE-WORKTREE-1: no git worktree add (protects sparse primary checkout)",
        ],
        "instruction_only": [
            "keep experiments in build/ and tests/; do not merge into integrated engineering without Prime",
        ],
        "assume": "ASSUME-GATE-WORKTREE-1: directory isolation under workers/, not git worktree add",
    }))
}

fn worker_start_md(id: &str) -> String {
    format!(
        "# Worker {id}\n\n\
Codex §4 workspace. This folder is your isolated place to experiment, build, test and document.\n\n\
## Layout\n\n\
- `assignment/` — pulled packs (PACK + empty RETURN forms)\n\
- `build/` — experimental code (not integrated engineering)\n\
- `tests/` — worker-local checks\n\
- `evidence/` — per-pack evidence sandboxes\n\
- `return/` — return provenance copies\n\n\
## software-enforced (Workstation refuses)\n\n\
- Your worker id cannot escape `workers/` (no `/`, `\\`, or `..`).\n\
- `returns submit --file` must point inside `workers/{id}/`.\n\
- Cross-worker isolation: a live write into another worker's folder refuses the return (exit 3).\n\
  The pull fence stores peer path hashes in `.ws/gate/events.jsonl`. Peer `pack.pull`/`return.submit`\n\
  allow only that peer's pack-scoped assignment/return/evidence dirs — not whole evidence roots, build/, or yours writing into them.\n\
  (Landlock process sandbox is not required for Stage 0.5; return-time path attribution is software-enforced.)\n\
  `files_changed` paths under `workers/<other>/` are refused.\n\
- Pack `file-permissions` (when set) is may-touch: Did `files_changed` outside the grant refuses (exit 3).\n\
- Roles: pull/return need builder capability; check submit needs checker capability; Prime creates/issues/accepts.\n\
- Project protected paths (world rules, acceptance fixtures) are hashed when a pack is assigned.\n\
  On return, any change is never silent: without grant coverage the return is refused (exit 3) and logged;\n\
  with grant coverage the return is accepted and a protected-change event names files and hashes.\n\
- `workers cleanup` moves this tree to `.ws/gate/archive/{id}/<timestamp>/` and logs it — never deletes.\n\
  Failed experiments remain recoverable in the archive; accepted work stays in the gate log.\n\
- Official state is `.ws/gate/events.jsonl`. Returns record pack id, worker, predecessor/event seq, and content hash.\n\
- ASSUME-GATE-WORKTREE-1: Stage 0.5 does not create git worktrees (avoids expanding a sparse primary checkout).\n\n\
## instruction (you must follow; not machine-enforced here)\n\n\
- Keep experiments under `build/` / `tests/` / `evidence/`; do not merge into integrated engineering without Prime.\n"
    )
}

fn require_path_under_worker(root: &Path, worker_id: &str, path: &Path) -> SRes<()> {
    validate_worker_id(worker_id)?;
    let base = worker_tree_root(root, worker_id)
        .canonicalize()
        .map_err(|e| StoreErr::Refused(format!("worker layout missing for {worker_id}: {e}")))?;
    let cand = if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    };
    let cand = cand.canonicalize().map_err(|e| {
        StoreErr::Refused(format!(
            "return file path not usable under worker layout: {e}"
        ))
    })?;
    if !cand.starts_with(&base) {
        return Err(StoreErr::Refused(format!(
            "return --file must be under workers/{worker_id}/ (path outside worker layout refused)"
        )));
    }
    Ok(())
}

/// Pass 16 + Pass 20b: snapshot peer worker trees at pull as path→content hashes
/// (stored in the gate log on pack.pull — WS-D6). Legacy string fingerprints still verify.
fn snapshot_peer_worker_trees(root: &Path, self_id: &str) -> Value {
    let mut map = Map::new();
    let workers_root = root.join("workers");
    let Ok(rd) = fs::read_dir(&workers_root) else {
        return Value::Object(map);
    };
    for ent in rd.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        if name == self_id || !ent.path().is_dir() {
            continue;
        }
        let paths = path_hash_tree(root, &ent.path());
        map.insert(
            name,
            json!({
                "kind": "path_hash_v1",
                "paths": paths,
                "fp": fingerprint_tree(&ent.path()),
            }),
        );
    }
    Value::Object(map)
}

fn fingerprint_tree(dir: &Path) -> String {
    let mut count = 0u64;
    let mut max_m = 0u64;
    fn walk(p: &Path, count: &mut u64, max_m: &mut u64) {
        let Ok(rd) = fs::read_dir(p) else {
            return;
        };
        for ent in rd.flatten() {
            let path = ent.path();
            if path.is_dir() {
                walk(&path, count, max_m);
            } else if path.is_file() {
                *count += 1;
                if let Ok(meta) = ent.metadata() {
                    if let Ok(modified) = meta.modified() {
                        if let Ok(d) = modified.duration_since(UNIX_EPOCH) {
                            let t = d.as_secs().saturating_mul(1_000_000_000)
                                + d.subsec_nanos() as u64;
                            if t > *max_m {
                                *max_m = t;
                            }
                        }
                    }
                }
            }
        }
    }
    walk(dir, &mut count, &mut max_m);
    format!("{count}:{max_m}")
}

fn path_hash_tree(root: &Path, dir: &Path) -> Map<String, Value> {
    use sha2::{Digest, Sha256};
    let mut out = Map::new();
    fn walk(root: &Path, p: &Path, out: &mut Map<String, Value>) {
        let Ok(rd) = fs::read_dir(p) else {
            return;
        };
        for ent in rd.flatten() {
            let path = ent.path();
            if path.is_dir() {
                walk(root, &path, out);
            } else if path.is_file() {
                let rel = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .display()
                    .to_string()
                    .replace('\\', "/");
                let bytes = fs::read(&path).unwrap_or_default();
                let mut h = Sha256::new();
                h.update(&bytes);
                out.insert(rel, json!(format!("{:x}", h.finalize())));
            }
        }
    }
    walk(root, dir, &mut out);
    out
}

fn fence_paths(entry: &Value) -> Option<Map<String, Value>> {
    if let Some(paths) = entry.get("paths").and_then(|p| p.as_object()) {
        return Some(paths.clone());
    }
    None
}

/// Pass 20 / DEFECT 2: preserve an existing RETURN when its pack_hash still matches.
/// Missing file or stale hash (re-issue) → write a fresh empty template.
fn preserve_existing_return_form(
    path: &Path,
    empty: &Value,
    current_pack_hash: Option<&str>,
) -> SRes<bool> {
    if path.is_file() {
        if let Ok(raw) = fs::read_to_string(path) {
            if let Ok(existing) = serde_json::from_str::<Value>(&raw) {
                let existing_hash = existing["pack_hash"].as_str();
                if existing_hash.is_some() && existing_hash == current_pack_hash {
                    return Ok(true);
                }
            }
        }
    }
    write_json(path, empty).map_err(StoreErr::Other)?;
    Ok(false)
}

/// Pass 16 + Pass 20 + Pass 20b: refuse unattributed writes into peer trees.
///
/// Attribution (Director Pass 20b — closes busy-coworker gap):
/// - Fence stores path→hash maps in the gate log (WS-D6).
/// - Peer-authored `pack.pull` / `return.submit` after `isolation_fence_n`, or an
///   open Claimed/Running/Blocked assignment as builder, allow changes only under
///   that peer's **pack-scoped** assignment/return/evidence dirs recorded from the
///   gate log / open packs (Pass 20b job 3 prototype — not whole `evidence/` roots).
/// - Any other new/changed path under a peer tree — including into an *active*
///   peer's `build/` or foreign files under `evidence/` — is unauthorized (refuse 3).
/// - Legacy string fingerprints: peer-authored events after the fence allow the
///   whole peer tree (Pass 20); otherwise refuse.
/// - Claimed `files_changed` under `workers/<other>/` still refused separately.
fn verify_isolation_fence(
    root: &Path,
    actor: &str,
    pack: &Value,
    events: &[Value],
    packs: &BTreeMap<String, Value>,
) -> SRes<()> {
    let Some(fence) = pack["isolation_fence"].as_object() else {
        return Ok(());
    };
    if fence.is_empty() {
        return Ok(());
    }
    let fence_n = pack["isolation_fence_n"].as_u64().unwrap_or(0);
    let now = snapshot_peer_worker_trees(root, actor);
    let Some(now_map) = now.as_object() else {
        return Ok(());
    };
    let mut dirty_unattributed = Vec::new();
    for (peer, old_v) in fence {
        // --- Pass 20b path-hash fence ---
        if let (Some(old_paths), Some(new_entry)) = (fence_paths(old_v), now_map.get(peer)) {
            let new_paths = fence_paths(new_entry).unwrap_or_default();
            let allowed = peer_allowed_prefixes(events, fence_n, peer, packs);
            let mut bad = Vec::new();
            // New or changed files.
            for (rel, new_hash) in &new_paths {
                let old_hash = old_paths.get(rel).and_then(|v| v.as_str());
                if old_hash == new_hash.as_str() {
                    continue;
                }
                if path_under_any_prefix(rel, &allowed) {
                    continue;
                }
                bad.push(rel.clone());
            }
            // Deleted files outside allowed prefixes also count (tamper).
            for (rel, _) in &old_paths {
                if new_paths.contains_key(rel) {
                    continue;
                }
                if path_under_any_prefix(rel, &allowed) {
                    continue;
                }
                bad.push(rel.clone());
            }
            if !bad.is_empty() {
                dirty_unattributed.push(format!(
                    "workers/{peer}/ ({})",
                    bad.into_iter().take(6).collect::<Vec<_>>().join(", ")
                ));
            }
            continue;
        }

        // --- Legacy string fingerprint (Pass 16/20 books) ---
        let old = old_v.as_str().unwrap_or("");
        let new = now_map
            .get(peer)
            .and_then(|v| {
                v.as_str()
                    .map(|s| s.to_string())
                    .or_else(|| v.get("fp").and_then(|f| f.as_str()).map(|s| s.to_string()))
            })
            .unwrap_or_default();
        if old.is_empty() || old == new {
            continue;
        }
        let peer_logged = events.iter().any(|ev| {
            let n = ev["n"].as_u64().unwrap_or(0);
            n > fence_n && ev["actor"].as_str() == Some(peer.as_str())
        });
        if peer_logged {
            continue;
        }
        dirty_unattributed.push(format!("workers/{peer}/"));
    }
    if dirty_unattributed.is_empty() {
        return Ok(());
    }
    Err(StoreErr::Refused(format!(
        "cross-worker write refused: peer tree(s) changed since pull: {}",
        dirty_unattributed.join(", ")
    )))
}

/// Pack-scoped prefixes a peer may mutate after the fence (WS-D6 / events.jsonl).
/// Practice job 3: no whole-tree `workers/<peer>/evidence` roots (Checker F-01 / NQ-2).
fn peer_allowed_prefixes(
    events: &[Value],
    fence_n: u64,
    peer: &str,
    packs: &BTreeMap<String, Value>,
) -> Vec<String> {
    let mut out = Vec::new();
    let push_pack_scoped = |out: &mut Vec<String>, peer: &str, pid: &str| {
        if pid.is_empty() {
            return;
        }
        out.push(format!("workers/{peer}/assignment/{pid}"));
        out.push(format!("workers/{peer}/return/{pid}"));
        out.push(format!("workers/{peer}/evidence/{pid}"));
    };
    for ev in events {
        let n = ev["n"].as_u64().unwrap_or(0);
        if n <= fence_n || ev["actor"].as_str() != Some(peer) {
            continue;
        }
        let kind = ev["kind"].as_str().unwrap_or("");
        let body = &ev["body"];
        match kind {
            "pack.pull" => {
                if let Some(pid) = body["id"].as_str() {
                    push_pack_scoped(&mut out, peer, pid);
                }
                for key in ["assignment_dir", "return_dir", "evidence_dir"] {
                    if let Some(p) = body[key].as_str() {
                        let norm = p.replace('\\', "/").trim_start_matches("./").to_string();
                        if !norm.is_empty() {
                            out.push(norm);
                        }
                    }
                }
            }
            "return.submit" => {
                if let Some(pid) = body["pack_id"].as_str() {
                    push_pack_scoped(&mut out, peer, pid);
                }
            }
            _ => {}
        }
    }
    // Open packs for this peer (pull may predate this submitter's fence). Pack-scoped
    // only — never whole assignment/return/evidence roots.
    for (pid, p) in packs {
        if p["builder"].as_str() != Some(peer) {
            continue;
        }
        if !matches!(
            p["state"].as_str(),
            Some("Claimed") | Some("Running") | Some("Blocked")
        ) {
            continue;
        }
        push_pack_scoped(&mut out, peer, pid);
    }
    out.sort();
    out.dedup();
    out
}

fn path_under_any_prefix(rel: &str, prefixes: &[String]) -> bool {
    let norm = rel.replace('\\', "/");
    prefixes.iter().any(|p| {
        let p = p.replace('\\', "/");
        // assignment_dir from pull may be absolute; compare by suffix workers/...
        let p_suf = p.find("workers/").map(|i| &p[i..]).unwrap_or(p.as_str());
        norm == p_suf
            || norm.starts_with(&(p_suf.to_string() + "/"))
            || norm.starts_with(&(p.clone() + "/"))
            || norm == p
    })
}

fn refuse_cross_worker_paths(actor: &str, paths: &[String]) -> SRes<()> {
    let prefix = "workers/";
    for p in paths {
        let norm = p.replace('\\', "/");
        if let Some(rest) = norm.strip_prefix(prefix) {
            let other = rest.split('/').next().unwrap_or("");
            if !other.is_empty() && other != actor {
                return Err(StoreErr::Refused(format!(
                    "cross-worker path refused in files_changed: {norm} (under workers/{other}/)"
                )));
            }
        }
    }
    Ok(())
}

fn default_project() -> Value {
    json!({
        "paused": false,
        "pause_why": "",
        "paused_by": Value::Null,
        "paused_unix": Value::Null,
        "last_resume_why": "",
        "last_resume_by": Value::Null,
        "protected_paths": [],
        // Pass 17 / 9.3 + 9.8.
        "objective": "",
        "decisions": [],
        "approvals": [],
        "limits": {
            "max_workers": 0,
            "max_failed_attempts": 0,
            // Pass 17 / 10.13–10.15 + 10.10.
            "max_auto_retries": 0,
            "max_events": 0,
            "require_approval": ""
        },
        // Pass 15 / 9.2: null until Prime accepts; rebuildable from pack.accept/integrate.
        "accepted_baseline": Value::Null,
        // Pass 17b / 10.9: append-only cost ledger (rebuilds from cost.record events).
        "cost_ledger": {
            "entries": [],
            "totals": {},
            "entry_count": 0
        },
    })
}

/// Snapshot an accepted/integrated baseline from the pack's latest return (WS-D6 body).
fn accepted_baseline_from_pack(pack: &Value, state: &str, actor: &str, note: &str) -> Value {
    let id = pack["id"].as_str().unwrap_or("");
    let last = pack["returns"]
        .as_array()
        .and_then(|a| a.last())
        .cloned()
        .unwrap_or(Value::Null);
    let body = last.get("body").cloned().unwrap_or(Value::Null);
    json!({
        "pack_id": id,
        "state": state,
        "pack_hash": pack.get("pack_hash").cloned().unwrap_or(Value::Null),
        "pack_revision": pack.get("revision").cloned().unwrap_or(Value::Null),
        "issuer": pack.get("issuer").cloned().unwrap_or(Value::Null),
        "builder": pack.get("builder").cloned().unwrap_or(Value::Null),
        "checker": pack.get("checker").cloned().unwrap_or(Value::Null),
        "objective": pack.get("objective").cloned().unwrap_or(Value::Null),
        "starting_commit": body.get("starting_commit").cloned().unwrap_or(json!("")),
        "returning_commit": body.get("returning_commit").cloned().unwrap_or(json!("")),
        "files_changed": body.get("files_changed").cloned().unwrap_or(json!([])),
        "return_content_hash": last.get("content_hash").cloned().unwrap_or(Value::Null),
        "git_check": last.get("git_check").cloned().unwrap_or(Value::Null),
        "by": actor,
        "note": note,
    })
}

fn book_prime(root: &Path) -> Option<String> {
    let cfg = read_json(&root.join(".ws/config.json")).ok();
    if let Some(v) = cfg.as_ref() {
        if let Some(p) = v["prime"].as_str().filter(|s| !s.is_empty()) {
            return Some(p.to_string());
        }
    }
    let book = read_json(&root.join(".ws/book.json")).ok()?;
    book["prime"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

fn now_stamp() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| format!("{}_{:09}", d.as_secs(), d.subsec_nanos()))
        .unwrap_or_else(|_| "0_000000000".into())
}

fn book_director(root: &Path) -> Option<String> {
    let cfg = read_json(&root.join(".ws/config.json")).ok();
    if let Some(v) = cfg.as_ref() {
        if let Some(d) = v["director"].as_str().filter(|s| !s.is_empty()) {
            return Some(d.to_string());
        }
        if let Some(p) = v["prime"].as_str().filter(|s| !s.is_empty()) {
            return Some(p.to_string());
        }
    }
    let book = read_json(&root.join(".ws/book.json")).ok()?;
    book["director"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

fn book_project_name(root: &Path) -> Option<String> {
    let p = root.join(".ws/book.json");
    let v = read_json(&p).ok()?;
    v["project_name"].as_str().map(|s| s.to_string())
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn read_json(path: &Path) -> Result<Value, String> {
    let t = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&t).map_err(|e| format!("{}: {e}", path.display()))
}

fn write_json(path: &Path, v: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let t = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    fs::write(path, t).map_err(|e| e.to_string())
}

/// Pass A: write `meta.json` only through a same-folder temp file + rename.
/// Order: write temp → `File::sync_all` on temp → `sync_dir` → rename → `sync_dir`.
/// This asks the OS to flush; it does not claim power-loss proof on every disk.
fn write_meta_atomic(path: &Path, v: &Value) -> Result<(), String> {
    let parent = path.parent().ok_or_else(|| format!("meta path has no parent: {}", path.display()))?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let tmp = parent.join(format!("{META}.tmp"));
    let t = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    {
        let mut f = fs::File::create(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
        f.write_all(t.as_bytes())
            .map_err(|e| format!("{}: {e}", tmp.display()))?;
        f.sync_all()
            .map_err(|e| format!("{} sync_all: {e}", tmp.display()))?;
    }
    crate::log::sync_dir(parent)?;
    fs::rename(&tmp, path).map_err(|e| {
        format!(
            "rename {} -> {}: {e}",
            tmp.display(),
            path.display()
        )
    })?;
    crate::log::sync_dir(parent)?;
    Ok(())
}

/// Result of comparing rebuildable `meta.json` to the events log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MetaLogCheck {
    Ok,
    /// `meta.next_event + 1 == log_next` and the last log line is already parsed whole.
    RecoverOneBehind { meta_next: u64, log_next: u64 },
}

fn event_line_shape_ok(ev: &Value) -> bool {
    !ev.get("kind").and_then(|v| v.as_str()).unwrap_or("").is_empty()
        && ev.get("actor").and_then(|v| v.as_str()).is_some()
        && ev.get("body").map(|b| b.is_object()).unwrap_or(false)
}

/// A2.1: before appending, ensure `events.jsonl` ends with `\n`.
/// - Already ends with `\n` (or empty/missing) → no-op.
/// - Last line is whole valid JSON without trailing `\n` → write only `\n`, sync.
/// - Last line is not whole JSON → refuse; leave every byte unchanged.
fn ensure_events_trailing_newline(path: &Path) -> SRes<()> {
    if !path.exists() {
        return Ok(());
    }
    let bytes = fs::read(path).map_err(|e| StoreErr::Other(e.to_string()))?;
    if bytes.is_empty() || bytes.ends_with(b"\n") {
        return Ok(());
    }
    let start = bytes
        .iter()
        .rposition(|&b| b == b'\n')
        .map(|i| i + 1)
        .unwrap_or(0);
    let last = &bytes[start..];
    let last_str = std::str::from_utf8(last).map_err(|e| {
        StoreErr::Other(format!(
            "events.jsonl last line is not valid UTF-8 ({e}); refuse to append (bytes left unchanged)"
        ))
    })?;
    match serde_json::from_str::<Value>(last_str) {
        Ok(ev) if event_line_shape_ok(&ev) => {
            let mut f = OpenOptions::new()
                .append(true)
                .open(path)
                .map_err(|e| StoreErr::Other(e.to_string()))?;
            f.write_all(b"\n")
                .map_err(|e| StoreErr::Other(e.to_string()))?;
            f.sync_all()
                .map_err(|e| StoreErr::Other(format!("events.jsonl newline sync_all: {e}")))?;
            if let Some(dir) = path.parent() {
                crate::log::sync_dir(dir).map_err(StoreErr::Other)?;
            }
            Ok(())
        }
        Ok(_) => Err(StoreErr::Other(
            "events.jsonl last line lacks trailing newline and is not a whole event (need kind, actor, object body); refuse to append (bytes left unchanged)"
                .into(),
        )),
        Err(e) => Err(StoreErr::Other(format!(
            "events.jsonl last line lacks trailing newline and is not whole JSON ({e}); refuse to append (bytes left unchanged)"
        ))),
    }
}

fn read_events(path: &Path) -> Result<Vec<Value>, String> {
    if !path.exists() {
        return Ok(vec![]);
    }
    let f = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut out = vec![];
    for (i, line) in BufReader::new(f).lines().enumerate() {
        let line = line.map_err(|e| e.to_string())?;
        if line.trim().is_empty() {
            continue;
        }
        let ev: Value = serde_json::from_str(&line).map_err(|e| {
            format!("malformed events.jsonl line {}: JSON parse failed ({e}); repair the log", i + 1)
        })?;
        if !event_line_shape_ok(&ev) {
            return Err(format!(
                "malformed events.jsonl line {}: need kind, actor, and object body; repair the log",
                i + 1
            ));
        }
        out.push(ev);
    }
    Ok(out)
}

/// F-01/F-03/G-03 + Pass A: compare meta.next_event to last_n+1 from the log.
/// - Exact match → Ok
/// - Exactly one behind a whole, already-parsed last line → RecoverOneBehind
/// - Ahead, ≥2 behind, empty/unreadable meta → refuse
fn check_meta_vs_log(gate: &Path, events: &[Value]) -> Result<MetaLogCheck, String> {
    let meta_path = gate.join(META);
    if !meta_path.is_file() {
        return Ok(MetaLogCheck::Ok);
    }
    let raw = fs::read_to_string(&meta_path).map_err(|e| e.to_string())?;
    if raw.trim().is_empty() {
        return Err(format!(
            "{}: empty or unreadable meta.json; refuse to open (repair or restore meta)",
            meta_path.display()
        ));
    }
    let meta: Value = serde_json::from_str(&raw).map_err(|e| {
        format!(
            "{}: empty or unreadable meta.json ({e}); refuse to open (repair or restore meta)",
            meta_path.display()
        )
    })?;
    let meta_next = meta["next_event"].as_u64().unwrap_or(0);
    if meta_next == 0 {
        return Ok(MetaLogCheck::Ok);
    }
    let log_next = events
        .last()
        .and_then(|e| e["n"].as_u64())
        .unwrap_or(0)
        .saturating_add(1);
    if meta_next > log_next {
        return Err(format!(
            "events.jsonl appears truncated or incomplete: meta next_event={meta_next} but log would next be {log_next}; restore the log from backup (refusing to sync views from a short SoT)"
        ));
    }
    if meta_next < log_next {
        // Pass A: recover only exact one-behind with a whole valid last line already in `events`.
        if meta_next + 1 == log_next && events.last().is_some() {
            return Ok(MetaLogCheck::RecoverOneBehind {
                meta_next,
                log_next,
            });
        }
        return Err(format!(
            "events.jsonl appears incomplete or meta deflated: meta next_event={meta_next} but log would next be {log_next}; restore meta from the log (refusing to open with a short next_event)"
        ));
    }
    Ok(MetaLogCheck::Ok)
}

/// Same sequence rules as `gate verify` (Checker G-02): rebuild/open must refuse breaks.
fn assert_event_sequence(events: &[Value]) -> Result<(), String> {
    let mut last = 0u64;
    for ev in events {
        let cur = ev["n"].as_u64().unwrap_or(0);
        if last == 0 {
            if cur != 1 {
                return Err(
                    "event sequence break: events must start at n=1; repair events.jsonl".into(),
                );
            }
            last = cur;
        } else if cur != last + 1 {
            return Err(format!(
                "event sequence break: after {last} got {cur}; repair events.jsonl"
            ));
        } else {
            last = cur;
        }
    }
    Ok(())
}

/// Checker G-01: truncating events.jsonl *and* syncing meta.next_event still leaves
/// pack/worker view files that the short log cannot produce. Views are rebuildable
/// from the log (WS-D6) — they are not a second work list — so orphan views mean
/// the log is shorter than the last honest materialization. Refuse before rewrite.
fn assert_views_not_ahead_of_log(gate: &Path, events: &[Value]) -> Result<(), String> {
    let mut packs = BTreeMap::new();
    let mut workers = BTreeMap::new();
    let mut knowledge = BTreeMap::new();
    let mut project = default_project();
    let mut next_qid = 1u64;
    for ev in events {
        apply_event(
            &mut packs,
            &mut workers,
            &mut knowledge,
            &mut project,
            &mut next_qid,
            ev,
        )
        .map_err(|e| format_replay_err(&e))?;
    }
    for (subdir, known) in [
        ("packs", packs.keys().cloned().collect::<Vec<_>>()),
        ("workers", workers.keys().cloned().collect::<Vec<_>>()),
    ] {
        let dir = gate.join(subdir);
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let Some(id) = p.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if !known.iter().any(|k| k == id) {
                return Err(format!(
                    "events.jsonl appears truncated or incomplete: {subdir} view '{id}.json' exists but is not produced by the log; restore the log from backup (refusing to sync views from a short SoT)"
                ));
            }
        }
    }
    Ok(())
}

fn dry_replay_events(events: &[Value]) -> SRes<()> {
    assert_event_sequence(events).map_err(StoreErr::Other)?;
    let mut packs = BTreeMap::new();
    let mut workers = BTreeMap::new();
    let mut knowledge = BTreeMap::new();
    let mut project = default_project();
    let mut next_qid = 1u64;
    for ev in events {
        apply_event(
            &mut packs,
            &mut workers,
            &mut knowledge,
            &mut project,
            &mut next_qid,
            ev,
        )?;
    }
    Ok(())
}

fn format_replay_err(e: &StoreErr) -> String {
    let msg = e.to_string();
    if msg.contains("malformed event") || msg.contains("repair events.jsonl") {
        msg
    } else {
        format!("{msg}; repair events.jsonl or restore from backup")
    }
}

fn clear_json_dir(dir: &Path) -> SRes<()> {
    let Ok(rd) = fs::read_dir(dir) else {
        return Ok(());
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().and_then(|s| s.to_str()) == Some("json") {
            let _ = fs::remove_file(&p);
        }
    }
    Ok(())
}

impl std::fmt::Display for StoreErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreErr::NotFound(m)
            | StoreErr::Refused(m)
            | StoreErr::AlreadyDone(m)
            | StoreErr::Invalid(m)
            | StoreErr::Busy(m)
            | StoreErr::Other(m) => write!(f, "{m}"),
        }
    }
}

impl From<StoreErr> for String {
    fn from(e: StoreErr) -> Self {
        e.to_string()
    }
}

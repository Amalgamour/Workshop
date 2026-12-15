//! Append-only event log + materialized pack/worker views under `.ws/gate/`.

use serde_json::{json, Map, Value};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const GATE_DIR: &str = ".ws/gate";
const EVENTS: &str = "events.jsonl";
const META: &str = "meta.json";

#[derive(Debug)]
pub enum StoreErr {
    NotFound(String),
    Refused(String),
    Invalid(String),
    Other(String),
}

type SRes<T> = Result<T, StoreErr>;

pub struct Store {
    root: PathBuf,
    events: Vec<Value>,
    meta: Value,
}

impl Store {
    pub fn open(root: &Path) -> Result<Self, String> {
        let gate = root.join(GATE_DIR);
        fs::create_dir_all(&gate).map_err(|e| e.to_string())?;
        fs::create_dir_all(gate.join("packs")).map_err(|e| e.to_string())?;
        fs::create_dir_all(gate.join("workers")).map_err(|e| e.to_string())?;
        let meta_path = gate.join(META);
        let meta = if meta_path.exists() {
            read_json(&meta_path)?
        } else {
            let m = json!({
                "version": 1,
                "created_unix": now_unix(),
                "project_name": book_project_name(root).unwrap_or_else(|| "unnamed".into()),
                "next_event": 1u64,
                "next_qid": 1u64,
            });
            write_json(&meta_path, &m)?;
            m
        };
        let events = read_events(&gate.join(EVENTS))?;
        Ok(Store {
            root: root.to_path_buf(),
            events,
            meta,
        })
    }

    fn gate(&self) -> PathBuf {
        self.root.join(GATE_DIR)
    }

    fn append(&mut self, kind: &str, actor: &str, body: Value) -> SRes<Value> {
        let n = self.meta["next_event"].as_u64().unwrap_or(1);
        let ev = json!({
            "n": n,
            "unix": now_unix(),
            "kind": kind,
            "actor": actor,
            "body": body,
        });
        let path = self.gate().join(EVENTS);
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| StoreErr::Other(e.to_string()))?;
        let line = serde_json::to_string(&ev).map_err(|e| StoreErr::Other(e.to_string()))?;
        writeln!(f, "{line}").map_err(|e| StoreErr::Other(e.to_string()))?;
        self.events.push(ev.clone());
        self.meta["next_event"] = json!(n + 1);
        write_json(&self.gate().join(META), &self.meta).map_err(StoreErr::Other)?;
        Ok(ev)
    }

    fn pack_path(&self, id: &str) -> PathBuf {
        self.gate().join("packs").join(format!("{id}.json"))
    }

    fn load_pack(&self, id: &str) -> SRes<Value> {
        let p = self.pack_path(id);
        if !p.exists() {
            return Err(StoreErr::NotFound(format!("pack not found: {id}")));
        }
        read_json(&p).map_err(StoreErr::Other)
    }

    fn save_pack(&self, pack: &Value) -> SRes<()> {
        let id = pack["id"].as_str().ok_or_else(|| StoreErr::Invalid("pack missing id".into()))?;
        write_json(&self.pack_path(id), pack).map_err(StoreErr::Other)
    }

    fn worker_path(&self, id: &str) -> PathBuf {
        self.gate().join("workers").join(format!("{id}.json"))
    }

    fn load_worker(&self, id: &str) -> SRes<Value> {
        let p = self.worker_path(id);
        if !p.exists() {
            return Err(StoreErr::NotFound(format!("worker not found: {id}")));
        }
        read_json(&p).map_err(StoreErr::Other)
    }

    fn save_worker(&self, w: &Value) -> SRes<()> {
        let id = w["id"].as_str().ok_or_else(|| StoreErr::Invalid("worker missing id".into()))?;
        write_json(&self.worker_path(id), w).map_err(StoreErr::Other)
    }

    pub fn verify(&self) -> Result<Value, String> {
        let n = self.events.len();
        let mut last = 0u64;
        for ev in &self.events {
            let cur = ev["n"].as_u64().unwrap_or(0);
            if cur != last + 1 && last != 0 {
                return Err(format!("event sequence break: after {last} got {cur}"));
            }
            if last == 0 {
                last = cur;
            } else {
                last = cur;
            }
        }
        if n > 0 && self.events[0]["n"].as_u64() != Some(1) {
            // allow only if first is 1
            if self.events[0]["n"].as_u64().unwrap_or(0) != 1 {
                return Err("events must start at n=1".into());
            }
        }
        Ok(json!({
            "ok": true,
            "events": n,
            "next_event": self.meta["next_event"],
            "project_name": self.meta["project_name"],
        }))
    }

    pub fn project_status(&self) -> Value {
        let packs = list_json_dir(&self.gate().join("packs"));
        let workers = list_json_dir(&self.gate().join("workers"));
        json!({
            "project_name": self.meta["project_name"],
            "workers": workers.len(),
            "packs": packs.len(),
            "events": self.events.len(),
            "worker_ids": workers.iter().filter_map(|w| w["id"].as_str().map(|s| s.to_string())).collect::<Vec<_>>(),
            "pack_summaries": packs.iter().map(|p| json!({
                "id": p["id"],
                "state": p["state"],
                "builder": p["builder"],
                "checker": p["checker"],
            })).collect::<Vec<_>>(),
        })
    }

    pub fn workers_list(&self) -> Value {
        json!({ "workers": list_json_dir(&self.gate().join("workers")) })
    }

    pub fn workers_status(&self, id: Option<&str>) -> Result<Value, String> {
        match id {
            Some(id) => self.load_worker(id).map_err(|e| format!("{e:?}")),
            None => Ok(self.workers_list()),
        }
    }

    pub fn workers_register(
        &mut self,
        actor: &str,
        id: &str,
        model: &str,
        provider: &str,
        caps: &str,
    ) -> SRes<Value> {
        if self.worker_path(id).exists() {
            return Err(StoreErr::Refused(format!("worker already registered: {id}")));
        }
        let w = json!({
            "id": id,
            "model": model,
            "provider": provider,
            "capabilities": caps.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<Vec<_>>(),
            "state": "Available",
            "assigned_pack": Value::Null,
            "last_activity_unix": now_unix(),
            "outstanding_questions": [],
        });
        self.save_worker(&w)?;
        let ev = self.append(
            "worker.register",
            actor,
            json!({"id": id, "model": model, "provider": provider}),
        )?;
        Ok(json!({ "worker": w, "event": ev["n"] }))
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
    ) -> SRes<Value> {
        if self.pack_path(id).exists() {
            return Err(StoreErr::Refused(format!("pack already exists: {id}")));
        }
        let _ = self.load_worker(builder)?;
        let _ = self.load_worker(checker)?;
        if builder == checker {
            return Err(StoreErr::Refused(
                "builder and checker must be different workers".into(),
            ));
        }
        let items = parse_items(items_raw)?;
        let pack = json!({
            "id": id,
            "revision": 1,
            "issuer": actor,
            "builder": builder,
            "checker": checker,
            "objective": objective,
            "reason": reason,
            "items": items,
            "state": "Draft",
            "questions": [],
            "returns": [],
            "checks": [],
            "paused": false,
            "superseded": false,
            "pack_hash": "",
        });
        let mut pack = pack;
        let hash = hash_pack(&pack);
        pack["pack_hash"] = json!(hash);
        self.save_pack(&pack)?;
        let ev = self.append(
            "pack.create",
            actor,
            json!({"id": id, "builder": builder, "checker": checker, "revision": 1, "pack_hash": hash}),
        )?;
        Ok(json!({ "pack": pack, "event": ev["n"] }))
    }

    pub fn packs_issue(&mut self, actor: &str, id: &str) -> SRes<Value> {
        let mut pack = self.load_pack(id)?;
        let state = pack["state"].as_str().unwrap_or("");
        if state != "Draft" && state != "Rejected" {
            return Err(StoreErr::Refused(format!(
                "pack {id} state is {state}; issue only from Draft or Rejected"
            )));
        }
        // bump revision when re-issuing after reject
        if state == "Rejected" {
            let rev = pack["revision"].as_u64().unwrap_or(1) + 1;
            pack["revision"] = json!(rev);
            let hash = hash_pack(&pack);
            pack["pack_hash"] = json!(hash);
        }
        pack["state"] = json!("Issued");
        pack["paused"] = json!(false);
        self.save_pack(&pack)?;
        let builder = pack["builder"].as_str().unwrap_or("").to_string();
        let mut w = self.load_worker(&builder)?;
        w["state"] = json!("Assigned");
        w["assigned_pack"] = json!(id);
        w["last_activity_unix"] = json!(now_unix());
        self.save_worker(&w)?;
        let ev = self.append(
            "pack.issue",
            actor,
            json!({"id": id, "revision": pack["revision"], "pack_hash": pack["pack_hash"]}),
        )?;
        Ok(json!({ "pack": pack, "event": ev["n"] }))
    }

    pub fn packs_pull(&mut self, root: &Path, actor: &str, id: &str) -> SRes<Value> {
        let mut pack = self.load_pack(id)?;
        let builder = pack["builder"].as_str().unwrap_or("");
        if actor != builder {
            return Err(StoreErr::Refused(format!(
                "only builder {builder} may pull pack {id}"
            )));
        }
        let state = pack["state"].as_str().unwrap_or("");
        if !matches!(state, "Issued" | "Claimed" | "Running" | "Blocked") {
            return Err(StoreErr::Refused(format!(
                "pack {id} state is {state}; pull needs Issued/Claimed/Running/Blocked"
            )));
        }
        if pack["paused"].as_bool() == Some(true) {
            return Err(StoreErr::Refused(format!("pack {id} is paused; resume first")));
        }
        pack["state"] = json!("Claimed");
        self.save_pack(&pack)?;

        let work_dir = root.join("workers").join(actor).join("assignment").join(id);
        fs::create_dir_all(&work_dir).map_err(|e| StoreErr::Other(e.to_string()))?;
        fs::create_dir_all(work_dir.join("evidence")).map_err(|e| StoreErr::Other(e.to_string()))?;

        let pack_path = work_dir.join("PACK.json");
        write_json(&pack_path, &pack).map_err(StoreErr::Other)?;

        let empty = empty_return_form(&pack);
        let ret_path = work_dir.join("RETURN.json");
        write_json(&ret_path, &empty).map_err(StoreErr::Other)?;

        let mut w = self.load_worker(actor)?;
        w["state"] = json!("Running");
        w["last_activity_unix"] = json!(now_unix());
        self.save_worker(&w)?;

        let ev = self.append(
            "pack.pull",
            actor,
            json!({
                "id": id,
                "revision": pack["revision"],
                "pack_hash": pack["pack_hash"],
                "assignment_dir": work_dir.strip_prefix(root).unwrap_or(&work_dir).display().to_string(),
                "return_form": ret_path.strip_prefix(root).unwrap_or(&ret_path).display().to_string(),
            }),
        )?;
        Ok(json!({
            "pack_id": id,
            "revision": pack["revision"],
            "pack_hash": pack["pack_hash"],
            "assignment_dir": work_dir.display().to_string(),
            "pack_file": pack_path.display().to_string(),
            "empty_return": ret_path.display().to_string(),
            "event": ev["n"],
        }))
    }

    pub fn packs_question(&mut self, actor: &str, id: &str, text: &str) -> SRes<Value> {
        let mut pack = self.load_pack(id)?;
        let builder = pack["builder"].as_str().unwrap_or("");
        if actor != builder {
            return Err(StoreErr::Refused("only the builder may ask on this pack".into()));
        }
        let qn = self.meta["next_qid"].as_u64().unwrap_or(1);
        self.meta["next_qid"] = json!(qn + 1);
        write_json(&self.gate().join(META), &self.meta).map_err(StoreErr::Other)?;
        let qid = format!("Q{qn:04}");
        let q = json!({
            "qid": qid,
            "pack_id": id,
            "from": actor,
            "text": text,
            "answer": Value::Null,
            "unix": now_unix(),
        });
        let mut qs = pack["questions"].as_array().cloned().unwrap_or_default();
        qs.push(q.clone());
        pack["questions"] = json!(qs);
        pack["state"] = json!("Blocked");
        self.save_pack(&pack)?;
        let mut w = self.load_worker(actor)?;
        w["state"] = json!("Waiting for input");
        let mut oq = w["outstanding_questions"].as_array().cloned().unwrap_or_default();
        oq.push(json!(qid));
        w["outstanding_questions"] = json!(oq);
        w["last_activity_unix"] = json!(now_unix());
        self.save_worker(&w)?;
        let ev = self.append(
            "pack.question",
            actor,
            json!({"qid": qid, "pack_id": id, "text": text}),
        )?;
        Ok(json!({ "question": q, "event": ev["n"] }))
    }

    pub fn packs_answer(&mut self, actor: &str, qid: &str, text: &str) -> SRes<Value> {
        let packs = list_json_dir(&self.gate().join("packs"));
        let mut found: Option<(String, Value, usize)> = None;
        for p in packs {
            if let Some(arr) = p["questions"].as_array() {
                for (i, q) in arr.iter().enumerate() {
                    if q["qid"].as_str() == Some(qid) {
                        found = Some((p["id"].as_str().unwrap_or("").to_string(), p, i));
                        break;
                    }
                }
            }
            if found.is_some() {
                break;
            }
        }
        let (pack_id, mut pack, idx) = found
            .ok_or_else(|| StoreErr::NotFound(format!("question not found: {qid}")))?;
        let mut qs = pack["questions"].as_array().cloned().unwrap_or_default();
        if qs[idx]["answer"].is_object() || qs[idx]["answer"].as_str().is_some() {
            if !qs[idx]["answer"].is_null() {
                return Err(StoreErr::Refused(format!("question {qid} already answered")));
            }
        }
        qs[idx]["answer"] = json!({ "by": actor, "text": text, "unix": now_unix() });
        pack["questions"] = json!(qs);
        pack["state"] = json!("Running");
        self.save_pack(&pack)?;
        let builder = pack["builder"].as_str().unwrap_or("").to_string();
        let mut w = self.load_worker(&builder)?;
        w["state"] = json!("Running");
        let oq: Vec<Value> = w["outstanding_questions"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|x| x.as_str() != Some(qid))
            .collect();
        w["outstanding_questions"] = json!(oq);
        w["last_activity_unix"] = json!(now_unix());
        self.save_worker(&w)?;
        let ev = self.append(
            "pack.answer",
            actor,
            json!({"qid": qid, "pack_id": pack_id, "text": text}),
        )?;
        Ok(json!({ "qid": qid, "pack_id": pack_id, "event": ev["n"] }))
    }

    pub fn packs_pause(&mut self, actor: &str, id: &str) -> SRes<Value> {
        let mut pack = self.load_pack(id)?;
        pack["paused"] = json!(true);
        self.save_pack(&pack)?;
        let builder = pack["builder"].as_str().unwrap_or("").to_string();
        if let Ok(mut w) = self.load_worker(&builder) {
            w["state"] = json!("Paused");
            self.save_worker(&w)?;
        }
        let ev = self.append("pack.pause", actor, json!({"id": id}))?;
        Ok(json!({ "id": id, "paused": true, "event": ev["n"] }))
    }

    pub fn packs_resume(&mut self, actor: &str, id: &str) -> SRes<Value> {
        let mut pack = self.load_pack(id)?;
        if pack["paused"].as_bool() != Some(true) {
            return Err(StoreErr::Refused(format!("pack {id} is not paused")));
        }
        pack["paused"] = json!(false);
        if pack["state"].as_str() == Some("Blocked") {
            // stay blocked if unanswered questions
            let unanswered = pack["questions"]
                .as_array()
                .map(|a| a.iter().any(|q| q["answer"].is_null()))
                .unwrap_or(false);
            if !unanswered {
                pack["state"] = json!("Running");
            }
        } else if matches!(pack["state"].as_str(), Some("Issued") | Some("Claimed") | Some("Paused")) {
            pack["state"] = json!("Running");
        }
        self.save_pack(&pack)?;
        let builder = pack["builder"].as_str().unwrap_or("").to_string();
        if let Ok(mut w) = self.load_worker(&builder) {
            w["state"] = json!("Running");
            self.save_worker(&w)?;
        }
        let ev = self.append("pack.resume", actor, json!({"id": id}))?;
        Ok(json!({ "id": id, "paused": false, "state": pack["state"], "event": ev["n"] }))
    }

    pub fn packs_inspect(&self, id: Option<&str>) -> Value {
        match id {
            Some(id) => self
                .load_pack(id)
                .unwrap_or_else(|e| json!({"error": format!("{e:?}")})),
            None => json!({ "packs": list_json_dir(&self.gate().join("packs")) }),
        }
    }

    pub fn packs_reject(&mut self, actor: &str, id: &str, why: &str) -> SRes<Value> {
        let mut pack = self.load_pack(id)?;
        let state = pack["state"].as_str().unwrap_or("");
        if state != "Returned" && state != "Checked" && state != "Checking" {
            return Err(StoreErr::Refused(format!(
                "pack {id} state is {state}; reject after a return/check"
            )));
        }
        pack["state"] = json!("Rejected");
        pack["reject_why"] = json!(why);
        self.save_pack(&pack)?;
        let builder = pack["builder"].as_str().unwrap_or("").to_string();
        if let Ok(mut w) = self.load_worker(&builder) {
            w["state"] = json!("Available");
            w["assigned_pack"] = Value::Null;
            self.save_worker(&w)?;
        }
        let ev = self.append("pack.reject", actor, json!({"id": id, "why": why}))?;
        Ok(json!({ "id": id, "state": "Rejected", "event": ev["n"] }))
    }

    pub fn returns_list(&self) -> Value {
        let mut out = vec![];
        for p in list_json_dir(&self.gate().join("packs")) {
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
        // id is pack id; last return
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
        let disp = match disposition {
            "Did" | "Blocked" | "Need" => disposition,
            _ => {
                return Err(StoreErr::Invalid(
                    "disposition must be Did, Blocked, or Need".into(),
                ))
            }
        };
        let mut pack = self.load_pack(id)?;
        let builder = pack["builder"].as_str().unwrap_or("");
        if actor != builder {
            return Err(StoreErr::Refused("only the builder may submit a return".into()));
        }
        if pack["paused"].as_bool() == Some(true) {
            return Err(StoreErr::Refused("pack is paused".into()));
        }
        let body = if let Some(path) = file {
            let t = fs::read_to_string(path).map_err(|e| StoreErr::Other(e.to_string()))?;
            serde_json::from_str(&t).map_err(|e| StoreErr::Invalid(format!("return file JSON: {e}")))?
        } else {
            empty_return_form(&pack)
        };
        // Pin pack version on the return
        let pinned = pack["pack_hash"].clone();
        let ret_body_hash = if let Some(ph) = body.get("pack_hash") {
            ph.clone()
        } else {
            Value::Null
        };
        if !ret_body_hash.is_null() && ret_body_hash != pinned {
            return Err(StoreErr::Refused(format!(
                "return pack_hash does not match issued pack (got {ret_body_hash}, want {pinned})"
            )));
        }
        let ret = json!({
            "disposition": disp,
            "by": actor,
            "unix": now_unix(),
            "pack_revision": pack["revision"],
            "pack_hash": pinned,
            "body": body,
        });
        let mut returns = pack["returns"].as_array().cloned().unwrap_or_default();
        returns.push(ret.clone());
        pack["returns"] = json!(returns);
        pack["state"] = json!("Returned");
        self.save_pack(&pack)?;
        let mut w = self.load_worker(actor)?;
        w["state"] = json!("Returned");
        w["last_activity_unix"] = json!(now_unix());
        self.save_worker(&w)?;
        let ev = self.append(
            "return.submit",
            actor,
            json!({"pack_id": id, "disposition": disp, "pack_hash": pinned}),
        )?;
        Ok(json!({ "return": ret, "event": ev["n"] }))
    }

    pub fn checks_assign(&mut self, actor: &str, id: &str) -> SRes<Value> {
        let mut pack = self.load_pack(id)?;
        if pack["state"].as_str() != Some("Returned") {
            return Err(StoreErr::Refused(format!(
                "pack {id} state is {}; checks assign needs Returned",
                pack["state"]
            )));
        }
        pack["state"] = json!("Checking");
        self.save_pack(&pack)?;
        let checker = pack["checker"].as_str().unwrap_or("").to_string();
        let mut w = self.load_worker(&checker)?;
        w["state"] = json!("Assigned");
        w["assigned_pack"] = json!(id);
        w["last_activity_unix"] = json!(now_unix());
        self.save_worker(&w)?;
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
    ) -> SRes<Value> {
        let outcome = match outcome {
            "pass" | "fail" => outcome,
            _ => return Err(StoreErr::Invalid("outcome must be pass or fail".into())),
        };
        let mut pack = self.load_pack(id)?;
        let checker = pack["checker"].as_str().unwrap_or("");
        if actor != checker {
            return Err(StoreErr::Refused("only the assigned checker may submit".into()));
        }
        if pack["builder"].as_str() == Some(actor) {
            return Err(StoreErr::Refused("builder cannot check their own pack".into()));
        }
        if pack["state"].as_str() != Some("Checking") {
            return Err(StoreErr::Refused(format!(
                "pack {id} state is {}; need Checking",
                pack["state"]
            )));
        }
        let chk = json!({
            "by": actor,
            "outcome": outcome,
            "note": note,
            "unix": now_unix(),
            "pack_hash": pack["pack_hash"],
        });
        let mut checks = pack["checks"].as_array().cloned().unwrap_or_default();
        checks.push(chk.clone());
        pack["checks"] = json!(checks);
        pack["state"] = json!(if outcome == "pass" { "Checked" } else { "Returned" });
        // fail leaves Returned so Prime may reject or ask redo
        if outcome == "fail" {
            pack["state"] = json!("Returned");
        }
        self.save_pack(&pack)?;
        let mut w = self.load_worker(actor)?;
        w["state"] = json!("Available");
        w["assigned_pack"] = Value::Null;
        self.save_worker(&w)?;
        let ev = self.append(
            "check.submit",
            actor,
            json!({"pack_id": id, "outcome": outcome, "note": note}),
        )?;
        Ok(json!({ "check": chk, "pack_state": pack["state"], "event": ev["n"] }))
    }

    pub fn checks_inspect(&self, id: &str) -> Result<Value, String> {
        let pack = self.load_pack(id).map_err(|e| format!("{e:?}"))?;
        Ok(json!({ "pack_id": id, "checks": pack["checks"] }))
    }

    pub fn checks_list(&self) -> Value {
        let mut out = vec![];
        for p in list_json_dir(&self.gate().join("packs")) {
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

    pub fn handoff_export(&self) -> Value {
        json!({
            "project": self.project_status(),
            "workers": list_json_dir(&self.gate().join("workers")),
            "packs": list_json_dir(&self.gate().join("packs")),
            "events_count": self.events.len(),
            "next_actions": next_actions(self),
            "assumptions": [
                "ASSUME-GATE-1: For Stage 0.5 tomorrow, Matthew relays prompts; Workstation does not launch worker processes yet (section 3 later pass).",
                "ASSUME-GATE-2: Worker identities act via CLI --as; process lifecycle is recorded as state only.",
            ],
        })
    }
}

fn next_actions(store: &Store) -> Vec<Value> {
    let mut out = vec![];
    for p in list_json_dir(&store.gate().join("packs")) {
        let id = p["id"].as_str().unwrap_or("");
        let state = p["state"].as_str().unwrap_or("");
        let msg = match state {
            "Draft" => format!("issue pack {id}"),
            "Issued" => format!("builder {} should pull pack {id}", p["builder"]),
            "Blocked" => format!("Prime should answer open questions on {id}"),
            "Returned" => format!("assign check on {id} or reject"),
            "Checking" => format!("checker {} should submit", p["checker"]),
            "Checked" => format!("Prime may accept/integrate {id}"),
            "Rejected" => format!("re-issue pack {id} after fixes"),
            _ => continue,
        };
        out.push(json!({"pack_id": id, "state": state, "next": msg}));
    }
    out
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
    json!({
        "disposition": "",
        "pack_id": pack["id"],
        "pack_revision": pack["revision"],
        "pack_hash": pack["pack_hash"],
        "starting_commit": "",
        "returning_commit": "",
        "files_changed": [],
        "explanation": "",
        "why_approach": "",
        "tests": [],
        "commands": [],
        "expected": "",
        "observed": "",
        "failed_tests": [],
        "limitations": "",
        "discoveries": "",
        "recommendations": "",
        "items": item_results,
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
    use sha2::{Digest, Sha256};
    // Hash stable fields only (exclude returns/checks/questions runtime).
    let slice = json!({
        "id": pack["id"],
        "revision": pack["revision"],
        "builder": pack["builder"],
        "checker": pack["checker"],
        "objective": pack["objective"],
        "reason": pack["reason"],
        "items": pack["items"],
    });
    let bytes = serde_json::to_vec(&slice).unwrap_or_default();
    let mut h = Sha256::new();
    h.update(&bytes);
    format!("{:x}", h.finalize())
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

fn read_events(path: &Path) -> Result<Vec<Value>, String> {
    if !path.exists() {
        return Ok(vec![]);
    }
    let f = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut out = vec![];
    for line in BufReader::new(f).lines() {
        let line = line.map_err(|e| e.to_string())?;
        if line.trim().is_empty() {
            continue;
        }
        out.push(serde_json::from_str(&line).map_err(|e| e.to_string())?);
    }
    Ok(out)
}

fn list_json_dir(dir: &Path) -> Vec<Value> {
    let mut out = vec![];
    let Ok(rd) = fs::read_dir(dir) else {
        return out;
    };
    let mut paths: Vec<_> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        if p.extension().and_then(|s| s.to_str()) == Some("json") {
            if let Ok(v) = read_json(&p) {
                out.push(v);
            }
        }
    }
    out
}

impl std::fmt::Display for StoreErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreErr::NotFound(m) | StoreErr::Refused(m) | StoreErr::Invalid(m) | StoreErr::Other(m) => {
                write!(f, "{m}")
            }
        }
    }
}

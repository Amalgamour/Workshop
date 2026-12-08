//! Attendance transitions. A refused request writes no clock event.

use crate::error::Error;
use crate::redact::redact;
use crate::store::{NewEvent, Registration, Store};
use crate::timeutil::utc_now;
use crate::wfread::{self, Evidence};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Outcome {
    pub event_id: i64,
    pub time: String,
    pub state: String,
    pub replay: bool,
}

pub struct Clock {
    store: Store,
    wf_run: PathBuf,
}

impl Clock {
    pub fn open(db: &Path, wf_run: &Path) -> Result<Self, Error> {
        Ok(Self { store: Store::open(db)?, wf_run: wf_run.to_path_buf() })
    }

    pub fn event_count(&self) -> Result<i64, Error> {
        self.store.event_count()
    }

    pub fn sign_in(&mut self, request_id: &str, slot: &str) -> Result<Outcome, Error> {
        self.need_id(request_id, slot)?;
        let body = body(&["action=sign_in", &format!("slot={slot}")]);
        if let Some(done) = self.replay(request_id, &body)? {
            return Ok(done);
        }
        let state = self.store.slot_state(slot)?;
        if state != "off" {
            return Err(Error::Refused("already on the clock".into()));
        }
        self.write(request_id, &body, slot, "sign_in", "", "", "standby", None)
    }

    pub fn sign_out(&mut self, request_id: &str, slot: &str) -> Result<Outcome, Error> {
        self.need_id(request_id, slot)?;
        let body = body(&["action=sign_out", &format!("slot={slot}")]);
        if let Some(done) = self.replay(request_id, &body)? {
            return Ok(done);
        }
        match self.store.slot_state(slot)?.as_str() {
            "working" => return Err(Error::Refused("stop before sign-out".into())),
            "standby" => {}
            _ => return Err(Error::Refused("not on the clock".into())),
        }
        self.write(request_id, &body, slot, "sign_out", "", "", "off", None)
    }

    pub fn register(
        &mut self,
        request_id: &str,
        slot: &str,
        page: &str,
        pass: &str,
        pack_hash: &str,
        branch: &str,
        start: &str,
    ) -> Result<Outcome, Error> {
        self.need_id(request_id, slot)?;
        let pass_n = self.need_pass(pass)?;
        let page = self.need_page(page)?;
        let pass_label = wfread::pass_label(pass_n);
        let body = body(&[
            "action=register",
            &format!("slot={slot}"),
            &format!("page={page}"),
            &format!("pass={pass_label}"),
            &format!("pack_hash={pack_hash}"),
            &format!("branch={branch}"),
            &format!("start={start}"),
        ]);
        if let Some(done) = self.replay(request_id, &body)? {
            return Ok(done);
        }
        let evidence = wfread::read_pass(&self.wf_run, &page, pass_n);
        let seen = match &evidence.pack {
            Evidence::Ready(p) => p,
            Evidence::None => return Err(Error::Mismatch { field: "pack", detail: "no pack record in the wf log".into() }),
            Evidence::Unavailable => return Err(Error::Unavailable),
        };
        wfread::same_pack(seen, pack_hash, branch, start)?;
        if self.store.registration(slot, &page, &pass_label)?.is_some() {
            return Err(Error::Refused("already registered".into()));
        }
        let state = self.store.slot_state(slot)?;
        let reg = Registration {
            pack_hash: pack_hash.to_string(),
            branch: branch.to_string(),
            start_commit: start.to_string(),
        };
        self.write(request_id, &body, slot, "register", &page, &pass_label, &state, Some(reg))
    }

    pub fn start(&mut self, request_id: &str, slot: &str, page: &str, pass: &str) -> Result<Outcome, Error> {
        self.need_id(request_id, slot)?;
        let pass_n = self.need_pass(pass)?;
        let page = self.need_page(page)?;
        let pass_label = wfread::pass_label(pass_n);
        let body = body(&["action=start", &format!("slot={slot}"), &format!("page={page}"), &format!("pass={pass_label}")]);
        if let Some(done) = self.replay(request_id, &body)? {
            return Ok(done);
        }
        if self.store.slot_state(slot)? != "standby" {
            return Err(Error::Refused("start needs an on-clock standby slot".into()));
        }
        let Some(reg) = self.store.registration(slot, &page, &pass_label)? else {
            return Err(Error::Refused("not registered".into()));
        };
        let evidence = wfread::read_pass(&self.wf_run, &page, pass_n);
        let seen = match &evidence.pack {
            Evidence::Ready(p) => p,
            Evidence::None => return Err(Error::Mismatch { field: "pack", detail: "no pack record in the wf log".into() }),
            Evidence::Unavailable => return Err(Error::Unavailable),
        };
        wfread::same_pack(seen, &reg.pack_hash, &reg.branch, &reg.start_commit)?;
        match &evidence.claim {
            Evidence::Ready(c) if c.actor == slot => {}
            Evidence::Ready(_) | Evidence::None => {
                return Err(Error::Mismatch { field: "claim", detail: "start needs the matching wf claim".into() });
            }
            Evidence::Unavailable => return Err(Error::Unavailable),
        }
        self.write(request_id, &body, slot, "start", &page, &pass_label, "working", None)
    }

    pub fn stop(&mut self, request_id: &str, slot: &str, page: &str, pass: &str) -> Result<Outcome, Error> {
        self.need_id(request_id, slot)?;
        let pass_n = self.need_pass(pass)?;
        let page = self.need_page(page)?;
        let pass_label = wfread::pass_label(pass_n);
        let body = body(&["action=stop", &format!("slot={slot}"), &format!("page={page}"), &format!("pass={pass_label}")]);
        if let Some(done) = self.replay(request_id, &body)? {
            return Ok(done);
        }
        if self.store.slot_state(slot)? != "working" {
            return Err(Error::Refused("not working".into()));
        }
        let Some(_) = self.store.registration(slot, &page, &pass_label)? else {
            return Err(Error::Refused("not registered on that pass".into()));
        };
        self.write(request_id, &body, slot, "stop", &page, &pass_label, "standby", None)
    }

    pub fn status_text(&self) -> Result<String, Error> {
        let mut lines = vec!["who:".to_string()];
        for (slot, state) in self.store.slots()? {
            lines.push(format!("{}: {}", redact(&slot), clock_words(&state)));
        }
        if lines.len() == 1 {
            lines.push("(nobody)".to_string());
        }
        lines.push("passes:".to_string());
        let regs = self.store.registrations()?;
        let mut seen = Vec::new();
        for (_, page, pass) in &regs {
            let key = (page.clone(), pass.clone());
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            let pass_n = wfread::parse_pass(pass).unwrap_or(0);
            let evidence = wfread::read_pass(&self.wf_run, page, pass_n);
            let done = matches!(&evidence.close, Evidence::Ready(c) if c.outcome == "passed");
            lines.push(format!("{page}.{pass}: {}", if done { "done" } else { "open" }));
            lines.push(match self.store.latest_stop(page, pass)? {
                Some((id, at, slot)) => format!("  worker stopped: event {id} slot {} at {}", redact(&slot), redact(&at)),
                None => "  worker stopped: none".into(),
            });
            lines.push(format!("  return filed: {}", evidence_line(&evidence.ret, |r| format!("log entry {} commit {} branch {} file {}", r.entry, redact(&r.commit), redact(&r.branch), redact(&r.file)))));
            lines.push(format!("  checker accepted: {}", evidence_line(&evidence.check, |c| format!("log entry {} verdict {}", c.entry, redact(&c.verdict)))));
            lines.push(format!("  close: {}", evidence_line(&evidence.close, |c| format!("log entry {} outcome {}", c.entry, redact(&c.outcome)))));
            lines.push(format!("  done: {}", if done { "yes" } else { "no" }));
        }
        if seen.is_empty() {
            lines.push("(none)".into());
        }
        Ok(lines.join("\n") + "\n")
    }

    pub fn export_jsonl(&self, page: &str, pass: &str) -> Result<String, Error> {
        let pass_n = self.need_pass(pass)?;
        let page = self.need_page(page)?;
        let pass_label = wfread::pass_label(pass_n);
        let evidence = wfread::read_pass(&self.wf_run, &page, pass_n);
        let mut lines = Vec::new();
        for ev in self.store.events_for_pass(&page, &pass_label)? {
            let row = json!({
                "kind": "clock",
                "event_id": ev.event_id,
                "time": redact(&ev.at),
                "slot": redact(&ev.slot),
                "action": ev.action,
                "state": state_word(&ev.state_after),
                "page": redact(&ev.page),
                "pass": redact(&ev.pass),
            });
            lines.push(row.to_string());
        }
        let work = json!({
            "kind": "work",
            "page": redact(&page),
            "pass": pass_label,
            "worker_stopped_event": self.store.latest_stop(&page, &pass_label)?.map(|s| s.0),
            "return_entry": ready_entry(&evidence.ret, |r| r.entry),
            "return_commit": ready_text(&evidence.ret, |r| redact(&r.commit)),
            "check_entry": ready_entry(&evidence.check, |c| c.entry),
            "check_verdict": ready_text(&evidence.check, |c| redact(&c.verdict)),
            "close_entry": ready_entry(&evidence.close, |c| c.entry),
            "close_outcome": ready_text(&evidence.close, |c| redact(&c.outcome)),
            "done": matches!(&evidence.close, Evidence::Ready(c) if c.outcome == "passed"),
            "evidence": if matches!(evidence.ret, Evidence::Unavailable) { "unavailable" } else { "read" },
        });
        lines.push(work.to_string());
        Ok(lines.join("\n") + "\n")
    }

    fn write(
        &mut self,
        request_id: &str,
        body: &str,
        slot: &str,
        action: &str,
        page: &str,
        pass: &str,
        state_after: &str,
        registration: Option<Registration>,
    ) -> Result<Outcome, Error> {
        let at = utc_now();
        let id = self.store.commit_event(
            NewEvent { request_id, body, slot, action, page, pass, at: &at, state_after },
            &json!({"time": at, "state": state_word(state_after)}).to_string(),
            registration,
        )?;
        Ok(Outcome { event_id: id, time: at, state: state_word(state_after).into(), replay: false })
    }

    fn replay(&self, request_id: &str, body: &str) -> Result<Option<Outcome>, Error> {
        let Some(saved) = self.store.saved(request_id)? else {
            return Ok(None);
        };
        if saved.body != body {
            return Err(Error::Conflict("request id was used for a different payload".into()));
        }
        Ok(Some(Outcome {
            event_id: saved.event_id,
            time: saved.at,
            state: state_word(&saved.state_after).into(),
            replay: true,
        }))
    }

    fn need_id(&self, request_id: &str, slot: &str) -> Result<(), Error> {
        if request_id.trim().is_empty() || slot.trim().is_empty() {
            return Err(Error::Bad("request_id and slot are required".into()));
        }
        Ok(())
    }

    fn need_page(&self, page: &str) -> Result<String, Error> {
        if !wfread::page_ok(page) {
            return Err(Error::Bad("page address is not four numeric groups".into()));
        }
        Ok(page.to_string())
    }

    fn need_pass(&self, pass: &str) -> Result<u32, Error> {
        wfread::parse_pass(pass).ok_or_else(|| Error::Bad("pass must be 1, 01, or 05.01".into()))
    }
}

fn body(parts: &[&str]) -> String {
    let mut s = String::new();
    for p in parts {
        s.push_str(p);
        s.push('\n');
    }
    s
}

pub fn clock_words(state: &str) -> String {
    match state {
        "standby" => "on clock, standby".into(),
        "working" => "on clock, working".into(),
        _ => "off clock".into(),
    }
}

fn state_word(state: &str) -> &'static str {
    match state {
        "standby" => "standby",
        "working" => "working",
        _ => "off",
    }
}

fn evidence_line<T>(ev: &Evidence<T>, ready: impl FnOnce(&T) -> String) -> String {
    match ev {
        Evidence::Ready(v) => ready(v),
        Evidence::None => "none".into(),
        Evidence::Unavailable => "evidence unavailable".into(),
    }
}

fn ready_entry<T>(ev: &Evidence<T>, f: impl FnOnce(&T) -> u64) -> Option<u64> {
    match ev {
        Evidence::Ready(v) => Some(f(v)),
        _ => None,
    }
}

fn ready_text<T>(ev: &Evidence<T>, f: impl FnOnce(&T) -> String) -> Value {
    match ev {
        Evidence::Ready(v) => Value::String(f(v)),
        Evidence::Unavailable => Value::String("evidence unavailable".into()),
        Evidence::None => Value::Null,
    }
}

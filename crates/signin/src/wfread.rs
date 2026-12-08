//! Read-only view of one page log. A missing or incomplete log is evidence unavailable.

use crate::Error;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Entry {
    pub seq: u64,
    pub kind: String,
    pub actor: String,
    pub data: Value,
}

#[derive(Clone, Debug)]
pub struct PackSeen {
    #[allow(dead_code)]
    pub entry: u64,
    pub pack_hash: String,
    pub branch: String,
    pub start: String,
}

#[derive(Clone, Debug)]
pub struct ClaimSeen {
    #[allow(dead_code)]
    pub entry: u64,
    pub actor: String,
}

#[derive(Clone, Debug)]
pub struct ReturnSeen {
    pub entry: u64,
    pub commit: String,
    pub branch: String,
    pub file: String,
}

#[derive(Clone, Debug)]
pub struct CheckSeen {
    pub entry: u64,
    pub verdict: String,
}

#[derive(Clone, Debug)]
pub struct CloseSeen {
    pub entry: u64,
    pub outcome: String,
}

#[derive(Clone, Debug)]
pub struct ReleaseSeen {
    #[allow(dead_code)]
    pub entry: u64,
}

#[derive(Clone, Debug)]
pub enum Evidence<T> {
    Ready(T),
    None,
    Unavailable,
}

pub struct PassEvidence {
    pub pack: Evidence<PackSeen>,
    pub claim: Evidence<ClaimSeen>,
    pub ret: Evidence<ReturnSeen>,
    pub check: Evidence<CheckSeen>,
    pub close: Evidence<CloseSeen>,
    #[allow(dead_code)]
    pub release: Evidence<ReleaseSeen>,
}

pub fn page_ok(page: &str) -> bool {
    let parts: Vec<&str> = page.split('.').collect();
    parts.len() == 4 && parts.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

pub fn parse_pass(raw: &str) -> Option<u32> {
    let raw = raw.trim();
    if let Some(tail) = raw.strip_prefix("05.") {
        return tail.parse().ok();
    }
    if raw.chars().all(|c| c.is_ascii_digit()) && !raw.is_empty() {
        return raw.parse().ok();
    }
    None
}

pub fn pass_label(n: u32) -> String {
    format!("05.{n:02}")
}

/// The log path, only when it stays inside the configured run folder.
pub fn log_file(wf_run: &Path, page: &str) -> Result<PathBuf, Error> {
    if !page_ok(page) {
        return Err(Error::Bad("page address is not four numeric groups".into()));
    }
    let root = std::fs::canonicalize(wf_run).unwrap_or_else(|_| wf_run.to_path_buf());
    let path = root.join("pages").join(page).join("log.jsonl");
    if path.exists() {
        let canon = std::fs::canonicalize(&path).map_err(|e| Error::Io(e.to_string()))?;
        if !canon.starts_with(&root) {
            return Err(Error::Bad("page log is outside the configured run folder".into()));
        }
        return Ok(canon);
    }
    let parent = path.parent().unwrap_or(&path);
    if let Ok(canon_parent) = std::fs::canonicalize(parent) {
        if !canon_parent.starts_with(&root) {
            return Err(Error::Bad("page log is outside the configured run folder".into()));
        }
    }
    Ok(path)
}

pub fn read_pass(wf_run: &Path, page: &str, pass: u32) -> PassEvidence {
    let path = match log_file(wf_run, page) {
        Ok(p) => p,
        Err(_) => return unavailable(),
    };
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(_) => return unavailable(),
    };
    let mut entries = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let Some(entry) = parse_entry(line) else {
            return unavailable();
        };
        entries.push(entry);
    }
    fold(&entries, pass)
}

fn unavailable() -> PassEvidence {
    PassEvidence {
        pack: Evidence::Unavailable,
        claim: Evidence::Unavailable,
        ret: Evidence::Unavailable,
        check: Evidence::Unavailable,
        close: Evidence::Unavailable,
        release: Evidence::Unavailable,
    }
}

fn parse_entry(line: &str) -> Option<Entry> {
    let v: Value = serde_json::from_str(line).ok()?;
    let seq = v.get("seq")?.as_u64()?;
    let kind = v.get("kind")?.as_str()?.to_string();
    let actor = v.get("actor")?.as_str()?.to_string();
    let data = v.get("data")?.clone();
    if !data.is_object() {
        return None;
    }
    Some(Entry { seq, kind, actor, data })
}

fn pass_of(data: &Value) -> Option<u32> {
    match data.get("pass")? {
        Value::Number(n) => n.as_u64().map(|n| n as u32),
        Value::String(s) => parse_pass(s),
        _ => None,
    }
}

fn text_field(data: &Value, key: &str) -> Option<String> {
    let s = data.get(key)?.as_str()?.trim();
    if s.is_empty() { None } else { Some(s.to_string()) }
}

fn fold(entries: &[Entry], pass: u32) -> PassEvidence {
    let mut pack = Evidence::None;
    let mut claim = Evidence::None;
    let mut ret = Evidence::None;
    let mut check = Evidence::None;
    let mut close = Evidence::None;
    let mut release = Evidence::None;
    let mut claimed = false;
    for e in entries {
        if e.kind == "release" {
            release = Evidence::Ready(ReleaseSeen { entry: e.seq });
            continue;
        }
        if pass_of(&e.data) != Some(pass) {
            continue;
        }
        match e.kind.as_str() {
            "pack" => {
                pack = match (text_field(&e.data, "pack_hash"), text_field(&e.data, "branch"), text_field(&e.data, "start")) {
                    (Some(pack_hash), Some(branch), Some(start)) => Evidence::Ready(PackSeen { entry: e.seq, pack_hash, branch, start }),
                    _ => Evidence::Unavailable,
                };
            }
            "claim" => {
                claimed = true;
                claim = Evidence::Ready(ClaimSeen { entry: e.seq, actor: e.actor.clone() });
            }
            "withdraw" => {
                claimed = false;
                claim = Evidence::None;
            }
            "return" => {
                ret = match (text_field(&e.data, "commit"), text_field(&e.data, "branch"), text_field(&e.data, "file")) {
                    (Some(commit), Some(branch), Some(file)) => Evidence::Ready(ReturnSeen { entry: e.seq, commit, branch, file }),
                    _ => Evidence::Unavailable,
                };
            }
            "check" => {
                check = match text_field(&e.data, "verdict") {
                    Some(verdict) if verdict == "pass" => Evidence::Ready(CheckSeen { entry: e.seq, verdict }),
                    Some(_) => Evidence::None,
                    None => Evidence::Unavailable,
                };
            }
            "close" => {
                close = match text_field(&e.data, "outcome") {
                    Some(outcome) => Evidence::Ready(CloseSeen { entry: e.seq, outcome }),
                    None => Evidence::Unavailable,
                };
            }
            _ => {}
        }
    }
    if !claimed {
        if !matches!(claim, Evidence::Unavailable) {
            claim = Evidence::None;
        }
    }
    PassEvidence { pack, claim, ret, check, close, release }
}

pub fn same_pack(seen: &PackSeen, pack_hash: &str, branch: &str, start: &str) -> Result<(), Error> {
    if seen.pack_hash != pack_hash {
        return Err(Error::Mismatch { field: "pack_hash", detail: "pack_hash does not match the wf pack".into() });
    }
    if seen.branch != branch {
        return Err(Error::Mismatch { field: "branch", detail: "branch does not match the wf pack".into() });
    }
    if seen.start != start {
        return Err(Error::Mismatch { field: "start", detail: "start does not match the wf pack".into() });
    }
    Ok(())
}

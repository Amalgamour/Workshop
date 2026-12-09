//! Views. Every file in a page folder except log.jsonl is printed here from the log.
//! Templates are fixed text built into the binary; only the tool fills them.

use crate::addr::{band_head, page_kind, PageKind};
use crate::chars::{escape_line, escape_text};
use crate::log::{sha, short, Res};
use crate::page::{s, Page, Pass, FACES};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;

pub const T_PACK: &str = include_str!("../templates/pack.txt");
pub const T_PROMPT: &str = include_str!("../templates/prompt.txt");
pub const T_AGENTS: &str = include_str!("../templates/agents.txt");
pub const T_RETURN: &str = include_str!("../templates/return.txt");
pub const T_CLOSE: &str = include_str!("../templates/close.txt");
/// v1: the 8eb1fdb text, used when a pack entry has no template version.
pub const T_PROMPT_V1: &str = include_str!("../templates/v1/prompt.txt");
pub const T_AGENTS_V1: &str = include_str!("../templates/v1/agents.txt");
pub const T_RETURN_V1: &str = include_str!("../templates/v1/return.txt");
/// v3 (Director t378u): AGENTS.md holds nothing pass-specific, so one released copy can serve
/// later passes; PROMPT.md names the AGENTS.md it goes with and its hash. Return is the v2 text.
pub const T_AGENTS_V3: &str = include_str!("../templates/v3/agents.txt");
pub const T_PROMPT_V3: &str = include_str!("../templates/v3/prompt.txt");
/// The one paste for a builder on Matthew's Windows machine (t400u, t401u). A view, not hashed.
pub const T_BUILDER_V3: &str = include_str!("../templates/v3/builder.txt");
/// v4 (t416u): the v3 agents and prompt, and a return that asks for a design review line.
pub const T_RETURN_V4: &str = include_str!("../templates/v4/return.txt");
/// v5 (why-first trial): its own agents and prompt, and a return with why, status, did, issues, and pack review.
pub const T_AGENTS_V5: &str = include_str!("../templates/v5/agents.txt");
pub const T_PROMPT_V5: &str = include_str!("../templates/v5/prompt.txt");
pub const T_RETURN_V5: &str = include_str!("../templates/v5/return.txt");
/// Version written into new pack entries. Missing or "1" means v1 (8eb1fdb).
/// Q6: after 5 closed why-first packs, Prima shows the rollup to Matthew. This candidate does not count them.
pub const TEMPLATE_VER: &str = "5";
pub const AXIOMS: &str = include_str!("../docs/AXIOMS.md");
pub const DESIGN: &str = include_str!("../docs/DESIGN.md");
/// The kit rules (roles, commands, checker notes): link 4 of a v3 AGENTS.md.
pub const KIT_AGENTS: &str = include_str!("../AGENTS.md");

/// Agents, prompt and return templates for one pack.
/// Only a missing field or the string "1" mean v1; only the string "2" means v2; "3" means v3; "4" means v4; "5" means v5.
/// Any other value is refused, and the message names the page and the pack entry.
pub fn packed_templates(pk: &Value, addr: &str) -> Res<(&'static str, &'static str, &'static str)> {
    let seq = pk.get("seq").and_then(|v| v.as_u64());
    let loc = match seq {
        Some(n) => format!(" (page {addr}, entry {n})"),
        None => format!(" (page {addr})"),
    };
    match pk.as_object().and_then(|m| m.get("templates")) {
        None => Ok((T_AGENTS_V1, T_PROMPT_V1, T_RETURN_V1)),
        Some(Value::String(s)) if s == "1" => Ok((T_AGENTS_V1, T_PROMPT_V1, T_RETURN_V1)),
        Some(Value::String(s)) if s == "2" => Ok((T_AGENTS, T_PROMPT, T_RETURN)),
        Some(Value::String(s)) if s == "3" => Ok((T_AGENTS_V3, T_PROMPT_V3, T_RETURN)),
        Some(Value::String(s)) if s == "4" => Ok((T_AGENTS_V3, T_PROMPT_V3, T_RETURN_V4)),
        Some(Value::String(s)) if s == "5" => Ok((T_AGENTS_V5, T_PROMPT_V5, T_RETURN_V5)),
        Some(v) => Err(format!("unknown template version {v}{loc}")),
    }
}

/// Fill `{{key}}` slots. Refuses if a slot is left empty or unknown.
pub fn fill(t: &str, vals: &[(&str, String)]) -> Res<String> {
    let mut out = t.to_string();
    for (k, v) in vals {
        out = out.replace(&format!("{{{{{k}}}}}"), v);
    }
    match out.find("{{") {
        Some(i) => Err(format!("template slot left unfilled: {}", &out[i..out[i..].find("}}").map(|j| i + j + 2).unwrap_or(out.len())])),
        None => Ok(out),
    }
}

pub fn pass_name(p: &Page, nn: u32) -> String {
    format!("{}.05.{nn:02}", p.addr)
}

pub fn jobs(f: &serde_json::Map<String, Value>) -> Vec<(String, String)> {
    // Q2: a job string may include `reason: ...`. The clause stays in the string. Card types are not seated.
    f.iter().filter(|(k, _)| k.len() == 3 && k.starts_with('w')).map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string())).collect()
}

fn jobs_text(f: &serde_json::Map<String, Value>) -> String {
    jobs(f).iter().map(|(k, v)| format!("  {k}: {v}")).collect::<Vec<_>>().join("\n")
}

/// The values every pass template shares, read from the pack event.
fn pass_vals(p: &Page, x: &Pass) -> Vec<(&'static str, String)> {
    let pk = x.pack.as_ref().cloned().unwrap_or(Value::Null);
    let f = &x.fields;
    let g = |k: &str| f.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    vec![
        ("pass", pass_name(p, x.nn)),
        ("addr", p.addr.clone()),
        ("nn", format!("{:02}", x.nn)),
        ("dir", format!("pages/{}/05.{:02}", p.addr, x.nn)),
        ("pack_hash", s(&pk, "pack_hash")),
        ("seq", pk["seq"].to_string()),
        ("time", s(&pk, "time")),
        ("repo", g("repo")),
        ("start", s(&pk, "start")),
        ("branch", s(&pk, "branch")),
        ("return_file", s(&pk, "return_file")),
        ("jobs", jobs_text(f)),
        ("may_touch", g("may touch")),
        ("checks", g("checks")),
        ("stop_if", g("stop if")),
        ("done_when", s(&pk, "done_when")),
        ("axioms", g("axioms")),
        ("src01", s(&pk["sources"], "01")),
        ("src_axioms", s(&pk["sources"], "axioms")),
        ("src_design", s(&pk["sources"], "design")),
        ("face01", s(&pk, "face01")),
        ("agents_file", agents_file(p, x)),
        ("links", links_text(&pk)),
        ("remote", { let r = s(&pk, "remote"); if r.is_empty() { "<repo url>".into() } else { escape_line(&r) } }),
        ("kit_branch", { let k = s(&pk, "kit_branch"); if k.is_empty() { "<kit branch>".into() } else { escape_line(&k) } }),
        ("agents_hash", recorded_hash(&pk, "agents_hash").map(|h| hash12(&h)).unwrap_or_default()),
        ("agents_note", agents_from(&pk).map(|f| format!(", reused from {}", escape_line(&f))).unwrap_or_default()),
    ]
}

/// The kit documents a link may name, as built into this wf.
fn kit_doc(name: &str) -> Option<&'static str> {
    match name {
        "docs/AXIOMS.md" => Some(AXIOMS),
        "docs/DESIGN.md" => Some(DESIGN),
        "AGENTS.md" => Some(KIT_AGENTS),
        _ => None,
    }
}

/// Face `face`'s text just after log entry `seq`, if entry `seq` wrote that face.
fn face_text_at(p: &Page, face: &str, seq: u64) -> Option<String> {
    let mut text = None::<String>;
    let mut hit = false;
    for e in p.events.iter().filter(|e| e.seq <= seq && e.kind == "face" && s(&e.data, "face") == face) {
        let t = text.get_or_insert_with(String::new);
        if s(&e.data, "mode") == "append" {
            t.push_str(&format!("- [{}] {} ({}, entry {})\n", s(&e.data, "section"), s(&e.data, "text").trim(), e.actor, e.seq));
        } else {
            *t = s(&e.data, "text");
        }
        hit = e.seq == seq;
    }
    if hit { text } else { None }
}

/// The connections a v3 AGENTS.md points to (Director t379u), each with its target's sha256 now.
pub fn pack_links(p: &Page) -> Res<Value> {
    let f01 = p.faces.get("01").ok_or("refused: face 01 (the agents card) is empty")?;
    // "path" is the pinned location (named in refusals); "source" says what it is (t386u table).
    let face = json!({"n": 1, "kind": "face", "face": "01", "entry": f01.seq, "source": "face 01, goal and done-when",
        "path": format!("pages/{}/log.jsonl entry {}, face 01 v{} text (01.md is its view)", p.addr, f01.seq, f01.version),
        "sha": f01.hash()});
    let kit = |n: u64, doc: &str, what: &str| json!({"n": n, "kind": "kit", "doc": doc, "source": what, "path": format!("kit {doc}"), "sha": sha(kit_doc(doc).unwrap_or(""))});
    Ok(json!([face, kit(2, "docs/AXIOMS.md", "AXIOMS.md, the nine axioms in full"), kit(3, "docs/DESIGN.md", "DESIGN.md, pages, faces, passes and roles"),
        kit(4, "AGENTS.md", "kit AGENTS.md, roles and commands")]))
}

/// The sha256 a link's target has now, or None when the target is missing or unknown.
fn link_target(p: &Page, l: &Value) -> Option<String> {
    match l["kind"].as_str()? {
        "face" => face_text_at(p, l["face"].as_str()?, l["entry"].as_u64()?).map(|t| sha(&t)),
        "kit" => kit_doc(l["doc"].as_str()?).map(sha),
        _ => None,
    }
}

fn link_label(i: usize, l: &Value) -> (String, String) {
    let n = match &l["n"] {
        Value::Number(n) => n.to_string(),
        Value::Null => (i + 1).to_string(),
        v => v.to_string(),
    };
    (escape_line(&n), escape_line(l["path"].as_str().unwrap_or("?")))
}

/// One table cell: escaped, with `|` written as `\|` so a field cannot add a column.
fn cell(t: &str) -> String {
    escape_line(t).replace('|', "\\|")
}

/// The Connections table of a v3 AGENTS.md (t386u), printed from the pack entry's link data.
fn links_text(pk: &Value) -> String {
    match pk.get("links").and_then(|v| v.as_array()) {
        None => "none recorded".into(),
        Some(a) => {
            let mut rows = vec!["| # | Source | Pinned location | Expected sha256 |".to_string(), "|---|---|---|---|".to_string()];
            for (i, l) in a.iter().enumerate() {
                let (n, _) = link_label(i, l);
                rows.push(format!(
                    "| {} | {} | {} | `{}` |",
                    n.replace('|', "\\|"),
                    cell(l["source"].as_str().unwrap_or("?")),
                    cell(l["path"].as_str().unwrap_or("?")),
                    cell(l["sha"].as_str().unwrap_or("?"))
                ));
            }
            rows.join("\n")
        }
    }
}

/// Links of one pass whose target is missing or no longer hashes as recorded:
/// (label, path, true when the target is a kit rule file that exists but changed).
fn broken_links(p: &Page, pk: &Value) -> Vec<(String, String, bool)> {
    let Some(v) = pk.as_object().and_then(|m| m.get("links")) else { return vec![] };
    let Some(a) = v.as_array() else { return vec![("?".into(), "links is not a list".into(), false)] };
    a.iter()
        .enumerate()
        .filter_map(|(i, l)| {
            let now = link_target(p, l);
            if now.is_some() && now.as_deref() == l["sha"].as_str() {
                return None;
            }
            let rule_changed = now.is_some() && l["kind"] == "kit";
            let (n, path) = link_label(i, l);
            Some((n, path, rule_changed))
        })
        .collect()
}

/// Closed and withdrawn are final. A pass is live only while it can still run.
fn live_pass(x: &Pass) -> bool {
    x.tail != "closed" && x.tail != "withdrawn"
}

/// One line per live pass locked under t381u (a kit rule file changed mid pass), for status and observe.
/// A withdrawn pass is final, so a later rule change is not a lock on it.
pub fn rule_locks(p: &Page) -> Vec<String> {
    let mut out = Vec::new();
    for x in p.passes.values().filter(|x| live_pass(x)) {
        let Some(pk) = &x.pack else { continue };
        for (n, path, rule_changed) in broken_links(p, pk) {
            if rule_changed {
                out.push(format!(
                    "05.{:02} locked: rule file link {n} ({path}) changed mid pass (t381u). It stays locked until the original kit returns (the wf built with the pinned rule files).",
                    x.nn
                ));
            }
        }
    }
    out
}

/// The pass whose released AGENTS.md this pack reuses (Director t378u), if any.
/// A field that is not a string reads as "", which names no pass.
pub fn agents_from(pk: &Value) -> Option<String> {
    pk.as_object().and_then(|m| m.get("agents_from")).map(|v| v.as_str().unwrap_or("").to_string())
}

/// The AGENTS.md this pass was given: its own, or the released one it reuses.
pub fn agents_file(p: &Page, x: &Pass) -> String {
    match x.pack.as_ref().and_then(agents_from) {
        Some(f) => format!("pages/{}/{}/AGENTS.md", p.addr, escape_line(&f)),
        None => format!("pages/{}/05.{:02}/AGENTS.md", p.addr, x.nn),
    }
}

/// The latest released AGENTS.md on the page apart from pass `skip`, by pack entry:
/// (the pass that printed it, its recorded hash). Packs before t373u have no hash and are not candidates.
pub fn latest_agents(p: &Page, skip: u32) -> Option<(String, String)> {
    p.passes
        .values()
        .filter(|x| x.nn != skip)
        .filter_map(|x| x.pack.as_ref().map(|pk| (x, pk)))
        .filter_map(|(x, pk)| recorded_hash(pk, "agents_hash").map(|h| (pk["seq"].as_u64().unwrap_or(0), x, pk, h)))
        .max_by_key(|t| t.0)
        .map(|(_, x, pk, h)| (agents_from(pk).unwrap_or_else(|| format!("05.{:02}", x.nn)), h))
}

/// Why a reuse pointer cannot stand, or None. The named pass must have been packed earlier,
/// must have printed its own AGENTS.md, and must have recorded the same hash.
fn reuse_fault(p: &Page, x: &Pass, pk: &Value) -> Option<String> {
    let from = agents_from(pk)?;
    let mine = recorded_hash(pk, "agents_hash");
    let src = from.strip_prefix("05.").filter(|d| d.len() == 2 && d.bytes().all(|b| b.is_ascii_digit())).and_then(|d| d.parse::<u32>().ok());
    let why = match src.and_then(|n| p.passes.get(&n)) {
        None => "no such pass".to_string(),
        Some(y) if y.nn == x.nn => "a pass cannot reuse its own file".to_string(),
        Some(y) => match &y.pack {
            None => "that pass was never packed".to_string(),
            Some(ypk) if ypk["seq"].as_u64().unwrap_or(0) >= pk["seq"].as_u64().unwrap_or(0) => "that pass was packed later".to_string(),
            Some(ypk) if agents_from(ypk).is_some() => "that pass reuses a file itself".to_string(),
            Some(ypk) => match (recorded_hash(ypk, "agents_hash"), mine) {
                (Some(a), Some(b)) if a == b => return None,
                (Some(a), Some(b)) => format!("that pass recorded {}, this pack {}", hash12(&a), hash12(&b)),
                (None, _) => "that pass recorded no hash".to_string(),
                (_, None) => "this pack recorded no hash".to_string(),
            },
        },
    };
    Some(format!("AGENTS.md for pass 05.{:02} is invalid: bad reuse of {} ({why})", x.nn, escape_line(&from)))
}

pub fn prompt(p: &Page, x: &Pass) -> Res<String> {
    let pk = x.pack.as_ref().cloned().unwrap_or(Value::Null);
    let (_, tmpl, _) = packed_templates(&pk, &p.addr)?;
    fill(tmpl, &pass_vals(p, x))
}

pub fn agents(p: &Page, x: &Pass) -> Res<String> {
    let pk = x.pack.as_ref().cloned().unwrap_or(Value::Null);
    let (tmpl, _, _) = packed_templates(&pk, &p.addr)?;
    fill(tmpl, &pass_vals(p, x))
}

pub fn return_template(p: &Page, x: &Pass) -> Res<String> {
    let pk = x.pack.as_ref().cloned().unwrap_or(Value::Null);
    let (_, _, tmpl) = packed_templates(&pk, &p.addr)?;
    let mut v = pass_vals(p, x);
    let ver5 = pk.get("templates").and_then(|v| v.as_str()) == Some("5");
    let lines = if ver5 {
        jobs(&x.fields)
            .iter()
            .map(|(k, j)| {
                format!(
                    "{k}: {j}\n  why: <Why do you think this task exists? Answer against pack axioms>\n  status: <done | partly-done | declined | need | blocked>\n  did: <files, SHAs, or none>\n  issues: <problems, or none>"
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        jobs(&x.fields).iter().map(|(k, j)| format!("{k}: <done | need | blocked> - {j}")).collect::<Vec<_>>().join("\n")
    };
    v.push(("job_lines", lines));
    fill(tmpl, &v)
}

fn face_text(p: &Page, f: &str) -> String {
    p.faces.get(f).map(|x| x.text.clone()).unwrap_or_default()
}

fn face_head(p: &Page, f: &str, name: &str) -> String {
    let v = match p.faces.get(f) {
        Some(x) => format!("v{} (entry {}, hash {})", x.version, x.seq, short(&x.hash())),
        None if ["00", "03", "05"].contains(&f) => "built fresh from the log".into(),
        None => "empty".into(),
    };
    format!("# {f} {name}: {}\nView printed by wf from log.jsonl. Do not edit. Version: {v}\n\n", p.addr)
}

fn face05(p: &Page) -> String {
    let mut o = face_head(p, "05", "work");
    for x in p.passes.values() {
        o += &format!("## 05.{:02}  tail: {}  claim: {}\n", x.nn, x.tail, x.claim.as_deref().unwrap_or("-"));
        if let Some(pk) = &x.pack {
            o += &format!("pack: {} (see 05.{:02}/PACK.md)\n", s(pk, "pack_hash"), x.nn);
        } else {
            o += "draft fields:\n";
            for (k, v) in &x.fields {
                o += &format!("  {k}: {}\n", v.as_str().unwrap_or(""));
            }
        }
        for (seq, why) in &x.refusals {
            o += &format!("return refused (entry {seq}): {}\n", escape_line(&why));
        }
        if let Some(r) = &x.ret {
            o += &format!("return: {} at {} (hash {})\n", s(r, "file"), s(r, "commit"), short(&s(r, "hash")));
            let git = git_changed_text(r);
            if !git.is_empty() {
                o += &format!("git: {git}\n");
            }
            o += &format!("```\n{}\n```\n", escape_text(s(r, "text").trim_end()));
        }
        if let Some((who, c)) = &x.check {
            o += &format!("check by {who}: verdict {}\n{}", s(c, "verdict"), escape_text(&s(c, "report")));
        }
        if let Some((who, seq, d)) = &x.signoff {
            o += &format!("signed off: {who} at entry {seq}, outcome {}\n", s(d, "outcome"));
        }
        if let Some(c) = &x.close {
            o += &format!("```\n{}```\n", escape_text(&s(c, "record")));
        }
        o += "\n";
    }
    o
}

const WO_SECTIONS: [&str; 8] = [
    "1 authority",
    "2 frame",
    "3 claim",
    "4 return",
    "5 check",
    "6 signoff",
    "7 close",
    "8 notes",
];

fn wo_words(x: &Pass) -> String {
    match x.fields.get("words").and_then(|v| v.as_str()) {
        Some(w) if !w.trim().is_empty() => w.trim().to_string(),
        _ => "words: not quoted; grant ref only".into(),
    }
}

fn wo_notes(p: &Page, nn: u32, after_seq: u64, through_seq: u64) -> String {
    let mut lines = Vec::new();
    for e in &p.events {
        if e.seq <= after_seq || e.seq > through_seq {
            continue;
        }
        let pass = e.data.get("pass").and_then(|v| v.as_u64()).map(|n| n as u32);
        let on_pass = pass == Some(nn);
        let kind = e.kind.as_str();
        let row = match kind {
            "face" if s(&e.data, "face") == "06" => Some(format!("entry {} face 06 ({}): {}", e.seq, e.actor, escape_line(s(&e.data, "text").trim()))),
            "return-refused" if on_pass => {
                let why = s(&e.data, "why");
                Some(format!("entry {} return refused: {}", e.seq, escape_line(&why)))
            }
            "elevate" if on_pass => {
                let item = s(&e.data, "item");
                Some(format!("entry {} elevate by {}: {}", e.seq, escape_line(&e.actor), escape_line(&item)))
            }
            "finding" => {
                let text = s(&e.data, "text");
                Some(format!("entry {} finding ({}): {}", e.seq, escape_line(&e.actor), escape_line(&text)))
            }
            _ if on_pass && matches!(kind, "issue" | "lockout" | "release") => {
                Some(format!("entry {} {} ({})", e.seq, kind, escape_line(&e.actor)))
            }
            _ => None,
        };
        if let Some(row) = row {
            lines.push(row);
        }
    }
    if lines.is_empty() {
        "none in this window".into()
    } else {
        lines.join("\n")
    }
}

/// One pass as WORK-ORDER.md (PASS-RECORD-t436u.md §5). Read-only render from the log.
pub fn work_order(p: &Page, x: &Pass) -> String {
    let mut o = format!(
        "# WORK-ORDER {}.05.{:02}\nView printed by wf from log.jsonl. Do not edit.\n\n",
        p.addr, x.nn
    );
    let prev_close = p.passes.values().filter(|p| p.nn < x.nn && p.tail == "closed").map(|p| p.last_seq).max().unwrap_or(0);
    let end_seq = if x.tail == "closed" {
        x.last_seq
    } else {
        p.events.last().map(|e| e.seq).unwrap_or(x.last_seq)
    };
    for title in WO_SECTIONS {
        o += &format!("## {title}\n");
        match title {
            "1 authority" => {
                o += &format!("{}\n", wo_words(x));
                o += &format!("grant: {} ({})\n", p.grant.join(", "), p.grant_refs.join(", "));
                o += &format!("prime: {}  person: {}\n", escape_line(&p.prime), escape_line(&p.person));
            }
            "2 frame" => {
                if let Some(pk) = &x.pack {
                    o += &format!("pack entry {}  hash {}  locked at pack\n", pk["seq"], short(&s(pk, "pack_hash")));
                    o += &format!("outcome: {}\noverview: {}\n", s(pk, "outcome"), s(pk, "overview"));
                    o += &format!("done when: {}\nchecks: {}\n", s(pk, "done_when"), g_field(x, "checks"));
                    o += &format!(
                        "PACK.md and PROMPT.md: see 05.{:02}/; agents_hash {} prompt_hash {}\n",
                        x.nn,
                        hash12(&recorded_hash(pk, "agents_hash").unwrap_or_default()),
                        hash12(&recorded_hash(pk, "prompt_hash").unwrap_or_default())
                    );
                } else if x.tail == "draft" || !x.fields.is_empty() {
                    o += "draft fields (not yet packed):\n";
                    for (k, v) in &x.fields {
                        o += &format!("  {k}: {}\n", v.as_str().unwrap_or(""));
                    }
                } else {
                    o += "not yet\n";
                }
            }
            "3 claim" => match &x.claim {
                Some(c) => o += &format!("builder: {} (claim recorded)\n", escape_line(c)),
                None => o += "not yet\n",
            },
            "4 return" => {
                if let Some(r) = &x.ret {
                    o += &format!(
                        "file: {}  commit: {}  hash: {}\n",
                        s(r, "file"),
                        s(r, "commit"),
                        short(&s(r, "hash"))
                    );
                    o += &format!("```\n{}\n```\n", escape_text(s(r, "text").trim_end()));
                } else {
                    o += "not yet\n";
                }
            }
            "5 check" => {
                if let Some((who, c)) = &x.check {
                    o += &format!("checker: {}  verdict: {}\n{}\n", escape_line(who), s(c, "verdict"), escape_text(&s(c, "report")));
                } else {
                    o += "not yet\n";
                }
            }
            "6 signoff" => {
                if let Some((who, seq, d)) = &x.signoff {
                    o += &format!(
                        "signed off: {} at entry {}  outcome: {}\n",
                        escape_line(who),
                        seq,
                        s(d, "outcome")
                    );
                } else {
                    o += "not yet\n";
                }
            }
            "7 close" => {
                if let Some(c) = &x.close {
                    o += &format!("```\n{}```\n", escape_text(&s(c, "record")));
                } else {
                    o += "not yet\n";
                }
            }
            "8 notes" => {
                o += &wo_notes(p, x.nn, prev_close, end_seq);
                o += "\n";
            }
            _ => o += "not yet\n",
        }
        o += "\n";
    }
    o
}

fn g_field(x: &Pass, k: &str) -> String {
    x.fields.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string()
}

fn face00(p: &Page) -> String {
    let mut o = face_head(p, "00", "stamp");
    o += &format!("title:   {}\nperson:  {}\nprime:   {} (since entry {})\nprevious primes:\n", p.title, p.person, p.prime, p.primes.last().map(|x| x.1).unwrap_or(0));
    for (n, a, b) in &p.primes[..p.primes.len().saturating_sub(1)] {
        o += &format!("  - {n}: entries {a}-{b}\n");
    }
    o += &format!("grant:   {} (from {})\n", p.grant.join(", "), p.grant_refs.join(", "));
    o += &format!("log:     {} entries, head {}\n", p.events.len(), short(&p.head));
    // BandHead is PP00 at or above 0100 (src/addr.rs page_kind). Any other page stays as the stamp above.
    if split_addr(&p.addr).is_some_and(|(_, n)| page_kind(n) == PageKind::BandHead) {
        o += "type: band\n";
        o += &band_contents(p);
    }
    o
}

/// `DD.SS.BB` and the page number of a work address. Nothing else counts as a page folder.
fn split_addr(addr: &str) -> Option<(String, u16)> {
    let mut parts = addr.split('.');
    let desk = parts.next()?;
    let shelf = parts.next()?;
    let book = parts.next()?;
    let page = parts.next()?;
    if parts.next().is_some() || desk.len() != 2 || shelf.len() != 2 || book.len() != 2 || page.len() != 4 {
        return None;
    }
    if !addr.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return None;
    }
    Some((format!("{desk}.{shelf}.{book}"), page.parse().ok()?))
}

/// Pages of this band, read from the run folder's pages directory at print time.
/// Each line is the address and the state that page's log already has.
/// The log has no dropped state (retire is page 0409); this does not invent one.
fn band_contents(p: &Page) -> String {
    let mut lines = Vec::new();
    let Some((prefix, door)) = split_addr(&p.addr) else {
        return "contents:\n".into();
    };
    let Some(pages) = p.dir.parent() else {
        return "contents:\n".into();
    };
    if let Ok(rd) = fs::read_dir(pages) {
        for ent in rd.flatten() {
            let path = ent.path();
            if !path.is_dir() {
                continue;
            }
            let name = ent.file_name().to_string_lossy().into_owned();
            let Some((band, n)) = split_addr(&name) else { continue };
            if band != prefix || band_head(n) != Some(door) {
                continue;
            }
            let (addr, state) = folder_state(&path, &name);
            lines.push(format!("  {addr}  {state}"));
        }
    }
    lines.sort();
    let mut o = String::from("contents:\n");
    for line in lines {
        o.push_str(&line);
        o.push('\n');
    }
    o
}

/// Address from the log when it loaded, otherwise the folder name. State from that log.
fn folder_state(dir: &Path, folder: &str) -> (String, String) {
    if !dir.join("log.jsonl").is_file() {
        return (folder.to_string(), "unreadable: no log.jsonl".into());
    }
    match Page::load(dir) {
        Err(why) => (folder.to_string(), format!("unreadable: {}", escape_line(&why))),
        Ok(p) if p.events.is_empty() => (folder.to_string(), "unreadable: the log is empty (no init entry)".into()),
        Ok(p) => {
            let shown = escape_line(if p.addr.is_empty() { folder } else { p.addr.as_str() });
            (shown, log_state(&p))
        }
    }
}

/// Halt, else the newest live pass's tail, else `closed` if any pass closed,
/// else `withdrawn` when every pass is withdrawn, else `init`.
/// Live means not closed and not withdrawn. The words are tails and entry kinds
/// the log already folded. Not `dropped`. `withdrawn` is that leftover tail:
/// the page has no live pass and no closed pass.
fn log_state(p: &Page) -> String {
    if p.halt.is_some() {
        return "halted".into();
    }
    if let Some(x) = p.passes.values().filter(|x| live_pass(x)).max_by_key(|x| x.nn) {
        return x.tail.clone();
    }
    if p.passes.values().any(|x| x.tail == "closed") {
        return "closed".into();
    }
    if p.passes.values().any(|x| x.tail == "withdrawn") {
        return "withdrawn".into();
    }
    "init".into()
}

fn face03(p: &Page) -> String {
    let mut o = face_head(p, "03", "menu");
    let names = ["stamp", "agents card", "pseudo code", "menu", "dev space", "work", "prime notes", "labs", "connections"];
    for (i, f) in FACES.iter().enumerate() {
        let st = match *f {
            "05" => p.passes.values().map(|x| format!("05.{:02} {}", x.nn, x.tail)).collect::<Vec<_>>().join(", "),
            "00" | "03" => "printed by wf".into(),
            _ => p.faces.get(*f).map(|x| format!("v{}", x.version)).unwrap_or("empty".into()),
        };
        o += &format!("{f} {:<12} {}\n", names[i], st);
    }
    o
}

/// Every view file of the page: relative path -> text.
pub fn views(p: &Page) -> Res<BTreeMap<String, String>> {
    let mut m = BTreeMap::new();
    m.insert("00.md".into(), face00(p));
    for (f, n) in [("01", "agents card"), ("02", "pseudo code"), ("04", "dev space"), ("06", "prime notes"), ("08", "connections")] {
        m.insert(format!("{f}.md"), face_head(p, f, n) + &face_text(p, f));
    }
    m.insert("03.md".into(), face03(p));
    m.insert("05.md".into(), face05(p));
    m.insert("07.md".into(), face_head(p, "07", "labs") + "Labs are not built in wf v0.\n");
    for x in p.passes.values() {
        if let Some(pk) = &x.pack {
            let d = format!("05.{:02}/", x.nn);
            m.insert(d.clone() + "PACK.md", s(pk, "pack_text"));
            m.insert(d.clone() + "PROMPT.md", prompt(p, x)?);
            if agents_from(pk).is_none() {
                m.insert(d.clone() + "AGENTS.md", agents(p, x)?);
            }
            if s(pk, "templates") == "3" || s(pk, "templates") == "4" || s(pk, "templates") == "5" {
                m.insert(d.clone() + "BUILDER-PROMPT.md", fill(T_BUILDER_V3, &pass_vals(p, x))?);
            }
            m.insert(d.clone() + "RETURN-TEMPLATE.md", return_template(p, x)?);
            m.insert(d + "WORK-ORDER.md", work_order(p, x));
        }
    }
    Ok(m)
}

/// Pass views whose released text is pinned by a sha256 in the pack entry (Director t373u).
pub const HASHED: [(&str, &str); 2] = [("AGENTS.md", "agents_hash"), ("PROMPT.md", "prompt_hash")];

/// The hash a pack entry recorded for one released file. None: the entry has no such
/// field (packed before t373u). A field that is not a string can match no text.
pub fn recorded_hash(pk: &Value, key: &str) -> Option<String> {
    pk.as_object().and_then(|m| m.get(key)).map(|v| v.as_str().unwrap_or("").to_string())
}

/// The first 12 characters of a recorded hash, escaped (a forged field may hold anything).
pub fn hash12(h: &str) -> String {
    escape_line(&h.chars().take(12).collect::<String>())
}

fn hash_invalid(file: &str, nn: u32, detail: String) -> String {
    format!("{file} for pass 05.{nn:02} is invalid: hash mismatch ({detail})")
}

/// The template label of a pack entry when it is "2", "3" or "4": packs that must carry hashes.
pub fn hashed_label(pk: &Value) -> Option<&str> {
    pk.get("templates").and_then(|v| v.as_str()).filter(|v| *v == "2" || *v == "3" || *v == "4")
}

/// Why a pack entry that must carry its hashes does not (Tester downgrade hole). A v2 or v3 pack
/// is written only by wf at t373u or later, so a missing hash there is a stripped hash, not an old page.
fn missing_hash_fault(x: &Pass, pk: &Value) -> Option<String> {
    let ver = hashed_label(pk)?;
    let entry = pk["seq"].to_string();
    if HASHED.iter().any(|(_, k)| recorded_hash(pk, k).is_none()) {
        return Some(format!("05.{:02}: pack entry {entry} (templates {ver}) has no hash recorded: invalid", x.nn));
    }
    let has = |k: &str| pk.as_object().is_some_and(|m| m.contains_key(k));
    if (ver == "3" || ver == "4") && !has("links") && !has("agents_from") {
        return Some(format!("05.{:02}: pack entry {entry} (templates {ver}) has no links recorded: invalid", x.nn));
    }
    None
}

/// A file named NN/AGENTS.md left in the folder of a pass that reuses another pass's file.
/// wf did not print it and never deletes it; verify names it so a person can.
pub fn stray_agents(p: &Page) -> Vec<String> {
    p.passes
        .values()
        .filter_map(|x| x.pack.as_ref().and_then(agents_from).map(|f| (x.nn, f)))
        .filter(|(nn, _)| fs::symlink_metadata(p.dir.join(format!("05.{nn:02}/AGENTS.md"))).is_ok())
        .map(|(nn, f)| format!(
            "warning: 05.{nn:02}/AGENTS.md is on disk, but 05.{nn:02} reuses {}/AGENTS.md. wf did not print it, does not check it, and will not delete it; remove it by hand if nobody needs it.",
            escape_line(&f)
        ))
        .collect()
}

/// Released files this wf would print differently from the hash recorded at pack
/// (a template changed after release). Built from the log only. Every view reprint is
/// refused while one is listed: wf never rewrites what a worker was given.
pub fn hash_faults(p: &Page) -> Res<Vec<String>> {
    let mut out = Vec::new();
    for x in p.passes.values() {
        let Some(pk) = &x.pack else { continue };
        if let Some(f) = missing_hash_fault(x, pk) {
            out.push(f);
        }
        if let Some(f) = reuse_fault(p, x, pk) {
            out.push(f);
        }
        // Mid-pass only. A withdrawn pass is final, so a later link change is not a fault.
        // missing_hash_fault, reuse_fault, and the HASHED loop below still run for it.
        if live_pass(x) {
            for (n, path, rule_changed) in broken_links(p, pk) {
                if rule_changed {
                    // Director t381u: "It never changes mid pass only after review and before a new draft starts".
                    // t382u: "Design never is updated during work." Rule and design files are frozen while a
                    // pass is open; refinement happens only between passes. So this is a strict lock.
                    out.push(format!(
                        "AGENTS.md for pass 05.{:02} is invalid: rule file link {n} ({path}) changed mid pass: rule files change only after review, before a new draft (t381u)",
                        x.nn
                    ));
                } else {
                    out.push(format!("AGENTS.md for pass 05.{:02} is invalid: link {n} ({path}) points to changed or missing work", x.nn));
                }
            }
        }
        for (file, key) in HASHED {
            let Some(want) = recorded_hash(pk, key) else { continue };
            let text = if file == "AGENTS.md" { agents(p, x)? } else { prompt(p, x)? };
            let got = sha(&text);
            if got != want {
                out.push(hash_invalid(file, x.nn, format!(
                    "pack entry {} recorded {}, this wf would print {}; the released text is not reprinted",
                    pk["seq"], hash12(&want), short(&got)
                )));
            }
        }
    }
    Ok(out)
}

/// One line per packed pass for verify: does the log pin its released files?
pub fn hash_notes(p: &Page) -> Vec<String> {
    let mut out = Vec::new();
    for x in p.passes.values() {
        let Some(pk) = &x.pack else { continue };
        let parts: Vec<String> = HASHED
            .iter()
            .map(|(file, key)| match recorded_hash(pk, key) {
                Some(h) if *file == "AGENTS.md" && agents_from(pk).is_some() => {
                    format!("{file} reused from {} (hash {} holds)", escape_line(&agents_from(pk).unwrap_or_default()), hash12(&h))
                }
                Some(h) => format!("{file} hash {} holds", hash12(&h)),
                None => format!("{file} no hash recorded (before t373u)"),
            })
            .collect();
        let mut line = format!("05.{:02}: {}", x.nn, parts.join("; "));
        if let Some(a) = pk.get("links").and_then(|v| v.as_array()) {
            let broken = broken_links(p, pk);
            if broken.is_empty() {
                line += &format!("; links {} hold", a.len());
            } else {
                let names = broken.iter().map(|(n, _, _)| format!("link {n}")).collect::<Vec<_>>().join(", ");
                // A closed pass keeps the closed sentence. A withdrawn pass is final too,
                // so its note names withdrawn. Any other tail keeps the closed sentence.
                let when = if x.tail == "withdrawn" {
                    "changed after the pass was withdrawn (history, not failed)"
                } else {
                    "changed after the pass closed (history, not failed)"
                };
                line += &format!("; {names} {when}");
            }
        }
        out.push(line);
    }
    out
}

/// Views on disk that do not match the log, split by kind.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct ViewDiff {
    pub missing: Vec<String>,
    pub unreadable: Vec<String>,
    pub changed: Vec<String>,
    /// Released files (AGENTS.md, PROMPT.md) that do not match their recorded hash.
    pub invalid: Vec<String>,
}

impl ViewDiff {
    pub fn is_empty(&self) -> bool {
        self.missing.is_empty() && self.unreadable.is_empty() && self.changed.is_empty() && self.invalid.is_empty()
    }

    /// Missing WORK-ORDER.md alone must not block commands on pages packed before this view existed (PASS-RECORD §5.10).
    pub fn blocks_commands(&self) -> bool {
        if !self.invalid.is_empty() || !self.unreadable.is_empty() || !self.changed.is_empty() {
            return true;
        }
        self.missing.iter().any(|p| !p.ends_with("WORK-ORDER.md"))
    }

    /// "<invalid>; missing view files: a; unreadable view files: b; view files differ from the log (hand edit or a failed reprint): c"
    pub fn report(&self) -> String {
        let mut parts = self.invalid.clone();
        if !self.missing.is_empty() {
            parts.push(format!("missing view files: {}", self.missing.join(", ")));
        }
        if !self.unreadable.is_empty() {
            parts.push(format!("unreadable view files: {}", self.unreadable.join(", ")));
        }
        if !self.changed.is_empty() {
            parts.push(format!(
                "view files differ from the log (hand edit or a failed reprint): {}",
                self.changed.join(", ")
            ));
        }
        parts.join("; ")
    }
}

/// The first symlink on `rel` below `dir`, as a path relative to `dir`.
/// Missing components are not links. Does not follow any symlink it finds.
fn symlink_on_path(dir: &Path, rel: &str) -> std::io::Result<Option<String>> {
    let mut cur = dir.to_path_buf();
    let mut acc = String::new();
    for part in Path::new(rel).components() {
        let std::path::Component::Normal(name) = part else {
            continue;
        };
        cur.push(name);
        if !acc.is_empty() {
            acc.push('/');
        }
        acc.push_str(&name.to_string_lossy());
        match fs::symlink_metadata(&cur) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
            Ok(meta) if meta.file_type().is_symlink() => return Ok(Some(acc)),
            Ok(_) => {}
        }
    }
    Ok(None)
}

/// Write `text` to a temp file in the same folder, sync it, then rename over `path`.
/// A hard-linked or symlinked view is replaced; the other name or target is left alone.
fn write_atomic(path: &Path, text: &str) -> Res<()> {
    let dir = path.parent().ok_or_else(|| format!("no parent for {}", path.display()))?;
    let name = path.file_name().ok_or_else(|| format!("no name for {}", path.display()))?;
    let tmp = dir.join(format!(".{}.wf-tmp", name.to_string_lossy()));
    let _ = fs::remove_file(&tmp);
    let write = (|| -> std::io::Result<()> {
        let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        fs::rename(&tmp, path)?;
        Ok(())
    })();
    if write.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    write.map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Compare the view files on disk with the log.
pub fn edited(p: &Page) -> Res<ViewDiff> {
    let mut d = ViewDiff::default();
    d.invalid = hash_faults(p)?;
    let pinned = pinned_files(p);
    let mut disk_hash: BTreeMap<String, String> = BTreeMap::new();
    for (rel, text) in views(p)? {
        let path = p.dir.join(&rel);
        match symlink_on_path(&p.dir, &rel) {
            Ok(Some(_)) => {
                d.changed.push(rel);
                continue;
            }
            Err(_) => {
                d.unreadable.push(rel);
                continue;
            }
            Ok(None) => {}
        }
        match fs::read_to_string(&path) {
            Ok(disk) => {
                let got = sha(&disk);
                disk_hash.insert(rel.clone(), got.clone());
                if let Some((nn, file, want)) = pinned.get(&rel) {
                    if &got != want {
                        d.invalid.push(hash_invalid(file, *nn, format!("the copy on disk hashes to {}, the log recorded {}", short(&got), hash12(want))));
                    }
                }
                if got != sha(&text) {
                    d.changed.push(rel);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => d.missing.push(rel),
            Err(_) => d.unreadable.push(rel),
        }
    }
    // A reused AGENTS.md is this pass's file too: a hand edit makes it invalid here as well.
    for x in p.passes.values() {
        let Some(pk) = &x.pack else { continue };
        let (Some(from), Some(want)) = (agents_from(pk), recorded_hash(pk, "agents_hash")) else { continue };
        if let Some(got) = disk_hash.get(&format!("{from}/AGENTS.md")) {
            if *got != want {
                d.invalid.push(hash_invalid("AGENTS.md", x.nn, format!(
                    "it reuses {}/AGENTS.md, whose copy on disk hashes to {}; the log recorded {}",
                    escape_line(&from), short(got), hash12(&want)
                )));
            }
        }
    }
    Ok(d)
}

/// Relative path -> (pass, file, recorded hash) for every released file the log pins.
fn pinned_files(p: &Page) -> BTreeMap<String, (u32, &'static str, String)> {
    let mut m = BTreeMap::new();
    for x in p.passes.values() {
        let Some(pk) = &x.pack else { continue };
        for (file, key) in HASHED {
            if file == "AGENTS.md" && agents_from(pk).is_some() {
                continue; // no file of its own; checked through the pass it reuses
            }
            if let Some(h) = recorded_hash(pk, key) {
                m.insert(format!("05.{:02}/{file}", x.nn), (x.nn, file, h));
            }
        }
    }
    m
}

pub fn write(p: &Page) -> Res<()> {
    write_except(p, &[])
}

/// Reprint views after the log was appended. If the reprint fails, name the
/// new log entry so a retry is not mistaken for a no-op (and does not double-log).
pub fn write_after_append(p: &Page) -> Res<()> {
    write(p).map_err(|e| {
        let n = p.events.last().map(|ev| ev.seq).unwrap_or(0);
        format!("logged as entry {n}; views not reprinted ({e}); run wf verify {} --fix", p.addr)
    })
}

/// Reprint views from the log, skipping the named relative paths.
pub fn write_except(p: &Page, skip: &[String]) -> Res<()> {
    let faults = hash_faults(p)?;
    if !faults.is_empty() {
        return Err(format!("refused to reprint: {}; nothing was changed (Director t373u: a released file that does not match its hash is invalid)", faults.join("; ")));
    }
    let all = views(p)?;
    let mut linked = Vec::new();
    for rel in all.keys() {
        if skip.iter().any(|s| s == rel) {
            continue;
        }
        match symlink_on_path(&p.dir, rel) {
            Ok(Some(link)) if link != *rel => {
                if !linked.contains(&link) {
                    linked.push(link);
                }
            }
            Err(e) => {
                return Err(format!("cannot read {}: {e}", p.dir.join(rel).display()));
            }
            _ => {}
        }
    }
    if !linked.is_empty() {
        return Err(format!(
            "linked folder{}: {}; nothing was changed",
            if linked.len() == 1 { "" } else { "s" },
            linked.join(", ")
        ));
    }
    for (rel, text) in all {
        if skip.iter().any(|s| s == &rel) {
            continue;
        }
        let path = p.dir.join(&rel);
        if let Some(d) = path.parent() {
            fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        write_atomic(&path, &text)?;
    }
    Ok(())
}

/// The return event's git change list, as "A path, M path, D path".
/// Paths that came from the builder are escaped when they contain a refused character.
pub fn git_changed_text(r: &Value) -> String {
    r["changed"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| {
                    if let Some(s) = v.as_str() {
                        Some(escape_line(s))
                    } else {
                        let letter = s(v, "letter");
                        let path = s(v, "path");
                        if path.is_empty() { None } else { Some(format!("{letter} {}", escape_line(&path))) }
                    }
                })
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default()
}

pub fn version_of(text: &str) -> String {
    format!("hash {}", short(&sha(text)))
}

pub fn cards_text(v: &Value) -> String {
    v.as_object().map(|m| m.iter().map(|(k, v)| format!("{k} {}", v.as_str().unwrap_or(""))).collect::<Vec<_>>().join(", ")).unwrap_or_default()
}


#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn missing_or_v1_selects_the_8eb1fdb_text() {
        for pk in [json!({}), json!({"templates": "1"})] {
            let (a, p, _) = packed_templates(&pk, "1.2.3.4").unwrap();
            assert!(a.contains("- docs/AXIOMS.md: {{src_axioms}}"), "{a}");
            assert!(!a.contains("kit folder"), "{a}");
            assert!(p.contains("Read first: {{dir}}/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md"), "{p}");
            assert!(!p.contains("kit folder"), "{p}");
        }
    }

    #[test]
    fn v2_selects_the_current_text() {
        let (a, p, _) = packed_templates(&json!({"templates": "2"}), "1.2.3.4").unwrap();
        assert!(a.contains("kit folder") && a.contains("cargo clean -p wf"), "{a}");
        assert!(p.contains("kit folder"), "{p}");
    }

    #[test]
    fn v3_agents_has_nothing_pass_specific() {
        let (a, p, r) = packed_templates(&json!({"templates": "3"}), "1.2.3.4").unwrap();
        for slot in ["{{pass}}", "{{pack_hash}}", "{{nn}}", "{{dir}}", "{{jobs}}", "{{may_touch}}", "{{branch}}", "{{return_file}}", "{{seq}}", "{{time}}"] {
            assert!(!a.contains(slot), "v3 AGENTS.md has {slot}");
        }
        assert!(a.contains("t373u") && a.contains("t380u") && a.contains("{{links}}"), "{a}");
        // t380u: narrow, not bare. The core of the frame is taught in plain lines.
        for core in ["1 Authority", "9 Trial: your own check is not proof", "A page is one piece of work", "A face is one side",
            "never from you,\n  and never from a copy", "If the prompt and the grant disagree", "## If you are the builder", "connection 4"] {
            assert!(a.contains(core), "v3 AGENTS.md lost '{core}'");
        }
        assert!(p.contains("Read first: {{agents_file}} (sha256 {{agents_hash}}{{agents_note}})"), "{p}");
        assert_eq!(r, T_RETURN);
        assert!(!r.contains("design review:"), "v3 return stays without the design review line");
    }

    #[test]
    fn v4_uses_the_v3_agents_and_prompt_and_the_v4_return() {
        let (a, p, r) = packed_templates(&json!({"templates": "4"}), "1.2.3.4").unwrap();
        let (a3, p3, _) = packed_templates(&json!({"templates": "3"}), "1.2.3.4").unwrap();
        assert_eq!(a, a3);
        assert_eq!(p, p3);
        assert_eq!(r, T_RETURN_V4);
        assert!(r.contains("design review: <the design files you compared your work against (at least docs/AXIOMS.md and docs/DESIGN.md in the kit), what matched, and any place it differs; t416u>"), "{r}");
        assert!(!r.contains("pack review:"), "v4 return stays without pack review");
    }

    fn pass_for(templates: &str) -> (crate::page::Page, crate::page::Pass) {
        let mut fields = serde_json::Map::new();
        fields.insert("w01".into(), json!("set a to 2"));
        let page = crate::page::Page {
            addr: "90.50.10.0001".into(),
            title: "t".into(),
            prime: "pri".into(),
            person: "mat".into(),
            ..Default::default()
        };
        let pass = crate::page::Pass {
            nn: 1,
            fields,
            pack: Some(json!({
                "templates": templates,
                "pack_hash": "abc",
                "start": "s",
                "branch": "b",
                "return_file": "r",
                "seq": 1,
                "time": "t",
                "face01": "Goal: a.",
                "done_when": "none",
                "sources": {}
            })),
            ..Default::default()
        };
        (page, pass)
    }

    #[test]
    fn v5_selects_the_why_first_return_and_template_ver_is_5() {
        let (a, p, r) = packed_templates(&json!({"templates": "5"}), "90.50.10.0001").unwrap();
        assert_eq!(a, T_AGENTS_V5);
        assert_eq!(p, T_PROMPT_V5);
        assert_eq!(r, T_RETURN_V5);
        assert!(r.contains("pack review:"), "{r}");
        assert!(r.contains("design review:"), "{r}");
        let review = r.find("pack review:").unwrap();
        let proof = r.find("proof:").unwrap();
        assert!(review < proof, "pack review sits before proof");
        assert!(a.contains("Write the why before the status"));
        assert!(p.contains("Do not write a fake why"));
        assert_eq!(TEMPLATE_VER, "5");
        let (a4, p4, r4) = packed_templates(&json!({"templates": "4"}), "90.50.10.0001").unwrap();
        assert_eq!(a4, T_AGENTS_V3);
        assert_eq!(p4, T_PROMPT_V3);
        assert_eq!(r4, T_RETURN_V4);
    }

    #[test]
    fn v5_return_template_prints_the_four_part_stub_and_v4_keeps_the_old_line() {
        let (page, pass) = pass_for("5");
        let text = return_template(&page, &pass).unwrap();
        assert!(text.contains("w01: set a to 2\n  why: <Why do you think this task exists? Answer against pack axioms>"), "{text}");
        assert!(text.contains("status: <done | partly-done | declined | need | blocked>"), "{text}");
        assert!(text.contains("did: <files, SHAs, or none>"), "{text}");
        assert!(text.contains("issues: <problems, or none>"), "{text}");
        assert!(!text.contains("<done | need | blocked> -"), "{text}");
        let review = text.find("pack review:").unwrap();
        let proof = text.find("proof:").unwrap();
        assert!(review < proof, "{text}");
        let (page4, pass4) = pass_for("4");
        let old = return_template(&page4, &pass4).unwrap();
        assert!(old.contains("w01: <done | need | blocked> - set a to 2"), "{old}");
        assert!(!old.contains("pack review:"), "{old}");
        let (page2, pass2) = pass_for("2");
        let v2 = return_template(&page2, &pass2).unwrap();
        assert!(v2.contains("w01: <done | need | blocked> - set a to 2"), "{v2}");
    }

    #[test]
    fn connections_table_cells_cannot_add_a_column() {
        let pk = json!({"links": [{"n": 1, "source": "a | b", "path": "x\u{1b}y", "sha": "c|d"}]});
        let t = links_text(&pk);
        assert!(t.contains("| 1 | a \\| b | x\\u{1b}y | `c\\|d` |"), "{t}");
        assert!(t.starts_with("| # | Source | Pinned location | Expected sha256 |\n|---|---|---|---|\n"), "{t}");
    }

    #[test]
    fn unknown_version_names_the_page_and_entry() {
        for pk in [
            json!({"templates": "9", "seq": 6}),
            json!({"templates": 2, "seq": 6}),
            json!({"templates": true, "seq": 6}),
            json!({"templates": null, "seq": 6}),
        ] {
            let err = packed_templates(&pk, "90.10.00.0001").unwrap_err();
            assert!(err.contains("unknown template version"), "{err}");
            assert!(err.contains("page 90.10.00.0001"), "{err}");
            assert!(err.contains("entry 6"), "{err}");
        }
    }
}

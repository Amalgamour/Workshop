//! Board view: real page / pass / item (wNN) from pack + optional face 05 log.
//! No shop/, no t0001 (t944u / WS-D6).
//! ASSUME-CL-4 status map: open | claimed | blocked | done from session answers + return tails.

use super::levels;
use crate::log::Res;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemStatus {
    Open,
    Claimed,
    Blocked,
    Done,
}

impl ItemStatus {
    pub fn column(&self) -> &'static str {
        match self {
            ItemStatus::Open => "OPEN",
            ItemStatus::Claimed => "CLAIMED",
            ItemStatus::Blocked => "BLOCKED",
            ItemStatus::Done => "DONE",
        }
    }
}

#[derive(Clone, Debug)]
pub struct BoardItem {
    pub page: String,
    pub pass: String,
    pub id: String,
    pub name: String,
    pub why: String,
    pub goal: String,
    pub done_when: String,
    pub status: ItemStatus,
    pub level_plain: String,
    pub holder: String,
}

#[derive(Clone, Debug)]
pub struct Board {
    pub page: String,
    pub pass: String,
    pub pack_title: String,
    pub items: Vec<BoardItem>,
}

pub fn work_items(pack: &Value) -> Vec<Value> {
    pack.get("fields")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter(|f| {
                    f.get("id")
                        .and_then(|v| v.as_str())
                        .map(|id| id.starts_with('w') && id.len() == 3)
                        .unwrap_or(false)
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}

pub fn page_pass_from_cfg(cfg: &Value) -> (String, String) {
    if let Some(f) = cfg.get("face05") {
        let page = f
            .get("page")
            .and_then(|v| v.as_str())
            .unwrap_or("practice")
            .to_string();
        let pass_n = f.get("pass").and_then(|v| v.as_u64()).unwrap_or(1);
        return (page, format!("05.{pass_n:02}"));
    }
    (
        cfg.get("page")
            .and_then(|v| v.as_str())
            .unwrap_or("practice")
            .to_string(),
        "05.01".into(),
    )
}

fn statuses_from_answers(answers: &BTreeMap<String, Value>) -> BTreeMap<String, ItemStatus> {
    let mut m = BTreeMap::new();
    for (id, v) in answers {
        let st = if v.get("report").is_some() {
            let verdict = v
                .pointer("/report/verdict")
                .and_then(|x| x.as_str())
                .unwrap_or("");
            if matches!(verdict, "blocked" | "bad_task" | "incomplete") {
                ItemStatus::Blocked
            } else {
                ItemStatus::Done
            }
        } else if v.get("response").is_some() {
            // Completed walk item (may include a face/need/gap request without §2c report).
            ItemStatus::Done
        } else if v.get("claimed").and_then(|x| x.as_bool()) == Some(true) {
            ItemStatus::Claimed
        } else {
            ItemStatus::Open
        };
        m.insert(id.clone(), st);
    }
    m
}

/// Merge statuses from face 05 pass log when present (WS-D6: log is truth).
fn statuses_from_pass_log(root: &Path, cfg: &Value) -> BTreeMap<String, ItemStatus> {
    let mut m = BTreeMap::new();
    let Some(dir) = face05_dir(root, cfg) else {
        return m;
    };
    let log_path = dir.join("log.jsonl");
    let Ok(text) = fs::read_to_string(log_path) else {
        return m;
    };
    for line in text.lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let kind = v.get("kind").and_then(|x| x.as_str()).unwrap_or("");
        let item = v
            .pointer("/data/item")
            .or_else(|| v.get("item"))
            .and_then(|x| x.as_str())
            .unwrap_or("");
        if item.is_empty() {
            continue;
        }
        match kind {
            "claim" => {
                m.insert(item.into(), ItemStatus::Claimed);
            }
            "return" => {
                m.insert(item.into(), ItemStatus::Done);
            }
            "report" => {
                m.insert(item.into(), ItemStatus::Blocked);
            }
            _ => {}
        }
    }
    // FF.return body may list per-item answers under items/answers (tg-0.1).
    let ret = dir.join("FF.return");
    if let Ok(body) = fs::read_to_string(&ret) {
        if let Ok(v) = serde_json::from_str::<Value>(&body) {
            for key in ["items", "answers"] {
                if let Some(obj) = v.get(key).and_then(|a| a.as_object()) {
                    for (id, ans) in obj {
                        if ans.get("requests").is_some() || ans.get("request").is_some() {
                            // Face/need/gap request without blocked report still "done" for board
                            // when a response was filed; blocked report → BLOCKED.
                            if ans.get("report").is_some() {
                                m.insert(id.clone(), ItemStatus::Blocked);
                            } else if ans.get("response").is_some() {
                                m.insert(id.clone(), ItemStatus::Done);
                            }
                        } else if ans.get("response").is_some() {
                            m.insert(id.clone(), ItemStatus::Done);
                        }
                    }
                }
            }
        }
    }
    m
}

fn face05_dir(root: &Path, cfg: &Value) -> Option<PathBuf> {
    let f = cfg.get("face05")?;
    let page = f.get("page")?.as_str()?;
    let pass = f.get("pass").and_then(|v| v.as_u64()).unwrap_or(1);
    let packs = cfg
        .get("packs_root")
        .and_then(|v| v.as_str())
        .unwrap_or("packs");
    Some(
        resolve_path(root, packs)
            .join("pages")
            .join(page)
            .join(format!("05.{pass:02}")),
    )
}

fn resolve_path(root: &Path, rel: &str) -> PathBuf {
    let p = Path::new(rel);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        root.join(p)
    }
}

pub fn build(
    root: &Path,
    ws: &Path,
    cfg: &Value,
    pack: &Value,
    answers: &BTreeMap<String, Value>,
    holder: &str,
) -> Res<Board> {
    let (mut page, pass) = page_pass_from_cfg(cfg);
    // Pass 11 book mode: first page from ws init when face05 is unset.
    if page == "practice" {
        if let Some(fp) = pack.get("first_page").and_then(|v| v.as_str()) {
            if !fp.is_empty() {
                page = fp.to_string();
            }
        }
    }
    let pack_title = pack
        .pointer("/pack/title")
        .and_then(|v| v.as_str())
        .unwrap_or("pack")
        .to_string();
    let pack_done = pack
        .pointer("/pack/done_when")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut from_ans = statuses_from_answers(answers);
    let from_log = statuses_from_pass_log(root, cfg);
    for (k, v) in from_log {
        from_ans.insert(k, v);
    }
    let mut items = Vec::new();
    for raw in work_items(pack) {
        let id = raw
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("?")
            .to_string();
        let name = raw
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let why = raw
            .pointer("/lead_why/reasoning")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let goal = raw
            .get("output_requirements")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let done_when = if goal.is_empty() {
            pack_done.clone()
        } else {
            goal.clone()
        };
        let status = from_ans.get(&id).cloned().unwrap_or(ItemStatus::Open);
        let level_plain = levels::card_for(ws, &name)
            .map(|c| c.plain_words())
            .unwrap_or_else(|_| "Level card unavailable".into());
        let holder_s = if matches!(status, ItemStatus::Claimed | ItemStatus::Blocked) {
            holder.to_string()
        } else {
            String::new()
        };
        items.push(BoardItem {
            page: page.clone(),
            pass: pass.clone(),
            id,
            name,
            why,
            goal,
            done_when,
            status,
            level_plain,
            holder: holder_s,
        });
    }
    Ok(Board {
        page,
        pass,
        pack_title,
        items,
    })
}

pub fn render_text(board: &Board, actor: &str, role: &str) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "[{actor}/{role}] BOARD  page {}  pass {}  pack {}\n",
        board.page, board.pass, board.pack_title
    ));
    out.push_str("-----------------------------------------------------------------\n");
    out.push_str("OPEN                 CLAIMED              BLOCKED              DONE\n");
    out.push_str("-----------------------------------------------------------------\n");

    let mut cols: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for key in ["OPEN", "CLAIMED", "BLOCKED", "DONE"] {
        cols.insert(key, Vec::new());
    }
    for it in &board.items {
        let label = format!("{} {}", it.id, truncate(&it.name, 16));
        cols.get_mut(it.status.column())
            .unwrap()
            .push(label);
    }
    let max_rows = cols.values().map(|v| v.len()).max().unwrap_or(0);
    for r in 0..max_rows {
        let mut line = String::new();
        for key in ["OPEN", "CLAIMED", "BLOCKED", "DONE"] {
            let cell = cols
                .get(key)
                .and_then(|v| v.get(r))
                .map(|s| s.as_str())
                .unwrap_or("");
            line.push_str(&format!("{:<20}", truncate(cell, 20)));
        }
        out.push_str(&line);
        out.push('\n');
    }
    if board.items.is_empty() {
        out.push_str("(no wNN items in pack)\n");
    }
    out.push_str("-----------------------------------------------------------------\n");
    out.push_str("Items (address = page / pass / wNN):\n");
    for it in &board.items {
        out.push_str(&format!(
            "  {} / {} / {}  [{}]  {}\n",
            it.page,
            it.pass,
            it.id,
            it.status.column(),
            it.name
        ));
        if !it.why.is_empty() {
            out.push_str(&format!("      why: {}\n", it.why));
        }
        if !it.done_when.is_empty() {
            out.push_str(&format!("      done-when: {}\n", truncate(&it.done_when, 90)));
        }
        out.push_str(&format!("      {}\n", it.level_plain));
        if !it.holder.is_empty() {
            out.push_str(&format!("      holder: {}\n", it.holder));
        }
    }
    out.push_str("Type: show job wNN | walk | help | stop\n");
    out
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let t: String = s.chars().take(n.saturating_sub(1)).collect();
        format!("{t}…")
    }
}

pub fn render_job(board: &Board, id: &str, actor: &str, role: &str) -> Res<String> {
    let it = board
        .items
        .iter()
        .find(|i| i.id == id)
        .ok_or_else(|| {
            format!(
                "no item {id} on this pack. Accepted form: show job w01 — next: show board"
            )
        })?;
    Ok(format!(
        "[{actor}/{role}] JOB {} / {} / {}\n\
         name: {}\n\
         status: {}\n\
         why: {}\n\
         goal: {}\n\
         done-when: {}\n\
         {}\n\
         holder: {}\n\
         next: work {id}   or   walk\n",
        it.page,
        it.pass,
        it.id,
        it.name,
        it.status.column(),
        it.why,
        it.goal,
        it.done_when,
        it.level_plain,
        if it.holder.is_empty() { "—" } else { &it.holder }
    ))
}

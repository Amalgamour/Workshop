//! Jobs from a pack: old one-line shape and new structured shape.

use crate::page::split_list;
use crate::render::jobs;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemKind {
    Build,
    Prove,
    Judge,
    Note,
    Other(String),
}

#[derive(Debug, Clone)]
pub struct WorkItem {
    pub id: String,
    pub kind: ItemKind,
    pub title: String,
    pub reason: String,
    pub how: String,
    pub file: Option<String>,
    pub size: String,
    pub done_when: String,
    pub check: String,
    /// Old shape: the whole job line text after wNN:
    pub legacy_line: Option<String>,
}

fn parse_kind(s: &str) -> ItemKind {
    match s.trim().to_lowercase().as_str() {
        "build" | "write" => ItemKind::Build,
        "prove" => ItemKind::Prove,
        "judge" => ItemKind::Judge,
        "note" => ItemKind::Note,
        other => ItemKind::Other(other.to_string()),
    }
}

fn field_map(text: &str) -> std::collections::BTreeMap<String, String> {
    let mut m = std::collections::BTreeMap::new();
    for part in text.split('|') {
        let part = part.trim();
        if let Some((k, v)) = part.split_once(':') {
            m.insert(k.trim().to_lowercase(), v.trim().to_string());
        }
    }
    m
}

fn is_structured(raw: &str) -> bool {
    raw.contains("kind:") || raw.lines().any(|l| l.trim().starts_with("kind:"))
}

pub fn parse_items(fields: &serde_json::Map<String, Value>) -> Vec<WorkItem> {
    jobs(fields)
        .into_iter()
        .map(|(id, raw)| parse_one(&id, &raw))
        .collect()
}

fn parse_one(id: &str, raw: &str) -> WorkItem {
    if is_structured(raw) {
        let flat = raw.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" | ");
        let m = field_map(&flat);
        let kind = parse_kind(m.get("kind").map(|s| s.as_str()).unwrap_or("build"));
        WorkItem {
            id: id.to_string(),
            kind,
            title: m.get("title").cloned().unwrap_or_default(),
            reason: m.get("reason").cloned().unwrap_or_default(),
            how: m.get("how").cloned().unwrap_or_default(),
            file: m.get("file").filter(|f| *f != "none" && !f.is_empty()).cloned(),
            size: m.get("size").cloned().unwrap_or_default(),
            done_when: m.get("done when").or_else(|| m.get("done_when")).cloned().unwrap_or_default(),
            check: m.get("check").cloned().unwrap_or_default(),
            legacy_line: None,
        }
    } else {
        WorkItem {
            id: id.to_string(),
            kind: if id.starts_with('w') && raw.to_lowercase().contains("note") {
                ItemKind::Note
            } else {
                ItemKind::Build
            },
            title: raw.to_string(),
            reason: String::new(),
            how: String::new(),
            file: None,
            size: String::new(),
            done_when: String::new(),
            check: String::new(),
            legacy_line: Some(raw.to_string()),
        }
    }
}

impl WorkItem {
    pub fn is_note(&self) -> bool {
        matches!(self.kind, ItemKind::Note)
    }

    pub fn is_code_item(&self) -> bool {
        if self.is_note() {
            return false;
        }
        if let Some(f) = &self.file {
            return !is_document_path(f);
        }
        if let Some(leg) = &self.legacy_line {
            let low = leg.to_lowercase();
            if low.contains(".md") || low.contains("docs/") {
                return false;
            }
        }
        true
    }

    /// Path to write for a legacy docs job line.
    pub fn legacy_doc_path(&self) -> Option<String> {
        let leg = self.legacy_line.as_ref()?;
        for word in leg.split_whitespace() {
            if word.starts_with("docs/") {
                if word.ends_with(".md") {
                    return Some(word.to_string());
                }
                return Some(format!("{word}.md"));
            }
        }
        None
    }

    pub fn allowed_files<'a>(&'a self, may_touch: &'a [String]) -> Vec<&'a str> {
        if let Some(f) = &self.file {
            return vec![f.as_str()];
        }
        if may_touch.len() == 1 {
            return vec![may_touch[0].as_str()];
        }
        may_touch.iter().map(|s| s.as_str()).collect()
    }

    pub fn show_step(&self, index: usize, total: usize) -> Vec<String> {
        let mut lines = vec![];
        if let Some(leg) = &self.legacy_line {
            lines.push(format!("JOB {} of {} {}", index, total, self.id));
            lines.push(leg.clone());
            return lines;
        }
        let kind = match &self.kind {
            ItemKind::Build => "build",
            ItemKind::Prove => "prove",
            ItemKind::Judge => "judge",
            ItemKind::Note => "note",
            ItemKind::Other(s) => s.as_str(),
        };
        lines.push(format!("JOB {} of {} {}", index, total, kind));
        if !self.title.is_empty() {
            lines.push(self.title.clone());
        }
        if !self.reason.is_empty() {
            lines.push(format!("Reason: {}", self.reason));
        }
        if !self.how.is_empty() {
            lines.push(format!("How: {}", self.how));
        }
        if let Some(f) = &self.file {
            lines.push(format!("File: {f}"));
        }
        if !self.done_when.is_empty() {
            lines.push(format!("Done when: {}", self.done_when));
        }
        if !self.check.is_empty() {
            lines.push(format!("Check: {}", self.check));
        }
        lines
    }
}

pub fn is_document_path(path: &str) -> bool {
    let low = path.to_lowercase();
    low.ends_with(".md")
        || low.ends_with(".txt")
        || low.ends_with(".markdown")
        || low.ends_with(".rst")
}

pub fn may_touch_list(fields: &serde_json::Map<String, serde_json::Value>) -> Vec<String> {
    split_list(fields.get("may touch").and_then(|v| v.as_str()).unwrap_or(""))
}
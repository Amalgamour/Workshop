use crate::note::{parse_notes_in_passage, Note};
use regex::Regex;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passage {
    pub id: String,
    pub raw: String,
    pub body: String,
    pub notes: Vec<Note>,
}

const OPEN: &str = "<!-- redraft:passage";
const CLOSE: &str = "<!-- /redraft:passage -->";

pub fn inject_passage_markers(source: &str) -> String {
    let mut out = String::new();
    let mut n = 1u32;
    let mut blocks = Vec::new();
    let mut cur = String::new();
    for line in source.lines() {
        if line.trim().is_empty() {
            if !cur.trim().is_empty() {
                blocks.push(cur.trim_end().to_string());
                cur.clear();
            }
        } else {
            if !cur.is_empty() {
                cur.push('\n');
            }
            cur.push_str(line);
        }
    }
    if !cur.trim().is_empty() {
        blocks.push(cur.trim_end().to_string());
    }
    for block in blocks {
        let id = format!("p{n:03}");
        n += 1;
        out.push_str(&format!("{OPEN} id=\"{id}\" -->\n"));
        out.push_str(&block);
        out.push('\n');
        out.push_str(CLOSE);
        out.push_str("\n\n");
    }
    while out.ends_with("\n\n") {
        out.pop();
    }
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

pub fn parse_document(text: &str) -> Vec<Passage> {
    let re_open = Regex::new(r#"<!--\s*redraft:passage\s+id="([^"]+)"\s*-->"#).unwrap();
    let mut passages = Vec::new();
    let mut pos = 0;
    while let Some(m) = re_open.captures_iter(&text[pos..]).next() {
        let start = pos + m.get(0).unwrap().start();
        let id = m.get(1).unwrap().as_str().to_string();
        let after_open = pos + m.get(0).unwrap().end();
        let rest = &text[after_open..];
        let close_idx = rest.find(CLOSE).unwrap_or(rest.len());
        let inner = &rest[..close_idx];
        let (body, notes) = strip_notes(inner);
        passages.push(Passage {
            id,
            raw: text[start..after_open + close_idx + CLOSE.len()].to_string(),
            body: body.trim().to_string(),
            notes,
        });
        pos = after_open + close_idx + CLOSE.len();
    }
    if passages.is_empty() {
        return legacy_whole_document(text);
    }
    passages
}

fn legacy_whole_document(text: &str) -> Vec<Passage> {
    vec![Passage {
        id: "p001".into(),
        raw: text.to_string(),
        body: text.trim().to_string(),
        notes: parse_notes_in_passage(text),
    }]
}

fn strip_notes(inner: &str) -> (String, Vec<Note>) {
    let notes = parse_notes_in_passage(inner);
    let re_note = Regex::new(
        r"(?s)>>> NOTE [^\n]+\n.*?<<< END NOTE [A-Z0-9]+\n?",
    )
    .unwrap();
    let body = re_note.replace_all(inner, "").to_string();
    (body, notes)
}

pub fn passages_map(passages: &[Passage]) -> BTreeMap<String, Passage> {
    passages
        .iter()
        .map(|p| (p.id.clone(), p.clone()))
        .collect()
}

pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

pub fn append_note_to_passage(file_text: &str, passage_id: &str, note_block: &str) -> Option<String> {
    let needle = format!(r#"id="{passage_id}""#);
    let open_idx = file_text.find(&needle)?;
    let after_id = &file_text[open_idx..];
    let close_marker = "<!-- /redraft:passage -->";
    let close_rel = after_id.find(close_marker)?;
    let insert_at = open_idx + close_rel;
    let mut out = String::with_capacity(file_text.len() + note_block.len() + 2);
    out.push_str(&file_text[..insert_at]);
    if !note_block.starts_with('\n') {
        out.push('\n');
    }
    out.push_str(note_block);
    if !note_block.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&file_text[insert_at..]);
    Some(out)
}

pub fn strike_note_in_file(file_text: &str, note_id: &str, struck_line: &str) -> Option<String> {
    let re = Regex::new(&format!(
        r">>> NOTE {note_id} \| ([^|]+) \| OPEN \| ([^\n]+)\n"
    ))
    .unwrap();
    re.is_match(file_text).then(|| {
        re.replace(file_text, format!(">>> NOTE {note_id} | $1 | {struck_line} | $2\n"))
            .into_owned()
    })
}
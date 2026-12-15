use regex::Regex;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoteKind {
    Change,
    Add,
    Remove,
    Question,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoteState {
    Open,
    Struck { when: String, integrator: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub id: String,
    pub kind: NoteKind,
    pub state: NoteState,
    pub reviewer: String,
    pub words: String,
    pub passage_id: Option<String>,
}

impl NoteKind {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim() {
            "change" => Some(Self::Change),
            "add" => Some(Self::Add),
            "remove" => Some(Self::Remove),
            "question" => Some(Self::Question),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Change => "change",
            Self::Add => "add",
            Self::Remove => "remove",
            Self::Question => "question",
        }
    }
}

impl fmt::Display for NoteKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

pub fn format_open_block(
    id: &str,
    kind: NoteKind,
    reviewer: &str,
    words: &str,
) -> String {
    format!(
        ">>> NOTE {id} | {kind} | OPEN | reviewer={reviewer}\n\"{words}\"\n<<< END NOTE {id}\n"
    )
}

pub fn format_struck_header(id: &str, kind: NoteKind, when: &str, integrator: &str) -> String {
    format!("STRUCK {when} | integrator={integrator}")
}

pub fn parse_notes_in_passage(inner: &str) -> Vec<Note> {
    let re = Regex::new(
        r#"(?s)>>> NOTE (\w+) \| (\w+) \| (OPEN|STRUCK[^\n]*)\|? ?([^\n]*)\n"([^"]*)"\n<<< END NOTE \w+"#,
    )
    .unwrap();
    let mut out = Vec::new();
    for cap in re.captures_iter(inner) {
        let id = cap.get(1).unwrap().as_str().to_string();
        let kind = NoteKind::parse(cap.get(2).unwrap().as_str()).unwrap_or(NoteKind::Change);
        let state_raw = cap.get(3).unwrap().as_str().trim();
        let meta = cap.get(4).unwrap().as_str().trim();
        let words = cap.get(5).unwrap().as_str().to_string();
        let state = if state_raw == "OPEN" {
            NoteState::Open
        } else {
            let when = state_raw
                .strip_prefix("STRUCK")
                .unwrap_or(state_raw)
                .trim()
                .to_string();
            let integrator = meta
                .strip_prefix("integrator=")
                .or_else(|| meta.strip_prefix("reviewer="))
                .unwrap_or(meta)
                .to_string();
            NoteState::Struck {
                when,
                integrator,
            }
        };
        let reviewer = if meta.starts_with("reviewer=") {
            meta.strip_prefix("reviewer=").unwrap_or(meta).to_string()
        } else {
            String::new()
        };
        out.push(Note {
            id,
            kind,
            state,
            reviewer,
            words,
            passage_id: None,
        });
    }
    out
}
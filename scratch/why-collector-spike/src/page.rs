//! Read markdown face files. One file is one face.
//!
//! The file name carries the page address and the face number, as `kernel/samples` does.
//! A card is a `##` heading. Fields come first, then a blank line, then the body.

use crate::words::{self, AsciiError};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub path: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub key: String,
    pub fields: Vec<(String, String)>,
    pub body: String,
}

impl Card {
    pub fn field_values(&self, name: &str) -> Vec<&str> {
        self.fields
            .iter()
            .filter(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Face {
    pub path: String,
    pub page: String,
    pub face: u8,
    pub title: Option<String>,
    pub cards: Vec<Card>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct NameParts {
    page: String,
    face: u8,
    title: Option<String>,
}

/// `Retry Policy` -> `retry-policy`. Same idea as a card key (index D30).
pub fn title_form(heading: &str) -> String {
    let mut out = String::new();
    let mut hyphen = false;
    for c in heading.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            hyphen = false;
        } else if !hyphen && !out.is_empty() {
            out.push('-');
            hyphen = true;
        }
    }
    if out.ends_with('-') {
        out.pop();
    }
    out
}

fn two_digits(s: &str) -> bool {
    s.len() == 2 && s.bytes().all(|b| b.is_ascii_digit())
}

fn four_digits(s: &str) -> bool {
    s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit())
}

fn title_token(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() => {
            s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        }
        _ => false,
    }
}

/// `10.11.21.0013.common-questions.04.draft.md` -> page, face, title.
fn address_from_name(file_name: &str) -> Option<NameParts> {
    let stem = file_name.strip_suffix(".md").unwrap_or(file_name);
    let parts: Vec<&str> = stem.split('.').filter(|p| !p.is_empty()).collect();
    let mut found = None;
    for i in 0..parts.len() {
        if !four_digits(parts[i]) || i < 3 {
            continue;
        }
        if two_digits(parts[i - 3]) && two_digits(parts[i - 2]) && two_digits(parts[i - 1]) {
            found = Some(i);
            break;
        }
    }
    let i = found?;
    let page = format!("{}.{}.{}.{}", parts[i - 3], parts[i - 2], parts[i - 1], parts[i]);
    let rest = &parts[i + 1..];
    let (title, face_at) = if rest.first().copied().is_some_and(title_token) {
        (Some(rest[0].to_string()), 1)
    } else {
        (None, 0)
    };
    let face = rest.get(face_at).copied().filter(|s| two_digits(s))?.parse().ok()?;
    Some(NameParts { page, face, title })
}

fn parse_cards(text: &str) -> Vec<Card> {
    let mut cards = Vec::new();
    let mut current: Option<Card> = None;
    let mut in_body = false;
    let mut body = String::new();

    let flush = |cards: &mut Vec<Card>, current: &mut Option<Card>, body: &mut String| {
        if let Some(mut card) = current.take() {
            card.body = std::mem::take(body);
            while card.body.ends_with('\n') {
                card.body.pop();
            }
            cards.push(card);
        }
    };

    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            flush(&mut cards, &mut current, &mut body);
            in_body = false;
            current = Some(Card {
                key: title_form(heading),
                fields: Vec::new(),
                body: String::new(),
            });
            continue;
        }
        let Some(card) = current.as_mut() else {
            continue;
        };
        if !in_body {
            if line.is_empty() {
                in_body = true;
                continue;
            }
            if let Some((name, value)) = field_line(line) {
                card.fields.push((name, value));
                continue;
            }
            in_body = true;
        }
        body.push_str(line);
        body.push('\n');
    }
    flush(&mut cards, &mut current, &mut body);
    cards
}

fn field_line(line: &str) -> Option<(String, String)> {
    let (name, value) = line.split_once(':')?;
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') {
        return None;
    }
    if !name.as_bytes()[0].is_ascii_lowercase() {
        return None;
    }
    Some((name.to_string(), value.trim().to_string()))
}

fn load_text(path: &Path, text: &str) -> Result<Option<Face>, Finding> {
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    let named = address_from_name(name);
    let cards = parse_cards(text);
    let (page, face, title) = if let Some(n) = named {
        (n.page, n.face, n.title)
    } else if cards.is_empty() {
        return Ok(None);
    } else {
        return Err(Finding {
            path: path.display().to_string(),
            detail: "markdown has cards but the file name has no page address".into(),
        });
    };
    Ok(Some(Face {
        path: path.display().to_string(),
        page,
        face,
        title,
        cards,
    }))
}

fn read_face(path: &Path) -> Result<Option<Face>, Finding> {
    let bytes = fs::read(path).map_err(|err| Finding {
        path: path.display().to_string(),
        detail: format!("could not read the file: {err}"),
    })?;
    // A CR is only a Windows line ending. Drop it, then apply the ASCII rule to the rest.
    let bytes: Vec<u8> = bytes.into_iter().filter(|b| *b != b'\r').collect();
    if let Err(AsciiError { at, byte }) = words::check_ascii(&bytes) {
        return Err(Finding {
            path: path.display().to_string(),
            detail: format!("byte 0x{byte:02X} at {at} is not printable ASCII plus newline (D04); file skipped"),
        });
    }
    let text = String::from_utf8(bytes).map_err(|_| Finding {
        path: path.display().to_string(),
        detail: "file is not UTF-8; skipped".into(),
    })?;
    load_text(path, &text)
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let read = fs::read_dir(dir).map_err(|err| format!("{}: {err}", dir.display()))?;
    for entry in read {
        let entry = entry.map_err(|err| err.to_string())?;
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out)?;
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
            out.push(path);
        }
    }
    Ok(())
}

/// Every markdown face under `dir`, plus findings. Files that are not pages are skipped.
pub fn walk(dir: &Path) -> Result<(Vec<Face>, Vec<Finding>), String> {
    if !dir.is_dir() {
        return Err(format!("not a directory: {}", dir.display()));
    }
    let mut paths = Vec::new();
    collect(dir, &mut paths)?;
    paths.sort();
    let mut faces = Vec::new();
    let mut findings = Vec::new();
    for path in paths {
        match read_face(&path) {
            Ok(Some(face)) => faces.push(face),
            Ok(None) => {}
            Err(finding) => findings.push(finding),
        }
    }
    Ok((faces, findings))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_form_spaces() {
        assert_eq!(title_form("what is my name"), "what-is-my-name");
        assert_eq!(title_form("Retry Policy"), "retry-policy");
    }

    #[test]
    fn address_from_sample_name() {
        let name = address_from_name("10.11.21.0013.common-questions.04.draft.md").unwrap();
        assert_eq!(name.page, "10.11.21.0013");
        assert_eq!(name.face, 4);
        assert_eq!(name.title.as_deref(), Some("common-questions"));
    }

    #[test]
    fn why_field_is_not_the_source_line() {
        let text = "\
## what is my name
source: [01 / what is my name] Bob test, session 2 question; why: docs/spec/DIRECTOR-RULINGS.md:44
why: This is how we let the compute solve.

When the user asks \"what is my name\", the key words what + my + name match this question, and it points to the bob card, the user's name.
";
        let cards = parse_cards(text);
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].field_values("why"), vec!["This is how we let the compute solve."]);
    }
}

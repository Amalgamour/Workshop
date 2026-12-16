//! The in-memory index. The plain file is a copy of this, not a second source.

use crate::page::{walk, Card, Face, Finding};
use crate::words::{self, Kind, Word};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhyLine {
    pub card: String,
    pub why: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LawKey {
    face: u8,
    key: String,
    path: String,
}

#[derive(Debug, Clone, Default)]
struct Acc {
    whys: Vec<WhyLine>,
    why_cards: BTreeSet<String>,
    why_keys: BTreeSet<String>,
    targets: BTreeSet<String>,
    words: BTreeMap<String, Kind>,
    law: Vec<LawKey>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub whys: Vec<WhyLine>,
    pub why_keys: BTreeSet<String>,
    pub targets: BTreeSet<String>,
    pub words: BTreeMap<String, Kind>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Index {
    pub pages: BTreeMap<String, Page>,
    pub words: BTreeMap<String, BTreeSet<String>>,
    pub findings: Vec<Finding>,
}

impl Index {
    pub fn page(&self, addr: &str) -> Option<&Page> {
        self.pages.get(addr)
    }
}

fn absorb_words(acc: &mut Acc, text: &str) {
    for word in words::split(text) {
        acc.words
            .entry(word.norm)
            .and_modify(|kind| {
                if word.kind == Kind::Key {
                    *kind = Kind::Key;
                }
            })
            .or_insert(word.kind);
    }
}

fn card_text(card: &Card) -> String {
    let mut text = card.key.replace('-', " ");
    for (_, value) in &card.fields {
        text.push('\n');
        text.push_str(value);
    }
    text.push('\n');
    text.push_str(&card.body);
    text
}

fn first_why(card: &Card, path: &str, findings: &mut Vec<Finding>) -> Option<String> {
    let values = card.field_values("why");
    if values.len() > 1 {
        findings.push(Finding {
            path: path.to_string(),
            detail: format!("card {} has two why: lines; the first is kept", card.key),
        });
    }
    values.first().map(|s| (*s).to_string())
}

/// Build an index from faces already parsed. Used by tests and by `load_dir`.
pub fn build(faces: Vec<Face>, mut findings: Vec<Finding>) -> Index {
    let mut accs: BTreeMap<String, Acc> = BTreeMap::new();
    for face in faces {
        let acc = accs.entry(face.page.clone()).or_default();
        for card in &face.cards {
            absorb_words(acc, &card_text(card));
            if face.face == 8 {
                for target in card.field_values("target") {
                    if !target.is_empty() {
                        acc.targets.insert(target.to_string());
                    }
                }
            }
            if face.face == 1 || face.face == 2 {
                acc.law.push(LawKey {
                    face: face.face,
                    key: card.key.clone(),
                    path: face.path.clone(),
                });
            }
            if face.face == 4 {
                acc.why_cards.insert(card.key.clone());
                match first_why(card, &face.path, &mut findings) {
                    Some(why) => {
                        for word in words::split(&why) {
                            if word.kind == Kind::Key {
                                acc.why_keys.insert(word.norm);
                            }
                        }
                        acc.whys.push(WhyLine { card: card.key.clone(), why });
                    }
                    None => findings.push(Finding {
                        path: face.path.clone(),
                        detail: format!("face 04 card {} has no why: line", card.key),
                    }),
                }
            }
        }
    }

    for (page, acc) in &accs {
        for law in &acc.law {
            if !acc.why_cards.contains(&law.key) {
                findings.push(Finding {
                    path: law.path.clone(),
                    detail: format!(
                        "card {} on face {:02} of {page} has no face 04 card with the same key",
                        law.key, law.face
                    ),
                });
            }
        }
        for target in &acc.targets {
            if !accs.contains_key(target) {
                findings.push(Finding {
                    path: page.clone(),
                    detail: format!("target {target} has no page in this folder"),
                });
            }
        }
    }

    findings.sort_by(|a, b| a.path.cmp(&b.path).then(a.detail.cmp(&b.detail)));

    let mut pages = BTreeMap::new();
    let mut words: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (addr, acc) in accs {
        for norm in acc.words.keys() {
            words.entry(norm.clone()).or_default().insert(addr.clone());
        }
        pages.insert(
            addr,
            Page {
                whys: acc.whys,
                why_keys: acc.why_keys,
                targets: acc.targets,
                words: acc.words,
            },
        );
    }

    Index { pages, words, findings }
}

pub fn load_dir(dir: &Path) -> Result<Index, String> {
    let (faces, findings) = walk(dir)?;
    Ok(build(faces, findings))
}

/// Query words from a typed phrase. Empty when nothing important was typed.
pub fn query_words(text: &str) -> Vec<Word> {
    words::split(text)
}

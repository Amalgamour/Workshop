//! The connect web, in two layers.
//!
//! Written edges come from face 08 `target:` lines.
//! Shared-word edges come from key words inside `why:` lines.
//! A shared word is not a lawful link (axiom 8). A one-way target is not repaired (axiom 7).

use crate::index::Index;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EdgeKind {
    OneWay,
    SharedWord,
    Written,
}

impl EdgeKind {
    pub fn label(self) -> &'static str {
        match self {
            EdgeKind::OneWay => "one-way",
            EdgeKind::SharedWord => "shared-word",
            EdgeKind::Written => "written",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub kind: EdgeKind,
    pub from: String,
    pub to: String,
    pub words: Vec<String>,
}

pub fn derive(index: &Index) -> Vec<Edge> {
    let mut edges = Vec::new();
    let mut written_pairs: BTreeSet<(String, String)> = BTreeSet::new();
    for (from, page) in &index.pages {
        for to in &page.targets {
            written_pairs.insert((from.clone(), to.clone()));
        }
    }
    for (from, to) in &written_pairs {
        let kind = if written_pairs.contains(&(to.clone(), from.clone())) {
            EdgeKind::Written
        } else {
            EdgeKind::OneWay
        };
        edges.push(Edge {
            kind,
            from: from.clone(),
            to: to.clone(),
            words: Vec::new(),
        });
    }

    let mut by_word: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (addr, page) in &index.pages {
        for word in &page.why_keys {
            by_word.entry(word.as_str()).or_default().push(addr.as_str());
        }
    }
    let mut shared: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
    for (word, pages) in by_word {
        if pages.len() < 2 {
            continue;
        }
        for i in 0..pages.len() {
            for j in (i + 1)..pages.len() {
                let (a, b) = if pages[i] < pages[j] {
                    (pages[i], pages[j])
                } else {
                    (pages[j], pages[i])
                };
                shared.entry((a.to_string(), b.to_string())).or_default().insert(word.to_string());
            }
        }
    }
    for ((from, to), words) in shared {
        edges.push(Edge {
            kind: EdgeKind::SharedWord,
            from,
            to,
            words: words.into_iter().collect(),
        });
    }

    edges.sort_by(|a, b| {
        a.kind
            .cmp(&b.kind)
            .then(a.from.cmp(&b.from))
            .then(a.to.cmp(&b.to))
    });
    edges
}

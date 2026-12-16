//! Rank pages for a typed word list. Copy why lines. Do not invent one.

use crate::index::{query_words, Index, WhyLine};
use crate::words::{Kind, Word};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub page: String,
    /// Matched words, in the order they were typed.
    pub matched: Vec<String>,
    /// Sum of the weights of the matched words.
    pub num: u32,
    /// Sum of the weights of the typed words.
    pub den: u32,
    /// How many matched words are key words inside a why line.
    pub why_hits: u32,
    pub whys: Vec<WhyLine>,
    /// Set when the page matched and has no face 04 why line.
    pub hole: Option<String>,
}

/// Pages that share the typed words, best first. No match returns an empty list.
pub fn suggest_text(index: &Index, text: &str) -> Vec<Hit> {
    suggest_words(index, &query_words(text))
}

/// Same ranking as `suggest_text`, for a word list already split.
pub fn suggest_words(index: &Index, query: &[Word]) -> Vec<Hit> {
    if query.is_empty() {
        return Vec::new();
    }
    let den: u32 = query.iter().map(|w| w.kind.weight()).sum();
    let mut hits = Vec::new();
    for (addr, page) in &index.pages {
        let mut matched = Vec::new();
        let mut num = 0;
        let mut why_hits = 0;
        for word in query {
            if page.words.contains_key(&word.norm) {
                matched.push(word.norm.clone());
                num += word.kind.weight();
                if word.kind == Kind::Key && page.why_keys.contains(&word.norm) {
                    why_hits += 1;
                }
            }
        }
        if num == 0 {
            continue;
        }
        let hole = if page.whys.is_empty() {
            Some("no face 04 why line".to_string())
        } else {
            None
        };
        hits.push(Hit {
            page: addr.clone(),
            matched,
            num,
            den,
            why_hits,
            whys: page.whys.clone(),
            hole,
        });
    }
    hits.sort_by(|a, b| {
        b.num
            .cmp(&a.num)
            .then(b.why_hits.cmp(&a.why_hits))
            .then(a.page.cmp(&b.page))
    });
    hits
}

//! Lookup as the words arrive.
//!
//! The index is built once. Each new important word reranks the pages and
//! shows the edges among those pages. A why line is still copied from the page.
//! Nothing is written.

use crate::index::query_words;
use crate::index::Index;
use crate::suggest::{suggest_words, Hit};
use crate::web::{derive, Edge};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// The important word just typed.
    pub word: String,
    /// Important words so far, in order.
    pub so_far: Vec<String>,
    pub hits: Vec<Hit>,
    /// Edges whose both ends are in `hits`. Written and shared-word both show.
    pub edges: Vec<Edge>,
}

pub fn as_you_type(index: &Index, text: &str) -> Vec<Step> {
    let query = query_words(text);
    let all = derive(index);
    let mut steps = Vec::new();
    for i in 0..query.len() {
        let hits = suggest_words(index, &query[..=i]);
        let pages: BTreeSet<&str> = hits.iter().map(|hit| hit.page.as_str()).collect();
        let edges = all
            .iter()
            .filter(|edge| pages.contains(edge.from.as_str()) && pages.contains(edge.to.as_str()))
            .cloned()
            .collect();
        steps.push(Step {
            word: query[i].norm.clone(),
            so_far: query[..=i].iter().map(|word| word.norm.clone()).collect(),
            hits,
            edges,
        });
    }
    steps
}

pub fn render_steps(steps: &[Step]) -> String {
    if steps.is_empty() {
        return "no important word\n".to_string();
    }
    let mut out = String::new();
    for step in steps {
        out.push_str("word ");
        out.push_str(&step.word);
        out.push('\n');
        out.push_str("so-far:");
        for word in &step.so_far {
            out.push(' ');
            out.push_str(word);
        }
        out.push('\n');
        if step.hits.is_empty() {
            out.push_str("no page matched\n");
        }
        for hit in &step.hits {
            out.push_str("page ");
            out.push_str(&hit.page);
            out.push('\n');
            out.push_str(&format!("score {}/{}\n", hit.num, hit.den));
            if hit.whys.is_empty() {
                out.push_str("hole: ");
                out.push_str(hit.hole.as_deref().unwrap_or("no face 04 why line"));
                out.push('\n');
            } else {
                for why in &hit.whys {
                    out.push_str("why ");
                    out.push_str(&why.card);
                    out.push_str(": ");
                    out.push_str(&why.why);
                    out.push('\n');
                }
            }
        }
        out.push_str("web\n");
        if step.edges.is_empty() {
            out.push_str("# none among these pages\n");
        }
        for edge in &step.edges {
            if edge.kind == crate::web::EdgeKind::SharedWord {
                out.push_str("shared-word ");
                out.push_str(&edge.from);
                out.push_str(" ~ ");
                out.push_str(&edge.to);
                out.push('\n');
            } else {
                out.push_str(edge.kind.label());
                out.push(' ');
                out.push_str(&edge.from);
                out.push_str(" -> ");
                out.push_str(&edge.to);
                out.push('\n');
            }
        }
        out.push('\n');
    }
    out
}

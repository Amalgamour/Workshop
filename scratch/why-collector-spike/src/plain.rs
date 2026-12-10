//! The inspectable copy. Derived. The next run does not read it back.

use crate::index::Index;
use crate::suggest::Hit;
use crate::web::Edge;

const HEADER: &str = "\
# why-collector derived index
# derived from the pages. not a source. delete this and rebuild.
# do not edit.
";

pub fn render(index: &Index, edges: &[Edge]) -> String {
    let mut out = String::from(HEADER);
    out.push('\n');
    if index.findings.is_empty() {
        out.push_str("# findings\n# none\n");
    } else {
        out.push_str("# findings\n");
        for finding in &index.findings {
            out.push_str("# ");
            out.push_str(&finding.path);
            out.push_str(": ");
            out.push_str(&finding.detail);
            out.push('\n');
        }
    }
    out.push('\n');
    for (addr, page) in &index.pages {
        out.push_str("page ");
        out.push_str(addr);
        out.push('\n');
        for why in &page.whys {
            out.push_str("why ");
            out.push_str(&why.card);
            out.push_str(": ");
            out.push_str(&why.why);
            out.push('\n');
        }
    }
    out.push('\n');
    for (word, pages) in &index.words {
        out.push_str("word ");
        out.push_str(word);
        out.push('\n');
        for page in pages {
            out.push_str("  ");
            out.push_str(page);
            out.push('\n');
        }
    }
    out.push_str("\nweb\n");
    if edges.is_empty() {
        out.push_str("# none\n");
    }
    for edge in edges {
        match edge.kind {
            crate::web::EdgeKind::SharedWord => {
                out.push_str("shared-word ");
                out.push_str(&edge.from);
                out.push_str(" ~ ");
                out.push_str(&edge.to);
                out.push_str(" words:");
                for word in &edge.words {
                    out.push(' ');
                    out.push_str(word);
                }
                out.push('\n');
            }
            other => {
                out.push_str(other.label());
                out.push(' ');
                out.push_str(&edge.from);
                out.push_str(" -> ");
                out.push_str(&edge.to);
                out.push('\n');
            }
        }
    }
    out
}

pub fn render_hits(hits: &[Hit]) -> String {
    if hits.is_empty() {
        return "no page matched\n".to_string();
    }
    let mut out = String::new();
    for hit in hits {
        out.push_str("page ");
        out.push_str(&hit.page);
        out.push('\n');
        out.push_str(&format!("score {}/{}\n", hit.num, hit.den));
        out.push_str("matched:");
        for word in &hit.matched {
            out.push(' ');
            out.push_str(word);
        }
        out.push('\n');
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
        out.push('\n');
    }
    out
}

use crate::note::{Note, NoteKind, NoteState};
use crate::passage::{parse_document, passages_map, Passage};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FindingCode {
    Lost,
    Open,
    OrphanStrike,
    Unasked,
}

#[derive(Clone, Debug)]
pub struct Finding {
    pub code: FindingCode,
    pub detail: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct CheckReport {
    pub base_name: String,
    pub draft_name: String,
    pub findings: Vec<Finding>,
}

impl CheckReport {
    pub fn pass(&self) -> bool {
        self.findings.is_empty()
    }

    pub fn summary_counts(&self) -> (u32, u32, u32, u32) {
        let mut lost = 0;
        let mut open = 0;
        let mut unasked = 0;
        let mut orphan = 0;
        for f in &self.findings {
            match f.code {
                FindingCode::Lost => lost += 1,
                FindingCode::Open => open += 1,
                FindingCode::Unasked => unasked += 1,
                FindingCode::OrphanStrike => orphan += 1,
            }
        }
        (lost, open, unasked, orphan)
    }
}

fn has_struck_note(notes: &[Note], kinds: &[NoteKind]) -> bool {
    notes.iter().any(|n| {
        matches!(n.state, NoteState::Struck { .. })
            && kinds.iter().any(|k| &n.kind == k)
    })
}

pub fn run_check(base_text: &str, draft_text: &str, base_name: &str, draft_name: &str) -> CheckReport {
    let base_ps = passages_map(&parse_document(base_text));
    let draft_ps = passages_map(&parse_document(draft_text));
    let mut findings = Vec::new();

    for (id, base_p) in &base_ps {
        let draft_p = draft_ps.get(id);
        let draft_body = draft_p.map(|p| p.body.as_str()).unwrap_or("");
        let notes = draft_p.map(|p| p.notes.as_slice()).unwrap_or(&[]);

        if draft_p.is_none() || draft_body.is_empty() {
            if !has_struck_note(notes, &[NoteKind::Remove]) {
                findings.push(Finding {
                    code: FindingCode::Lost,
                    detail: vec![
                        format!("FINDING LOST {id}"),
                        format!("  base: {:?}", truncate(&base_p.body, 80)),
                        "  draft: (missing)".into(),
                        "  notes: (no STRUCK remove)".into(),
                    ],
                });
            }
            continue;
        }

        if base_p.body != draft_p.unwrap().body {
            if !has_struck_note(notes, &[NoteKind::Change, NoteKind::Remove]) {
                findings.push(Finding {
                    code: FindingCode::Lost,
                    detail: vec![
                        format!("FINDING LOST {id}"),
                        format!("  base: {:?}", truncate(&base_p.body, 80)),
                        format!("  draft: {:?}", truncate(draft_body, 80)),
                        "  notes: (no STRUCK change/remove)".into(),
                    ],
                });
            }
        }

        for note in notes {
            match &note.state {
                NoteState::Open => {
                    findings.push(Finding {
                        code: FindingCode::Open,
                        detail: vec![
                            format!("FINDING OPEN {} {} {}", note.id, id, note.kind),
                            format!("  {:?}", note.words),
                        ],
                    });
                }
                NoteState::Struck { .. } => {
                    let changed = base_p.body != draft_p.unwrap().body;
                    match note.kind {
                        NoteKind::Change | NoteKind::Remove => {
                            if !changed && note.kind == NoteKind::Change {
                                findings.push(Finding {
                                    code: FindingCode::OrphanStrike,
                                    detail: vec![
                                        format!("FINDING ORPHAN_STRIKE {} {}", note.id, id),
                                        "  STRUCK change but passage body matches base".into(),
                                    ],
                                });
                            }
                            if note.kind == NoteKind::Remove && !draft_body.is_empty() {
                                findings.push(Finding {
                                    code: FindingCode::OrphanStrike,
                                    detail: vec![
                                        format!("FINDING ORPHAN_STRIKE {} {}", note.id, id),
                                        "  STRUCK remove but passage still present".into(),
                                    ],
                                });
                            }
                        }
                        NoteKind::Add => {
                            if base_p.body == draft_p.unwrap().body {
                                findings.push(Finding {
                                    code: FindingCode::OrphanStrike,
                                    detail: vec![
                                        format!("FINDING ORPHAN_STRIKE {} {}", note.id, id),
                                        "  STRUCK add but no new passage text".into(),
                                    ],
                                });
                            }
                        }
                        NoteKind::Question => {
                            if base_p.body == draft_p.unwrap().body {
                                findings.push(Finding {
                                    code: FindingCode::OrphanStrike,
                                    detail: vec![
                                        format!("FINDING ORPHAN_STRIKE {} {}", note.id, id),
                                        "  STRUCK question without passage change".into(),
                                    ],
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    let base_ids: BTreeSet<_> = base_ps.keys().cloned().collect();
    for (id, draft_p) in &draft_ps {
        if !base_ids.contains(id) && !draft_p.body.is_empty() {
            if !has_struck_note(&draft_p.notes, &[NoteKind::Add]) {
                findings.push(Finding {
                    code: FindingCode::Unasked,
                    detail: vec![
                        format!("FINDING UNASKED {id}"),
                        "  draft adds passage not in base".into(),
                        "  hint: add STRUCK add note or revert text".into(),
                    ],
                });
            }
        } else if let Some(base_p) = base_ps.get(id) {
            if base_p.body != draft_p.body
                && !has_struck_note(&draft_p.notes, &[NoteKind::Change, NoteKind::Remove, NoteKind::Add])
            {
                if !findings.iter().any(|f| {
                    f.detail.first().map(|l| l.contains(id.as_str())).unwrap_or(false)
                        && matches!(f.code, FindingCode::Lost)
                }) {
                    findings.push(Finding {
                        code: FindingCode::Unasked,
                        detail: vec![
                            format!("FINDING UNASKED {id}"),
                            "  draft changes text not covered by any STRUCK note".into(),
                            "  hint: add note or revert text".into(),
                        ],
                    });
                }
            }
        }
    }

    CheckReport {
        base_name: base_name.into(),
        draft_name: draft_name.into(),
        findings,
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::note::format_open_block;
    use crate::passage::inject_passage_markers;

    fn doc(passages: &[(&str, &str)]) -> String {
        passages
            .iter()
            .map(|(id, body)| {
                format!(
                    "<!-- redraft:passage id=\"{id}\" -->\n{body}\n<!-- /redraft:passage -->\n"
                )
            })
            .collect()
    }

    #[test]
    fn silently_dropped_passage_fails() {
        let base = doc(&[("p001", "Keep this."), ("p002", "Also keep.")]);
        let draft = doc(&[("p001", "Keep this.")]);
        let r = run_check(&base, &draft, "draft-01.md", "draft-02.md");
        assert!(!r.pass());
        assert!(r.findings.iter().any(|f| f.code == FindingCode::Lost));
    }

    #[test]
    fn silently_reworded_fails() {
        let base = doc(&[("p001", "Exact wording matters.")]);
        let draft = doc(&[("p001", "Exact wording matter.")]);
        let r = run_check(&base, &draft, "draft-01.md", "draft-02.md");
        assert!(!r.pass());
        assert!(
            r.findings
                .iter()
                .any(|f| matches!(f.code, FindingCode::Lost | FindingCode::Unasked))
        );
    }

    #[test]
    fn struck_change_after_edit_passes() {
        let base = doc(&[("p001", "Hello world.")]);
        let note = format_open_block("R001", NoteKind::Change, "director", "Shorten.");
        let struck = note.replace("OPEN", "STRUCK 2026-12-15T18:00:00Z")
            .replace("reviewer=Director", "integrator=builder");
        let draft = format!(
            "<!-- redraft:passage id=\"p001\" -->\nHello.\n{struck}<!-- /redraft:passage -->\n"
        );
        let r = run_check(&base, &draft, "draft-01.md", "draft-02.md");
        assert!(r.pass(), "{:?}", r.findings);
    }

    #[test]
    fn open_note_fails() {
        let base = doc(&[("p001", "Same.")]);
        let note = format_open_block("R002", NoteKind::Question, "director", "Still open?");
        let draft = format!(
            "<!-- redraft:passage id=\"p001\" -->\nSame.\n{note}<!-- /redraft:passage -->\n"
        );
        let r = run_check(&base, &draft, "draft-01.md", "draft-02.md");
        assert!(!r.pass());
        assert!(r.findings.iter().any(|f| f.code == FindingCode::Open));
    }

    #[test]
    fn inject_markers_splits_paragraphs() {
        let t = "A\n\nB";
        let m = inject_passage_markers(t);
        assert!(m.contains("p001"));
        assert!(m.contains("p002"));
    }
}
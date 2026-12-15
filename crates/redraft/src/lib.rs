pub mod check;
pub mod note;
pub mod passage;
pub mod project;

pub use check::{run_check, CheckReport, Finding, FindingCode};
pub use note::{Note, NoteKind, NoteState};
pub use passage::{inject_passage_markers, parse_document, Passage};
pub use project::Project;
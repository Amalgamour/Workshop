//! A small why collector.
//!
//! It reads markdown face files, indexes the important words, and suggests
//! pages plus their face 04 why lines. The plain index is derived. The pages
//! stay the source. This crate is not wired into wf.

pub mod index;
pub mod page;
pub mod plain;
pub mod suggest;
pub mod typing;
pub mod web;
pub mod words;

pub use index::{load_dir, Index};
pub use suggest::suggest_text;
pub use typing::as_you_type;
pub use web::derive;

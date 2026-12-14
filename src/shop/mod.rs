//! Shop board store — plain files Matthew can open in Notepad (Step 1).
//! SEAM-STEP2: handoff runner will read assignee labels and dispatch.
//! SEAM-STEP3: climb automation will update levels and open level-0 prompts.

pub mod levels;
pub mod store;
pub mod task;

pub use levels::{pick_levels, LevelCard, LevelPick};
pub use store::Shop;
pub use task::{Status, Task};

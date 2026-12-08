//! Local punch clock for page 90.50.10.0427.
//! The clock owns attendance events. It reads a configured wf run folder and does not write it.

mod clock;
mod error;
mod http;
mod redact;
mod store;
mod timeutil;
mod wfread;

pub use clock::{Clock, Outcome};
pub use error::Error;
pub use http::{require_loopback, serve};
pub use timeutil::utc_stamp;

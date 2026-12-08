use std::fmt;

#[derive(Debug)]
pub enum Error {
    Mismatch { field: &'static str, detail: String },
    Refused(String),
    Conflict(String),
    Unavailable,
    Bad(String),
    Io(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Mismatch { field, detail } => write!(f, "{field}: {detail}"),
            Error::Refused(d) | Error::Conflict(d) | Error::Bad(d) | Error::Io(d) => write!(f, "{d}"),
            Error::Unavailable => write!(f, "evidence unavailable"),
        }
    }
}

impl std::error::Error for Error {}

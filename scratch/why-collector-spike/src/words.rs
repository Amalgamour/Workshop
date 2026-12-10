//! Important words, as ruling R11 describes them.
//!
//! The lists are a reading of `crates/ask/src/lib.rs`. They are not a second law.
//! One module holds them so a later change is one edit.

/// Question words (R11: "what" + "name" + "my").
const QUESTION: &[&str] = &[
    "what", "who", "whom", "whose", "where", "when", "why", "how", "which",
];

/// Small linking words kept as signal.
const LINK: &[&str] = &[
    "i", "me", "my", "mine", "myself", "you", "your", "yours", "we", "us", "our", "it", "its",
    "am", "do", "does", "did", "to", "for", "of", "in", "on", "at", "by", "with", "from", "about",
    "into", "over", "under", "after", "before", "up", "out", "off", "than", "as", "if",
];

/// Filler dropped before matching.
const FILLER: &[&str] = &[
    "a", "an", "the", "is", "are", "was", "were", "be", "been", "being", "and", "or", "but", "so",
    "please", "just", "um", "uh", "er", "hey", "hi", "hello", "ok", "okay", "then", "really",
    "very",
];

/// Contractions folded after the apostrophe is removed.
const FOLDS: &[(&str, &str)] = &[
    ("whats", "what"),
    ("whos", "who"),
    ("wheres", "where"),
    ("whens", "when"),
    ("hows", "how"),
    ("im", "i"),
    ("ive", "i"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Key,
    Link,
    Question,
}

impl Kind {
    /// Key words count more. The numbers are provisional, same shape as `crates/ask`.
    pub fn weight(self) -> u32 {
        match self {
            Kind::Key => 2,
            Kind::Link | Kind::Question => 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    pub text: String,
    pub norm: String,
    pub kind: Kind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AsciiError {
    pub at: usize,
    pub byte: u8,
}

/// Printable ASCII (0x20-0x7E) plus newline. Index D04.
pub fn check_ascii(bytes: &[u8]) -> Result<(), AsciiError> {
    for (at, byte) in bytes.iter().copied().enumerate() {
        if byte != b'\n' && !(0x20..=0x7e).contains(&byte) {
            return Err(AsciiError { at, byte });
        }
    }
    Ok(())
}

fn kind_of(norm: &str) -> Option<Kind> {
    if norm.is_empty() || norm.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if FILLER.contains(&norm) {
        None
    } else if QUESTION.contains(&norm) {
        Some(Kind::Question)
    } else if LINK.contains(&norm) {
        Some(Kind::Link)
    } else {
        Some(Kind::Key)
    }
}

/// Important words, in order, with repeats removed.
pub fn split(s: &str) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::new();
    for raw in s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '\'')) {
        let text: String = raw.chars().filter(|c| *c != '\'').collect();
        if text.is_empty() {
            continue;
        }
        let mut norm = text.to_ascii_lowercase();
        if let Some((_, to)) = FOLDS.iter().find(|(from, _)| *from == norm) {
            norm = (*to).to_string();
        }
        let Some(kind) = kind_of(&norm) else {
            continue;
        };
        if out.iter().any(|w| w.norm == norm) {
            continue;
        }
        out.push(Word { text, norm, kind });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r11_what_is_my_name() {
        let norms: Vec<_> = split("What is my name?").into_iter().map(|w| w.norm).collect();
        assert_eq!(norms, vec!["what", "my", "name"]);
    }

    #[test]
    fn drops_filler_and_digits() {
        let norms: Vec<_> = split("the 10.11.21 page").into_iter().map(|w| w.norm).collect();
        assert_eq!(norms, vec!["page"]);
    }

    #[test]
    fn folds_whats() {
        let words = split("whats my name");
        assert_eq!(words[0].norm, "what");
        assert_eq!(words[0].kind, Kind::Question);
    }

    #[test]
    fn rejects_non_ascii() {
        let err = check_ascii(b"caf\xE9").unwrap_err();
        assert_eq!(err.byte, 0xE9);
        assert_eq!(err.at, 3);
    }

    #[test]
    fn allows_newline() {
        assert!(check_ascii(b"line\nline").is_ok());
    }
}

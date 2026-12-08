//! Outward text keeps event ids, times, and pass refs. It drops machine paths and secret values.

pub fn redact(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if let Some(n) = secret_at(input, i) {
            out.push_str("[redacted]");
            i += n;
            continue;
        }
        if let Some(n) = path_at(input, i) {
            out.push_str("[redacted]");
            i += n;
            continue;
        }
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn secret_at(input: &str, i: usize) -> Option<usize> {
    let rest = &input[i..];
    let lower = rest.to_ascii_lowercase();
    for key in ["api_key", "apikey", "token", "password", "secret"] {
        if !lower.starts_with(key) {
            continue;
        }
        let after = &rest[key.len()..];
        let trimmed = after.trim_start_matches([' ', '\t']);
        if !trimmed.starts_with(['=', ':']) {
            continue;
        }
        let sep = after.len() - trimmed.len() + 1;
        let value = &rest[key.len() + sep..];
        let n = value.find(char::is_whitespace).unwrap_or(value.len());
        return Some(key.len() + sep + n);
    }
    None
}

fn path_at(input: &str, i: usize) -> Option<usize> {
    let rest = &input[i..];
    if rest.len() >= 3 && rest.as_bytes()[0].is_ascii_alphabetic() && rest.as_bytes()[1] == b':' && (rest.as_bytes()[2] == b'\\' || rest.as_bytes()[2] == b'/') {
        return Some(take_path(rest));
    }
    if rest.starts_with("\\\\") || rest.starts_with("/home/") || rest.starts_with("/Users/") || rest.starts_with("/tmp/") {
        return Some(take_path(rest));
    }
    None
}

fn take_path(rest: &str) -> usize {
    rest.find(|c: char| c.is_whitespace() || c == '"' || c == ',').unwrap_or(rest.len())
}

#[cfg(test)]
mod tests {
    use super::redact;

    #[test]
    fn hides_paths_and_secrets_and_keeps_hashes() {
        let raw = r#"branch C:\Users\misg\secret token=abc /home/matthew/run hash e818e67f"#;
        let got = redact(raw);
        assert!(!got.contains("Users"));
        assert!(!got.contains("abc"));
        assert!(!got.contains("/home/matthew"));
        assert!(got.contains("e818e67f"));
        assert!(got.contains("[redacted]"));
    }
}

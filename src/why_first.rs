//! Why-first job blocks for template version 5.
//! Compute checks the shape. It does not grade whether a why is true (Q5).

use crate::chars;

/// Q1. done, partly-done, declined, need, blocked.
pub const STATUSES: [&str; 5] = ["done", "partly-done", "declined", "need", "blocked"];

/// One job after a version 5 return is parsed.
#[derive(Debug, PartialEq, Eq)]
pub struct Job {
    pub why: String,
    pub status: String,
    pub did: String,
    pub issues: String,
}

impl Job {
    /// Status is the first word so elevate and jobs_not_done can read it.
    /// why, did, and issues stay on the same line.
    pub fn canonical(&self) -> String {
        format!(
            "{} why: {} did: {} issues: {}",
            self.status,
            one_line(&self.why),
            one_line(&self.did),
            one_line(&self.issues)
        )
    }
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn filled(id: &str, key: &str, v: &str) -> Result<(), String> {
    if v.is_empty() || v.starts_with('<') {
        Err(format!("job {} has no '{key}:' line filled in", chars::escape_line(id)))
    } else {
        Ok(())
    }
}

/// Parse one job block. Lines are `why:`, `status:`, `did:`, and `issues:`.
/// A later line with no key continues the line before it.
pub fn parse_job(id: &str, raw: &str) -> Result<Job, String> {
    let mut why: Option<String> = None;
    let mut status: Option<String> = None;
    let mut did: Option<String> = None;
    let mut issues: Option<String> = None;
    let mut cur: Option<&str> = None;
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim();
            if key == "typed" {
                cur = None;
                continue;
            }
            if matches!(key, "why" | "status" | "did" | "issues") {
                let val = v.trim().to_string();
                match key {
                    "why" => why = Some(val),
                    "status" => status = Some(val),
                    "did" => did = Some(val),
                    "issues" => issues = Some(val),
                    _ => {}
                }
                cur = Some(match key {
                    "why" => "why",
                    "status" => "status",
                    "did" => "did",
                    "issues" => "issues",
                    _ => "",
                });
                continue;
            }
        }
        let Some(c) = cur else { continue };
        let slot = match c {
            "why" => &mut why,
            "status" => &mut status,
            "did" => &mut did,
            "issues" => &mut issues,
            _ => continue,
        };
        if let Some(s) = slot.as_mut() {
            s.push('\n');
            s.push_str(line);
        }
    }
    let why = why.unwrap_or_default();
    filled(id, "why", &why)?;
    let status = status.unwrap_or_default();
    if !STATUSES.contains(&status.as_str()) {
        return Err(format!(
            "job {} status must be one of {}",
            chars::escape_line(id),
            STATUSES.join(", ")
        ));
    }
    let did = did.unwrap_or_default();
    filled(id, "did", &did)?;
    let issues = issues.unwrap_or_default();
    filled(id, "issues", &issues)?;
    Ok(Job { why, status, did, issues })
}

/// Q4. pack review is required on a why-first return, and it must not be a placeholder.
pub fn require_pack_review(v: Option<&str>) -> Result<(), String> {
    let v = v.unwrap_or("").trim();
    if v.is_empty() || v.starts_with('<') {
        Err("the return has no 'pack review:' line filled in".into())
    } else {
        Ok(())
    }
}

/// The old one-line job: first word done, need, or blocked, and no why-block keys.
/// A version 5 return refuses this shape. Versions 1 to 4 still accept it.
/// tests/common writes it. A plain draft packs as 4, so that file stays on the old rule.
pub fn is_legacy_job(raw: &str) -> bool {
    let st = raw.split_whitespace().next().unwrap_or("");
    if !matches!(st, "done" | "need" | "blocked") {
        return false;
    }
    !raw.lines().any(|l| {
        let t = l.trim();
        t.starts_with("why:") || t.starts_with("status:") || t.starts_with("did:") || t.starts_with("issues:")
    })
}

/// Q2. A draft job may carry `reason: ...` until work-card types are seated.
/// No reason is allowed. The rest of the job string stays as it was.
#[allow(dead_code)] // read by tests; jobs() keeps the clause in the job string
pub fn draft_reason(job: &str) -> Option<&str> {
    let rest = job.split("reason:").nth(1)?;
    let clause = rest.split('|').next().unwrap_or(rest).trim();
    if clause.is_empty() { None } else { Some(clause) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLOCK: &str = "\nwhy: The job exists so the reason is written first.\nIt serves axiom 4.\nstatus: done\ndid: src/why_first.rs\nissues: none\n";

    #[test]
    fn why_block_requires_why_status_did_and_issues() {
        let job = parse_job("w01", BLOCK).unwrap();
        assert_eq!(job.status, "done");
        assert!(job.why.contains("axiom 4"), "{}", job.why);
        assert_eq!(job.did, "src/why_first.rs");
        assert_eq!(job.issues, "none");
        assert_eq!(
            job.canonical(),
            "done why: The job exists so the reason is written first. It serves axiom 4. did: src/why_first.rs issues: none"
        );
    }

    #[test]
    fn missing_or_placeholder_why_is_refused() {
        let no_why = "\nstatus: done\ndid: src/a.rs\nissues: none\n";
        let err = parse_job("w01", no_why).unwrap_err();
        assert!(err.contains("has no 'why:'"), "{err}");
        let empty = "\nwhy:\nstatus: done\ndid: src/a.rs\nissues: none\n";
        assert!(parse_job("w01", empty).unwrap_err().contains("has no 'why:'"));
        let placeholder = "\nwhy: <Why do you think this task exists?\nstatus: done\ndid: src/a.rs\nissues: none\n";
        assert!(parse_job("w01", placeholder).unwrap_err().contains("has no 'why:'"));
        assert!(parse_job("w01", "\nwhy: because\nstatus: done\ndid:\nissues: none\n").unwrap_err().contains("has no 'did:'"));
        assert!(parse_job("w01", "\nwhy: because\nstatus: done\ndid: src/a.rs\nissues: <problems\n").unwrap_err().contains("has no 'issues:'"));
    }

    #[test]
    fn status_must_be_one_of_the_five() {
        for status in STATUSES {
            let raw = format!("why: because\nstatus: {status}\ndid: none\nissues: none\n");
            assert_eq!(parse_job("w02", &raw).unwrap().status, status);
        }
        let err = parse_job("w02", "why: because\nstatus: finished\ndid: none\nissues: none\n").unwrap_err();
        assert!(err.contains("status must be one of"), "{err}");
        assert!(err.contains("partly-done") && err.contains("declined"), "{err}");
    }

    #[test]
    fn pack_review_must_be_filled() {
        assert!(require_pack_review(None).unwrap_err().contains("pack review"));
        assert!(require_pack_review(Some("")).unwrap_err().contains("pack review"));
        assert!(require_pack_review(Some("<look-back")).unwrap_err().contains("pack review"));
        assert!(require_pack_review(Some("the whys match")).is_ok());
    }

    #[test]
    fn legacy_job_line_is_not_a_why_block() {
        assert!(is_legacy_job("done - a is 2"));
        assert!(is_legacy_job("need - authority"));
        assert!(is_legacy_job("blocked - missing tool"));
        assert!(!is_legacy_job("\nwhy: because\nstatus: done\ndid: none\nissues: none"));
        assert!(!is_legacy_job("declined - the ask is bad"));
        assert!(!is_legacy_job("partly-done - half"));
        assert!(!is_legacy_job(""));
    }

    #[test]
    fn draft_reason_is_optional() {
        assert_eq!(draft_reason("reason: axiom 4 | ask: add the parser"), Some("axiom 4"));
        assert_eq!(draft_reason("set a to 2"), None);
        assert_eq!(draft_reason("reason: "), None);
        assert_eq!(draft_reason("reason: frame holds"), Some("frame holds"));
    }
}

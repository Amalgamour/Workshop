//! Level-4 rule table: plain text picks primary/second/third (Step 1).
//! ASSUME-BOARD-LEVEL-1: first matching substring wins; no ML.

use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct LevelCard {
    pub primary: u8,
    pub second: Option<u8>,
    pub third: Option<u8>,
    pub kind: String,
    pub reason: String,
    pub source: String,
}

#[derive(Debug, Clone)]
pub enum LevelPick {
    Matched(LevelCard),
    /// No rule matched — Steps 2–3 would ask level 3 then 1.
    Unsure,
}

#[derive(Debug, Clone)]
pub struct Rule {
    pattern: String,
    primary: u8,
    second: Option<u8>,
    third: Option<u8>,
    kind: String,
    reason: String,
}

pub fn load_rules(path: &Path) -> Result<Vec<Rule>, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse_rules(&raw)
}

pub fn parse_rules(raw: &str) -> Result<Vec<Rule>, String> {
    let mut out = Vec::new();
    for (i, line) in raw.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split('|').map(|s| s.trim()).collect();
        if parts.len() < 6 {
            return Err(format!(
                "level-rules line {}: need pattern|P|S|T|kind|reason",
                i + 1
            ));
        }
        let primary = parse_level(parts[1])?;
        let second = parse_opt_level(parts[2])?;
        let third = parse_opt_level(parts[3])?;
        out.push(Rule {
            pattern: parts[0].to_lowercase(),
            primary,
            second,
            third,
            kind: parts[4].to_string(),
            reason: parts[5..].join("|"),
        });
    }
    Ok(out)
}

fn parse_level(s: &str) -> Result<u8, String> {
    let n: u8 = s
        .parse()
        .map_err(|_| format!("bad level number {s:?}"))?;
    if n > 4 {
        return Err(format!("level must be 0–4, got {n}"));
    }
    Ok(n)
}

fn parse_opt_level(s: &str) -> Result<Option<u8>, String> {
    let t = s.trim();
    if t.is_empty() || t == "-" || t == "—" || t == "–" {
        return Ok(None);
    }
    Ok(Some(parse_level(t)?))
}

pub fn pick_levels(title: &str, rules: &[Rule]) -> LevelPick {
    let low = title.to_lowercase();
    for r in rules {
        if !r.pattern.is_empty() && low.contains(&r.pattern) {
            return LevelPick::Matched(LevelCard {
                primary: r.primary,
                second: r.second,
                third: r.third,
                kind: r.kind.clone(),
                reason: r.reason.clone(),
                source: format!("rule:{}", r.pattern),
            });
        }
    }
    LevelPick::Unsure
}

/// Pasteable levels sheet (t915u) — embedded so WHITE01 works offline.
pub const LEVELS_SHEET: &str = r#"WORKSHOP INTELLIGENCE LEVELS (Director numbering t913u)
Cheapest authority first: try level 4 before 3 before 2 before 1 before 0.

  0  Director   — purpose, taste, responsibility; can change the goal
  1  LLM        — explore, draft, weigh tradeoffs, critique
  2  Procedure  — designed, resumable routines (walk, templates)
  3  Search     — small SeqAddr / path search (not seated yet)
  4  Script     — fixed rules: hash, diff, tests, validators

Each task has primary / second / third = default climb path (cheapest → next).
Stuck → climb toward 0 (more authority, more cost).
Command `climb` / handoff to models = Steps 2–3 (not built in Step 1).

Pin (design): page 90.50.10.1801 face 01 — ASSUME until seated.
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_rule_picks_level_4() {
        let rules = parse_rules(
            "hash|4|3|1|K4|Exact compare\ndesign|1|0|-|K2|Design prose\n",
        )
        .unwrap();
        match pick_levels("Please hash the return file", &rules) {
            LevelPick::Matched(c) => {
                assert_eq!(c.primary, 4);
                assert_eq!(c.second, Some(3));
                assert_eq!(c.kind, "K4");
            }
            LevelPick::Unsure => panic!("expected match"),
        }
    }

    #[test]
    fn no_match_is_unsure() {
        let rules = parse_rules("hash|4|3|1|K4|Exact\n").unwrap();
        assert!(matches!(
            pick_levels("Invent a new biome system", &rules),
            LevelPick::Unsure
        ));
    }
}

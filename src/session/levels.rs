//! Plain-words level cards (INT-LEVEL §5–§6). Codes live in the rules file only.
//! ASSUME-CL-3 / ASSUME-WS-LEVELS-1: page 90.50.10.1801 not seated; seed file under .ws/.

use crate::log::Res;
use std::fs;
use std::path::Path;

/// Default rules when `.ws/level-rules.txt` is missing (framing seed).
pub const DEFAULT_RULES: &str = r#"# level-rules.txt — ASSUME until page 90.50.10.1801 seated
# format: KIND|match-substr|primary|second|third|reason-plain
# levels: 0 Director, 1 LLM, 2 procedure, 3 search, 4 script (cheapest first = higher number)
K4|hash|4|3|1|Exact compare / hash is script work
K4|smoke|4|2|1|Named checker script is script work
K9|test|4|2|1|Automated test run is script work
K8|file|4|3|1|Create or edit a known file path is script work
K8|print|4|3|1|Print a fixed layout is script work
K2|loop|2|4|1|Interactive loop needs a short procedure
K2|input|2|4|1|User input handling is procedure then script
K6|face|1|0|3|Face / law ask needs an LLM then Director
K6|rules|1|3|0|Reading hidden rules may need LLM then search
K1|why|1|0|—|Open judgment stays with LLM then Director
DEFAULT|*|4|3|1|Default cheapest: try script, then search, then LLM
"#;

#[derive(Clone, Debug)]
pub struct LevelCard {
    pub kind: String,
    pub primary: u8,
    pub second: u8,
    pub third: Option<u8>,
    pub reason: String,
}

impl LevelCard {
    /// Plain words for the board / show job (no raw codes required on screen).
    pub fn plain_words(&self) -> String {
        let p = level_word(self.primary);
        let s = level_word(self.second);
        let t = self
            .third
            .map(level_word)
            .unwrap_or_else(|| "none".into());
        format!(
            "Level {} {}, if blocked {} {}, then {} {} — {}",
            self.primary, p, self.second, s, self.third.map(|n| n.to_string()).unwrap_or_else(|| "—".into()), t, self.reason
        )
    }
}

fn level_word(n: u8) -> String {
    match n {
        0 => "Director".into(),
        1 => "LLM".into(),
        2 => "procedure".into(),
        3 => "search".into(),
        4 => "script".into(),
        _ => format!("L{n}"),
    }
}

pub fn ensure_rules_file(ws: &Path) -> Res<std::path::PathBuf> {
    let path = ws.join("level-rules.txt");
    if !path.exists() {
        fs::write(&path, DEFAULT_RULES).map_err(|e| e.to_string())?;
    }
    Ok(path)
}

pub fn load_rules(ws: &Path) -> Res<Vec<(String, String, LevelCard)>> {
    let path = ensure_rules_file(ws)?;
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() < 6 {
            continue;
        }
        let kind = parts[0].trim().to_string();
        let needle = parts[1].trim().to_lowercase();
        let primary: u8 = parts[2].trim().parse().unwrap_or(4);
        let second: u8 = parts[3].trim().parse().unwrap_or(3);
        let third = match parts[4].trim() {
            "—" | "-" | "" => None,
            s => s.parse().ok(),
        };
        let reason = parts[5].trim().to_string();
        out.push((
            kind.clone(),
            needle,
            LevelCard {
                kind,
                primary,
                second,
                third,
                reason,
            },
        ));
    }
    Ok(out)
}

pub fn card_for(ws: &Path, title: &str) -> Res<LevelCard> {
    let rules = load_rules(ws)?;
    let lower = title.to_lowercase();
    for (_kind, needle, card) in &rules {
        if needle == "*" {
            continue;
        }
        if lower.contains(needle) {
            return Ok(card.clone());
        }
    }
    if let Some((_, _, card)) = rules.iter().find(|(k, n, _)| k == "DEFAULT" || n == "*") {
        return Ok(card.clone());
    }
    Ok(LevelCard {
        kind: "DEFAULT".into(),
        primary: 4,
        second: 3,
        third: Some(1),
        reason: "Default cheapest path".into(),
    })
}

pub fn sheet_text(ws: &Path) -> Res<String> {
    let _ = ensure_rules_file(ws)?;
    Ok(format!(
        "Levels (Director numbering)\n\
         0 Director — person decides\n\
         1 LLM — large language model\n\
         2 procedure — refined compute / checklist\n\
         3 search — small SeqAddr search (stand-in until seated)\n\
         4 script — cheapest: named script or hash check\n\
         \n\
         Rule: try the highest number first (cheapest). Climb toward 0 when blocked.\n\
         Each item shows primary / second / third as plain words.\n\
         Rules file: {}\n\
         (ASSUME-WS-LEVELS-1: seated page 90.50.10.1801 not on this branch yet)\n",
        ws.join("level-rules.txt").display()
    ))
}

pub fn list_kinds(ws: &Path) -> Res<String> {
    let rules = load_rules(ws)?;
    let mut lines = vec!["Kind codes (from level-rules.txt; face 04 list when seated):".to_string()];
    for (kind, needle, card) in rules {
        lines.push(format!(
            "  {kind} match={needle} P{} S{} T{} — {}",
            card.primary,
            card.second,
            card.third.map(|n| n.to_string()).unwrap_or_else(|| "—".into()),
            card.reason
        ));
    }
    Ok(lines.join("\n") + "\n")
}

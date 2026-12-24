//! WS04 — Level-2 deterministic assignment-review advisory (Clerk).
//!
//! Detects short lists, generic process wording, and duplicate items.
//! Never blocks issue or unattended callers. Does not judge adequacy (L1)
//! and does not invent host/attachment verification.

use serde_json::{json, Value};

/// Stable advisory codes (JSON). Human phrases stay separate.
pub const CODE_SHORT_LIST: &str = "short_list";
pub const CODE_GENERIC_WORKFLOW: &str = "generic_workflow";
pub const CODE_REPEATED_ITEM: &str = "repeated_item";

/// Trial threshold: three or fewer items → short_list (Matthew may change).
pub const SHORT_LIST_THRESHOLD: usize = 3;

/// Known generic process phrases (normalized: lower, collapsed space, trim trailing `.`).
fn generic_phrases() -> &'static [&'static str] {
    &[
        "build and challenge",
        "implement and challenge",
        "correct and challenge",
        "return evidence and limitations",
        "return evidence and limits",
        "verify inputs and record expectations",
        "verify pins and predictions",
        "verify baseline and expectations",
        "verify pins and predict",
    ]
}

fn norm_text(s: &str) -> String {
    let collapsed: String = s
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    collapsed.trim_end_matches('.').to_string()
}

fn item_texts(pack: &Value) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(arr) = pack["items"].as_array() {
        for (i, it) in arr.iter().enumerate() {
            let id = it["id"]
                .as_str()
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("w{:02}", i + 1));
            let desc = it["description"]
                .as_str()
                .or_else(|| it["text"].as_str())
                .unwrap_or("")
                .to_string();
            out.push((id, desc));
        }
    }
    out
}

/// Pure L2 review. Returns empty triggered=false when no flags fire.
pub fn assignment_review(pack: &Value) -> Value {
    let items = item_texts(pack);
    let texts: Vec<String> = items.iter().map(|(_, d)| norm_text(d)).collect();
    let mut codes: Vec<&str> = Vec::new();
    let mut flags: Vec<&str> = Vec::new();

    if texts.len() <= SHORT_LIST_THRESHOLD {
        codes.push(CODE_SHORT_LIST);
        flags.push("short list");
    }
    let generic = generic_phrases();
    let generic_hits = texts
        .iter()
        .filter(|t| generic.iter().any(|g| g == t))
        .count();
    if generic_hits >= 2 {
        codes.push(CODE_GENERIC_WORKFLOW);
        flags.push("generic workflow steps");
    }
    let unique: std::collections::BTreeSet<_> = texts.iter().cloned().collect();
    if !texts.is_empty() && unique.len() < texts.len() {
        codes.push(CODE_REPEATED_ITEM);
        flags.push("repeated item wording");
    }

    let triggered = !codes.is_empty();
    let id = pack["id"].as_str().unwrap_or("");
    let objective = pack["objective"].as_str().unwrap_or("");
    let item_objs: Vec<Value> = items
        .iter()
        .map(|(iid, d)| json!({ "id": iid, "description": d }))
        .collect();

    let near = "Near view: Can the worker fulfil every required outcome from these items? What evidence proves each result, and where could a fresh session resume?";
    let far = "Far view: Given time, dependencies, permissions and remaining capacity, what related stage could the same worker finish before a human decision? What specifically requires stopping?";
    let options_line =
        "Options: expand, split, or retain with a brief reason. No minimum item count. Advisory only — does not block issue.";

    let mut message = String::new();
    if triggered {
        message.push_str(&format!(
            "Prime review for {id} ({} items, {})\n",
            texts.len(),
            flags.join(", ")
        ));
        message.push_str(&format!("Objective: {objective}\n"));
        message.push_str("Items:\n");
        for (iid, d) in &items {
            message.push_str(&format!("  {iid}: {d}\n"));
        }
        message.push_str(near);
        message.push('\n');
        message.push_str(far);
        message.push('\n');
        message.push_str(options_line);
        message.push('\n');
        message.push_str(
            "Clerk note: host/attachment evidence is not evaluated here; missing host proof stays unverified.\n",
        );
    }

    json!({
        "triggered": triggered,
        "codes": codes,
        "flags": flags,
        "item_count": texts.len(),
        "items": item_objs,
        "objective": objective,
        "pack_id": id,
        "revision": pack["revision"],
        "pack_hash": pack["pack_hash"],
        "near_view": near,
        "far_view": far,
        "options": ["expand", "split", "retain"],
        "message": message,
        // L2 never invents host verification from unstructured attachments.
        "host_evidence": "unverified",
        "host_evidence_note": "Clerk does not understand unstructured attachments; missing host evidence stays unverified.",
    })
}

/// Merge prior `assignment_reviews` on the pack into the advisory view.
pub fn enrich_with_prior_response(mut advisory: Value, pack: &Value) -> Value {
    let cur_hash = pack["pack_hash"].as_str().unwrap_or("");
    let cur_rev = pack["revision"].as_u64().unwrap_or(0);
    let reviews = pack["assignment_reviews"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let last = reviews.last().cloned();
    let (answered, needs_fresh) = match last {
        Some(ref r) => {
            let same_hash = r["pack_hash"].as_str() == Some(cur_hash);
            let same_rev = r["revision"].as_u64() == Some(cur_rev);
            let fresh = !(same_hash && same_rev);
            (Some(r.clone()), fresh)
        }
        None => (None, advisory["triggered"].as_bool() == Some(true)),
    };
    advisory["answered"] = match answered {
        Some(a) => a,
        None => Value::Null,
    };
    advisory["needs_fresh_review"] = json!(needs_fresh && advisory["triggered"] == true);
    // Ask-once: when answered for this revision+hash, viewing still shows the
    // advisory but marks ask_again=false so callers know not to re-prompt.
    let ask_again = advisory["triggered"] == true
        && (advisory["answered"].is_null() || advisory["needs_fresh_review"] == true);
    advisory["ask_again"] = json!(ask_again);
    advisory
}

/// Human text for CLI/TUI (stderr or plain stdout helpers).
pub fn format_human(advisory: &Value) -> String {
    if advisory["triggered"].as_bool() != Some(true) {
        return String::new();
    }
    let mut s = advisory["message"].as_str().unwrap_or("").to_string();
    if let Some(ans) = advisory["answered"].as_object() {
        s.push_str(&format!(
            "Prior response: {} — {}\n",
            ans.get("decision").and_then(|v| v.as_str()).unwrap_or("?"),
            ans.get("why").and_then(|v| v.as_str()).unwrap_or("")
        ));
        if advisory["needs_fresh_review"].as_bool() == Some(true) {
            s.push_str("Scope changed since that response — fresh review needed.\n");
        } else {
            s.push_str("Already answered for this revision/hash (ask once).\n");
        }
    }
    s
}

#[cfg(test)]
mod unit {
    use super::*;

    #[test]
    fn short_generic_historical_template_triggers() {
        let pack = json!({
            "id": "L100",
            "objective": "research",
            "revision": 1,
            "pack_hash": "abc",
            "items": [
                {"id": "w01", "description": "Verify pins and predict"},
                {"id": "w02", "description": "Implement and challenge"},
                {"id": "w03", "description": "Return evidence and limits"},
            ]
        });
        let a = assignment_review(&pack);
        assert_eq!(a["triggered"], true);
        let codes = a["codes"].as_array().unwrap();
        assert!(codes.iter().any(|c| c == CODE_SHORT_LIST));
        assert!(codes.iter().any(|c| c == CODE_GENERIC_WORKFLOW));
    }

    #[test]
    fn specific_four_item_list_silent() {
        let pack = json!({
            "id": "X",
            "objective": "geometry",
            "items": [
                {"id": "w01", "description": "Generate post"},
                {"id": "w02", "description": "Generate trunk"},
                {"id": "w03", "description": "Reject open caps"},
                {"id": "w04", "description": "Verify ring order"},
            ]
        });
        let a = assignment_review(&pack);
        assert_eq!(a["triggered"], false);
    }

    #[test]
    fn repeated_six_triggers_repeated() {
        let items: Vec<Value> = (1..=6)
            .map(|i| json!({"id": format!("w{i:02}"), "description": "Write output"}))
            .collect();
        let pack = json!({"id": "R", "objective": "o", "items": items});
        let a = assignment_review(&pack);
        assert!(a["codes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c == CODE_REPEATED_ITEM));
    }
}

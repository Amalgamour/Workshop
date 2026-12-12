//! Guided tg-0.1 grammar walk — the real workstation program (D167 / D168).
//! Framing only (t813u): no locks, guards, or secured sign-in.
//! Rulings: D162–D169.

use crate::log::{self, Res};
use crate::prompt::{need_yes_no, AskResult, Prompter, StdinPrompt};
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

const PREFIX: &str = "workstation:";
const WS_DIR: &str = ".ws";

pub fn run(root: &Path) -> Res<()> {
    let mut p = StdinPrompt;
    run_with(root, &mut p)
}

pub fn run_with(root: &Path, pr: &mut dyn Prompter) -> Res<()> {
    pr.say(&format!("{PREFIX} Workstation guided CLI (grammar walk). Framing loop only."));
    let ws = root.join(WS_DIR);
    fs::create_dir_all(&ws).map_err(|e| e.to_string())?;

    let cfg_path = ws.join("config.json");
    if !cfg_path.exists() {
        return Err(format!(
            "Missing {}. Copy demo/workstation/sample-grammar-worker/.ws/config.json first.",
            cfg_path.display()
        ));
    }
    let cfg: Value = read_json(&cfg_path)?;
    let worker = cfg
        .get("worker")
        .and_then(|v| v.as_str())
        .unwrap_or("builder")
        .to_string();
    let role = cfg
        .get("role")
        .and_then(|v| v.as_str())
        .unwrap_or("builder")
        .to_string();

    let pack_rel = cfg
        .get("grammar_pack")
        .and_then(|v| v.as_str())
        .unwrap_or("pack.tg.json");
    let pack_path = resolve_path(root, pack_rel);
    if !pack_path.exists() {
        return Err(format!("Pack not found: {}", pack_path.display()));
    }
    let pack: Value = read_json(&pack_path)?;

    // Optional: where to also file the return for face 05 (D169 — via tails, no new faced page).
    let face05 = cfg
        .get("face05_return")
        .and_then(|v| v.as_str())
        .map(|s| resolve_path(root, s));

    identity_confirm(pr, &worker, &role)?;
    print_hand(pr, &pack)?;

    let items = work_items(&pack);
    if items.is_empty() {
        return Err("pack: no wNN work items".into());
    }

    let mut answers = Map::new();
    for (i, item) in items.iter().enumerate() {
        let iid = item
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("?")
            .to_string();
        pr.say(&format!("{PREFIX} --- Item {} of {} ---", i + 1, items.len()));
        let entry = collect_item(pr, item)?;
        answers.insert(iid, entry);
    }

    let title = pack
        .pointer("/pack/title")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let body = json!({
        "grammar_version": "tg-0.1",
        "pack_ref": title,
        "worker": worker,
        "filed_at": log::iso(log::now()),
        "items": Value::Object(answers),
    });

    let outbox = ws.join("outbox");
    fs::create_dir_all(&outbox).map_err(|e| e.to_string())?;
    let out_path = outbox.join("return.tg.json");
    write_json(&out_path, &body)?;
    pr.say(&format!("{PREFIX} Return filed: {}", out_path.display()));

    if let Some(face_path) = face05 {
        if let Some(parent) = face_path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        write_json(&face_path, &body)?;
        pr.say(&format!(
            "{PREFIX} Face 05 return filed (via tails, no new faced page — D169): {}",
            face_path.display()
        ));
    }

    pr.say(&format!(
        "{PREFIX} Done. Check with: python3 docs/design/template-grammar/check.py --pack {} --return {}",
        pack_path.display(),
        out_path.display()
    ));
    Ok(())
}

fn identity_confirm(pr: &mut dyn Prompter, worker: &str, role: &str) -> Res<()> {
    pr.say(&format!("{PREFIX} You are {worker}, {role}. Right? (yes / no)"));
    match pr.ask("> ") {
        AskResult::Eof => return Err("eof at sign-in".into()),
        AskResult::Answer(a) => {
            if a.trim().eq_ignore_ascii_case("yes") || a.trim().eq_ignore_ascii_case("y") {
                pr.say(&format!("{PREFIX} Signed in."));
                Ok(())
            } else {
                Err("sign-in declined".into())
            }
        }
    }
}

fn print_hand(pr: &mut dyn Prompter, pack: &Value) -> Res<()> {
    let title = pack
        .pointer("/pack/title")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let grammar = pack
        .get("grammar_version")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    pr.say(&format!("{PREFIX} Pack: {title} · grammar {grammar}"));
    if let Some(goals) = pack.pointer("/pack/goals").and_then(|v| v.as_array()) {
        let g: Vec<&str> = goals.iter().filter_map(|v| v.as_str()).collect();
        pr.say(&format!("{PREFIX} Goals: {}", g.join("; ")));
    }
    pr.say(&format!(
        "{PREFIX} Lead work items (lead why shown; you are not asked a job why):"
    ));
    for item in work_items(pack) {
        let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("?");
        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
        pr.say(&format!("{PREFIX}   {id}: {name}"));
        if let Some(lw) = item.get("lead_why") {
            if let Some(r) = lw.get("reasoning").and_then(|v| v.as_str()) {
                pr.say(&format!("{PREFIX}     lead why: {r}"));
            }
            if let Some(ax) = lw.get("axiom").and_then(|v| v.as_str()) {
                if !ax.is_empty() {
                    pr.say(&format!("{PREFIX}     axiom cite (optional): {ax}"));
                }
            }
        }
        let prompt = item
            .get("template_prompt_response")
            .and_then(|v| v.as_str())
            .unwrap_or("What was the outcome?");
        pr.say(&format!("{PREFIX}     prompt: ({prompt})"));
    }
    Ok(())
}

fn work_items(pack: &Value) -> Vec<Value> {
    pack.get("fields")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter(|f| {
                    f.get("id")
                        .and_then(|v| v.as_str())
                        .map(|id| id.starts_with('w') && id.len() == 3)
                        .unwrap_or(false)
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}

fn collect_item(pr: &mut dyn Prompter, item: &Value) -> Res<Value> {
    let iid = item.get("id").and_then(|v| v.as_str()).unwrap_or("?");
    let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
    pr.say(&format!("{PREFIX} Item {iid}: {name}"));
    let prompt = item
        .get("template_prompt_response")
        .and_then(|v| v.as_str())
        .unwrap_or("What was the outcome?");
    pr.say(&format!("{PREFIX} {prompt}"));
    let response = match pr.ask("> ") {
        AskResult::Eof => return Err(format!("{iid}: eof waiting for response")),
        AskResult::Answer(a) => a.trim().to_string(),
    };
    if response.is_empty() {
        return Err(format!("{iid}: Response required."));
    }
    let mut entry = json!({ "response": response });

    // D163: skip requests on success
    let completed = need_yes_no(
        pr,
        &format!(
            "{PREFIX} {iid}: Did you complete this task successfully (no extra permission needed)? (yes / no) > "
        ),
    )?;
    match completed {
        None => return Err(format!("{iid}: eof at complete?")),
        Some(true) => {}
        Some(false) => {
            pr.say(&format!(
                "{PREFIX} {iid}: Request kind? need / blocked / gap (known gap outside frame) / face (ask for face 01 or other — D169)"
            ));
            let kind = match pr.ask("> ") {
                AskResult::Eof => return Err(format!("{iid}: eof at request kind")),
                AskResult::Answer(a) => a.trim().to_lowercase(),
            };
            if !matches!(kind.as_str(), "need" | "blocked" | "gap" | "face") {
                return Err(format!("{iid}: Use need, blocked, gap, or face."));
            }
            pr.say(&format!(
                "{PREFIX} {iid}: Why (reasoning). Axiom number only if it changes the outcome (optional):"
            ));
            let reasoning = match pr.ask("> ") {
                AskResult::Eof => return Err(format!("{iid}: eof at why")),
                AskResult::Answer(a) => a.trim().to_string(),
            };
            if reasoning.is_empty() {
                return Err(format!("{iid}: Reasoning required on a request."));
            }
            pr.say(&format!(
                "{PREFIX} {iid}: Axiom number if it changes the outcome (empty to skip):"
            ));
            let axiom = match pr.ask("> ") {
                AskResult::Eof => String::new(),
                AskResult::Answer(a) => a.trim().to_string(),
            };
            let mut why = json!({ "reasoning": reasoning });
            if !axiom.is_empty() {
                why["axiom"] = json!(axiom);
            }
            let mut req = json!({ "kind": kind, "why": why });
            match kind.as_str() {
                "face" => {
                    pr.say(&format!("{PREFIX} {iid}: Which face? (default 01)"));
                    let face = match pr.ask("> ") {
                        AskResult::Eof => "01".into(),
                        AskResult::Answer(a) => {
                            let t = a.trim();
                            if t.is_empty() {
                                "01".into()
                            } else {
                                t.to_string()
                            }
                        }
                    };
                    req["face"] = json!(face);
                    pr.say(&format!(
                        "{PREFIX} Noted. Pack comes from the template; results still return via face 05 tails (D169)."
                    ));
                }
                "gap" => {
                    pr.say(&format!("{PREFIX} {iid}: Describe the known gap:"));
                    let body = match pr.ask("> ") {
                        AskResult::Eof => return Err(format!("{iid}: eof at gap")),
                        AskResult::Answer(a) => a.trim().to_string(),
                    };
                    if body.is_empty() {
                        return Err(format!("{iid}: Gap text required."));
                    }
                    req["gap"] = json!(body);
                    pr.say(&format!("{PREFIX} {iid}: Optional stage note (empty to skip):"));
                    if let AskResult::Answer(stage) = pr.ask("> ") {
                        let stage = stage.trim();
                        if !stage.is_empty() {
                            req["stage_note"] = json!(stage);
                        }
                    }
                }
                "need" | "blocked" => {
                    pr.say(&format!("{PREFIX} {iid}: Describe the request:"));
                    let body = match pr.ask("> ") {
                        AskResult::Eof => return Err(format!("{iid}: eof at request body")),
                        AskResult::Answer(a) => a.trim().to_string(),
                    };
                    if body.is_empty() {
                        return Err(format!("{iid}: Request text required."));
                    }
                    req[&kind] = json!(body);
                }
                _ => {}
            }
            entry["requests"] = json!([req]);
        }
    }

    collect_insight(pr, iid, &mut entry)?;
    Ok(entry)
}

fn collect_insight(pr: &mut dyn Prompter, iid: &str, entry: &mut Value) -> Res<()> {
    pr.say(&format!(
        "{PREFIX} {iid}: Optional insight — reason (plain) or issue (problem even on success)? empty / reason / issue"
    ));
    let kind = match pr.ask("> ") {
        AskResult::Eof => return Ok(()),
        AskResult::Answer(a) => a.trim().to_lowercase(),
    };
    if kind == "reason" || kind == "issue" {
        pr.say(&format!("{PREFIX} {iid}: Insight text:"));
        if let AskResult::Answer(text) = pr.ask("> ") {
            let text = text.trim();
            if !text.is_empty() {
                entry["insights"] = json!([{ "kind": kind, "text": text }]);
            }
        }
    }
    Ok(())
}

fn read_json(path: &Path) -> Res<Value> {
    let raw = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&raw).map_err(|e| format!("{}: {e}", path.display()))
}

fn write_json(path: &Path, v: &Value) -> Res<()> {
    let s = serde_json::to_string_pretty(v).map_err(|e| e.to_string())? + "\n";
    fs::write(path, s).map_err(|e| format!("{}: {e}", path.display()))
}

fn resolve_path(root: &Path, rel: &str) -> PathBuf {
    let p = PathBuf::from(rel);
    if p.is_absolute() {
        p
    } else {
        root.join(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prompt::VecPrompt;
    use std::fs;

    fn write_pack(dir: &Path) {
        let pack = r#"{
  "grammar_version": "tg-0.1",
  "pack": {"title": "unit pack", "goals": ["g1"]},
  "fields": [
    {"id": "w01", "name": "One", "datatype": "Words",
     "template_prompt_response": "What was the outcome?",
     "lead_why": {"reasoning": "Do one because first."}}
  ]
}"#;
        fs::write(dir.join("pack.tg.json"), pack).unwrap();
        fs::create_dir_all(dir.join(".ws")).unwrap();
        fs::write(
            dir.join(".ws/config.json"),
            r#"{"worker":"unit","role":"builder","grammar_pack":"pack.tg.json","face05_return":"pages/10.10.10.9091/05.01/return.tg.json"}"#,
        )
        .unwrap();
    }

    #[test]
    fn success_skips_requests_and_files_face05() {
        let dir = std::env::temp_dir().join(format!("ws-gram-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        write_pack(&dir);
        let mut pr = VecPrompt::new([
            "yes",
            "built it",
            "yes",
            "",
        ]);
        run_with(&dir, &mut pr).unwrap();
        let ret: Value =
            serde_json::from_str(&fs::read_to_string(dir.join(".ws/outbox/return.tg.json")).unwrap())
                .unwrap();
        assert_eq!(ret["worker"], "unit");
        assert!(ret["items"]["w01"].get("requests").is_none());
        assert!(dir
            .join("pages/10.10.10.9091/05.01/return.tg.json")
            .exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn face_request_records_face_01() {
        let dir = std::env::temp_dir().join(format!("ws-gram-face-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        write_pack(&dir);
        let mut pr = VecPrompt::new([
            "yes",
            "need law",
            "no",
            "face",
            "Need face 01 for bound rules",
            "",
            "01",
            "",
        ]);
        run_with(&dir, &mut pr).unwrap();
        let ret: Value =
            serde_json::from_str(&fs::read_to_string(dir.join(".ws/outbox/return.tg.json")).unwrap())
                .unwrap();
        let req = &ret["items"]["w01"]["requests"][0];
        assert_eq!(req["kind"], "face");
        assert_eq!(req["face"], "01");
        let _ = fs::remove_dir_all(&dir);
    }
}

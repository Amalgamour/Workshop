//! Guided tg-0.1 grammar walk — the real workstation program (D167 / D168).
//! Framing only (t813u): no locks, guards, or secured sign-in.
//! Rulings: D162–D169. Session stop/resume settles WS-O12 for the grammar walk.
//! Face 05 return is a real tail file `FF.return` (ASSUME-FACE05-2), never a new faced page.

use crate::log::{self, Res};
use crate::prompt::{need_yes_no, yes_no, AskResult, Prompter, StdinPrompt};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

const PREFIX: &str = "workstation:";
const WS_DIR: &str = ".ws";
const STOP: &str = "stop";

#[derive(Debug)]
enum WalkCtrl {
    Cont(String),
    Stop,
    Eof,
}

pub fn run(root: &Path) -> Res<()> {
    let mut p = StdinPrompt;
    run_with(root, &mut p)
}

/// Framing: append a `report-override` line on the face 05 pass log (core design §2c).
/// Never a new faced page. Locks/guards not applied (t813u).
pub fn report_override(
    root: &Path,
    page: &str,
    pass: u32,
    item: &str,
    decision: &str,
    note: &str,
    who: &str,
) -> Res<()> {
    let allowed = ["accept_report", "reject_and_reopen", "redirect"];
    if !allowed.contains(&decision) {
        return Err(format!(
            "decision must be one of {}",
            allowed.join(", ")
        ));
    }
    let cfg_path = root.join(WS_DIR).join("config.json");
    let cfg: Value = if cfg_path.exists() {
        read_json(&cfg_path)?
    } else {
        json!({})
    };
    let packs = cfg
        .get("packs_root")
        .and_then(|v| v.as_str())
        .unwrap_or("packs");
    let dir = resolve_path(root, packs)
        .join("pages")
        .join(page)
        .join(format!("05.{pass:02}"));
    if !dir.exists() {
        return Err(format!(
            "pass folder missing: {} (file a walk return first)",
            dir.display()
        ));
    }
    let log_path = dir.join("log.jsonl");
    let (head, seq) = if log_path.exists() {
        match log::read(&log_path) {
            Ok((events, head)) => {
                let next = events.last().map(|e| e.seq + 1).unwrap_or(1);
                (head, next)
            }
            Err(_) => ("0".into(), 1u64),
        }
    } else {
        ("0".into(), 1u64)
    };
    let data = json!({
        "face": "05",
        "pass": format!("05.{pass:02}"),
        "item": item,
        "decision": decision,
        "note": note,
        "override": true,
        "basis": { "type": "framing", "note": "ASSUME-REPORT-3: report-override on pass log" }
    });
    let role = "prime";
    let _ = log::append(&log_path, &head, seq, who, role, "report-override", data)?;
    println!(
        "{PREFIX} report-override filed on {} (item {item}, decision {decision})",
        log_path.display()
    );
    Ok(())
}

pub fn run_with(root: &Path, pr: &mut dyn Prompter) -> Res<()> {
    pr.say(&format!(
        "{PREFIX} Workstation guided CLI (grammar walk). Framing loop only. Type {STOP} to pause."
    ));
    let ws = ensure_ws_layout(root)?;
    let cfg_path = ws.join("config.json");
    if !cfg_path.exists() {
        return Err(format!(
            "Missing {}. Copy demo/workstation/loop-worker/.ws/config.json first.",
            cfg_path.display()
        ));
    }
    let cfg: Value = read_json(&cfg_path)?;
    let worker = cfg_str(&cfg, "worker", "builder");
    let role = cfg_str(&cfg, "role", "builder");

    let pack_rel = cfg_str(&cfg, "grammar_pack", "pack.tg.json");
    let pack_path = resolve_path(root, &pack_rel);
    if !pack_path.exists() {
        return Err(format!("Pack not found: {}", pack_path.display()));
    }
    let pack: Value = read_json(&pack_path)?;
    let title = pack
        .pointer("/pack/title")
        .and_then(|v| v.as_str())
        .unwrap_or("pack")
        .to_string();
    let session_id = slug(&title);
    let session_path = ws.join("sessions").join(format!("{session_id}.json"));

    rebuild_folder_view(root, &ws, &cfg, &pack_path, &title)?;

    // WS-O8: confirm identity every start, including resume.
    identity_confirm(pr, &worker, &role)?;
    append_sign_in(&ws, &worker, &role)?;

    let items = work_items(&pack);
    if items.is_empty() {
        return Err("pack: no wNN work items".into());
    }

    let mut answers = Map::new();
    let mut start_at = 0usize;
    if session_path.exists() {
        if let Some(true) = need_yes_no(pr, &format!("{PREFIX} Resume where you stopped? (yes / no) > "))? {
            let state: Value = read_json(&session_path)?;
            if let Some(obj) = state.get("answers").and_then(|v| v.as_object()) {
                answers = obj.clone();
            }
            start_at = state.get("next_index").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            pr.say(&format!(
                "{PREFIX} Resumed: {} item(s) done; next is item {} of {}.",
                answers.len(),
                start_at + 1,
                items.len()
            ));
            print_resume_context(pr, &pack, &answers, start_at, items.len());
        } else {
            let _ = fs::remove_file(&session_path);
        }
    }

    print_hand(pr, &pack)?;

    let ctx = WalkCtx {
        root,
        cfg: &cfg,
        worker: &worker,
        role: &role,
    };

    for i in start_at..items.len() {
        let item = &items[i];
        let iid = item
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("?")
            .to_string();
        pr.say(&format!("{PREFIX} --- Item {} of {} ---", i + 1, items.len()));
        match collect_item(pr, item, &ctx)? {
            Collect::Stop => {
                save_session(&session_path, &title, &worker, &answers, i)?;
                pr.say(&format!(
                    "{PREFIX} Stopped. Session saved: {}. Run again and choose resume.",
                    session_path.display()
                ));
                return Ok(());
            }
            Collect::Done(entry) => {
                answers.insert(iid, entry);
                // Checkpoint after each finished item so a crash still resumes.
                save_session(&session_path, &title, &worker, &answers, i + 1)?;
            }
        }
    }

    let body = json!({
        "grammar_version": "tg-0.1",
        "pack_ref": title,
        "worker": worker,
        "filed_at": log::iso(log::now()),
        "items": Value::Object(answers.clone()),
    });

    let outbox = ws.join("outbox");
    let out_path = outbox.join("return.tg.json");
    write_json(&out_path, &body)?;
    pr.say(&format!("{PREFIX} Return filed: {}", out_path.display()));

    let tail_path = file_face05_tail(root, &cfg, &body, &worker, &role, pr)?;
    write_push_stub(&outbox, &out_path, tail_path.as_deref())?;

    let _ = fs::remove_file(&session_path);

    pr.say(&format!(
        "{PREFIX} Done. Check with: python docs/design/template-grammar/check.py --pack {} --return {}",
        pack_path.display(),
        out_path.display()
    ));
    Ok(())
}

fn ensure_ws_layout(root: &Path) -> Res<PathBuf> {
    let ws = root.join(WS_DIR);
    for sub in ["outbox", "sessions", "prompts"] {
        fs::create_dir_all(ws.join(sub)).map_err(|e| e.to_string())?;
    }
    // Optional work/ checkout dir (WS-P1); create if missing so the layout is visible.
    let _ = fs::create_dir_all(root.join("work"));
    Ok(ws)
}

fn rebuild_folder_view(
    root: &Path,
    ws: &Path,
    cfg: &Value,
    pack_path: &Path,
    title: &str,
) -> Res<()> {
    let packs_root = cfg
        .get("packs_root")
        .and_then(|v| v.as_str())
        .map(|s| resolve_path(root, s));
    let view = json!({
        "rebuilt_at": log::iso(log::now()),
        "worker": cfg_str(cfg, "worker", "builder"),
        "role": cfg_str(cfg, "role", "builder"),
        "ready_pack": {
            "title": title,
            "path": pack_path.display().to_string(),
        },
        "packs_root": packs_root.as_ref().map(|p| p.display().to_string()),
        "work_checkout": root.join("work").display().to_string(),
        "sessions_dir": ws.join("sessions").display().to_string(),
        "outbox_dir": ws.join("outbox").display().to_string(),
    });
    write_json(&ws.join("folder-view.json"), &view)
}

fn append_sign_in(ws: &Path, worker: &str, role: &str) -> Res<()> {
    let path = ws.join("sign-in.log");
    let line = format!(
        "{} worker={worker} role={role}\n",
        log::iso(log::now())
    );
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| e.to_string())?;
    f.write_all(line.as_bytes()).map_err(|e| e.to_string())?;
    Ok(())
}

fn write_push_stub(outbox: &Path, return_path: &Path, face05_tail: Option<&Path>) -> Res<()> {
    let stub = json!({
        "kind": "PUSH-STUB",
        "note": "Compute (or builder later) pushes the filed return; framing leaves a stub (WS-O7 / WS-D9).",
        "return_path": return_path.display().to_string(),
        "face05_tail": face05_tail.map(|p| p.display().to_string()),
        "filed_at": log::iso(log::now()),
    });
    write_json(&outbox.join("PUSH-STUB.json"), &stub)
}

/// File face 05 return as a real tail `FF.return` under `05.NN/` (D169). Never creates a new faced page.
/// ASSUME-FACE05-2: `FF.return` holds the tg return body; a `log.jsonl` line kind `return` records the tail.
fn file_face05_tail(
    root: &Path,
    cfg: &Value,
    body: &Value,
    worker: &str,
    role: &str,
    pr: &mut dyn Prompter,
) -> Res<Option<PathBuf>> {
    let Some(dir) = face05_pass_dir(root, cfg) else {
        return Ok(None);
    };
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let tail_path = dir.join("FF.return");
    write_json(&tail_path, body)?;

    // Append a return event on the pass log (framing chain; prev "0" if new).
    let log_path = dir.join("log.jsonl");
    let (head, seq) = if log_path.exists() {
        match log::read(&log_path) {
            Ok((events, head)) => {
                let next = events.last().map(|e| e.seq + 1).unwrap_or(1);
                (head, next)
            }
            Err(_) => ("0".into(), 1u64),
        }
    } else {
        ("0".into(), 1u64)
    };
    let data = json!({
        "face": "05",
        "tail": "FF.return",
        "path": "FF.return",
        "pack_ref": body.get("pack_ref"),
        "filed_at": body.get("filed_at"),
    });
    let _ = log::append(&log_path, &head, seq, worker, role, "return", data)?;

    pr.say(&format!(
        "{PREFIX} Face 05 return logged as tail FF.return (no new faced page — D169): {}",
        tail_path.display()
    ));
    Ok(Some(tail_path))
}

fn face05_pass_dir(root: &Path, cfg: &Value) -> Option<PathBuf> {
    if let Some(f) = cfg.get("face05") {
        let page = f.get("page")?.as_str()?;
        let pass = f.get("pass").and_then(|v| v.as_u64()).unwrap_or(1);
        let packs = cfg
            .get("packs_root")
            .and_then(|v| v.as_str())
            .unwrap_or("packs");
        return Some(
            resolve_path(root, packs)
                .join("pages")
                .join(page)
                .join(format!("05.{pass:02}")),
        );
    }
    // Backward-compat: face05_return path → parent dir is the pass folder.
    if let Some(p) = cfg.get("face05_return").and_then(|v| v.as_str()) {
        let path = resolve_path(root, p);
        if path.extension().is_some() {
            return path.parent().map(|d| d.to_path_buf());
        }
        return Some(path);
    }
    None
}

fn save_session(
    path: &Path,
    title: &str,
    worker: &str,
    answers: &Map<String, Value>,
    next_index: usize,
) -> Res<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let state = json!({
        "pack_ref": title,
        "worker": worker,
        "saved_at": log::iso(log::now()),
        "next_index": next_index,
        "answers": Value::Object(answers.clone()),
    });
    write_json(path, &state)
}

fn print_resume_context(
    pr: &mut dyn Prompter,
    pack: &Value,
    answers: &Map<String, Value>,
    next: usize,
    total: usize,
) {
    let title = pack
        .pointer("/pack/title")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    pr.say(&format!("{PREFIX} Pack: {title}"));
    let done: Vec<&str> = answers.keys().map(|s| s.as_str()).collect();
    pr.say(&format!("{PREFIX} Done so far: {}", done.join(", ")));
    if next < total {
        pr.say(&format!("{PREFIX} Next: item {} of {total}", next + 1));
    }
}

fn identity_confirm(pr: &mut dyn Prompter, worker: &str, role: &str) -> Res<()> {
    pr.say(&format!("{PREFIX} You are {worker}, {role}. Right? (yes / no)"));
    match ask_line(pr)? {
        WalkCtrl::Eof => Err("eof at sign-in".into()),
        WalkCtrl::Stop => Err("stop at sign-in".into()),
        WalkCtrl::Cont(a) => {
            if yes_no(&a) == Some(true) {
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

enum Collect {
    Done(Value),
    Stop,
}

struct WalkCtx<'a> {
    root: &'a Path,
    cfg: &'a Value,
    worker: &'a str,
    role: &'a str,
}

fn collect_item(pr: &mut dyn Prompter, item: &Value, ctx: &WalkCtx<'_>) -> Res<Collect> {
    let iid = item.get("id").and_then(|v| v.as_str()).unwrap_or("?");
    let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
    pr.say(&format!("{PREFIX} Item {iid}: {name}"));
    let prompt = item
        .get("template_prompt_response")
        .and_then(|v| v.as_str())
        .unwrap_or("What was the outcome?");
    pr.say(&format!("{PREFIX} {prompt}"));
    let response = match ask_line(pr)? {
        WalkCtrl::Stop => return Ok(Collect::Stop),
        WalkCtrl::Eof => return Err(format!("{iid}: eof waiting for response")),
        WalkCtrl::Cont(a) => a,
    };
    if response.is_empty() {
        return Err(format!("{iid}: Response required."));
    }
    let mut entry = json!({ "response": response });

    pr.say(&format!(
        "{PREFIX} {iid}: Did you complete this task successfully (no extra permission needed)? (yes / no / {STOP})"
    ));
    let completed = match ask_line(pr)? {
        WalkCtrl::Stop => return Ok(Collect::Stop),
        WalkCtrl::Eof => return Err(format!("{iid}: eof at complete?")),
        WalkCtrl::Cont(a) => match yes_no(&a) {
            Some(b) => b,
            None => return Err(format!("{iid}: Please type yes or no (or {STOP}).")),
        },
    };

    if !completed {
        pr.say(&format!(
            "{PREFIX} {iid}: Request kind? need / blocked / gap / face (or {STOP})"
        ));
        let kind = match ask_line(pr)? {
            WalkCtrl::Stop => return Ok(Collect::Stop),
            WalkCtrl::Eof => return Err(format!("{iid}: eof at request kind")),
            WalkCtrl::Cont(a) => a.to_lowercase(),
        };
        if !matches!(kind.as_str(), "need" | "blocked" | "gap" | "face") {
            return Err(format!("{iid}: Use need, blocked, gap, or face (D169)."));
        }
        pr.say(&format!(
            "{PREFIX} {iid}: Why (reasoning). Axiom number only if it changes the outcome (optional):"
        ));
        let reasoning = match ask_line(pr)? {
            WalkCtrl::Stop => return Ok(Collect::Stop),
            WalkCtrl::Eof => return Err(format!("{iid}: eof at why")),
            WalkCtrl::Cont(a) => a,
        };
        if reasoning.is_empty() {
            return Err(format!("{iid}: Reasoning required on a request."));
        }
        pr.say(&format!(
            "{PREFIX} {iid}: Axiom number if it changes the outcome (empty to skip):"
        ));
        let axiom = match ask_line(pr)? {
            WalkCtrl::Stop => return Ok(Collect::Stop),
            WalkCtrl::Eof => String::new(),
            WalkCtrl::Cont(a) => a,
        };
        let mut why = json!({ "reasoning": reasoning });
        if !axiom.is_empty() {
            why["axiom"] = json!(axiom);
        }
        let mut req = json!({ "kind": kind, "why": why });
        match kind.as_str() {
            "face" => {
                pr.say(&format!(
                    "{PREFIX} {iid}: Which face to write or request? 01-08 (default 01)"
                ));
                let face = match ask_line(pr)? {
                    WalkCtrl::Stop => return Ok(Collect::Stop),
                    WalkCtrl::Eof => "01".into(),
                    WalkCtrl::Cont(a) => {
                        if a.is_empty() {
                            "01".into()
                        } else {
                            a
                        }
                    }
                };
                if !is_face_01_08(&face) {
                    return Err(format!("{iid}: face must be 01-08 (got {face})."));
                }
                req["face"] = json!(face);
                // Framing: worker may file the face text now (lab C-WG-FACE03 WORKAROUND).
                pr.say(&format!(
                    "{PREFIX} {iid}: Path to face text to write now (relative to worker root; empty = request only, do not write):"
                ));
                match ask_line(pr)? {
                    WalkCtrl::Stop => return Ok(Collect::Stop),
                    WalkCtrl::Cont(src) if !src.is_empty() => {
                        let wrote = write_face_through_walk(ctx, &face, &src, iid)?;
                        req["wrote"] = wrote;
                        pr.say(&format!(
                            "{PREFIX} Face {face} filed under the page (framing write; D169)."
                        ));
                    }
                    _ => {
                        pr.say(&format!(
                            "{PREFIX} Noted face {face} request only. Results still return via face 05 tails (D169)."
                        ));
                    }
                }
            }
            "gap" => {
                pr.say(&format!("{PREFIX} {iid}: Describe the known gap:"));
                let body = match ask_line(pr)? {
                    WalkCtrl::Stop => return Ok(Collect::Stop),
                    WalkCtrl::Eof => return Err(format!("{iid}: eof at gap")),
                    WalkCtrl::Cont(a) => a,
                };
                if body.is_empty() {
                    return Err(format!("{iid}: Gap text required."));
                }
                req["gap"] = json!(body);
                pr.say(&format!("{PREFIX} {iid}: Optional stage note (empty to skip):"));
                match ask_line(pr)? {
                    WalkCtrl::Stop => return Ok(Collect::Stop),
                    WalkCtrl::Cont(stage) if !stage.is_empty() => {
                        req["stage_note"] = json!(stage);
                    }
                    _ => {}
                }
            }
            "need" | "blocked" => {
                pr.say(&format!("{PREFIX} {iid}: Describe the request (one-line label):"));
                let body = match ask_line(pr)? {
                    WalkCtrl::Stop => return Ok(Collect::Stop),
                    WalkCtrl::Eof => return Err(format!("{iid}: eof at request body")),
                    WalkCtrl::Cont(a) => a,
                };
                if body.is_empty() {
                    return Err(format!("{iid}: Request text required."));
                }
                req[&kind] = json!(body);
            }
            _ => {}
        }
        entry["requests"] = json!([req]);
        // §2c / t894u: blocked requires report (attempted, verdict, body).
        if kind == "blocked" {
            match collect_report(pr, iid)? {
                Collect::Stop => return Ok(Collect::Stop),
                Collect::Done(report) => {
                    entry["report"] = report;
                }
            }
        }
    }

    // Optional pack verify command (harness proposal 2 / world-game lesson).
    // Non-zero exit → blocked + §2c report (not a false "done").
    if let Some(cmd) = item.get("verify").and_then(|v| v.as_str()) {
        if !cmd.trim().is_empty() {
            let cmd = cmd.trim();
            let verify = run_verify_command(ctx.root, cmd);
            let ok = verify.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
            pr.say(&format!(
                "{PREFIX} {iid}: verify `{cmd}` → {}",
                if ok { "ok" } else { "fail" }
            ));
            entry["verify"] = verify.clone();
            let _ = append_pass_event(
                ctx,
                "verify",
                json!({
                    "item": iid,
                    "command": cmd,
                    "ok": ok,
                    "exit_code": verify.get("exit_code"),
                    "stdout_tail": verify.get("stdout_tail"),
                    "stderr_tail": verify.get("stderr_tail"),
                }),
            );
            if !ok {
                apply_verify_failure_blocked(iid, cmd, &verify, &mut entry);
                pr.say(&format!(
                    "{PREFIX} {iid}: verify failed — filed as blocked + report (§2c), not done."
                ));
            }
        }
    }

    // Output file hashes on the return (world-game lesson 4).
    match collect_output_hashes(pr, item, ctx.root, iid, &mut entry)? {
        Collect::Stop => return Ok(Collect::Stop),
        Collect::Done(_) => {}
    }

    if collect_insight(pr, iid, &mut entry)? {
        return Ok(Collect::Stop);
    }
    pr.say(&format!("{PREFIX} Next: continue the walk (or check the return when the pack is done)."));
    Ok(Collect::Done(entry))
}

/// Failed pack verify must not look like a successful item (world-game round 2).
fn apply_verify_failure_blocked(iid: &str, cmd: &str, verify: &Value, entry: &mut Value) {
    let already_blocked_report = entry.get("report").is_some()
        && entry
            .get("requests")
            .and_then(|v| v.as_array())
            .is_some_and(|reqs| {
                reqs.iter()
                    .any(|r| r.get("kind").and_then(|k| k.as_str()) == Some("blocked"))
            });
    if already_blocked_report {
        return;
    }
    let code = verify
        .get("exit_code")
        .map(|v| v.to_string())
        .unwrap_or_else(|| "null".into());
    let stderr = verify
        .get("stderr_tail")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let stdout = verify
        .get("stdout_tail")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let mut body = format!(
        "Verify `{cmd}` exited non-zero (exit {code}) for {iid}. Item is not done; filing blocked report instead of a false pass."
    );
    if !stderr.is_empty() {
        body.push_str(" stderr: ");
        body.push_str(stderr);
    } else if !stdout.is_empty() {
        body.push_str(" stdout: ");
        body.push_str(stdout);
    }
    entry["requests"] = json!([{
        "kind": "blocked",
        "blocked": "verify failed",
        "why": {
            "reasoning": format!(
                "Pack verify command exited non-zero (`{cmd}`). Work is not accepted as complete."
            )
        }
    }]);
    entry["report"] = json!({
        "attempted": "yes",
        "verdict": "incomplete",
        "body": body,
    });
}

fn is_face_01_08(face: &str) -> bool {
    matches!(
        face,
        "01" | "02" | "03" | "04" | "05" | "06" | "07" | "08"
    )
}

/// Write face text under packs/pages/<page>/<face>/FACE.md and log it (framing; no locks).
fn write_face_through_walk(
    ctx: &WalkCtx<'_>,
    face: &str,
    src_rel: &str,
    iid: &str,
) -> Res<Value> {
    let page = ctx
        .cfg
        .get("face05")
        .and_then(|f| f.get("page"))
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            format!("{iid}: face write needs face05.page in .ws/config.json (book page address)")
        })?;
    let packs = ctx
        .cfg
        .get("packs_root")
        .and_then(|v| v.as_str())
        .unwrap_or("packs");
    let src = resolve_path(ctx.root, src_rel);
    if !src.is_file() {
        return Err(format!(
            "{iid}: face source not found: {} (from {src_rel})",
            src.display()
        ));
    }
    let text = fs::read_to_string(&src).map_err(|e| format!("{}: {e}", src.display()))?;
    let dest_dir = resolve_path(ctx.root, packs)
        .join("pages")
        .join(page)
        .join(face);
    fs::create_dir_all(&dest_dir).map_err(|e| e.to_string())?;
    let dest = dest_dir.join("FACE.md");
    fs::write(&dest, &text).map_err(|e| format!("{}: {e}", dest.display()))?;
    let sha = sha256_hex(text.as_bytes());
    let rel = format!("pages/{page}/{face}/FACE.md");
    let _ = append_pass_event(
        ctx,
        "face-write",
        json!({
            "item": iid,
            "face": face,
            "page": page,
            "path": rel,
            "source": src_rel.replace('\\', "/"),
            "sha256": sha,
        }),
    );
    Ok(json!({
        "page": page,
        "path": rel,
        "sha256": sha,
    }))
}

fn run_verify_command(root: &Path, cmd: &str) -> Value {
    let abs_root = absolute_root(root);
    let mut c = if cfg!(windows) {
        let mut x = Command::new("cmd");
        x.args(["/C", cmd]);
        x
    } else {
        let mut x = Command::new("sh");
        x.args(["-c", cmd]);
        x
    };
    c.current_dir(&abs_root);
    match c.output() {
        Ok(out) => {
            let code = out.status.code().unwrap_or(-1);
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            json!({
                "command": cmd,
                "ok": out.status.success(),
                "exit_code": code,
                "stdout_tail": tail_chars(&stdout, 2000),
                "stderr_tail": tail_chars(&stderr, 2000),
            })
        }
        Err(e) => json!({
            "command": cmd,
            "ok": false,
            "exit_code": null,
            "stdout_tail": "",
            "stderr_tail": format!("spawn failed: {e}"),
        }),
    }
}

fn collect_output_hashes(
    pr: &mut dyn Prompter,
    item: &Value,
    root: &Path,
    iid: &str,
    entry: &mut Value,
) -> Res<Collect> {
    let mut paths: Vec<String> = Vec::new();
    if let Some(arr) = item.get("outputs").and_then(|v| v.as_array()) {
        for v in arr {
            if let Some(s) = v.as_str() {
                let t = s.trim();
                if !t.is_empty() {
                    paths.push(t.replace('\\', "/"));
                }
            }
        }
    }
    pr.say(&format!(
        "{PREFIX} {iid}: Output files to hash (comma-separated paths relative to worker root; empty to skip extras):"
    ));
    match ask_line(pr)? {
        WalkCtrl::Stop => return Ok(Collect::Stop),
        WalkCtrl::Cont(extra) if !extra.trim().is_empty() => {
            for part in extra.split([',', ';']) {
                let t = part.trim().replace('\\', "/");
                if !t.is_empty() && !paths.iter().any(|p| p == &t) {
                    paths.push(t);
                }
            }
        }
        _ => {}
    }
    if paths.is_empty() {
        return Ok(Collect::Done(json!(null)));
    }
    let mut out = Vec::new();
    for rel in paths {
        let p = resolve_path(root, &rel);
        if !p.is_file() {
            out.push(json!({
                "path": rel,
                "missing": true,
            }));
            continue;
        }
        match fs::read(&p) {
            Ok(bytes) => {
                out.push(json!({
                    "path": rel,
                    "sha256": sha256_hex(&bytes),
                    "bytes": bytes.len(),
                }));
            }
            Err(e) => {
                out.push(json!({
                    "path": rel,
                    "error": e.to_string(),
                }));
            }
        }
    }
    entry["outputs"] = json!(out);
    Ok(Collect::Done(json!(null)))
}

fn append_pass_event(ctx: &WalkCtx<'_>, kind: &str, data: Value) -> Res<()> {
    let Some(dir) = face05_pass_dir(ctx.root, ctx.cfg) else {
        return Ok(());
    };
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let log_path = dir.join("log.jsonl");
    let (head, seq) = if log_path.exists() {
        match log::read(&log_path) {
            Ok((events, head)) => {
                let next = events.last().map(|e| e.seq + 1).unwrap_or(1);
                (head, next)
            }
            Err(_) => ("0".into(), 1u64),
        }
    } else {
        ("0".into(), 1u64)
    };
    let _ = log::append(&log_path, &head, seq, ctx.worker, ctx.role, kind, data)?;
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let d = Sha256::digest(bytes);
    d.iter().map(|b| format!("{b:02x}")).collect()
}

fn tail_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let t: String = s.chars().rev().take(max).collect();
        t.chars().rev().collect()
    }
}

/// Collect report fields required on blocked / bad-task / incomplete (core design §2c).
fn collect_report(pr: &mut dyn Prompter, iid: &str) -> Res<Collect> {
    pr.say(&format!(
        "{PREFIX} {iid}: Report required (t894u / §2c). attempted? yes / no / partial"
    ));
    let attempted = match ask_line(pr)? {
        WalkCtrl::Stop => return Ok(Collect::Stop),
        WalkCtrl::Eof => return Err(format!("{iid}: eof at report attempted")),
        WalkCtrl::Cont(a) => a.to_lowercase(),
    };
    if !matches!(attempted.as_str(), "yes" | "no" | "partial") {
        return Err(format!("{iid}: attempted must be yes, no, or partial."));
    }
    pr.say(&format!(
        "{PREFIX} {iid}: Report verdict? blocked / bad_task / incomplete"
    ));
    let verdict = match ask_line(pr)? {
        WalkCtrl::Stop => return Ok(Collect::Stop),
        WalkCtrl::Eof => return Err(format!("{iid}: eof at report verdict")),
        WalkCtrl::Cont(a) => a.to_lowercase(),
    };
    if !matches!(verdict.as_str(), "blocked" | "bad_task" | "incomplete") {
        return Err(format!("{iid}: verdict must be blocked, bad_task, or incomplete."));
    }
    pr.say(&format!(
        "{PREFIX} {iid}: Report body (what happened; why you move on; no axiom):"
    ));
    let body = match ask_line(pr)? {
        WalkCtrl::Stop => return Ok(Collect::Stop),
        WalkCtrl::Eof => return Err(format!("{iid}: eof at report body")),
        WalkCtrl::Cont(a) => a,
    };
    if body.is_empty() {
        return Err(format!("{iid}: report body required."));
    }
    Ok(Collect::Done(json!({
        "attempted": attempted,
        "verdict": verdict,
        "body": body,
    })))
}

/// Returns true when the worker typed stop.
fn collect_insight(pr: &mut dyn Prompter, iid: &str, entry: &mut Value) -> Res<bool> {
    pr.say(&format!(
        "{PREFIX} {iid}: Optional insight — empty / reason / issue (or {STOP})"
    ));
    let kind = match ask_line(pr)? {
        WalkCtrl::Stop => return Ok(true),
        WalkCtrl::Eof => return Ok(false),
        WalkCtrl::Cont(a) => a.to_lowercase(),
    };
    if kind == "reason" || kind == "issue" {
        pr.say(&format!("{PREFIX} {iid}: Insight text:"));
        match ask_line(pr)? {
            WalkCtrl::Stop => return Ok(true),
            WalkCtrl::Cont(text) if !text.is_empty() => {
                entry["insights"] = json!([{ "kind": kind, "text": text }]);
            }
            _ => {}
        }
    }
    Ok(false)
}

fn ask_line(pr: &mut dyn Prompter) -> Res<WalkCtrl> {
    match pr.ask("> ") {
        AskResult::Eof => Ok(WalkCtrl::Eof),
        AskResult::Answer(a) => {
            let t = a.trim().to_string();
            if t.eq_ignore_ascii_case(STOP) {
                Ok(WalkCtrl::Stop)
            } else {
                Ok(WalkCtrl::Cont(t))
            }
        }
    }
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
    // Accept `/` or `\` in config JSON (ASSUME-WIN-PATH-1).
    // Prefer relative pack paths; absolute Unix paths are not absolute on Windows PE.
    let normalized = rel.replace('\\', "/");
    let p = PathBuf::from(&normalized);
    if p.is_absolute() {
        return p;
    }
    // Drive-letter absolute written with forward slashes (e.g. C:/Users/...).
    let bytes = normalized.as_bytes();
    if bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'/' || bytes[2] == b'\\')
    {
        return PathBuf::from(&normalized);
    }
    // Turn WORKSTATION_ROOT=. (and other relative roots) into a real directory
    // before applying `..` segments. Otherwise `.` + `../pack` pops the dot and
    // the pack path collapses to `pack` under cwd's parent — world-game field bug.
    let mut out = absolute_root(root);
    for part in normalized.split('/').filter(|s| !s.is_empty() && *s != ".") {
        if part == ".." {
            let _ = out.pop();
        } else {
            out.push(part);
        }
    }
    out
}

/// Real directory for `root` before `..` joins (`.` → current_dir).
fn absolute_root(root: &Path) -> PathBuf {
    if root.as_os_str().is_empty() || root == Path::new(".") {
        return std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    }
    if root.is_absolute() {
        return root.to_path_buf();
    }
    match std::env::current_dir() {
        Ok(cwd) => cwd.join(root),
        Err(_) => root.to_path_buf(),
    }
}


fn cfg_str(cfg: &Value, key: &str, default: &str) -> String {
    cfg.get(key)
        .and_then(|v| v.as_str())
        .unwrap_or(default)
        .to_string()
}

fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let t = out.trim_matches('-').to_string();
    if t.is_empty() {
        "pack".into()
    } else {
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prompt::VecPrompt;

    fn write_pack(dir: &Path) {
        let pack = r#"{
  "grammar_version": "tg-0.1",
  "pack": {"title": "unit pack", "goals": ["g1"]},
  "fields": [
    {"id": "w01", "name": "One", "datatype": "Words",
     "template_prompt_response": "What was the outcome?",
     "lead_why": {"reasoning": "Do one because first."}},
    {"id": "w02", "name": "Two", "datatype": "Words",
     "template_prompt_response": "What was the outcome?",
     "lead_why": {"reasoning": "Do two because second."}}
  ]
}"#;
        fs::write(dir.join("pack.tg.json"), pack).unwrap();
        fs::create_dir_all(dir.join(".ws")).unwrap();
        fs::write(
            dir.join(".ws/config.json"),
            r#"{
  "worker": "unit",
  "role": "builder",
  "grammar_pack": "pack.tg.json",
  "packs_root": "packs",
  "face05": {"page": "90.50.10.1701", "pass": 1}
}"#,
        )
        .unwrap();
    }

    #[test]
    fn success_files_ff_return_tail_and_ws_layout() {
        let dir = std::env::temp_dir().join(format!("ws-gram-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        write_pack(&dir);
        // identity; w01 response/complete/outputs/insight; w02 same
        let mut pr = VecPrompt::new(["yes", "built", "yes", "", "", "built2", "yes", "", ""]);
        run_with(&dir, &mut pr).unwrap();
        assert!(dir.join(".ws/outbox/return.tg.json").exists());
        assert!(dir.join(".ws/outbox/PUSH-STUB.json").exists());
        assert!(dir.join(".ws/folder-view.json").exists());
        assert!(dir.join(".ws/sign-in.log").exists());
        assert!(dir.join(".ws/sessions").is_dir());
        let tail = dir.join("packs/pages/90.50.10.1701/05.01/FF.return");
        assert!(tail.exists(), "missing FF.return");
        assert!(dir.join("packs/pages/90.50.10.1701/05.01/log.jsonl").exists());
        let ret: Value =
            serde_json::from_str(&fs::read_to_string(dir.join(".ws/outbox/return.tg.json")).unwrap())
                .unwrap();
        assert!(ret["items"]["w01"].get("requests").is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn stop_saves_session_and_resume_continues() {
        let dir = std::env::temp_dir().join(format!("ws-gram-stop-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        write_pack(&dir);
        // Complete w01 (outputs+insight), then stop at the start of w02.
        let mut pr = VecPrompt::new(["yes", "done-w01", "yes", "", "", "stop"]);
        run_with(&dir, &mut pr).unwrap();
        let state: Value =
            serde_json::from_str(&fs::read_to_string(dir.join(".ws/sessions/unit-pack.json")).unwrap())
                .unwrap();
        assert_eq!(state["next_index"], 1);
        assert!(state["answers"].get("w01").is_some());
        let mut pr2 = VecPrompt::new(["yes", "yes", "done-w02", "yes", "", ""]);
        run_with(&dir, &mut pr2).unwrap();
        let ret: Value =
            serde_json::from_str(&fs::read_to_string(dir.join(".ws/outbox/return.tg.json")).unwrap())
                .unwrap();
        assert!(ret["items"].get("w01").is_some());
        assert!(ret["items"].get("w02").is_some());
        assert!(!dir.join(".ws/sessions/unit-pack.json").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn blocked_requires_report_fields() {
        let dir = std::env::temp_dir().join(format!("ws-gram-rep-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let pack = r#"{
  "grammar_version": "tg-0.1",
  "pack": {"title": "report pack", "goals": ["g"]},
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
            r#"{"worker":"unit","role":"builder","grammar_pack":"pack.tg.json","face05":{"page":"10.10.10.9091","pass":1},"packs_root":"packs"}"#,
        )
        .unwrap();
        let mut pr = VecPrompt::new([
            "yes",
            "stopped",
            "no",
            "blocked",
            "Grant path not writable; cannot finish without Prime.",
            "",
            "cannot write under grant",
            "partial",
            "blocked",
            "Tried layout; grant blocks write; moving on.",
            "",
            "",
        ]);
        run_with(&dir, &mut pr).unwrap();
        let ret: Value =
            serde_json::from_str(&fs::read_to_string(dir.join(".ws/outbox/return.tg.json")).unwrap())
                .unwrap();
        let rep = &ret["items"]["w01"]["report"];
        assert_eq!(rep["attempted"], "partial");
        assert_eq!(rep["verdict"], "blocked");
        report_override(
            &dir,
            "10.10.10.9091",
            1,
            "w01",
            "accept_report",
            "Honor for framing",
            "prima",
        )
        .unwrap();
        let log = fs::read_to_string(dir.join("packs/pages/10.10.10.9091/05.01/log.jsonl")).unwrap();
        assert!(log.contains("report-override"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn face_request_records_face_01() {
        let dir = std::env::temp_dir().join(format!("ws-gram-face-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        // one-item pack
        let pack = r#"{
  "grammar_version": "tg-0.1",
  "pack": {"title": "face pack", "goals": ["g"]},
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
            r#"{"worker":"unit","role":"builder","grammar_pack":"pack.tg.json","face05":{"page":"10.10.10.9091","pass":1},"packs_root":"packs"}"#,
        )
        .unwrap();
        let mut pr = VecPrompt::new([
            "yes",
            "need law",
            "no",
            "face",
            "Need face 01 for bound rules",
            "",
            "01",
            "", // write path empty = request only
            "", // outputs
            "", // insight
        ]);
        run_with(&dir, &mut pr).unwrap();
        let ret: Value =
            serde_json::from_str(&fs::read_to_string(dir.join(".ws/outbox/return.tg.json")).unwrap())
                .unwrap();
        let req = &ret["items"]["w01"]["requests"][0];
        assert_eq!(req["kind"], "face");
        assert_eq!(req["face"], "01");
        assert!(dir.join("packs/pages/10.10.10.9091/05.01/FF.return").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_path_dot_root_keeps_parent_segments() {
        let cwd = std::env::current_dir().unwrap();
        let got = resolve_path(Path::new("."), "../pack.tg.json");
        let want = cwd.parent().unwrap().join("pack.tg.json");
        assert_eq!(got, want, "WORKSTATION_ROOT=. must not drop .. parents");
        let nested = resolve_path(Path::new("."), "packs/pages/x");
        assert_eq!(nested, cwd.join("packs/pages/x"));
    }

    #[test]
    fn verify_command_and_output_hashes_and_face_write() {
        let dir = std::env::temp_dir().join(format!("ws-gram-vfy-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let pack = r#"{
  "grammar_version": "tg-0.1",
  "pack": {"title": "verify pack", "goals": ["g"]},
  "fields": [
    {"id": "w01", "name": "One", "datatype": "Words",
     "template_prompt_response": "What was the outcome?",
     "lead_why": {"reasoning": "Do one because first."},
     "verify": "python3 -c \"print('VERIFY_OK')\"",
     "outputs": ["out.txt"]},
    {"id": "w02", "name": "Write face 01", "datatype": "Words",
     "template_prompt_response": "What was the outcome?",
     "lead_why": {"reasoning": "Do face write because law belongs on the page."}}
  ]
}"#;
        fs::write(dir.join("pack.tg.json"), pack).unwrap();
        fs::write(dir.join("out.txt"), "hello outputs\n").unwrap();
        fs::write(dir.join("face01.txt"), "# Law\nwet = 25\n").unwrap();
        fs::create_dir_all(dir.join(".ws")).unwrap();
        fs::write(
            dir.join(".ws/config.json"),
            r#"{"worker":"unit","role":"builder","grammar_pack":"pack.tg.json","face05":{"page":"80.20.10.1001","pass":1},"packs_root":"packs"}"#,
        )
        .unwrap();
        let mut pr = VecPrompt::new([
            "yes",
            "ran verify",
            "yes",
            "", // outputs extras
            "", // insight
            "wrote face",
            "no",
            "face",
            "Need face 01 on the book page",
            "",
            "01",
            "face01.txt", // write path
            "",           // outputs
            "",           // insight
        ]);
        run_with(&dir, &mut pr).unwrap();
        let ret: Value =
            serde_json::from_str(&fs::read_to_string(dir.join(".ws/outbox/return.tg.json")).unwrap())
                .unwrap();
        assert_eq!(ret["items"]["w01"]["verify"]["ok"], true);
        let outs = ret["items"]["w01"]["outputs"].as_array().unwrap();
        assert_eq!(outs[0]["path"], "out.txt");
        assert!(outs[0]["sha256"].as_str().unwrap().len() == 64);
        let face_path = dir.join("packs/pages/80.20.10.1001/01/FACE.md");
        assert!(face_path.exists(), "missing face write {}", face_path.display());
        let text = fs::read_to_string(&face_path).unwrap();
        assert!(text.contains("wet = 25"));
        let req = &ret["items"]["w02"]["requests"][0];
        assert_eq!(req["kind"], "face");
        assert_eq!(req["wrote"]["path"], "pages/80.20.10.1001/01/FACE.md");
        let log = fs::read_to_string(dir.join("packs/pages/80.20.10.1001/05.01/log.jsonl")).unwrap();
        assert!(log.contains("\"verify\"") || log.contains("verify"));
        assert!(log.contains("face-write"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn verify_nonzero_files_blocked_report_not_done() {
        let dir = std::env::temp_dir().join(format!("ws-gram-vfy-fail-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let pack = r#"{
  "grammar_version": "tg-0.1",
  "pack": {"title": "verify fail pack", "goals": ["g"]},
  "fields": [
    {"id": "w01", "name": "One", "datatype": "Words",
     "template_prompt_response": "What was the outcome?",
     "lead_why": {"reasoning": "Do one because first."},
     "verify": "exit 2"}
  ]
}"#;
        fs::write(dir.join("pack.tg.json"), pack).unwrap();
        fs::create_dir_all(dir.join(".ws")).unwrap();
        fs::write(
            dir.join(".ws/config.json"),
            r#"{"worker":"unit","role":"builder","grammar_pack":"pack.tg.json","face05":{"page":"10.10.10.9091","pass":1},"packs_root":"packs"}"#,
        )
        .unwrap();
        // Claim success; verify must flip to blocked + report.
        let mut pr = VecPrompt::new(["yes", "thought done", "yes", "", ""]);
        run_with(&dir, &mut pr).unwrap();
        let ret: Value =
            serde_json::from_str(&fs::read_to_string(dir.join(".ws/outbox/return.tg.json")).unwrap())
                .unwrap();
        let item = &ret["items"]["w01"];
        assert_eq!(item["verify"]["ok"], false);
        assert_eq!(item["requests"][0]["kind"], "blocked");
        assert_eq!(item["requests"][0]["blocked"], "verify failed");
        assert_eq!(item["report"]["attempted"], "yes");
        assert_eq!(item["report"]["verdict"], "incomplete");
        let body = item["report"]["body"].as_str().unwrap();
        assert!(body.contains("Verify"), "{body}");
        let log = fs::read_to_string(dir.join("packs/pages/10.10.10.9091/05.01/log.jsonl")).unwrap();
        assert!(log.contains("verify"));
        let _ = fs::remove_dir_all(&dir);
    }
}

//! Workstation guided TUI session (t918u / t939u / t944u).
//! Primary I/O: plain stdin/stdout so a model can drive it.
//! Optional `--screen` reprints the board after each command.
//! No shop/, no t0001 — board rows are page / 05.NN / wNN.

mod board;
mod director;
mod help;
mod levels;

use crate::grammar;
use crate::log::Res;
use crate::prompt::{need_yes_no, yes_no, AskResult, Prompter, StdinPrompt};
use board::{build as build_board, render_job, render_text, Board};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

const PREFIX: &str = "workstation:";
const WS_DIR: &str = ".ws";

pub struct SessionOpts {
    /// When true, reprint the board after each command (person-friendly).
    pub screen: bool,
}

impl Default for SessionOpts {
    fn default() -> Self {
        Self { screen: false }
    }
}

pub fn run(root: &Path, opts: SessionOpts) -> Res<()> {
    let mut pr = StdinPrompt;
    run_with(root, opts, &mut pr)
}

pub fn run_with(root: &Path, opts: SessionOpts, pr: &mut dyn Prompter) -> Res<()> {
    pr.say(&format!(
        "{PREFIX} Guided TUI session (plain text). Same commands for person and model (t939u)."
    ));
    pr.say(&format!(
        "{PREFIX} Type help for the full command list. Type stop to pause."
    ));

    let ws = ensure_ws_layout(root)?;
    let cfg_path = ws.join("config.json");
    if !cfg_path.exists() {
        return Err(format!(
            "Missing {}. Copy demo/workstation/practice/worker/.ws/config.json first. Next: set WORKSTATION_ROOT to the worker folder.",
            cfg_path.display()
        ));
    }
    let mut cfg: Value = read_json(&cfg_path)?;
    let mut worker = cfg_str(&cfg, "worker", "builder");
    let mut role = cfg_str(&cfg, "role", "builder");

    let pack_rel = cfg_str(&cfg, "grammar_pack", "pack.tg.json");
    let pack_path = resolve_path(root, &pack_rel);
    // Pass 11: plain `ws init` books have no grammar pack — run in book mode.
    let (pack, title, book_mode) = if pack_path.exists() {
        let pack: Value = read_json(&pack_path)?;
        let title = pack
            .pointer("/pack/title")
            .and_then(|v| v.as_str())
            .unwrap_or("pack")
            .to_string();
        (pack, title, false)
    } else if root.join(".ws/book.json").is_file() {
        let book: Value = read_json(&root.join(".ws/book.json"))?;
        let project = book
            .get("project_name")
            .and_then(|v| v.as_str())
            .unwrap_or("book");
        let first = book
            .get("first_page")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let title = format!("{project} ({first})");
        let pack = json!({
            "grammar_version": "book",
            "pack": {
                "title": title,
                "goals": [],
                "done_when": "book session",
                "grant": "."
            },
            "fields": [],
            "book_mode": true,
            "first_page": first,
            "project_name": project,
        });
        (pack, title, true)
    } else {
        return Err(format!(
            "Pack not found: {}. Accepted form: put grammar_pack in .ws/config.json, or run ws init first — next: show links",
            pack_path.display()
        ));
    };

    let _ = levels::ensure_rules_file(&ws);
    if !book_mode {
        rebuild_folder_view(root, &ws, &cfg, &pack_path, &title)?;
    }

    // Book mode: prefer names from ws init config when present.
    if book_mode {
        if let Some(p) = cfg.get("prime").and_then(|v| v.as_str()) {
            if !p.is_empty() {
                worker = p.to_string();
            }
        }
        if worker.is_empty() || worker == "builder" {
            if let Some(d) = cfg.get("director").or_else(|| cfg.get("person")).and_then(|v| v.as_str()) {
                worker = d.to_string();
            }
        }
        role = "prime".into();
        if let Some(obj) = cfg.as_object_mut() {
            obj.insert("worker".into(), json!(worker.clone()));
            obj.insert("role".into(), json!(role.clone()));
        }
        let _ = write_json(&cfg_path, &cfg);
    }

    identity_confirm(pr, &worker, &role)?;
    append_sign_in(&ws, &worker, &role)?;
    if book_mode {
        pr.say(&format!("[{worker}/{role}] signed in. Book session: {title}"));
    } else {
        pr.say(&format!("[{worker}/{role}] signed in. Pack: {title}"));
    }

    // Prefix tui- so this file does not collide with grammar walk sessions (same pack slug).
    let session_id = slug(&title);
    let session_path = ws.join("sessions").join(format!("tui-{session_id}.json"));
    let mut answers: BTreeMap<String, Value> = BTreeMap::new();
    if session_path.exists() {
        if let Some(true) =
            need_yes_no(pr, &format!("{PREFIX} Resume where you stopped? (yes / no) > "))?
        {
            if let Ok(state) = read_json(&session_path) {
                if let Some(obj) = state.get("answers").and_then(|v| v.as_object()) {
                    for (k, v) in obj {
                        answers.insert(k.clone(), v.clone());
                    }
                }
                pr.say(&format!(
                    "[{worker}/{role}] resumed session {}",
                    session_path.display()
                ));
            }
        }
    }

    let mut board = build_board(root, &ws, &cfg, &pack, &answers, &worker)?;
    pr.say(&render_text(&board, &worker, &role));

    loop {
        let prompt = format!("[{worker}/{role}] workstation> ");
        let line = match pr.ask(&prompt) {
            AskResult::Eof => {
                save_session(&session_path, &title, &worker, &answers)?;
                pr.say(&format!("[{worker}/{role}] eof — session saved."));
                break;
            }
            AskResult::Answer(a) => a,
        };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let cmd = parts.next().unwrap_or("").to_lowercase();
        let rest: Vec<&str> = parts.collect();

        let msg = match cmd.as_str() {
            "help" | "?" | "h" => help::HELP.to_string(),
            "quit" | "exit" | "q" => {
                save_session(&session_path, &title, &worker, &answers)?;
                pr.say(&format!("[{worker}/{role}] bye"));
                break;
            }
            "stop" => {
                save_session(&session_path, &title, &worker, &answers)?;
                pr.say(&format!(
                    "[{worker}/{role}] stopped. Session: {}. Next: run workstation again and choose resume.",
                    session_path.display()
                ));
                break;
            }
            "who" => format!("[{worker}/{role}] actor={worker} role={role}"),
            // Pass 18 / 10.1–10.4: Director overview (same views as show projects).
            "director" => director::render_overview(root, &worker, &role)?,
            // Pass 19 / 10.6: pause|resume project <why>
            "pause" => {
                if rest.first().copied() == Some("project") {
                    let why = rest.get(1..).unwrap_or(&[]).join(" ");
                    if why.trim().is_empty() {
                        format!(
                            "[{worker}/{role}] refused: need why. Accepted form: pause project <why>"
                        )
                    } else {
                        director::pause_project(root, &worker, &why)?
                    }
                } else {
                    format!(
                        "[{worker}/{role}] refused: unknown pause target. Accepted form: pause project <why>"
                    )
                }
            }
            "resume" => {
                if rest.first().copied() == Some("project") {
                    let why = rest.get(1..).unwrap_or(&[]).join(" ");
                    if why.trim().is_empty() {
                        format!(
                            "[{worker}/{role}] refused: need why. Accepted form: resume project <why>"
                        )
                    } else {
                        director::resume_project(root, &worker, &why)?
                    }
                } else {
                    format!(
                        "[{worker}/{role}] refused: unknown resume target. Accepted form: resume project <why>"
                    )
                }
            }
            // Pass 19 / 10.7: priority <pack-id> <level>
            "priority" => {
                let id = rest.first().copied().unwrap_or("");
                let level = rest.get(1).copied().unwrap_or("");
                if id.is_empty() || level.is_empty() {
                    format!(
                        "[{worker}/{role}] refused: Accepted form: priority <pack-id> <level> — next: show assignment"
                    )
                } else {
                    director::set_priority(root, &worker, id, level)?
                }
            }
            "show" => cmd_show(
                &rest, &board, &pack, root, &ws, &cfg, &pack_path, &worker, &role,
            )?,
            "answers" => format_answers(&answers, &worker, &role),
            "levels" => cmd_levels(&rest, &ws)?,
            "walk" | "work" => {
                if cmd == "work" && rest.first().map(|s| s.starts_with('w')).unwrap_or(false) {
                    let id = rest[0];
                    mark_claimed(&mut answers, id);
                    board = build_board(root, &ws, &cfg, &pack, &answers, &worker)?;
                    pr.say(&format!(
                        "[{worker}/{role}] claimed {id} on {} / {}. Starting grammar walk for this pack…",
                        board.page, board.pass
                    ));
                } else {
                    pr.say(&format!(
                        "[{worker}/{role}] starting grammar walk (full pack)…"
                    ));
                }
                match grammar::run_with(root, pr) {
                    Ok(()) => {
                        merge_outbox_answers(root, &mut answers);
                        board = build_board(root, &ws, &cfg, &pack, &answers, &worker)?;
                        format!("[{worker}/{role}] walk finished. Board refreshed.")
                    }
                    Err(e) => {
                        board = build_board(root, &ws, &cfg, &pack, &answers, &worker)?;
                        format!("[{worker}/{role}] walk ended: {e}. Next: show board | help")
                    }
                }
            }
            "claim" => {
                let id = rest.first().copied().unwrap_or("");
                if !id.starts_with('w') || id.len() != 3 {
                    format!(
                        "[{worker}/{role}] refused: need item id. Accepted form: claim w01 — next: show board"
                    )
                } else if board.items.iter().all(|i| i.id != id) {
                    format!(
                        "[{worker}/{role}] refused: no {id} in pack. Accepted form: claim w01 — next: show board"
                    )
                } else {
                    mark_claimed(&mut answers, id);
                    board = build_board(root, &ws, &cfg, &pack, &answers, &worker)?;
                    format!("[{worker}/{role}] claimed {id}. Next: work {id}  or  walk")
                }
            }
            "return" => format!(
                "[{worker}/{role}] returns file via the grammar walk to .ws/outbox/return.tg.json and face 05 FF.return when configured. Next: walk"
            ),
            "request" => {
                let kind = rest.first().copied().unwrap_or("");
                if !matches!(kind, "need" | "blocked" | "gap" | "face") {
                    format!(
                        "[{worker}/{role}] refused: bad kind. Accepted form: request blocked — kinds: need|blocked|gap|face. Next: walk (request is collected per item there)"
                    )
                } else {
                    format!(
                        "[{worker}/{role}] request kind '{kind}' is collected inside walk when an item is not complete (D164/D169). Next: walk"
                    )
                }
            }
            "report" => format!(
                "[{worker}/{role}] report fields: attempted yes|no|partial; verdict blocked|bad_task|incomplete; body. Filed on the item in the walk / §2c. Next: walk"
            ),
            "check" | "signoff" | "close" => {
                cmd_page_action(cmd.as_str(), &rest, root, &worker, &role, &cfg)?
            }
            "signin" | "sign-in" => {
                identity_confirm(pr, &worker, &role)?;
                append_sign_in(&ws, &worker, &role)?;
                format!("[{worker}/{role}] signed in again")
            }
            "as" => {
                if rest.len() < 2 {
                    format!(
                        "[{worker}/{role}] refused: Accepted form: as <name> <role> — next: who"
                    )
                } else {
                    worker = rest[0].to_string();
                    role = rest[1].to_string();
                    if let Some(obj) = cfg.as_object_mut() {
                        obj.insert("worker".into(), json!(worker.clone()));
                        obj.insert("role".into(), json!(role.clone()));
                    }
                    let _ = write_json(&cfg_path, &cfg);
                    append_sign_in(&ws, &worker, &role)?;
                    format!("[{worker}/{role}] actor set. Next: who")
                }
            }
            other => format!(
                "[{worker}/{role}] refused: unknown command '{other}'. Accepted form: help — next: show board"
            ),
        };

        pr.say(&msg);
        if opts.screen {
            board = build_board(root, &ws, &cfg, &pack, &answers, &worker)?;
            pr.say(&render_text(&board, &worker, &role));
        }
        let _ = save_session(&session_path, &title, &worker, &answers);
    }
    Ok(())
}

fn cmd_show(
    rest: &[&str],
    board: &Board,
    pack: &Value,
    root: &Path,
    ws: &Path,
    cfg: &Value,
    pack_path: &Path,
    worker: &str,
    role: &str,
) -> Res<String> {
    let sub = rest.first().copied().unwrap_or("").to_lowercase();
    match sub.as_str() {
        "" | "board" => Ok(render_text(board, worker, role)),
        "pack" => Ok(format_pack(pack, worker, role)),
        "links" => Ok(format_links(root, ws, cfg, pack_path, worker, role)),
        "job" => {
            let id = rest.get(1).copied().unwrap_or("");
            if id.is_empty() {
                Ok(format!(
                    "[{worker}/{role}] refused: need item id. Accepted form: show job w01 — next: show board"
                ))
            } else {
                render_job(board, id, worker, role)
            }
        }
        // Pass 18 / Codex 10.1–10.4: Director views from the gate Store.
        "projects" | "project" | "overview" => director::render_projects(root, worker, role),
        "workers" | "worker" => director::render_workers(root, worker, role),
        "assignment" | "assignments" | "gate-pack" => {
            let id = rest.get(1).copied().unwrap_or("");
            director::render_assignment(root, id, worker, role)
        }
        "questions" | "question" => director::render_questions(root, worker, role),
        "returns" | "return" => director::render_returns(root, worker, role),
        "decisions" | "decision" => director::render_decisions(root, worker, role),
        other => Ok(format!(
            "[{worker}/{role}] refused: unknown show '{other}'. Accepted form: show pack | show links | show job w01 | show board | show projects | show workers | show assignment A001 | show questions | show returns | show decisions"
        )),
    }
}

fn cmd_levels(rest: &[&str], ws: &Path) -> Res<String> {
    match rest.first().copied() {
        Some("--list-kinds") | Some("kinds") => levels::list_kinds(ws),
        Some(other) => Ok(format!(
            "refused: unknown levels arg '{other}'. Accepted form: levels | levels --list-kinds"
        )),
        None => levels::sheet_text(ws),
    }
}

fn cmd_page_action(
    cmd: &str,
    rest: &[&str],
    root: &Path,
    worker: &str,
    role: &str,
    cfg: &Value,
) -> Res<String> {
    let (page, nn) = if rest.len() >= 2 {
        (rest[0].to_string(), rest[1].to_string())
    } else if let Some(f) = cfg.get("face05") {
        let page = f
            .get("page")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let pass = f.get("pass").and_then(|v| v.as_u64()).unwrap_or(1);
        (page, pass.to_string())
    } else {
        return Ok(format!(
            "[{worker}/{role}] refused: need page and pass. Accepted form: {cmd} <page> <NN> — next: show links"
        ));
    };
    if page.is_empty() {
        return Ok(format!(
            "[{worker}/{role}] refused: no page configured. Accepted form: {cmd} <page> <NN>"
        ));
    }

    let bin = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("workstation"));
    let mut args = vec![
        cmd.to_string(),
        page.clone(),
        nn.clone(),
        "--as".into(),
        worker.to_string(),
    ];
    if cmd == "signoff" {
        if !rest.iter().any(|s| s.starts_with("--")) {
            args.push("--outcome".into());
            args.push("passed".into());
        } else {
            for s in rest.iter().skip(2) {
                args.push((*s).to_string());
            }
        }
    } else {
        for s in rest.iter().skip(2) {
            args.push((*s).to_string());
        }
    }

    let note = if cmd == "close" {
        format!("[{worker}/{role}] close invoked by {worker} (role {role}) — framing shows actor; non-Prime not blocked yet (t944u).")
    } else {
        format!("[{worker}/{role}] running {cmd} {page} {nn} …")
    };

    let out = Command::new(&bin)
        .args(&args)
        .env("WORKSTATION_ROOT", root)
        .output();
    match out {
        Ok(o) => {
            let stdout = String::from_utf8_lossy(&o.stdout);
            let stderr = String::from_utf8_lossy(&o.stderr);
            Ok(format!(
                "{note}\n{stdout}{stderr}[{worker}/{role}] {cmd} exit={}",
                o.status.code().unwrap_or(-1)
            ))
        }
        Err(e) => Ok(format!(
            "[{worker}/{role}] could not spawn {cmd}: {e}. Next: run `workstation {cmd} {page} {nn} --as {worker}` from the shell."
        )),
    }
}

fn format_pack(pack: &Value, worker: &str, role: &str) -> String {
    let title = pack
        .pointer("/pack/title")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let done = pack
        .pointer("/pack/done_when")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let grant = pack
        .pointer("/pack/grant")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let mut s = format!("[{worker}/{role}] PACK {title}\n");
    if let Some(goals) = pack.pointer("/pack/goals").and_then(|v| v.as_array()) {
        s.push_str("goals:\n");
        for g in goals {
            if let Some(t) = g.as_str() {
                s.push_str(&format!("  - {t}\n"));
            }
        }
    }
    s.push_str(&format!("done-when: {done}\n"));
    s.push_str(&format!("grant: {grant}\n"));
    s.push_str("next: show board | show job w01\n");
    s
}

fn format_links(
    root: &Path,
    ws: &Path,
    cfg: &Value,
    pack_path: &Path,
    worker: &str,
    role: &str,
) -> String {
    let (page, pass) = board::page_pass_from_cfg(cfg);
    let packs = cfg
        .get("packs_root")
        .and_then(|v| v.as_str())
        .unwrap_or("(none)");
    format!(
        "[{worker}/{role}] LINKS\n\
         root: {}\n\
         pack: {}\n\
         .ws: {}\n\
         outbox: {}\n\
         sessions: {}\n\
         sign-in.log: {}\n\
         packs_root: {}\n\
         face05: {} / {}\n\
         next: show pack | show board\n",
        root.display(),
        pack_path.display(),
        ws.display(),
        ws.join("outbox").display(),
        ws.join("sessions").display(),
        ws.join("sign-in.log").display(),
        packs,
        page,
        pass
    )
}

fn format_answers(answers: &BTreeMap<String, Value>, worker: &str, role: &str) -> String {
    if answers.is_empty() {
        return format!("[{worker}/{role}] no answers yet. Next: walk");
    }
    let mut s = format!("[{worker}/{role}] ANSWERS\n");
    for (id, v) in answers {
        s.push_str(&format!("  {id}: {v}\n"));
    }
    s
}

fn mark_claimed(answers: &mut BTreeMap<String, Value>, id: &str) {
    let mut obj = answers
        .get(id)
        .cloned()
        .unwrap_or_else(|| json!({}))
        .as_object()
        .cloned()
        .unwrap_or_default();
    obj.insert("claimed".into(), json!(true));
    answers.insert(id.to_string(), Value::Object(obj));
}

fn merge_outbox_answers(root: &Path, answers: &mut BTreeMap<String, Value>) {
    let path = root.join(WS_DIR).join("outbox").join("return.tg.json");
    let Ok(v) = read_json(&path) else {
        return;
    };
    // Grammar walk files items under `items` (tg-0.1). Also accept answers/fields.
    for key in ["items", "answers", "fields"] {
        if let Some(obj) = v.get(key).and_then(|a| a.as_object()) {
            for (k, val) in obj {
                if k.starts_with('w') {
                    answers.insert(k.clone(), val.clone());
                }
            }
        }
    }
}

fn identity_confirm(pr: &mut dyn Prompter, worker: &str, role: &str) -> Res<()> {
    pr.say(&format!(
        "{PREFIX} You are {worker}, {role}. Right? (yes / no)"
    ));
    match pr.ask(&format!("{PREFIX} > ")) {
        AskResult::Eof => Err("eof at sign-in".into()),
        AskResult::Answer(a) => {
            if yes_no(&a) == Some(true) {
                Ok(())
            } else {
                Err("sign-in declined. Accepted form: yes — next: fix worker/role in .ws/config.json".into())
            }
        }
    }
}

fn ensure_ws_layout(root: &Path) -> Res<PathBuf> {
    let ws = root.join(WS_DIR);
    for sub in ["outbox", "sessions", "prompts"] {
        fs::create_dir_all(ws.join(sub)).map_err(|e| e.to_string())?;
    }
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
        "rebuilt_at": crate::log::iso(crate::log::now()),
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
        crate::log::iso(crate::log::now())
    );
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| e.to_string())?;
    f.write_all(line.as_bytes()).map_err(|e| e.to_string())?;
    Ok(())
}

fn save_session(
    path: &Path,
    title: &str,
    worker: &str,
    answers: &BTreeMap<String, Value>,
) -> Res<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let map: Map<String, Value> = answers.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    let state = json!({
        "pack_ref": title,
        "worker": worker,
        "saved_at": crate::log::iso(crate::log::now()),
        "answers": Value::Object(map),
    });
    write_json(path, &state)
}

fn read_json(path: &Path) -> Res<Value> {
    let t = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&t).map_err(|e| format!("{}: {e}", path.display()))
}

fn write_json(path: &Path, v: &Value) -> Res<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let t = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    fs::write(path, t + "\n").map_err(|e| e.to_string())
}

fn cfg_str(cfg: &Value, key: &str, default: &str) -> String {
    cfg.get(key)
        .and_then(|v| v.as_str())
        .unwrap_or(default)
        .to_string()
}

fn resolve_path(root: &Path, rel: &str) -> PathBuf {
    let p = Path::new(rel);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        root.join(p)
    }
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
    let t: String = out.trim_matches('-').chars().take(48).collect();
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
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp() -> PathBuf {
        let n = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let d = std::env::temp_dir().join(format!("ws-session-{n}"));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join(".ws")).unwrap();
        d
    }

    fn seed_practice(root: &Path) {
        let pack = json!({
            "grammar_version": "tg-0.1",
            "pack": {
                "title": "practice-01 tic-tac-toe warm-up",
                "goals": ["g1"],
                "done_when": "PASS",
                "grant": "worker/"
            },
            "fields": [
                {"id":"pack","name":"Pack","datatype":"Title","value":"x"},
                {"id":"w01","name":"Create tictactoe.py with board print","datatype":"Words",
                 "output_requirements":"File path",
                 "lead_why":{"reasoning":"Do create the file first because you need a visible board."}},
                {"id":"w02","name":"Add two-player input loop","datatype":"Words",
                 "output_requirements":"Turns",
                 "lead_why":{"reasoning":"Do add the turn loop second because win detection needs moves."}}
            ]
        });
        fs::write(
            root.join("pack.tg.json"),
            serde_json::to_string_pretty(&pack).unwrap(),
        )
        .unwrap();
        let cfg = json!({
            "worker": "codex-practice",
            "role": "builder",
            "grammar_pack": "pack.tg.json",
            "packs_root": "packs",
            "face05": { "page": "90.50.10.1701", "pass": 1 }
        });
        fs::write(
            root.join(".ws/config.json"),
            serde_json::to_string_pretty(&cfg).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn help_and_board_use_page_pass_wnn_not_t0001() {
        let root = tmp();
        seed_practice(&root);
        let mut pr = VecPrompt::new(vec![
            "yes",
            "no",
            "help",
            "show board",
            "show job w01",
            "levels",
            "quit",
        ]);
        run_with(&root, SessionOpts::default(), &mut pr).unwrap();
        let out = pr.out.join("\n");
        assert!(out.contains("show pack"), "help missing show pack: {out}");
        assert!(out.contains("90.50.10.1701"), "board missing page: {out}");
        assert!(out.contains("05.01"), "board missing pass: {out}");
        assert!(out.contains("w01"), "board missing w01: {out}");
        // Help may name t0001/shop/ only as forbidden; board must not invent task ids.
        assert!(
            !out.contains("created t0001") && !out.contains("shop/tasks"),
            "must not invent shop task ids: {out}"
        );
        assert!(out.contains("codex-practice"), "actor missing: {out}");
        assert!(
            out.contains("Level 4 script") || out.contains("Level"),
            "level card missing: {out}"
        );
        assert!(out.contains("why:"), "job why missing: {out}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn claim_moves_item_on_board() {
        let root = tmp();
        seed_practice(&root);
        let mut pr = VecPrompt::new(vec!["yes", "no", "claim w01", "show board", "quit"]);
        run_with(&root, SessionOpts::default(), &mut pr).unwrap();
        let out = pr.out.join("\n");
        assert!(out.contains("claimed w01"), "{out}");
        assert!(out.contains("CLAIMED") || out.contains("[CLAIMED]"), "{out}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn refusal_names_accepted_form() {
        let root = tmp();
        seed_practice(&root);
        let mut pr = VecPrompt::new(vec!["yes", "no", "blarg", "show job", "quit"]);
        run_with(&root, SessionOpts::default(), &mut pr).unwrap();
        let out = pr.out.join("\n");
        assert!(out.contains("Accepted form"), "{out}");
        let _ = fs::remove_dir_all(&root);
    }
}

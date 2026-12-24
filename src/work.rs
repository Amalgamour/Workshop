//! ws work: interactive worker session (claim through return).

use crate::cmd::{self, parse_return, why_first};
use crate::cmd::why_first::Job as WhyJob;
use crate::git;
use crate::log::Res;
use crate::page::{inside, s, split_list, Page, Pass};
use crate::prompt::{need_yes_no, AskResult, Prompter, StdinPrompt};
use crate::render::{self, pass_name};
use crate::work_item::{is_document_path, may_touch_list, parse_items, WorkItem};
use crate::Lock;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

const STOP: &str = "stop";

pub fn run(root: &Path) -> Res<()> {
    let mut p = StdinPrompt;
    run_with(root, &mut p)
}

pub fn run_with(root: &Path, pr: &mut dyn Prompter) -> Res<()> {
    pr.say("Sign in.");
    let name = match pr.ask("Name? > ") {
        AskResult::Eof => return Ok(()),
        AskResult::Answer(a) => a.trim().to_string(),
    };
    crate::chars::check_text(&name, "name")?;
  let role = match pr.ask("Role? > ") {
        AskResult::Eof => return Ok(()),
        AskResult::Answer(a) => a.trim().to_string(),
    };
    crate::chars::check_text(&role, "role")?;

    let addr = loop {
        match pr.ask("Which page? > ") {
            AskResult::Eof => return Ok(()),
            AskResult::Answer(a) if a.eq_ignore_ascii_case(STOP) => return Ok(()),
            AskResult::Answer(a) => {
                let a = a.trim().to_string();
                if let Err(e) = crate::page::check_addr(&a) {
                    pr.say(&e);
                    continue;
                }
                break a;
            }
        }
    };

    let dir = root.join("pages").join(&addr);
    if !dir.join("log.jsonl").exists() {
        return Err(format!("no page {addr} under {}", dir.display()));
    }

    let _page_lock = Lock::take(&dir)?;
    let mut page = Page::load(&dir)?;
    let edited = render::edited(&page)?;
    if !edited.is_empty() {
        return Err(format!(
            "refused: {}. Run ws verify {addr} --fix first.",
            edited.report()
        ));
    }

    if let Some((nn, claim)) = resume_pass(&page, &name) {
        pr.say(&format!(
            "You already hold 05.{nn:02} (claimed as {}).",
            crate::chars::escape_line(&claim)
        ));
        let file = session_path(root, &addr, nn);
        if file.exists() {
            if let Some(true) = need_yes_no(pr, "Resume where you stopped? (yes / no) > ")? {
                return resume_session(root, &dir, &mut page, pr, &name, &role, nn);
            }
        } else if page.passes.get(&nn).map(|x| x.tail.as_str()) == Some("open") {
            if let Some(true) = need_yes_no(pr, "Continue this pack? (yes / no) > ")? {
                return run_session(root, &dir, &mut page, pr, &name, &role, nn, true);
            }
            return Ok(());
        }
    }

    let Some(nn) = next_ready(&page) else {
        pr.say(&nothing_ready_msg(&page));
        return Ok(());
    };

    let title = page.title.clone();
    pr.say(&format!(
        "Page {} \"{}\". Next ready pack: 05.{nn:02}.",
        addr, crate::chars::escape_line(&title)
    ));
    let Some(true) = need_yes_no(pr, "Take it? (yes / no) > ")? else {
        return Ok(());
    };

    run_session(root, &dir, &mut page, pr, &name, &role, nn, false)
}

fn nothing_ready_msg(p: &Page) -> String {
    if p.halt.is_some() {
        return format!("Nothing ready: page {} is halted.", p.addr);
    }
    let issued: Vec<_> = p
        .passes
        .values()
        .filter(|x| x.tail == "pack" && x.issue.is_some() && x.claim.is_none())
        .collect();
    if issued.is_empty() {
        let waiting: Vec<_> = p
            .passes
            .values()
            .filter(|x| x.tail == "pack" && x.issue.is_none())
            .map(|x| format!("05.{:02} packed, not issued", x.nn))
            .collect();
        if !waiting.is_empty() {
            return format!("Nothing ready: {}. Prime must issue first.", waiting.join("; "));
        }
        return format!("Nothing ready on page {}.", p.addr);
    }
    format!("Nothing ready on page {}.", p.addr)
}

fn next_ready(p: &Page) -> Option<u32> {
    p.passes
        .values()
        .filter(|x| x.tail == "pack" && x.issue.is_some() && x.claim.is_none())
        .map(|x| x.nn)
        .min()
}

fn resume_pass(p: &Page, name: &str) -> Option<(u32, String)> {
    p.passes
        .values()
        .find(|x| x.tail == "open" && x.claim.as_deref() == Some(name))
        .map(|x| (x.nn, x.claim.clone().unwrap()))
}

fn session_path(root: &Path, addr: &str, nn: u32) -> PathBuf {
    root.join(".workshop/work-sessions")
        .join(format!("{addr}.05.{nn:02}.json"))
}

fn save_session(root: &Path, state: &Value) -> Res<()> {
    use std::io::Write;
    let dir = root.join(".workshop/work-sessions");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let addr = s(state, "addr");
    let nn = state["nn"].as_u64().unwrap_or(0) as u32;
    let p = session_path(root, &addr, nn);
    let text = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    let tmp = p.with_extension("json.wf-tmp");
    let _ = fs::remove_file(&tmp);
    let write = (|| -> std::io::Result<()> {
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        fs::rename(&tmp, &p)?;
        Ok(())
    })();
    if write.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    write.map_err(|e| format!("cannot write session {}: {e}", p.display()))
}

fn load_session(root: &Path, addr: &str, nn: u32) -> Option<Value> {
    let p = session_path(root, addr, nn);
    let text = fs::read_to_string(&p).ok()?;
    serde_json::from_str(&text).ok()
}

fn clear_session(root: &Path, addr: &str, nn: u32) {
    let _ = fs::remove_file(session_path(root, addr, nn));
}

fn resume_session(
    root: &Path,
    dir: &Path,
    page: &mut Page,
    pr: &mut dyn Prompter,
    name: &str,
    role: &str,
    nn: u32,
) -> Res<()> {
    let state = load_session(root, &page.addr, nn).ok_or("no saved session to resume")?;
    run_session_inner(root, dir, page, pr, name, role, nn, true, Some(state))
}

fn release_if_holder(page: &mut Page, name: &str) -> Res<()> {
    if page.hold.as_ref().map(|h| h.worker.as_str()) == Some(name) {
        release_session(page, name)?;
    }
    Ok(())
}

fn run_session(
    root: &Path,
    dir: &Path,
    page: &mut Page,
    pr: &mut dyn Prompter,
    name: &str,
    role: &str,
    nn: u32,
    already_claimed: bool,
) -> Res<()> {
    run_session_inner(root, dir, page, pr, name, role, nn, already_claimed, None)
}

fn run_session_inner(
    root: &Path,
    dir: &Path,
    page: &mut Page,
    pr: &mut dyn Prompter,
    name: &str,
    role: &str,
    nn: u32,
    already_claimed: bool,
    state: Option<Value>,
) -> Res<()> {
    if state.is_none() {
        if page.hold.is_none() {
            page.add(
                name,
                "worker",
                "lockout",
                json!({"face": "05", "reason": "ws work session", "wrap": true}),
            )?;
            render::write_after_append(page)?;
            *page = Page::load(dir)?;
        }
        page.lock_block(name, Some("05"))?;
        if !already_claimed {
            let a = crate::Args::parse(&[page.addr.clone(), nn.to_string()]);
            cmd::claim(page, root, &a, name)?;
            render::write_after_append(page)?;
            *page = Page::load(dir)?;
        }
        let x = page.pass(nn)?;
        let reset_branch = !already_claimed;
        ensure_branch(root, page, x, reset_branch)?;
        pr.say(&format!(
            "You have 05.{nn:02}. I made your branch. I hold the page until you finish."
        ));
        show_goal(pr, page, x);
    } else {
        if page.hold.is_none() {
            page.add(
                name,
                "worker",
                "lockout",
                json!({"face": "05", "reason": "ws work session resume", "wrap": true}),
            )?;
            render::write_after_append(page)?;
            *page = Page::load(dir)?;
        }
        page.lock_block(name, Some("05"))?;
        pr.say(&format!("Resuming 05.{nn:02}."));
        let x = page.pass(nn)?;
        ensure_branch(root, page, x, false)?;
    }

    let x = page.pass(nn)?.clone();
    let items = parse_items(&x.fields);
    let may = may_touch_list(&x.fields);
    let repo = cmd::repo(root, &x);

    let mut job_answers: Map<String, Value> = state
        .as_ref()
        .and_then(|s| s.get("job_answers").cloned())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    let mut pack_answers: Map<String, Value> = state
        .as_ref()
        .and_then(|s| s.get("pack_answers").cloned())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    let mut note_answers: Map<String, Value> = state
        .as_ref()
        .and_then(|s| s.get("note").cloned())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    let mut written_files: Vec<String> = state
        .as_ref()
        .and_then(|s| s.get("written_files").cloned())
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();
    let mut code_touched: Vec<String> = state
        .as_ref()
        .and_then(|s| s.get("code_touched").cloned())
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();
    let is_resume = state.is_some();
    let session_has_snapshot = state
        .as_ref()
        .is_some_and(|s| s.get("tree_snapshot").is_some());
    let mut tree_snapshot: BTreeMap<String, String> = state
        .as_ref()
        .and_then(|s| s.get("tree_snapshot"))
        .map(snap_from_value)
        .unwrap_or_default();
    if !session_has_snapshot {
        if is_resume {
            // Incomplete session restore: never baseline from the current tree (post-stop
            // files would look unchanged). Empty snap => all in-scope diffs are staged.
            tree_snapshot.clear();
        } else {
            tree_snapshot = git::worktree_snapshot(&repo)?;
        }
    }
    let mut partial: JobPartial = state
        .as_ref()
        .and_then(|s| s.get("partial"))
        .map(partial_from_value)
        .unwrap_or_default();
    let start_job = state
        .as_ref()
        .and_then(|s| s.get("job_index").and_then(|v| v.as_u64()))
        .unwrap_or(0) as usize;

    let total = items.len();
    let ver5 = matches!(
        x.pack.as_ref().and_then(|p| p.get("templates")).and_then(|v| v.as_str()),
        Some("5") | Some("6")
    );
    for (i, item) in items.iter().enumerate().skip(start_job) {
        for line in item.show_step(i + 1, total) {
            pr.say(&line);
        }
        if item.is_note() {
            if job_answers.contains_key(&item.id) {
                continue;
            }
            match note_questions(pr, &mut note_answers)? {
                NoteOutcome::Stop => {
                    return save_exit(
                        root, page, name, role, nn, i, &job_answers, &pack_answers, &note_answers,
                        &partial, &written_files, &code_touched, &tree_snapshot,
                    );
                }
                NoteOutcome::Eof => {
                    return save_exit(
                        root, page, name, role, nn, i, &job_answers, &pack_answers, &note_answers,
                        &partial, &written_files, &code_touched, &tree_snapshot,
                    );
                }
                NoteOutcome::Done => {
                    let job = note_as_job(&note_answers);
                    let pk = x.pack.as_ref();
                    let ver5 = matches!(
                        pk.and_then(|p| p.get("templates")).and_then(|v| v.as_str()),
                        Some("5") | Some("6")
                    );
                    let line = if ver5 {
                        format!(
                            "why: {}\nstatus: done\ndid: {}\nissues: {}\n",
                            job.why, job.did, job.issues
                        )
                    } else {
                        format!("done - {}", job.did)
                    };
                    job_answers.insert(item.id.clone(), json!(line));
                }
            }
            continue;
        }

        if partial.id != item.id {
            partial = JobPartial {
                id: item.id.clone(),
                ..JobPartial::default()
            };
        }
        if !partial.why.is_empty() && partial.step != "why" && partial.step != "" {
            pr.say(&format!(
                "Your saved answer — why: {}",
                crate::chars::escape_line(&partial.why)
            ));
        }

        if partial.step.is_empty() || partial.step == "why" {
            let why = if !partial.why.is_empty() {
                pr.say(&format!(
                    "Your saved answer — why: {}",
                    crate::chars::escape_line(&partial.why)
                ));
                partial.why.clone()
            } else {
                match ask_or_stop(pr, "Why does this job exist? > ")? {
                    AskAnswer::Value(v) => v,
                    AskAnswer::Stop | AskAnswer::Eof => {
                        partial.step = "why".into();
                        return save_exit(
                            root, page, name, role, nn, i, &job_answers, &pack_answers,
                            &note_answers, &partial, &written_files, &code_touched, &tree_snapshot,
                        );
                    }
                }
            };
            partial.why = why;
            partial.step = "work".into();
        }

        if partial.step == "work" {
            let append_doc = partial.doc_flushed && !partial.typed.is_empty();
            if append_doc {
                pr.say(&format!(
                    "Your saved typed words: {}",
                    crate::chars::escape_line(&partial.typed)
                ));
                pr.say("Add more typed words (blank line ends).");
            }
            match do_work(
                pr,
                root,
                &repo,
                item,
                &may,
                &x,
                &mut written_files,
                &mut code_touched,
                &partial.typed,
                append_doc,
            )? {
                    WorkExit::Done { typed, doc_flushed } => {
                        partial.typed = typed;
                        partial.doc_flushed = doc_flushed;
                        partial.step = "status".into();
                    }
                    WorkExit::PausedDoc { typed, doc_flushed } => {
                        partial.typed = typed;
                        partial.doc_flushed = doc_flushed;
                        partial.step = "work".into();
                        return save_exit(
                            root, page, name, role, nn, i, &job_answers, &pack_answers,
                            &note_answers, &partial, &written_files, &code_touched, &tree_snapshot,
                        );
                    }
                    WorkExit::Stop | WorkExit::Eof => {
                        return save_exit(
                            root, page, name, role, nn, i, &job_answers, &pack_answers,
                            &note_answers, &partial, &written_files, &code_touched, &tree_snapshot,
                        );
                    }
                }
        }

        if partial.step == "status" {
            loop {
                let status = if !partial.status.is_empty() {
                    pr.say(&format!(
                        "Your saved answer — status: {}",
                        crate::chars::escape_line(&partial.status)
                    ));
                    partial.status.clone()
                } else {
                    match ask_or_stop(
                        pr,
                        "How did it go? done / partly-done / declined / need / blocked > ",
                    )? {
                        AskAnswer::Value(v) => v,
                        AskAnswer::Stop | AskAnswer::Eof => {
                            return save_exit(
                                root, page, name, role, nn, i, &job_answers, &pack_answers,
                                &note_answers, &partial, &written_files, &code_touched,
                                &tree_snapshot,
                            );
                        }
                    }
                };
                if why_first::STATUSES
                    .iter()
                    .any(|s| status.eq_ignore_ascii_case(s))
                {
                    partial.status = normalize_status(&status);
                    partial.step = "did".into();
                    break;
                }
                pr.say("Pick one of: done, partly-done, declined, need, blocked.");
                partial.status.clear();
            }
        }

        if partial.step == "did" {
            let did = if !partial.did.is_empty() {
                pr.say(&format!(
                    "Your saved answer — did: {}",
                    crate::chars::escape_line(&partial.did)
                ));
                partial.did.clone()
            } else {
                match ask_or_stop(pr, "What did you do? > ")? {
                    AskAnswer::Value(v) => v,
                    AskAnswer::Stop | AskAnswer::Eof => {
                        return save_exit(
                            root, page, name, role, nn, i, &job_answers, &pack_answers,
                            &note_answers, &partial, &written_files, &code_touched, &tree_snapshot,
                        );
                    }
                }
            };
            partial.did = did;
            partial.step = "issues".into();
        }

        if partial.step == "issues" {
            let issues = if !partial.issues.is_empty() {
                pr.say(&format!(
                    "Your saved answer — issues: {}",
                    crate::chars::escape_line(&partial.issues)
                ));
                partial.issues.clone()
            } else {
                match ask_or_stop(pr, "Any issues? > ")? {
                    AskAnswer::Value(v) => v,
                    AskAnswer::Stop | AskAnswer::Eof => {
                        return save_exit(
                            root, page, name, role, nn, i, &job_answers, &pack_answers,
                            &note_answers, &partial, &written_files, &code_touched, &tree_snapshot,
                        );
                    }
                }
            };
            partial.issues = issues;
        }

        let line = format_job_block(
            ver5,
            &partial.why,
            &partial.typed,
            &partial.status,
            &partial.did,
            &partial.issues,
        );
        job_answers.insert(item.id.clone(), json!(line));
        partial = JobPartial::default();
    }

    pr.say("Whole-pack questions.");
    for (key, prompt) in [
        ("noticed", "What did you notice? > "),
        ("not done", "What is not done? > "),
        ("unprompted", "Anything unprompted? > "),
        ("overflow", "Anything that did not fit? > "),
        (
            "design review",
            "Design review (files compared and result)? > ",
        ),
    ] {
        if pack_field(pr, key, prompt, &mut pack_answers).is_err() {
            return save_exit(
                root, page, name, role, nn, total, &job_answers, &pack_answers, &note_answers,
                &partial, &written_files, &code_touched, &tree_snapshot,
            );
        }
    }
    if ver5 {
        if pack_field(
            pr,
            "pack review",
            "Pack review (whys and responses)? > ",
            &mut pack_answers,
        )
        .is_err()
        {
            return save_exit(
                root, page, name, role, nn, total, &job_answers, &pack_answers, &note_answers,
                &partial, &written_files, &code_touched, &tree_snapshot,
            );
        }
    }
    if pack_field(pr, "done", "Pack done summary? > ", &mut pack_answers).is_err() {
        return save_exit(
            root, page, name, role, nn, total, &job_answers, &pack_answers, &note_answers,
            &partial, &written_files, &code_touched, &tree_snapshot,
        );
    }
    if pack_typo_field(pr, &mut pack_answers).is_err() {
        return save_exit(
            root, page, name, role, nn, total, &job_answers, &pack_answers, &note_answers,
            &partial, &written_files, &code_touched, &tree_snapshot,
        );
    }

    let check_out = run_checks(pr, root, &x)?;
    pack_answers.insert("proof".into(), json!(check_out));

    loop {
        let ret_text = build_return_text(page, &x, &job_answers, &pack_answers)?;
        pr.say("Here is your return.");
        for line in ret_text.lines().take(40) {
            pr.say(line);
        }
        if ret_text.lines().count() > 40 {
            pr.say("... (truncated; use ws show --full after filing)");
        }
        match ask_file_it(pr)? {
            FileItAnswer::Yes => match file_return(
                root,
                dir,
                page,
                pr,
                name,
                nn,
                &x,
                &ret_text,
                &tree_snapshot,
                &written_files,
                &code_touched,
            ) {
                Ok(()) => {
                    clear_session(root, &page.addr, nn);
                    release_session(page, name)?;
                    pr.say(&format!("DONE. 05.{nn:02} is now \"return\"."));
                    pr.say(&format!("To see it: ws show {} 05.{nn:02}", page.addr));
                    return Ok(());
                }
                Err(why) => {
                    save_exit(
                        root, page, name, role, nn, total, &job_answers, &pack_answers,
                        &note_answers, &partial, &written_files, &code_touched, &tree_snapshot,
                    )?;
                    return Err(why);
                }
            },
            FileItAnswer::No => {
                pr.say("Change an answer, then we will show the return again.");
                if pack_field(pr, "done", "Pack done summary? > ", &mut pack_answers).is_err() {
                    return save_exit(
                        root, page, name, role, nn, total, &job_answers, &pack_answers,
                        &note_answers, &partial, &written_files, &code_touched, &tree_snapshot,
                    );
                }
            }
            FileItAnswer::Stop | FileItAnswer::Eof => {
                return save_exit(
                    root, page, name, role, nn, total, &job_answers, &pack_answers, &note_answers,
                    &partial, &written_files, &code_touched, &tree_snapshot,
                );
            }
        }
    }
}

#[derive(Default, Clone)]
struct JobPartial {
    id: String,
    why: String,
    typed: String,
    status: String,
    did: String,
    issues: String,
    step: String,
    doc_flushed: bool,
}

enum NoteOutcome {
    Done,
    Stop,
    Eof,
}

enum AskAnswer {
    Value(String),
    Stop,
    Eof,
}

enum WorkExit {
    Done { typed: String, doc_flushed: bool },
    PausedDoc { typed: String, doc_flushed: bool },
    Stop,
    Eof,
}

enum FieldExit {
    Stop,
    Eof,
}

enum FileItAnswer {
    Yes,
    No,
    Stop,
    Eof,
}

fn note_as_job(note: &Map<String, Value>) -> WhyJob {
    WhyJob {
        why: note
            .get("learned")
            .and_then(|v| v.as_str())
            .unwrap_or("note")
            .to_string(),
        status: "done".into(),
        did: format!(
            "doing: {} | stopped: {} | next: {}",
            note.get("doing").and_then(|v| v.as_str()).unwrap_or(""),
            note.get("stopped").and_then(|v| v.as_str()).unwrap_or(""),
            note.get("next").and_then(|v| v.as_str()).unwrap_or("")
        ),
        issues: note
            .get("not_work")
            .and_then(|v| v.as_str())
            .unwrap_or("none")
            .to_string(),
    }
}

fn save_exit(
    root: &Path,
    page: &Page,
    name: &str,
    role: &str,
    nn: u32,
    job_index: usize,
    jobs: &Map<String, Value>,
    pack: &Map<String, Value>,
    note: &Map<String, Value>,
    partial: &JobPartial,
    written_files: &[String],
    code_touched: &[String],
    tree_snapshot: &BTreeMap<String, String>,
) -> Res<()> {
    let state = json!({
        "name": name,
        "role": role,
        "addr": page.addr,
        "nn": nn,
        "job_index": job_index,
        "job_answers": jobs,
        "pack_answers": pack,
        "note": note,
        "partial": partial_to_value(partial),
        "written_files": written_files,
        "code_touched": code_touched,
        "tree_snapshot": snap_to_value(tree_snapshot),
    });
    save_session(root, &state)?;
    let dir = page.dir.clone();
    if let Ok(mut p) = Page::load(&dir) {
        let _ = release_if_holder(&mut p, name);
    }
    println!("Stopped. Your answers are saved. Run ws work again on this page to resume.");
    Ok(())
}

fn snap_to_value(m: &BTreeMap<String, String>) -> Value {
    let mut o = serde_json::Map::new();
    for (k, v) in m {
        o.insert(k.clone(), json!(v));
    }
    Value::Object(o)
}

fn snap_from_value(v: &Value) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if let Some(obj) = v.as_object() {
        for (k, val) in obj {
            if let Some(s) = val.as_str() {
                out.insert(k.clone(), s.to_string());
            }
        }
    }
    out
}

fn partial_to_value(p: &JobPartial) -> Value {
    json!({
        "id": p.id,
        "why": p.why,
        "typed": p.typed,
        "status": p.status,
        "did": p.did,
        "issues": p.issues,
        "step": p.step,
        "doc_flushed": p.doc_flushed,
    })
}

fn partial_from_value(v: &Value) -> JobPartial {
    JobPartial {
        id: s(v, "id"),
        why: s(v, "why"),
        typed: s(v, "typed"),
        status: s(v, "status"),
        did: s(v, "did"),
        issues: s(v, "issues"),
        step: s(v, "step"),
        doc_flushed: v
            .get("doc_flushed")
            .and_then(|x| x.as_bool())
            .unwrap_or(false),
    }
}

fn format_job_block(
    ver5: bool,
    why: &str,
    typed: &str,
    status: &str,
    did: &str,
    issues: &str,
) -> String {
    if ver5 {
        let mut lines = vec![format!("why: {why}")];
        if !typed.is_empty() {
            lines.push(format!("typed: {typed}"));
        }
        lines.push(format!("status: {status}"));
        lines.push(format!("did: {did}"));
        lines.push(format!("issues: {issues}"));
        lines.push(String::new());
        lines.join("\n")
    } else if !typed.is_empty() {
        format!("{status} - typed: {typed} | {did}")
    } else {
        format!("{status} - {did}")
    }
}

fn ask_file_it(pr: &mut dyn Prompter) -> Res<FileItAnswer> {
    loop {
        match pr.ask("File it? (yes / no) > ") {
            AskResult::Eof => return Ok(FileItAnswer::Eof),
            AskResult::Answer(a) if a.eq_ignore_ascii_case(STOP) => return Ok(FileItAnswer::Stop),
            AskResult::Answer(a) => {
                if let Some(true) = crate::prompt::yes_no(&a) {
                    return Ok(FileItAnswer::Yes);
                }
                if let Some(false) = crate::prompt::yes_no(&a) {
                    return Ok(FileItAnswer::No);
                }
                pr.say("Please type yes or no.");
            }
        }
    }
}

fn run_checks(pr: &mut dyn Prompter, root: &Path, x: &Pass) -> Res<String> {
    let cmds: Vec<String> = x.fields["checks"]
        .as_str()
        .unwrap_or("")
        .split(';')
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty())
        .collect();
    pr.say("Running the checks...");
    let r = cmd::repo(root, x);
    git::git(&r, &["checkout", "-q", &s(x.pack.as_ref().unwrap_or(&Value::Null), "branch")])?;
    let mut parts = vec![];
    for c in &cmds {
        let (ok, out) = git::run_check(&r, c);
        parts.push(format!("{}: {}\n{}", c, if ok { "ok" } else { "FAIL" }, out));
        pr.say(&format!("  {c}: {}", if ok { "ok" } else { "FAIL" }));
    }
    Ok(parts.join("\n"))
}

fn do_work(
    pr: &mut dyn Prompter,
    _root: &Path,
    repo: &Path,
    item: &WorkItem,
    may: &[String],
    _x: &Pass,
    written_files: &mut Vec<String>,
    code_touched: &mut Vec<String>,
    existing_typed: &str,
    append_doc: bool,
) -> Res<WorkExit> {
    let allowed = item.allowed_files(may);
    let mut target = item.legacy_doc_path().unwrap_or_default();
    if target.is_empty() {
        target = if allowed.len() > 1 {
            pr.say("This job may touch:");
            for (i, f) in allowed.iter().enumerate() {
                pr.say(&format!("  {}. {}", i + 1, f));
            }
            let pick = match ask_or_stop(pr, "Which file number? > ")? {
                AskAnswer::Value(v) => v,
                AskAnswer::Stop => return Ok(WorkExit::Stop),
                AskAnswer::Eof => return Ok(WorkExit::Eof),
            };
            let n: usize = pick.parse().unwrap_or(0);
            if n == 0 || n > allowed.len() {
                return Err("invalid file number".into());
            }
            allowed[n - 1].to_string()
        } else if allowed.len() == 1 {
            allowed[0].to_string()
        } else {
            String::new()
        };
    }
    if let Some(f) = &item.file {
        if f != "none" && !f.is_empty() {
            target = f.clone();
        }
    }

    if item.is_code_item() {
        pr.say("This is a code item. Edit the file, then type \"ready\".");
        if let Some(f) = item.file.as_deref().or(if target.is_empty() { None } else { Some(target.as_str()) }) {
            pr.say(&format!("File: {f}"));
        }
        loop {
            let a = match pr.ask("> ") {
                AskResult::Eof => return Ok(WorkExit::Eof),
                AskResult::Answer(v) => v,
            };
            if a.eq_ignore_ascii_case(STOP) {
                return Ok(WorkExit::Stop);
            }
            if a.eq_ignore_ascii_case("ready") {
                break;
            }
            pr.say("Type \"ready\" when your edit is saved.");
        }
        if let Some(f) = item
            .file
            .as_deref()
            .filter(|f| *f != "none" && !f.is_empty())
            .or(if target.is_empty() {
                None
            } else {
                Some(target.as_str())
            })
        {
            if !code_touched.iter().any(|p| p == f) {
                code_touched.push(f.to_string());
            }
        }
        return Ok(WorkExit::Done {
            typed: String::new(),
            doc_flushed: false,
        });
    }

    if !append_doc {
        pr.say("Type your words for this document item (blank line ends).");
    }
    let mut words = if append_doc {
        existing_typed.to_string()
    } else {
        String::new()
    };
    let base_len = words.len();
    loop {
        match pr.ask("> ") {
            AskResult::Eof => {
                if words.len() > base_len {
                    if append_doc {
                        append_doc_lines(repo, &target, &words[base_len..], written_files)?;
                    } else {
                        partial_write_doc(repo, &target, &words, written_files)?;
                    }
                    return Ok(WorkExit::PausedDoc {
                        typed: words,
                        doc_flushed: true,
                    });
                }
                return Ok(WorkExit::Eof);
            }
            AskResult::Answer(a) if a.eq_ignore_ascii_case(STOP) => {
                if words.len() > base_len {
                    if append_doc {
                        append_doc_lines(repo, &target, &words[base_len..], written_files)?;
                    } else {
                        partial_write_doc(repo, &target, &words, written_files)?;
                    }
                    return Ok(WorkExit::PausedDoc {
                        typed: words,
                        doc_flushed: true,
                    });
                }
                return Ok(WorkExit::Stop);
            }
            AskResult::Answer(a) if a.is_empty() => break,
            AskResult::Answer(a) => {
                if !words.is_empty() && !words.ends_with('\n') {
                    words.push('\n');
                }
                words.push_str(&a);
            }
        }
    }
    if !target.is_empty() && is_document_path(&target) {
        if append_doc && words.len() > base_len {
            append_doc_lines(repo, &target, &words[base_len..], written_files)?;
        } else if !append_doc {
            partial_write_doc(repo, &target, &words, written_files)?;
        }
        pr.say(&format!("Wrote {target}."));
    }
    Ok(WorkExit::Done {
        typed: words,
        doc_flushed: !target.is_empty() && is_document_path(&target),
    })
}

fn append_doc_lines(
    repo: &Path,
    target: &str,
    words: &str,
    written_files: &mut Vec<String>,
) -> Res<()> {
    if target.is_empty() || !is_document_path(target) || words.is_empty() {
        return Ok(());
    }
    let full = repo.join(target);
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut existing = fs::read_to_string(&full).unwrap_or_default();
    let words = words.trim_start_matches('\n');
    if words.is_empty() {
        return Ok(());
    }
    if !existing.is_empty() && !existing.ends_with('\n') {
        existing.push('\n');
    }
    existing.push_str(words);
    if !existing.ends_with('\n') {
        existing.push('\n');
    }
    fs::write(&full, &existing).map_err(|e| e.to_string())?;
    if !written_files.iter().any(|p| p == target) {
        written_files.push(target.to_string());
    }
    Ok(())
}

fn partial_write_doc(
    repo: &Path,
    target: &str,
    words: &str,
    written_files: &mut Vec<String>,
) -> Res<()> {
    if target.is_empty() || !is_document_path(target) {
        return Ok(());
    }
    let full = repo.join(target);
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut existing = fs::read_to_string(&full).unwrap_or_default();
    if !existing.is_empty() && !existing.ends_with('\n') {
        existing.push('\n');
    }
    if !words.is_empty() {
        existing.push_str(words);
        existing.push('\n');
    } else if existing.is_empty() {
        existing.push('\n');
    }
    fs::write(&full, &existing).map_err(|e| e.to_string())?;
    if !written_files.iter().any(|p| p == target) {
        written_files.push(target.to_string());
    }
    Ok(())
}

fn note_questions(pr: &mut dyn Prompter, note: &mut Map<String, Value>) -> Res<NoteOutcome> {
    let qs = [
        ("doing", "What were you doing? > "),
        ("not_work", "What did not work? > "),
        ("learned", "What did you learn? > "),
        ("stopped", "Where did you stop? > "),
        ("next", "What comes next? > "),
    ];
    for (k, q) in qs {
        if note
            .get(k)
            .and_then(|v| v.as_str())
            .is_some_and(|s| !s.is_empty())
        {
            continue;
        }
        match ask_or_stop(pr, q)? {
            AskAnswer::Value(v) => {
                note.insert(k.to_string(), json!(v));
            }
            AskAnswer::Stop => return Ok(NoteOutcome::Stop),
            AskAnswer::Eof => return Ok(NoteOutcome::Eof),
        }
    }
    pr.say("Saved in the return.");
    Ok(NoteOutcome::Done)
}

fn pack_typo_field(pr: &mut dyn Prompter, pack: &mut Map<String, Value>) -> Result<(), FieldExit> {
    const KEY: &str = "pack-typo";
    const PROMPT: &str = "Pack-typo (none or wNN | blocking=yes/no | note: ...)? > ";
    if let Some(saved) = pack.get(KEY).and_then(|v| v.as_str()) {
        if crate::cmd::validate_pack_typo_answer(saved).is_err() {
            pack.remove(KEY);
        }
    }
    loop {
        if pack
            .get(KEY)
            .and_then(|v| v.as_str())
            .is_some_and(|s| !s.is_empty())
        {
            return Ok(());
        }
        match ask_or_stop(pr, PROMPT) {
            Ok(AskAnswer::Value(v)) => {
                if let Err(e) = crate::cmd::validate_pack_typo_answer(&v) {
                    pr.say(&e);
                    continue;
                }
                pack.insert(KEY.to_string(), json!(v));
                return Ok(());
            }
            Ok(AskAnswer::Stop) => return Err(FieldExit::Stop),
            Ok(AskAnswer::Eof) => return Err(FieldExit::Eof),
            Err(_) => return Err(FieldExit::Eof),
        }
    }
}

fn is_work_internal_path(path: &str, rfile: &str) -> bool {
    let p = path.replace('\\', "/");
    if p.starts_with(".workshop/work-sessions/") {
        return true;
    }
    let rdir = std::path::Path::new(rfile)
        .parent()
        .map(|d| d.to_string_lossy().replace('\\', "/"))
        .unwrap_or_default();
    if rdir.is_empty() {
        return false;
    }
    p == rdir || p.starts_with(&format!("{rdir}/"))
}

fn pack_field(
    pr: &mut dyn Prompter,
    key: &str,
    prompt: &str,
    pack: &mut Map<String, Value>,
) -> Result<(), FieldExit> {
    if pack
        .get(key)
        .and_then(|v| v.as_str())
        .is_some_and(|s| !s.is_empty())
    {
        return Ok(());
    }
    match ask_or_stop(pr, prompt) {
        Ok(AskAnswer::Value(v)) => {
            pack.insert(key.to_string(), json!(v));
            Ok(())
        }
        Ok(AskAnswer::Stop) => Err(FieldExit::Stop),
        Ok(AskAnswer::Eof) => Err(FieldExit::Eof),
        Err(_) => Err(FieldExit::Eof),
    }
}

fn ask_or_stop(pr: &mut dyn Prompter, prompt: &str) -> Res<AskAnswer> {
    match pr.ask(prompt) {
        AskResult::Eof => Ok(AskAnswer::Eof),
        AskResult::Answer(a) if a.eq_ignore_ascii_case(STOP) => Ok(AskAnswer::Stop),
        AskResult::Answer(a) => {
            crate::chars::check_text(&a, "answer")?;
            Ok(AskAnswer::Value(a))
        }
    }
}

fn normalize_status(s: &str) -> String {
    let low = s.trim().to_lowercase();
    for st in why_first::STATUSES {
        if low == *st {
            return (*st).to_string();
        }
    }
    low
}

fn show_goal(pr: &mut dyn Prompter, page: &Page, x: &Pass) {
    pr.say("GOAL");
    let pk = x.pack.as_ref();
    if let Some(f01) = pk.and_then(|p| p.get("face01")).and_then(|v| v.as_str()) {
        for line in f01.lines().take(8) {
            pr.say(line);
        }
    } else if let Some(f) = page.faces.get("01") {
        for line in f.text.lines().take(8) {
            pr.say(line);
        }
    }
    let ov = x.fields.get("overview").and_then(|v| v.as_str()).unwrap_or("");
    if !ov.is_empty() {
        pr.say("THIS PACK");
        pr.say(ov);
    }
}

fn ensure_branch(root: &Path, _page: &Page, x: &Pass, reset: bool) -> Res<()> {
    let pk = x.pack.as_ref().ok_or("no pack")?;
    let branch = s(pk, "branch");
    let start = s(pk, "start");
    let r = cmd::repo(root, x);
    if reset || !git::branch_exists(&r, &branch) {
        let _ = git::git(&r, &["checkout", "-q", "-B", &branch, &start]);
    } else {
        git::git(&r, &["checkout", "-q", &branch])?;
    }
    Ok(())
}

fn build_return_text(
    page: &Page,
    x: &Pass,
    job_answers: &Map<String, Value>,
    pack_answers: &Map<String, Value>,
) -> Res<String> {
    let pk = x.pack.as_ref().ok_or("no pack")?;
    let hash = s(pk, "pack_hash");
    let ver5 = matches!(pk.get("templates").and_then(|v| v.as_str()), Some("5") | Some("6"));
    let ver4 = matches!(pk.get("templates").and_then(|v| v.as_str()), Some("4")) || ver5;
    let g = |k: &str| {
        pack_answers
            .get(k)
            .and_then(|v| v.as_str())
            .unwrap_or("none")
            .to_string()
    };
    let mut lines = vec![
        format!("# Return {}", pass_name(page, x.nn)),
        format!("pack: {hash}"),
        format!("done: {}", g("done")),
        format!(
            "changed: {}",
            if g("changed") == "none" {
                "ws will fill from git".to_string()
            } else {
                g("changed")
            }
        ),
        format!("noticed: {}", g("noticed")),
    ];
    let mut job_ids: Vec<_> = job_answers.keys().cloned().collect();
    job_ids.sort();
    for id in job_ids {
        let raw = job_answers[&id].as_str().unwrap_or("");
        if ver5 {
            lines.push(format!("{id}:"));
            for line in raw.lines() {
                if !line.is_empty() {
                    lines.push(format!("  {line}"));
                }
            }
        } else {
            lines.push(format!("{id}: {raw}"));
        }
    }
    if ver5 {
        lines.push(format!("pack-typo: {}", g("pack-typo")));
        lines.push(format!("pack review: {}", g("pack review")));
    }
    lines.push(format!("proof: {}", g("proof")));
    if ver4 {
        lines.push(format!("design review: {}", g("design review")));
    }
    lines.push(format!("not done: {}", g("not done")));
    lines.push(format!("unprompted: {}", g("unprompted")));
    lines.push(format!("overflow: {}", g("overflow")));
    Ok(lines.join("\n") + "\n")
}

fn return_commit_paths(
    repo: &Path,
    rfile: &str,
    scope: &[String],
    snap: &BTreeMap<String, String>,
    also: &[String],
) -> Res<(Vec<String>, Vec<String>)> {
    let session_changed = git::paths_changed_since_snapshot_in_scope(repo, snap, scope)?;
    let mut paths: HashSet<String> = HashSet::new();
    paths.insert(rfile.to_string());
    let mut warnings = Vec::new();
    for path in also {
        if crate::page::inside(path, scope) {
            paths.insert(path.clone());
        }
    }
    for path in session_changed {
        if path == rfile {
            continue;
        }
        if inside(&path, scope) {
            paths.insert(path);
        } else if !is_work_internal_path(&path, rfile) {
            warnings.push(format!(
                "{path} changed during this session but is outside may touch; it was not committed."
            ));
        }
    }
    let mut out: Vec<String> = paths.into_iter().collect();
    out.sort();
    Ok((out, warnings))
}

fn file_return(
    root: &Path,
    dir: &Path,
    page: &mut Page,
    pr: &mut dyn Prompter,
    name: &str,
    nn: u32,
    x: &Pass,
    ret_text: &str,
    tree_snapshot: &BTreeMap<String, String>,
    written_files: &[String],
    code_touched: &[String],
) -> Res<()> {
    let pk = x.pack.clone().unwrap();
    let branch = s(&pk, "branch");
    let rfile = s(&pk, "return_file");
    let start = s(&pk, "start");
    let scope = split_list(x.fields["may touch"].as_str().unwrap_or(""));
    let r = cmd::repo(root, x);
    git::git(&r, &["checkout", "-q", &branch])?;
    if let Some(parent) = r.join(&rfile).parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(r.join(&rfile), ret_text).map_err(|e| e.to_string())?;
    let mut also: Vec<String> = written_files.to_vec();
    for p in code_touched {
        if !also.iter().any(|q| q == p) {
            also.push(p.clone());
        }
    }
    let (commit_paths, warnings) = return_commit_paths(&r, &rfile, &scope, tree_snapshot, &also)?;
    for w in &warnings {
        pr.say(w);
    }
    let mut staged_for_commit: Vec<String> = Vec::new();
    for p in &commit_paths {
        let full = r.join(p);
        if full.exists() || git::path_is_tracked(&r, p) {
            git::git(&r, &["add", "--", p])?;
            staged_for_commit.push(p.clone());
        }
    }
    let changed = git::staged_since_start(&r, &start)?;
    let sum: String = changed
        .iter()
        .filter(|c| commit_paths.iter().any(|p| p == &c.path))
        .map(|c| c.tag())
        .collect::<Vec<_>>()
        .join(", ");
    let fixed = ret_text
        .lines()
        .map(|l| {
            if l.starts_with("changed:") {
                format!("changed: {sum}")
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let fixed = if ret_text.ends_with('\n') {
        format!("{fixed}\n")
    } else {
        fixed
    };
    fs::write(r.join(&rfile), &fixed).map_err(|e| e.to_string())?;
    git::git(&r, &["add", "--", &rfile])?;
    let mut paths = staged_for_commit;
    if !paths.iter().any(|p| p == &rfile) {
        paths.push(rfile.clone());
    }
    parse_return(&fixed, x, &s(&pk, "pack_hash")).map_err(|e| e.to_string())?;
    if let Err(why) = git::commit_paths(&r, name, "ws work return", &paths) {
        return Err(format!("return commit failed: {why}"));
    }
    let sha_commit = git::git(&r, &["rev-parse", "HEAD"])?;
    let a = crate::Args::parse(&[
        page.addr.clone(),
        nn.to_string(),
        "--branch".into(),
        branch,
        "--commit".into(),
        sha_commit,
        "--file".into(),
        rfile,
        "--as".into(),
        name.to_string(),
    ]);
    cmd::ret(page, root, &a, name)?;
    render::write_after_append(page)?;
    *page = Page::load(dir)?;
    Ok(())
}

fn release_session(page: &mut Page, name: &str) -> Res<()> {
    if page.hold.as_ref().map(|h| h.worker.as_str()) == Some(name) {
        let h = page.hold.clone().unwrap();
        page.add(
            name,
            "worker",
            "release",
            json!({"face": h.face, "lockout": h.seq}),
        )?;
        render::write_after_append(page)?;
    }
    Ok(())
}

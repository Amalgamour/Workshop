//! ws build: interactive Prime session to draft, pack, issue, and publish a pass.

use crate::cmd;
use crate::log::Res;
use crate::page::{s, Page};
use crate::prompt::{need_yes_no, AskResult, Prompter, StdinPrompt};
use crate::render;
use crate::Args;
use serde_json::json;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const STOP: &str = "stop";

#[derive(Clone, Debug)]
struct Overview {
    outcome: String,
    stop_if: String,
    may_touch: String,
    checks: String,
    done_when: String,
    repo: String,
    start: String,
}

#[derive(Clone, Debug)]
struct DraftItem {
    kind: String,
    title: String,
    reason: String,
    how: String,
    file: String,
    size: String,
    done_when: String,
    check: String,
}

pub fn run(root: &Path) -> Res<()> {
    let mut p = StdinPrompt;
    run_with(root, &mut p)
}

pub fn run_with(root: &Path, pr: &mut dyn Prompter) -> Res<()> {
    pr.say("Sign in.");
    let name = ask_line(pr, "Name? > ")?;
    crate::chars::check_text(&name, "name")?;
    let role = ask_line(pr, "Role? > ")?;
    crate::chars::check_text(&role, "role")?;
    let _role = role;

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
    let _lock = crate::Lock::take(&dir)?;
    let mut page = Page::load(&dir)?;
    let edited = render::edited(&page)?;
    if !edited.is_empty() {
        return Err(format!(
            "refused: {}. Run ws verify {addr} --fix first.",
            edited.report()
        ));
    }

    let prime_role = crate::page_set::must_may_prime_work(root, &page, &name, "build")?;

    let out = build_session(
        root,
        &dir,
        &mut page,
        pr,
        &name,
        prime_role,
    );
    if out.is_err() {
        if let Ok(mut p) = Page::load(&dir) {
            let _ = release_wf_build_session_hold(&mut p, &name, prime_role);
        }
    }
    out
}

fn build_session(
    root: &Path,
    dir: &Path,
    page: &mut Page,
    pr: &mut dyn Prompter,
    name: &str,
    prime_role: &str,
) -> Res<()> {
    ensure_faces(pr, root, dir, page, name, prime_role)?;

    list_packs(pr, page);

    let nn = next_pack_nn(page);
    pr.say(&format!("Next pack number: 05.{nn:02}."));
    refuse_open_pass_before_draft(page, nn)?;
    ensure_06_note_for_draft(pr, dir, page, name, prime_role)?;

    let (overview, items) = loop {
        let overview = ask_overview(pr, page)?;
        let items = ask_task_items(pr, root, page, &overview)?;
        show_pack_preview(pr, &overview, &items);
        if let Some(true) = need_yes_no(pr, "Seal it? (yes / no) > ")? {
            break (overview, items);
        }
        pr.say("Change the overview or items.");
    };

    let pack_path = write_pack_file(root, nn, &overview, &items)?;
    let addr = page.addr.clone();
    match seal_and_issue(
        root,
        dir,
        page,
        pr,
        name,
        prime_role,
        &addr,
        nn,
        &pack_path,
    ) {
        Ok(()) => {}
        Err(e) => {
            release_wf_build_session_hold(page, name, prime_role)?;
            return Err(e);
        }
    }

    pr.say(&format!(
        "Pack ready: 05.{nn:02} is issued and ready for a worker. Next: ws work on page {addr}."
    ));
    Ok(())
}

fn needs_06_note_since_close(page: &Page) -> bool {
    let since = page.last_closed().map(|x| x.last_seq).unwrap_or(0);
    !page
        .faces
        .get("06")
        .map(|x| x.seq > since)
        .unwrap_or(false)
}

fn ensure_06_note_for_draft(
    pr: &mut dyn Prompter,
    dir: &Path,
    page: &mut Page,
    who: &str,
    role: &str,
) -> Res<()> {
    if !needs_06_note_since_close(page) {
        return Ok(());
    }
    pr.say("Prime writes a 06 note, then ws draft.");
    let text = ask_line(pr, "06 note? > ")?;
    crate::chars::check_text_nl(&text, "06 note")?;
    if text.is_empty() {
        return Err("refused: 06 note cannot be empty".into());
    }
    prime_face_write(dir, page, who, role, "06", &text, None)?;
    *page = Page::load(dir)?;
    Ok(())
}

fn release_wf_build_session_hold(page: &mut Page, who: &str, role: &str) -> Res<()> {
    let Some(h) = page.hold.clone() else {
        return Ok(());
    };
    if h.worker != who || (h.reason != "ws build session" && h.reason != "wf build session") {
        return Ok(());
    }
    page.add(
        who,
        role,
        "release",
        json!({"face": h.face, "lockout": h.seq}),
    )?;
    render::write_after_append(page)?;
    *page = Page::load(&page.dir)?;
    Ok(())
}

fn ask_line(pr: &mut dyn Prompter, prompt: &str) -> Res<String> {
    match pr.ask(prompt) {
        AskResult::Eof => Err("end of input".into()),
        AskResult::Answer(a) => Ok(a.trim().to_string()),
    }
}

fn face_designed(page: &Page, face: &str) -> bool {
    page.faces
        .get(face)
        .is_some_and(|f| !f.text.trim().is_empty())
}

fn ensure_faces(
    pr: &mut dyn Prompter,
    _root: &Path,
    dir: &Path,
    page: &mut Page,
    who: &str,
    role: &str,
) -> Res<()> {
    if face_designed(page, "01") && face_designed(page, "04") {
        return Ok(());
    }
    pr.say("The page needs face 01 (agents card) and face 04 (dev space goals).");
    if !face_designed(page, "01") {
        pr.say("Face 01 — goal and done-when (template).");
        let goal = ask_line(pr, "Goal? > ")?;
        let done = ask_line(pr, "Done when? > ")?;
        let text = format!("Goal: {goal}\nDone when: {done}");
        prime_face_write(dir, page, who, role, "01", &text, None)?;
        *page = Page::load(dir)?;
    }
    if !face_designed(page, "04") {
        let goals = ask_line(pr, "Face 04 goals? > ")?;
        prime_face_write(dir, page, who, role, "04", &goals, Some("goals"))?;
        *page = Page::load(dir)?;
    }
    if !face_designed(page, "06") {
        prime_face_write(dir, page, who, role, "06", "ws build session.", None)?;
        *page = Page::load(dir)?;
    }
    Ok(())
}

fn lockout_face(face: &str) -> &str {
    match crate::page::lock_face(face) {
        Some(Some(f)) => f,
        Some(None) => face,
        None => face,
    }
}

/// Face 06 is appended under a face-01 lockout (same as manual `face-write` practice).
fn lockout_face_for_write(face: &str) -> &str {
    if face == "06" {
        "01"
    } else {
        lockout_face(face)
    }
}

fn prime_face_write(
    dir: &Path,
    page: &mut Page,
    who: &str,
    role: &str,
    face: &str,
    text: &str,
    section: Option<&str>,
) -> Res<()> {
    let hold = lockout_face_for_write(face);
    held_start(page, who, role, hold)?;
    let mut d = json!({"face": face, "mode": if face == "06" { "append" } else { "replace" }, "text": text});
    if let Some(sec) = section {
        d["section"] = json!(sec);
        d["mode"] = json!("append");
    }
    page.add(who, role, "face", d)?;
    render::write_after_append(page)?;
    held_end(page, who, role)?;
    *page = Page::load(dir)?;
    Ok(())
}

fn refuse_open_pass_before_draft(page: &Page, n: u32) -> Res<()> {
    for x in page
        .passes
        .values()
        .filter(|x| x.nn != n && x.tail != "closed" && x.tail != "withdrawn")
    {
        let redo = if x.tail == "draft" {
            format!(
                ", or redraft it: ws draft {} --pass {}",
                page.addr, x.nn
            )
        } else {
            String::new()
        };
        return Err(format!(
            "refused: 05.{:02} is at '{}' and not closed. Draft the next pass after it closes. Next for 05.{:02}: {}{redo}",
            x.nn,
            x.tail,
            x.nn,
            crate::status::pass_next(page, x)
        ));
    }
    Ok(())
}

fn list_packs(pr: &mut dyn Prompter, page: &Page) {
    if page.passes.is_empty() {
        pr.say("No packs on this page yet.");
        return;
    }
    pr.say("Existing packs:");
    for nn in page.passes.keys() {
        let x = &page.passes[nn];
        pr.say(&format!("  05.{nn:02} — tail {}", crate::status::display_tail(x)));
    }
}

fn next_pack_nn(page: &Page) -> u32 {
    page.passes.keys().max().unwrap_or(&0) + 1
}

fn ask_overview(pr: &mut dyn Prompter, page: &Page) -> Res<Overview> {
    pr.say("Pack overview.");
    let default_repo = page.grant.first().map(|_| "game".to_string());
    Ok(Overview {
        outcome: ask_line(pr, "Outcome (do)? > ")?,
        stop_if: ask_line(pr, "Stop if? > ")?,
        may_touch: pick_grant_dirs(pr, &page.grant, "May touch? (comma-separated paths, or pick by number) > ")?,
        checks: ask_line(pr, "Checks? > ")?,
        done_when: ask_line(pr, "Done when? > ")?,
        repo: {
            let r = ask_line(pr, "Repo folder (game)? > ")?;
            if r.is_empty() {
                default_repo.unwrap_or_else(|| "game".into())
            } else {
                r
            }
        },
        start: {
            let s = ask_line(pr, "Start branch or commit (main)? > ")?;
            if s.is_empty() { "main".into() } else { s }
        },
    })
}

fn pick_grant_dirs(pr: &mut dyn Prompter, allowed: &[String], prompt: &str) -> Res<String> {
    pick_numbered(pr, allowed, "Allowed from the grant:", prompt, None)
}

fn pick_numbered(
    pr: &mut dyn Prompter,
    allowed: &[String],
    list_title: &str,
    prompt: &str,
    empty_default: Option<&str>,
) -> Res<String> {
    if allowed.is_empty() {
        return ask_line(pr, prompt);
    }
    pr.say(list_title);
    for (i, p) in allowed.iter().enumerate() {
        pr.say(&format!("  {}. {}", i + 1, p));
    }
    loop {
        let a = ask_line(pr, prompt)?;
        if a.is_empty() {
            return Ok(
                empty_default
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| allowed.join(",")),
            );
        }
        if a.chars()
            .all(|c| c.is_ascii_digit() || c == ',' || c.is_whitespace())
        {
            let mut out = Vec::new();
            let mut bad = false;
            for part in a.split(|c: char| c == ',' || c.is_whitespace()) {
                let part = part.trim();
                if part.is_empty() {
                    continue;
                }
                let Ok(n) = part.parse::<usize>() else {
                    bad = true;
                    break;
                };
                if n == 0 || n > allowed.len() {
                    bad = true;
                    break;
                }
                out.push(allowed[n - 1].clone());
            }
            if bad {
                pr.say("Pick a number from the list.");
                continue;
            }
            if !out.is_empty() {
                return Ok(out.join(","));
            }
            continue;
        }
        return Ok(a);
    }
}

fn repo_rel_path(repo_root: &Path, path: &Path) -> Option<String> {
    path.strip_prefix(repo_root)
        .ok()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
}

fn walk_repo_files(repo_root: &Path, dir: &Path, out: &mut BTreeSet<String>) -> Res<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.file_name().is_some_and(|n| n == ".git") {
            continue;
        }
        if path.is_dir() {
            walk_repo_files(repo_root, &path, out)?;
        } else if let Some(rel) = repo_rel_path(repo_root, &path) {
            out.insert(rel);
        }
    }
    Ok(())
}

fn files_under_grant(repo_root: &Path, prefixes: &[String]) -> Res<Vec<String>> {
    let mut set = BTreeSet::new();
    for raw in prefixes {
        let p = raw.trim().trim_end_matches('/');
        if p.is_empty() {
            continue;
        }
        let base = repo_root.join(p);
        if base.is_file() {
            if let Some(rel) = repo_rel_path(repo_root, &base) {
                set.insert(rel);
            }
        } else if base.is_dir() {
            walk_repo_files(repo_root, &base, &mut set)?;
        }
    }
    Ok(set.into_iter().collect())
}

fn pick_file_path(
    pr: &mut dyn Prompter,
    root: &Path,
    repo_name: &str,
    prefixes: &[String],
    prompt: &str,
) -> Res<String> {
    let repo_root = root.join(repo_name);
    let files = files_under_grant(&repo_root, prefixes)?;
    pick_numbered(
        pr,
        &files,
        "Files under may touch (or type a new path):",
        prompt,
        None,
    )
}

fn ask_task_items(
    pr: &mut dyn Prompter,
    root: &Path,
    page: &Page,
    overview: &Overview,
) -> Res<Vec<DraftItem>> {
    let allowed = crate::page::split_list(&overview.may_touch);
    let mut items = Vec::new();
    loop {
        pr.say("Task item.");
        let kind = loop {
            let k = ask_line(pr, "Kind?  build / write / prove / judge > ")?;
            let low = k.to_lowercase();
            if matches!(low.as_str(), "build" | "write" | "prove" | "judge") {
                break low;
            }
            pr.say("Pick one of: build, write, prove, judge.");
        };
        let title = ask_line(pr, "Title? > ")?;
        let reason = ask_line(pr, "Reason? > ")?;
        let how = ask_line(pr, "How? > ")?;
        let file = if matches!(kind.as_str(), "build" | "write") {
            pick_file_path(pr, root, &overview.repo, &allowed, "File? (path or number) > ")?
        } else {
            ask_line(pr, "File? (none) > ")?
        };
        let size = ask_line(pr, "Size? > ")?;
        let done_when = ask_line(pr, "Done when? > ")?;
        let check = ask_line(pr, "Check? > ")?;
        items.push(DraftItem {
            kind,
            title,
            reason,
            how,
            file,
            size,
            done_when,
            check,
        });
        if let Some(false) = need_yes_no(pr, "Another item? (yes / no) > ")? {
            break;
        }
    }
    items.push(note_item(&page.title));
    Ok(items)
}

fn note_item(page_title: &str) -> DraftItem {
    DraftItem {
        kind: "note".into(),
        title: "Closing note".into(),
        reason: format!("Close pass on {page_title}"),
        how: "Answer the note questions when you finish the other jobs".into(),
        file: "none".into(),
        size: String::new(),
        done_when: "done".into(),
        check: "none".into(),
    }
}

fn show_pack_preview(pr: &mut dyn Prompter, overview: &Overview, items: &[DraftItem]) {
    pr.say("Here is the pack draft.");
    pr.say(&format!("  outcome: {}", overview.outcome));
    pr.say(&format!("  stop if: {}", overview.stop_if));
    pr.say(&format!("  may touch: {}", overview.may_touch));
    pr.say(&format!("  checks: {}", overview.checks));
    pr.say(&format!("  done-when: {}", overview.done_when));
    for (i, item) in items.iter().enumerate() {
        let id = format!("w{:02}", i + 1);
        pr.say(&format!("  {id}: {}", item.pack_line()));
    }
}

fn write_pack_file(root: &Path, nn: u32, overview: &Overview, items: &[DraftItem]) -> Res<PathBuf> {
    let path = root.join(format!(".workshop/build-draft-05.{nn:02}.txt"));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut text = format!(
        "repo: {}\nstart: {}\noutcome: {}\nmay touch: {}\nchecks: {}\nstop if: {}\ndone-when: {}\n",
        overview.repo,
        overview.start,
        overview.outcome,
        overview.may_touch,
        overview.checks,
        overview.stop_if,
        overview.done_when,
    );
    if nn > 1 {
        text.push_str(&format!("predecessor: 05.{:02}\n", nn - 1));
    }
    for (i, item) in items.iter().enumerate() {
        let id = format!("w{:02}", i + 1);
        text.push_str(&format!("{id}: {}\n", item.pack_line()));
    }
    fs::write(&path, &text).map_err(|e| e.to_string())?;
    Ok(path)
}

impl DraftItem {
    fn pack_line(&self) -> String {
        format!(
            "kind: {} | title: {} | reason: {} | how: {} | file: {} | size: {} | done when: {} | check: {}",
            self.kind, self.title, self.reason, self.how, self.file, self.size, self.done_when, self.check
        )
    }
}

fn with_held<F>(page: &mut Page, who: &str, role: &str, face: &str, f: F) -> Res<()>
where
    F: FnOnce(&mut Page) -> Res<()>,
{
    held_start(page, who, role, face)?;
    match f(page) {
        Ok(()) => held_end(page, who, role),
        Err(e) => {
            let _ = held_end(page, who, role);
            Err(e)
        }
    }
}

fn seal_and_issue(
    root: &Path,
    dir: &Path,
    page: &mut Page,
    pr: &mut dyn Prompter,
    who: &str,
    role: &str,
    addr: &str,
    nn: u32,
    pack_path: &Path,
) -> Res<()> {
    let pack_str = pack_path.to_str().ok_or("pack path not UTF-8")?;
    let addr_d = addr.to_string();
    let pack_arg = pack_str.to_string();
    with_held(page, who, role, "04", |page| {
        let a = Args::parse(&[addr_d.clone(), "--file".into(), pack_arg.clone()]);
        cmd::draft(page, &a, root, who)
    })?;
    *page = Page::load(dir)?;

    with_held(page, who, role, "05", |page| {
        let a = Args::parse(&[addr.to_string(), nn.to_string()]);
        cmd::pack(page, root, &a, who)
    })?;
    *page = Page::load(dir)?;

    let x = page.pass(nn)?.clone();
    let hash = x.pack.as_ref().map(|p| s(p, "pack_hash")).unwrap_or_default();
    let short = if hash.len() >= 8 { &hash[..8] } else { &hash };

    with_held(page, who, role, "05", |page| {
        let a = Args::parse(&[addr.to_string(), nn.to_string()]);
        cmd::issue(page, root, &a, who)
    })?;
    *page = Page::load(dir)?;

    pr.say(&format!("Sealed. Pack hash {short}…  Issued."));

    if let Ok(head) = crate::git::git(root, &["rev-parse", "--abbrev-ref", "HEAD"]) {
        if head == "packs" {
            let a = Args::parse(&[addr.to_string(), nn.to_string()]);
            if cmd::publish_pack(page, root, addr, &a, who).is_ok() {
                pr.say("Published.");
                return Ok(());
            }
        }
    }
    pr.say("Publish skipped (check out the packs branch and run ws publish-pack if needed).");
    Ok(())
}

fn held_start(page: &mut Page, who: &str, role: &str, face: &str) -> Res<()> {
    if page.hold.is_none() {
        page.add(
            who,
            role,
            "lockout",
            json!({"face": face, "reason": "ws build session", "wrap": true}),
        )?;
        render::write_after_append(page)?;
        *page = Page::load(&page.dir)?;
    }
    page.lock_block(who, Some(face))?;
    Ok(())
}

fn held_end(page: &mut Page, who: &str, role: &str) -> Res<()> {
    let h = page.hold.clone().ok_or("refused: no lockout holds")?;
    page.add(
        who,
        role,
        "release",
        json!({"face": h.face, "lockout": h.seq}),
    )?;
    render::write_after_append(page)?;
    *page = Page::load(&page.dir)?;
    Ok(())
}
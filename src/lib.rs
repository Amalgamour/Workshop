//! workstation: Workshop guided TUI (D168 / t885u / t918u). One page per piece of work.
//! The log (pages/<page>/log.jsonl) is the only truth; every other page file is a view
//! printed from it. People and models never edit page files; they run workstation.
//! Default entry is the plain-text session (t939u / t944u); `walk` keeps the grammar walk.

mod addr;
mod board;
mod chars;
mod cmd;
mod git;
pub mod grammar;
pub mod log;
pub mod pack_delegate;
pub mod page;
pub mod page_set;
pub mod prompt;
pub mod render;
pub mod session;
mod project;
mod show;
mod status;
pub mod build;
pub mod work;
mod work_item;
pub mod gate;

use page::Page;

/// Map a page-engine / shared error string to a stable process exit code (Pass 3).
/// See `jobs/2026-12-16-worldcraft-mvp/EXIT-CODES.md`. Gate commands use [`gate::ExitCode`] directly.
pub fn exit_code_for(err: &str) -> i32 {
    let low = err.to_ascii_lowercase();
    // Corrupt / unreadable page log stays Error (1), even if the reason mentions "already".
    if low.contains("log entry") && low.contains("out of order") {
        return gate::ExitCode::Error.as_i32();
    }
    // Pass 11: other-worker claim is refused 3 ("first claim wins"), even though the
    // message also says "already claimed". Same-worker / already-issued stay 6.
    if (low.starts_with("refused:") || low.starts_with("refused, nothing written:"))
        && low.contains("first claim wins")
    {
        return gate::ExitCode::Refused.as_i32();
    }
    // Idempotent retries only — do not match "already halted" style log reasons.
    if low.contains("already claimed")
        || low.contains("already issued")
        || low.contains("already passed")
        || low.contains("(already done)")
        || low.contains("already registered")
        || low.contains("already exists")
        || low.contains("already answered")
        || low.contains("already in state")
        || low.contains("already locked")
        || low.contains("already released")
        || low.contains("already open for")
    {
        return gate::ExitCode::AlreadyDone.as_i32();
    }
    if low.starts_with("refused:") || low.starts_with("refused, nothing written:") {
        return gate::ExitCode::Refused.as_i32();
    }
    if low.contains("another command is using this project") {
        return gate::ExitCode::Busy.as_i32();
    }
    if low.contains("not found")
        || low.contains("no page ")
        || low.contains("which was never drafted")
        || low.contains("is not in commit")
    {
        return gate::ExitCode::NotFound.as_i32();
    }
    if low.contains("missing --")
        || low.starts_with("give ")
        || low.contains("bad --")
        || low.contains("cannot contain")
        || low.contains("needs --")
    {
        return gate::ExitCode::Invalid.as_i32();
    }
    gate::ExitCode::Error.as_i32()
}
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const HELP: &str = "workstation - Workshop guided TUI (D168 / t918u). Plain-text session is the default (t939u).
  (no args) | session         guided TUI session (board = page/pass/wNN; t944u)
  session --screen            same session; reprint board after each command
  walk | work                 guided tg-0.1 grammar walk (D167; also available inside session)
  report-override --page P --pass N --item wNN --decision D --note T --as NAME
                              append report-override on face 05 pass log (§2c)
  work-legacy                 old page claim/return session (kept for comparison)
Every page-write command needs --as <name> (or set WF_AS).
  init --project-name NAME --person P [--prime L] [--title T] [--grant PATH] [--workshop] [--as P]
                              bootstrap a book in the current folder (plain page ids p000001…; --workshop uses DD.SS.BB.PPPP)
  init-page <page> --title T --person P --prime L --grant \"src/,tests/x.rs\" --grant-ref t300u [--system --system-ref tNNNu]
  set-prime <page> <name> --ref tNNNu         person or current prime
  set-pack-delegate <page> <name> --ref tNNNu [--revoke]   person or prime; a pack-delegate may pack, and may not close or sign off
  grant <page> --paths \"a,b\" --ref t301u [--answers <entry>]   person
  face-write <page> <01|02|04|06|08> --text T | --file F [--section goals|decisions|responses]
  draft <page> --file pack.txt [--pass NN] [--overlap-ok NN --why T]  prime; pins 04, 06, last closed 05
  pack <page> <NN> [--overlap-ok NN --why T]    prime or a pack-delegate; the delegate may not close or sign off; checks, then prints the prompt box
  issue <page> <NN>                             prime; log-only hand-off before claim (does not publish)
  claim <page> <NN>                             builder; first claim wins (after issue)
  withdraw <page> <NN> --why T                  prime; a packed pass with no claim; tail becomes withdrawn
  unclaim <page> <NN> --why T                  prime; clears a stuck open claim so another builder may claim
  return <page> <NN> --branch B --commit SHA --file PATH   the claim holder's ping
  check <page> <NN> [--note T] [--fail T] [--dry-run]   checker (never the builder); --dry-run writes nothing
  signoff <page> <NN> --outcome passed|failed|blocked|needs-authority [--cards w01=accepted,..] [--note T]
  close <page> <NN>                             prime; writes the close record
  elevate <page> <NN> --to prime|person --item T
  answer <page> <entry> --text T
  halt <page> --note \"why (ref)\"               prime or person; refused while a pass is open
  resume <page> --note \"why (ref)\"             prime or person; draft, pack and claim go on
  lockout <page> <01|04|05> --reason T          one worker; first lockout wins
  try-out <page>                                read only: does the lockout hold
  release <page> [--override --reason T]        holder releases; Prime or person may override
  status <page>                                 now strip, board, feed (read only)
  observe <page> [--stall-hours 24] [--record T]   observer signals; --record files a finding
  verify <page> [--fix]                         check the log chain and every view file
  pack ... --branch returns                     use the one shared returns branch (t401u)
  publish-pack <page> [<NN>]                    prime: commit pages/<page> by path, push to packs (never forced); a pack-delegate may not
  builder-prompt <page> <NN>                    read-only print of the sealed prompt (no log entry)
  return ... --push                             builder: merge the commit into the branch, record, push it
  intake [--repo work] [--branch returns]       prime: fetch returns, take each page's new log entries
  board [<page>] [--all] [--card NN] [--stall-hours 24]   read-only work-order board from the log;
                                                no page: one line per page (book board)
  walk | work                                   guided grammar walk
  work-legacy                                   old worker session: claim, jobs, return
  build                                         Prime session: design check, pack, seal, issue
  show <page> <NN> [--full]                       read-only pass summary (or full return with --full)
Root folder: current folder, or WF_ROOT / WORKSTATION_ROOT.
Session commands (inside workstation>): help, show pack|links|job|board, answers, levels,
  walk, claim wNN, stop, check/signoff/close (actor always shown; framing).
Worldcraft Stage 0.5 gate (JSON with --json; stable exit codes 0/1/2/3/4/5/6):
  workers register|list|status|set-state|message|ensure-layout|launch|dispatch|stop|pause|resume|revoke|capabilities --id ID [--pack ID] [--why T] [--state S] [--text T] [--capabilities C] --model M --provider P --as NAME
  (Codex §4: register creates workers/<id>/{START.md,assignment,build,tests,evidence,return})
  packs create|issue|pull|question|answer|escalate|pause|resume|reject|accept|integrate|supersede|inspect|validate|versions|history --id ID [--qid Q] [--why T] [--successor ID] [--predecessor ID] [--note T] ... --as NAME
  returns submit|list|inspect --id ID --disposition Did|Blocked|Need [--file PATH] --as NAME
  checks assign|submit|inspect|list --id ID --outcome pass|fail --as NAME
  knowledge create|link|list|inspect --id ID --question Q --hypothesis H --experiment E --finding F [--pack ID] [--core-designs A,B] [--core-design D] --as NAME
  projects status|cost|pause|resume|set-objective|set-limits --why T --text T [--max-workers N] [--max-failed-attempts N] [--max-auto-retries N] [--max-events N] [--require-approval OPS] --as DIRECTOR
  packs set-priority --id ID --priority P --as DIRECTOR
  decisions list|resolve --id D --text T --as DIRECTOR
  approvals list|request|grant|deny --op OP --target T --why T --id APR --as NAME
  blockers list | projects status | events list [--since N] | handoff export | gate verify|rebuild
  Exit codes 0–6: see jobs/.../EXIT-CODES.md (already_done=6, refused=3, check_fail=5).
  (Director level 0 pauses the project; new assigns/claims/passes refuse=3 until resume --why.
   Gate SoT is .ws/gate/events.jsonl; packs/workers/knowledge/project/meta are rebuildable views.)";

pub struct Args {
    pub pos: Vec<String>,
    flags: BTreeMap<String, String>,
}

impl Args {
    fn parse(raw: &[String]) -> Args {
        let (mut pos, mut flags, mut i) = (vec![], BTreeMap::new(), 0);
        while i < raw.len() {
            if let Some(k) = raw[i].strip_prefix("--") {
                let v = raw.get(i + 1).filter(|v| !v.starts_with("--")).cloned();
                i += if v.is_some() { 2 } else { 1 };
                flags.insert(k.to_string(), v.unwrap_or_default());
            } else {
                pos.push(raw[i].clone());
                i += 1;
            }
        }
        Args { pos, flags }
    }
    pub fn flag(&self, k: &str) -> Option<&str> {
        self.flags.get(k).map(|s| s.as_str())
    }
    /// Every flag name given, without the leading `--`.
    pub fn flag_names(&self) -> impl Iterator<Item = &str> {
        self.flags.keys().map(|k| k.as_str())
    }
    pub fn req(&self, k: &str) -> log::Res<&str> {
        self.flag(k).filter(|v| !v.is_empty()).ok_or(format!("missing --{k}"))
    }

    pub(crate) fn from_parts(pos: Vec<String>, flags: BTreeMap<String, String>) -> Args {
        Args { pos, flags }
    }
}

/// One writer at a time per page. A lock file; `take` retries for up to 5 seconds.
#[derive(Debug)]
pub(crate) struct Lock(PathBuf);
impl Lock {
    pub(crate) fn take(dir: &Path) -> log::Res<Lock> {
        Lock::acquire(dir, Duration::from_secs(5))
    }

    fn acquire(dir: &Path, wait: Duration) -> log::Res<Lock> {
        let p = dir.join(".wf-lock");
        let start = Instant::now();
        loop {
            match fs::OpenOptions::new().write(true).create_new(true).open(&p) {
                Ok(_) => return Ok(Lock(p)),
                Err(_) if start.elapsed() < wait => std::thread::sleep(Duration::from_millis(20)),
                Err(_) => {
                    return Err(format!(
                        "another workstation command is writing this page ({} exists). If none is running, remove that file.",
                        p.display()
                    ))
                }
            }
        }
    }
}
impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Commands that append to the log or reprint views. The rest only read.
fn writes(c: &str, a: &Args) -> bool {
    match c {
        // publish-pack runs git only; a lock file would be staged with pages/<page>.
        "status" | "board" | "help" | "--help" | "publish-pack" | "try-out" | "builder-prompt" | "show" => false,
        "verify" => a.flag("fix").is_some(),
        "observe" => a.flag("record").is_some(),
        "check" => false, // commands run unlocked; check takes the lock itself before it appends
        _ => true,
    }
}

/// Integration tests that build a log by hand reprint views the way a write command would.
pub fn reprint_views(p: &Page) -> log::Res<()> {
    render::write(p)
}

pub fn run(raw: &[String]) -> log::Res<()> {
    // No args → plain-text guided TUI session (t918u / t939u). Walk stays explicit.
    let c = raw.first().map(|s| s.as_str()).unwrap_or("session");
    let a = Args::parse(&raw[1.min(raw.len())..]);
    let root = std::env::var("WORKSTATION_ROOT")
        .or_else(|_| std::env::var("WF_ROOT"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    let who = a
        .flag("as")
        .map(String::from)
        .or_else(|| std::env::var("WORKSTATION_AS").ok())
        .or_else(|| std::env::var("WF_AS").ok())
        .unwrap_or_default();
    if c == "help" || c == "--help" {
        println!("{HELP}");
        return Ok(());
    }
    if c == "re-pack" || c == "repack" {
        return Err("refused: there is no workstation re-pack command; use pack-typo notes on the return (D157)".into());
    }
    if c == "builder-prompt" {
        let addr = a.pos.first().ok_or("give the page address")?;
        page::check_addr(addr)?;
        let dir = root.join("pages").join(addr);
        if !dir.join("log.jsonl").exists() {
            return Err(format!("no page {addr} under {}", dir.display()));
        }
        let p = Page::load(&dir)?;
        return cmd::builder_prompt(&p, &a);
    }
    // Guided TUI session (default). Framing only (t813u).
    if c == "session" || c == "tui" {
        let screen = a.flag("screen").is_some()
            || raw.iter().any(|s| s == "--screen");
        return session::run(&root, session::SessionOpts { screen });
    }
    // Grammar walk (D167). Also reachable from inside the session via `walk`.
    if c == "walk" || c == "work" {
        return grammar::run(&root);
    }
    if c == "report-override" {
        need_who(&who)?;
        let page = a.req("page")?;
        let pass: u32 = a
            .req("pass")?
            .parse()
            .map_err(|_| "pass must be a number (e.g. 1 for 05.01)".to_string())?;
        let item = a.req("item")?;
        let decision = a.req("decision")?;
        let note = a.req("note")?;
        return grammar::report_override(&root, page, pass, item, decision, note, &who);
    }
    if c == "work-legacy" {
        return work::run(&root);
    }
    if c == "build" {
        return build::run(&root);
    }
    if c == "show" {
        let full = a.flag("full").is_some();
        return show::run(&root, &a.pos, full);
    }
    if c == "board" {
        // Read only: no lock, no view reprint, no log entry, no git (WF-BOARD.md).
        debug_assert!(!writes(c, &a));
        return board::run(&root, &a);
    }
    if c == "init" {
        need_who(&who)?;
        return project::init(&root, &a, &who);
    }
    // Worldcraft Stage 0.5 gate — intercept before page-address commands.
    if gate::is_gate_command(c) {
        return match gate::run(&root, c, &a, &who) {
            Ok(()) => Ok(()),
            Err((code, _msg)) => {
                // JSON/error already printed; exit with stable code.
                std::process::exit(code.as_i32());
            }
        };
    }
    if c == "init-page" {
        need_who(&who)?;
        let (dir, _l) = cmd::init_page(&root, &a, &who)?;
        render::write_after_append(&Page::load(&dir)?)?;
        println!("page {} started. Next: Prime writes 01 and 04 goals.", a.pos[0]);
        return Ok(());
    }
    if c == "init-blank" {
        need_who(&who)?;
        return cmd::init_blank(&root, &a, &who);
    }
    if c == "intake" {
        return cmd::intake(&root, &a);
    }
    let addr = a.pos.first().ok_or("give the page address")?;
    page::check_addr(addr)?;
    let dir = root.join("pages").join(addr);
    if !dir.join("log.jsonl").exists() {
        return Err(format!("no page {addr} under {}", dir.display()));
    }
    let _l = if writes(c, &a) { Some(Lock::take(&dir)?) } else { None };
    let mut p = Page::load(&dir)?;
    let edited = render::edited(&p)?;
    match c {
        "status" => return Ok(print!("{}", status::status(&p))),
        "try-out" => {
            need_who(&who)?;
            return cmd::try_out(&p, &who);
        }
        "verify" => {
            for w in render::stray_agents(&p) {
                println!("{w}");
            }
            if edited.is_empty() {
                println!("ok: log chain holds ({} entries, head {}); every view matches the log", p.events.len(), log::short(&p.head));
                for n in render::hash_notes(&p) {
                    println!("  {n}");
                }
            } else if a.flag("fix").is_some() {
                render::write_except(&p, &edited.unreadable)?;
                let mut reprinted = edited.missing.clone();
                reprinted.extend(edited.changed.iter().cloned());
                if !reprinted.is_empty() {
                    println!("reprinted from the log: {}", reprinted.join(", "));
                }
                if !edited.unreadable.is_empty() {
                    return Err(format!(
                        "unreadable view files: {}. Make them readable, then run ws verify {addr} --fix if they still differ.",
                        edited.unreadable.join(", ")
                    ));
                }
            } else {
                return Err(format!("{}. The log is the truth; run ws verify {addr} --fix to reprint missing and changed views.", edited.report()));
            }
            return Ok(());
        }
        _ => {}
    }
    if c == "observe" && a.flag("record").is_none() {
        // Read only: runs even on a locked or unclean page, and says so (Tester, CHECK-4e64e47).
        let mut found = status::observe(&p, a.flag("stall-hours").and_then(|h| h.parse().ok()).unwrap_or(24));
        found.extend(render::rule_locks(&p));
        if !edited.is_empty() {
            found.push(format!("page not clean: {}", edited.report()));
        }
        println!("observer view of {addr} (prime: {})", chars::escape_line(&p.prime));
        found.iter().for_each(|f| println!("  - {f}"));
        if found.is_empty() {
            println!("  findings: none");
        }
        return Ok(());
    }
    if !edited.is_empty() {
        return Err(format!(
            "refused: {}. Nobody writes page files directly. Run ws verify {addr} --fix to reprint missing and changed views from the log.",
            edited.report()
        ));
    }
    if c == "publish-pack" {
        need_who(&who)?;
        pack_delegate::refuse_if_delegate(&p, &who, c)?;
        return cmd::publish_pack(&p, &root, addr, &a, &who);
    }
    if c == "check" {
        need_who(&who)?;
        return cmd::check(&mut p, &root, &a, &who);
    }
    if c == "observe" {
        let found = status::observe(&p, a.flag("stall-hours").and_then(|h| h.parse().ok()).unwrap_or(24));
        println!("observer view of {addr} (prime: {})", chars::escape_line(&p.prime));
        found.iter().for_each(|f| println!("  - {f}"));
        if found.is_empty() {
            println!("  findings: none");
        }
        let Some(text) = a.flag("record") else { return Ok(()) };
        need_who(&who)?;
        cmd::no_ctrl(text, "record")?;
        if who == p.prime {
            return Err("refused: the observer watches Prime, so Prime cannot file observer findings".into());
        }
        p.add(&who, "observer", "finding", serde_json::json!({"text": text, "evidence": found}))?;
        return render::write_after_append(&p);
    }
    need_who(&who)?;
    if matches!(c, "signoff" | "close" | "set-prime" | "withdraw" | "grant" | "override-decline") {
        pack_delegate::refuse_if_delegate(&p, &who, c)?;
    }
    match c {
        "set-prime" => cmd::set_prime(&mut p, &a, &who),
        "set-pack-delegate" => pack_delegate::set_pack_delegate(&mut p, &a, &who),
        "grant" => cmd::grant(&mut p, &a, &who),
        "face-write" => cmd::face_write(&mut p, &a, &who),
        "assign-set" => crate::page_set::assign_set(&mut p, &a, &who),
        "draft" => cmd::draft(&mut p, &a, &root, &who),
        "pack" => cmd::pack(&mut p, &root, &a, &who),
        "issue" => cmd::issue(&mut p, &root, &a, &who),
        "claim" => cmd::claim(&mut p, &root, &a, &who),
        "withdraw" => cmd::withdraw(&mut p, &a, &who),
        "unclaim" => cmd::unclaim(&mut p, &a, &who),
        "override-decline" => cmd::override_decline(&mut p, &a, &who),
        "lockout" => cmd::lockout(&mut p, &a, &who),
        "release" => cmd::release(&mut p, &a, &who),
        "return" => cmd::ret(&mut p, &root, &a, &who),
        "signoff" => cmd::signoff(&mut p, &a, &who),
        "close" => cmd::close(&mut p, &a, &who),
        "elevate" => cmd::elevate(&mut p, &a, &who),
        "answer" => cmd::answer(&mut p, &a, &who),
        "halt" => cmd::halt(&mut p, &a, &who),
        "resume" => cmd::resume(&mut p, &a, &who),
        _ => Err(format!("unknown command '{c}'. Run ws help")),
    }
    .and(Ok(()))
    .map_err(|e| {
        let _ = render::write(&p);
        e
    })?;
    render::write_after_append(&p)
}

fn need_who(who: &str) -> log::Res<()> {
    if who.is_empty() {
        Err("say who you are: --as <name> (or set WF_AS)".into())
    } else {
        crate::chars::check_text(who, "as")
    }
}

#[cfg(test)]
mod lock_tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("wf-lock-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn board_is_read_only() {
        let a = Args::parse(&["1.2.3.4".into(), "--all".into()]);
        assert!(!writes("board", &a) && !writes("status", &a));
        assert!(!writes("try-out", &a));
        assert!(writes("claim", &a));
        assert!(writes("withdraw", &a));
        assert!(writes("lockout", &a) && writes("release", &a));
    }

    #[test]
    fn acquire_succeeds_when_free() {
        let d = tmp("free");
        let l = Lock::acquire(&d, Duration::from_secs(1)).unwrap();
        assert!(d.join(".wf-lock").exists());
        drop(l);
        assert!(!d.join(".wf-lock").exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn acquire_waits_then_succeeds() {
        let d = tmp("wait");
        fs::write(d.join(".wf-lock"), "").unwrap();
        let dir = d.clone();
        let h = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(40));
            fs::remove_file(dir.join(".wf-lock")).unwrap();
        });
        let start = Instant::now();
        let l = Lock::acquire(&d, Duration::from_millis(400)).unwrap();
        assert!(start.elapsed() >= Duration::from_millis(40));
        drop(l);
        h.join().unwrap();
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn acquire_refuses_after_the_wait() {
        let d = tmp("busy");
        fs::write(d.join(".wf-lock"), "").unwrap();
        let start = Instant::now();
        let err = Lock::acquire(&d, Duration::from_millis(60)).unwrap_err();
        assert!(start.elapsed() >= Duration::from_millis(60));
        assert!(err.contains("another workstation command is writing"));
        let _ = fs::remove_dir_all(&d);
    }
}

#[cfg(test)]
mod pack_delegate_help_tests {
    use super::*;

    #[test]
    fn help_says_a_pack_delegate_may_pack_and_may_not_close() {
        assert!(HELP.contains("set-pack-delegate <page> <name> --ref tNNNu [--revoke]"));
        assert!(HELP.contains("a pack-delegate may pack, and may not close or sign off"));
        assert!(HELP.contains("prime or a pack-delegate; the delegate may not close or sign off"));
        assert!(HELP.contains("pack <page> <NN> [--overlap-ok NN --why T]"));
        let a = Args::parse(&[]);
        assert!(writes("set-pack-delegate", &a));
    }
}

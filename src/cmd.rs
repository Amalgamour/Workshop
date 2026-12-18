//! The commands that write. Each one checks the role, then appends to the log.

use crate::chars::{self, check_text, check_text_nl};
use crate::git;
use crate::log::{sha, short, Res};
use crate::page::{check_addr, face01_drift, inside, lock_face, paths_overlap, s, split_list, Page, Pass};
use crate::render::{self, fill, jobs, pass_name, AXIOMS, DESIGN, T_CLOSE, T_PACK};
use crate::Args;
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "why_first.rs"]
pub(crate) mod why_first;

const CARD_WORDS: [&str; 4] = ["accepted", "carried", "discarded", "candidate"];
pub(crate) const OUTCOMES: [&str; 4] = ["passed", "failed", "blocked", "needs-authority"];
const RETURN_KEYS: [&str; 7] = ["done", "changed", "noticed", "proof", "not done", "unprompted", "overflow"];
const REQUIRED: [&str; 7] = ["outcome", "repo", "start", "may touch", "checks", "stop if", "done-when"];
const PACK_MISTAKES: &str = "If a sealed pack field is wrong: ask 'Does this stop work item N?' No → pack-typo note (blocking=no) and continue. Yes → mark that item not done; request a new pass. No ws re-pack (D157).";

fn wf_pin_used() -> String {
    std::env::var("WF_PIN").unwrap_or_else(|_| "unknown".to_string())
}

fn field_or(fields: &Map<String, Value>, key: &str, default: &str) -> String {
    let v = fields.get(key).and_then(|v| v.as_str()).unwrap_or("").trim();
    if v.is_empty() {
        default.to_string()
    } else {
        v.to_string()
    }
}

fn need(ok: bool, msg: impl Into<String>) -> Res<()> {
    if ok { Ok(()) } else { Err(msg.into()) }
}

/// True when the latest check for pass `n` is a fail and no newer return exists yet.
/// Tail stays `review` after a fail; a newer return moves it to `return`.
fn failed_check_stands(p: &Page, n: u32) -> bool {
    let Ok(x) = p.pass(n) else {
        return false;
    };
    x.tail == "review"
        && x.check
            .as_ref()
            .is_some_and(|(_, c)| s(c, "verdict") == "fail")
}

/// Text that is not empty after trimming. Used for --ref and --text, and by why_ref.
fn nonblank<'a>(text: &'a str, flag: &str) -> Res<&'a str> {
    let t = text.trim();
    need(!t.is_empty(), format!("--{flag} must have non-blank text"))?;
    check_text(text, flag)?;
    Ok(t)
}

pub(crate) fn no_ctrl(text: &str, flag: &str) -> Res<()> {
    check_text(text, flag)
}

/// A valid "<why> (ref)": both the why and the ref have non-blank text after trimming.
fn why_ref<'a>(text: &'a str, flag: &str) -> Res<&'a str> {
    no_ctrl(text, flag)?;
    let t = text.trim();
    let ok = match (t.find('('), t.rfind(')')) {
        (Some(i), Some(j)) if j > i => !t[..i].trim().is_empty() && nonblank(&t[i + 1..j], flag).is_ok(),
        _ => false,
    };
    need(ok, format!("--{flag} needs a reason and a (ref), like \"why (t275u)\""))?;
    if let (Some(i), _) = (t.find('('), t.rfind(')')) {
        check_text(t[..i].trim(), flag)?;
    }
    Ok(t)
}

fn job_word(v: &Value) -> &str {
    v.as_str().unwrap_or("").split_whitespace().next().unwrap_or("")
}

fn jobs_not_done(ret: &Value) -> Vec<String> {
    ret["jobs"]
        .as_object()
        .map(|m| {
            m.iter()
                .filter(|(_, v)| matches!(job_word(v), "need" | "blocked" | "declined" | "partly-done"))
                .map(|(k, _)| k.clone())
                .collect()
        })
        .unwrap_or_default()
}

fn must_be(p: &Page, who: &str, role: &str) -> Res<()> {
    let holder = if role == "prime" { &p.prime } else { &p.person };
    need(who == holder, format!("refused: only the {role} ({}) may do this, not {}", chars::escape_line(holder), chars::escape_line(who)))
}

/// Draft, pack and claim stop on a halted page.
fn not_halted(p: &Page) -> Res<()> {
    match &p.halt {
        Some((who, _, note, seq)) => Err(format!("refused: page {} is halted (by {}, entry {seq}: {}). {}", p.addr, chars::escape_line(who), chars::escape_line(note), crate::status::how_to_resume(p))),
        None => Ok(()),
    }
}

fn prime_or_person(p: &Page, who: &str) -> Res<&'static str> {
    need(who == p.prime || who == p.person, format!("refused: only Prime ({}) or the person ({}) may do this, not {}", chars::escape_line(&p.prime), chars::escape_line(&p.person), chars::escape_line(who)))?;
    Ok(if who == p.person { "person" } else { "prime" })
}

/// Stop work on the page. Refused while a pass holds files (pack, open, return or review).
pub fn halt(p: &mut Page, a: &Args, who: &str) -> Res<()> {
    let role = prime_or_person(p, who)?;
    let note = why_ref(a.flag("note").unwrap_or(""), "note")?.to_string();
    need(p.halt.is_none(), format!("refused: page {} is already halted", p.addr))?;
    if let Some(x) = p.passes.values().find(|x| x.is_open_tail()) {
        return Err(format!("refused: 05.{:02} is at '{}'; halt only when no pass is open. Next for it: {}", x.nn, x.tail, crate::status::pass_next(p, x)));
    }
    p.add(who, role, "halt", json!({"note": note}))?;
    println!("page {} halted. To go on: ws resume {} --note \"why (ref)\"", p.addr, p.addr);
    Ok(())
}

pub fn resume(p: &mut Page, a: &Args, who: &str) -> Res<()> {
    let role = prime_or_person(p, who)?;
    let note = why_ref(a.flag("note").unwrap_or(""), "note")?.to_string();
    need(p.halt.is_some(), format!("refused: page {} is not halted", p.addr))?;
    p.add(who, role, "resume", json!({"note": note}))?;
    println!("page {} resumed.", p.addr);
    Ok(())
}

/// A pass part the command needs is not in the log (a forged or wrong-order log).
fn no_part(n: u32, what: &str) -> String {
    format!("refused: 05.{n:02} has no {what} in the log; nothing was written. Run ws verify to check the log")
}

fn tail_is(x: &Pass, want: &[&str]) -> Res<()> {
    need(want.contains(&x.tail.as_str()), format!("refused: 05.{:02} is at '{}', this needs {}", x.nn, x.tail, want.join(" or ")))
}

/// Digits, or 05.NN. Refuses signed forms like +1.
pub(crate) fn parse_pass(v: &str, err: &str) -> Res<u32> {
    let v = v.strip_prefix("05.").unwrap_or(v);
    if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
        return Err(err.into());
    }
    v.parse().map_err(|_| err.to_string())
}

/// `05.NN` for a pass number in 01-98; otherwise `pass N` (never `05.100`).
fn pass_label(n: u32) -> String {
    if (1..=98).contains(&n) { format!("05.{n:02}") } else { format!("pass {n}") }
}

fn nn(a: &Args, i: usize) -> Res<u32> {
    parse_pass(a.pos.get(i).map(|s| s.as_str()).unwrap_or(""), "give the pass number, like 3 or 05.03")
}

/// Pass numbers are 01-98 (R9). 00 is not a pass; after 98 is open (QD16).
fn pass_number_ok(n: u32) -> Res<()> {
    if n == 0 {
        return Err("refused: pass 0 is not allowed (R9)".into());
    }
    if n > 98 {
        return Err("counter 98 reached: after 98 is open (QD16); ask Prime".into());
    }
    Ok(())
}

fn text_arg(a: &Args) -> Res<String> {
    match (a.flag("text"), a.flag("file")) {
        (Some(t), _) => Ok(t.to_string()),
        (_, Some(f)) => {
            let raw = fs::read_to_string(f).map_err(|e| format!("cannot read {f}: {e}"))?;
            // Windows editors often write UTF-8 BOM + CRLF; normalize before checks.
            Ok(chars::normalize_file_text(&raw))
        }
        _ => Err("give --text \"...\" or --file path".into()),
    }
}

/// `key: value` lines; a line starting with spaces continues the last key.
pub fn fields(text: &str) -> Map<String, Value> {
    let mut m = Map::new();
    let mut last = String::new();
    for line in text.lines() {
        if line.starts_with(' ') && !last.is_empty() {
            let v = format!("{}\n{}", m[&last].as_str().unwrap_or(""), line.trim());
            m.insert(last.clone(), v.into());
        } else if let Some((k, v)) = line.split_once(':') {
            last = k.trim().to_lowercase();
            m.insert(last.clone(), v.trim().into());
        }
    }
    m
}

pub(crate) fn repo(root: &Path, x: &Pass) -> PathBuf {
    root.join(x.fields.get("repo").and_then(|v| v.as_str()).unwrap_or("."))
}

/// `--system` together with `--system-ref` skips the work-address rules.
/// `--system` alone is refused. A ref without `--system` does not skip them.
fn system_ref(a: &Args) -> Res<Option<String>> {
    if a.flag("system").is_none() {
        return Ok(None);
    }
    match a.flag("system-ref").map(str::trim).filter(|s| !s.is_empty()) {
        Some(r) => {
            check_text(r, "system-ref")?;
            Ok(Some(r.to_string()))
        }
        None => Err("refused: --system needs --system-ref tNNNu".into()),
    }
}

pub fn init_page(root: &Path, a: &Args, who: &str) -> Res<(PathBuf, crate::Lock)> {
    let addr = a.pos.first().ok_or("give a page address")?;
    check_addr(addr)?;
    let system_ref = system_ref(a)?;
    if system_ref.is_none() {
        crate::addr::check_work(addr)?;
    }
    let person = a.req("person")?;
    check_text(person, "person")?;
    need(who == person, "refused: the person starts their own page (--as must match --person)")?;
    let title = a.req("title")?;
    check_text(title, "title")?;
    let prime = a.req("prime")?;
    check_text(prime, "prime")?;
    let grant_raw = a.req("grant")?;
    check_text(grant_raw, "grant")?;
    let grant = split_list(grant_raw);
    let grant_ref = a.req("grant-ref")?;
    check_text(grant_ref, "grant-ref")?;
    let dir = root.join("pages").join(addr);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let lock = crate::Lock::take(&dir)?;
    need(!dir.join("log.jsonl").exists(), format!("refused: page {addr} already exists"))?;
    let mut data = json!({"address": addr, "title": title, "person": person, "prime": prime,
                      "grant": grant, "grant_ref": grant_ref});
    if let Some(r) = system_ref {
        data["system_ref"] = json!(r);
    }
    crate::log::append(&dir.join("log.jsonl"), "0", 1, who, "person", "init", data)?;
    Ok((dir, lock))
}

/// Create a pre-authorized blank page from a live band-door page-set.
pub fn init_blank(root: &Path, a: &Args, who: &str) -> Res<()> {
    let addr = a.pos.first().ok_or("give the blank page address")?;
    check_addr(addr)?;
    let Some(door_addr) = crate::page_set::book_addr(addr) else {
        return Err("refused: init-blank needs a work-band address".into());
    };
    let door_dir = root.join("pages").join(&door_addr);
    if !door_dir.join("log.jsonl").is_file() {
        return Err(format!("refused: no band door {door_addr}; assign a page-set first"));
    }
    let door = Page::load(&door_dir)?;
    let set = door.page_set.as_ref().ok_or("refused: the band door has no live page-set")?;
    need(set.blanks.iter().any(|b| b == addr), format!("refused: {addr} is not a listed blank in the page-set"))?;
    need(
        who == set.sub_lead || who == door.prime || who == door.person,
        format!(
            "refused: only the sub-lead ({}) or the door prime/person may init-blank, not {}",
            chars::escape_line(&set.sub_lead),
            chars::escape_line(who)
        ),
    )?;
    let dir = root.join("pages").join(addr);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let _lock = crate::Lock::take(&dir)?;
    need(!dir.join("log.jsonl").exists(), format!("refused: page {addr} already exists"))?;
    let title = a.flag("title").filter(|t| !t.is_empty()).unwrap_or("blank");
    check_text(title, "title")?;
    let grant = set.blank_paths.clone();
    let data = json!({
        "address": addr,
        "title": title,
        "person": door.person,
        "prime": door.prime,
        "grant": grant,
        "grant_ref": &set.set_ref,
        "from_set": door_addr,
    });
    crate::log::append(
        &dir.join("log.jsonl"),
        "0",
        1,
        who,
        if who == door.person {
            "person"
        } else if who == door.prime {
            "prime"
        } else {
            "delegate"
        },
        "init",
        data,
    )?;
    render::write_after_append(&Page::load(&dir)?)?;
    println!(
        "page {addr} started from page-set on {door_addr}. Prime stays {}.",
        chars::escape_line(&door.prime)
    );
    Ok(())
}

pub fn set_prime(p: &mut Page, a: &Args, who: &str) -> Res<()> {
    need(who == p.person || who == p.prime, "refused: only the person or the current prime may set prime")?;
    let name = a.pos.get(1).ok_or("give the new prime's name")?;
    check_text(name, "name")?;
    let prime_ref = nonblank(a.req("ref")?, "ref")?;
    // Trap 5 / Pass 10: when this page sits under a book with no prime, pin the book too
    // so lock override can see a Ready book Prime (set-prime must actually fix it).
    if let Ok(Some(mut book)) = book_page(p) {
        if book.addr != p.addr && book.prime.is_empty() {
            book.add(
                who,
                "person",
                "prime",
                json!({"name": name, "ref": prime_ref, "why": "set-prime from work page; book had no prime"}),
            )?;
            render::write_after_append(&book)?;
        }
    }
    p.add(
        who,
        "person",
        "prime",
        json!({"name": name, "ref": prime_ref}),
    )
}

pub fn grant(p: &mut Page, a: &Args, who: &str) -> Res<()> {
    must_be(p, who, "person")?;
    let ans = a.flag("answers").and_then(|x| x.parse::<u64>().ok());
    let grant_ref = nonblank(a.req("ref")?, "ref")?;
    let paths = a.req("paths")?;
    check_text(paths, "paths")?;
    p.add(who, "person", "grant", json!({"paths": split_list(paths), "ref": grant_ref}))?;
    if let Some(seq) = ans {
        p.add(who, "person", "answer", json!({"elevation": seq, "text": format!("grant {grant_ref} widened")}))?;
    }
    Ok(())
}

pub fn face_write(p: &mut Page, a: &Args, who: &str) -> Res<()> {
    let face = a.pos.get(1).map(|x| x.as_str()).unwrap_or("");
    let text = text_arg(a)?;
    if a.flag("file").is_some() {
        check_text_nl(&text, "file")?;
    } else {
        check_text_nl(&text, "text")?;
    }
    let (mode, section, role) = match (face, a.flag("section").unwrap_or("")) {
        ("01" | "02" | "08", _) => ("replace", "", "prime"),
        ("04", "responses") => ("append", "responses", "person"),
        ("04", sec @ ("goals" | "decisions")) => ("append", sec, "prime"),
        ("04", _) => return Err("face 04 needs --section goals, decisions (prime) or responses (person)".into()),
        ("06", _) => ("append", "note", "prime"),
        ("00" | "03" | "05", _) => return Err(format!("refused: face {face} is printed by ws; nobody writes it")),
        _ => return Err(format!("refused: face '{face}' cannot be written in ws v0")),
    };
    if let Some(need) = lock_face(face) {
        p.lock_block(who, need)?;
    }
    must_be(p, who, role)?;
    p.add(who, role, "face", json!({"face": face, "mode": mode, "section": section, "text": text}))
}

fn pin(p: &Page, f: &str) -> Value {
    p.faces.get(f).map(|x| json!({"entry": x.seq, "hash": x.hash()})).unwrap_or(json!("none"))
}

fn pin05(p: &Page) -> Value {
    p.last_closed().map(|x| json!({"pass": x.nn, "entry": x.last_seq})).unwrap_or(json!("none"))
}

pub fn draft(p: &mut Page, a: &Args, root: &Path, who: &str) -> Res<()> {
    p.lock_block(who, Some("04"))?;
    let role = crate::page_set::must_may_prime_work(root, p, who, "draft")?;
    not_halted(p)?;
    let mut f = fields(&text_arg(a)?);
    for (k, v) in &f {
        check_text(k, "field")?;
        if let Some(s) = v.as_str() {
            check_text_nl(s, k)?;
        }
    }
    let n = match a.flag("pass") {
        Some(v) => {
            let n = parse_pass(v, "bad --pass")?;
            pass_number_ok(n)?;
            tail_is(p.pass(n)?, &["draft"])?;
            n
        }
        None => {
            let n = p.passes.keys().max().unwrap_or(&0) + 1;
            pass_number_ok(n)?;
            n
        }
    };
    let allow = overlap_ok_flag(p, a)?;
    // A pass at draft cannot be overlapped. An open pass (pack, open, return, review)
    // may, when Prime names it with --overlap-ok and a why.
    // withdrawn is final like closed (catch 19): withdraw-then-repack may draft the next pass.
    for x in p.passes.values().filter(|x| x.nn != n && x.tail != "closed" && x.tail != "withdrawn") {
        if allow.as_ref().map(|(okn, _)| *okn) == Some(x.nn) {
            continue;
        }
        let redo = if x.tail == "draft" { format!(", or redraft it: ws draft {} --pass {}", p.addr, x.nn) } else { String::new() };
        return Err(format!("refused: 05.{:02} is at '{}' and not closed. Draft the next pass after it closes. Next for 05.{:02}: {}{redo}",
            x.nn, x.tail, x.nn, crate::status::pass_next(p, x)));
    }
    let since = p.last_closed().map(|x| x.last_seq).unwrap_or(0);
    need(p.faces.get("06").map(|x| x.seq > since).unwrap_or(false),
        "refused: before a draft, read 04, 06 and the last closed 05, then write a 06 note (ws face-write <page> 06)")?;
    if !f.contains_key("predecessor") {
        let pre = if n > 1 { format!("05.{:02}", n - 1) } else { "none".into() };
        f.insert("predecessor".into(), pre.into());
    }
    let pins = json!({"04": pin(p, "04"), "06": pin(p, "06"), "05": pin05(p)});
    let mut d = json!({"pass": n, "fields": f, "pins": pins});
    if let Some((okn, why)) = &allow {
        d["overlap_ok"] = json!(okn);
        d["overlap_why"] = json!(why);
    }
    p.add(who, role, "draft", d)?;
    println!("drafted 05.{n:02}. Next: ws pack {} {n} --as {who}", p.addr);
    Ok(())
}

fn pin_text(v: &Value) -> String {
    match v {
        Value::Object(m) if m.contains_key("pass") => {
            format!("05.{:02} closed at entry {}", m["pass"].as_u64().unwrap_or(0), m["entry"].as_u64().unwrap_or(0))
        }
        Value::Object(m) => format!("entry {}, hash {}", m["entry"], short(m["hash"].as_str().unwrap_or(""))),
        _ => "none".into(),
    }
}

fn overlap_ok_flag(p: &Page, a: &Args) -> Res<Option<(u32, String)>> {
    match a.flag("overlap-ok") {
        None => Ok(None),
        Some(v) => {
            let why = why_ref(a.req("why")?, "why")?.to_string();
            let n = parse_pass(v, "give --overlap-ok a pass number, like 3 or 05.03")?;
            match p.passes.get(&n) {
                Some(x) if x.is_open_tail() => Ok(Some((n, why))),
                Some(x) => Err(format!("refused: --overlap-ok {} is not open (tail is {})", pass_label(n), x.tail)),
                None => Err(format!("refused: --overlap-ok {} is not open (no such pass)", pass_label(n))),
            }
        }
    }
}

fn refuse_overlap(p: &Page, n: u32, mine: &[String], allow: Option<u32>) -> Res<()> {
    let mut hits = Vec::new();
    for x in p.passes.values() {
        if x.nn == n || !x.is_open_tail() || allow == Some(x.nn) {
            continue;
        }
        let theirs = split_list(x.fields.get("may touch").and_then(|v| v.as_str()).unwrap_or(""));
        let pairs: Vec<String> = mine
            .iter()
            .flat_map(|a| theirs.iter().filter(move |b| paths_overlap(a, b)).map(move |b| format!("{a} and {b}")))
            .collect();
        if !pairs.is_empty() {
            hits.push(format!("05.{:02} ({})", x.nn, pairs.join(", ")));
        }
    }
    need(hits.is_empty(), format!("refused: may touch overlaps open pass {}", hits.join("; ")))
}

/// What a new pack records as its template version.
/// Default is "6" (Pass 11: sealed prompt says `ws claim` / `ws return`).
/// Versions 1–5 stay frozen for M07 past-pack reprints.
fn pack_templates(fields: &Map<String, Value>) -> Res<String> {
    let raw = fields.get("templates").and_then(|v| v.as_str()).unwrap_or("").trim();
    if raw.is_empty() {
        return Ok("6".to_string());
    }
    if matches!(raw, "1" | "2" | "3" | "4" | "5" | "6") {
        Ok(raw.to_string())
    } else {
        Err(format!(
            "refused: template version '{}' is not 1, 2, 3, 4, 5, or 6",
            chars::escape_line(raw)
        ))
    }
}

pub fn pack(p: &mut Page, root: &Path, a: &Args, who: &str) -> Res<()> {
    p.lock_block(who, Some("05"))?;
    crate::pack_delegate::must_may_pack(p, root, who)?;
    let pack_role = if crate::page_set::is_set_sub_lead(root, p, who)? {
        "delegate"
    } else {
        "prime"
    };
    not_halted(p)?;
    let n = nn(a, 1)?;
    let x = p.pass(n)?.clone();
    tail_is(&x, &["draft"])?;
    let f = &x.fields;
    let g = |k: &str| f.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    for k in REQUIRED {
        need(!g(k).is_empty(), format!("refused: pack field '{k}' is empty"))?;
    }
    need(!jobs(f).is_empty(), "refused: the pack has no jobs (w01: ...)")?;
    let mine = split_list(&g("may touch"));
    let return_file = format!(".workshop/returns/{}.md", pass_name(p, n));
    for path in &mine {
        if path == &return_file {
            continue;
        }
        need(inside(path, &p.grant), format!("refused: may touch '{path}' is outside the grant ({})", p.grant.join(", ")))?;
    }
    let tier = field_or(f, "check-tier", "full");
    if tier == "light" && !may_touch_allows_light(&mine) {
        return Err("refused: check-tier light needs docs-only or one small non-runtime path outside src/ and tests/".into());
    }
    let allow = overlap_ok_flag(p, a)?;
    refuse_overlap(p, n, &mine, allow.as_ref().map(|(n, _)| *n))?;
    for (k, now) in [("04", pin(p, "04")), ("06", pin(p, "06")), ("05", pin05(p))] {
        need(x.pins[k] == now, format!("refused: stale pin {k}: drafted against {}, now {}. Write a new 06 note and redraft (ws face-write {} 06, then ws draft {} --pass {n} --file ...)",
            pin_text(&x.pins[k]), pin_text(&now), p.addr, p.addr))?;
    }
    let f01 = p.faces.get("01").ok_or("refused: face 01 (the agents card) is empty")?.clone();
    let start = git::commit(&repo(root, &x), &g("start"))?;
    let name = pass_name(p, n);
    // --branch returns: the one shared returns branch (t401u). Default: one branch per pass.
    let branch = match a.flag("branch") {
        Some(b) => { check_text(b, "branch")?; need(!b.is_empty() && !b.contains(' '), "give --branch a branch name, like returns")?; b.to_string() }
        None => format!("pass/{name}"),
    };
    let rfile = format!(".workshop/returns/{name}.md");
    let src01 = format!("v{} entry {} hash {}", f01.version, f01.seq, short(&f01.hash()));
    let (sax, sds) = (render::version_of(AXIOMS), render::version_of(DESIGN));
    let jobs_txt = jobs(f).iter().map(|(k, v)| format!("  {k}: {v}")).collect::<Vec<_>>().join("\n");
    let done_when = g("done-when");
    let templates = pack_templates(f)?;
    let text = fill(T_PACK, &[("pass", name.clone()), ("addr", p.addr.clone()), ("title", p.title.clone()), ("prime", p.prime.clone()),
        ("predecessor", g("predecessor")), ("repo", g("repo")), ("start", start.clone()), ("branch", branch.clone()),
        ("return_file", rfile.clone()), ("grant", format!("{} ({})", p.grant.join(", "), p.grant_refs.join(", "))),
        ("axioms", g("axioms")), ("outcome", g("outcome")), ("overview", g("overview")),
        ("builder", field_or(f, "builder", "(set at issue)")),
        ("checker", field_or(f, "checker", "(set at pack)")),
        ("close", field_or(f, "close", "Prime only (D141; D156)")),
        ("jobs", jobs_txt),
        ("may_touch", g("may touch")), ("checks", g("checks")), ("done_when", done_when.clone()), ("stop_if", g("stop if")),
        ("wf_pin", wf_pin_used()), ("issue", "(empty until issue)".to_string()), ("templates", templates.clone()),
        ("check_tier", field_or(f, "check-tier", "full")),
        ("pack_mistakes", PACK_MISTAKES.to_string()),
        ("smoke", field_or(f, "smoke", "none")),
        ("pin04", pin_text(&x.pins["04"])), ("pin06", pin_text(&x.pins["06"])), ("pin05", pin_text(&x.pins["05"])),
        ("src01", src01.clone()), ("src_axioms", sax.clone()), ("src_design", sds.clone())])?;
    let seq = p.events.len() as u64 + 1;
    let mut d = json!({"pass": n, "pack_text": text, "pack_hash": sha(&text), "branch": branch, "return_file": rfile, "start": start,
        "seq": seq, "time": crate::log::iso(crate::log::now()), "face01": f01.text, "done_when": done_when,
        "templates": templates, "wf_pin": wf_pin_used(),
        "check_tier": field_or(f, "check-tier", "full"),
        "links": render::pack_links(p)?,
        "remote": git::git(&repo(root, &x), &["remote", "get-url", "origin"]).unwrap_or_default(),
        "kit_branch": std::env::var("WF_KIT_BRANCH").unwrap_or_default(),
        "sources": {"01": src01, "axioms": sax, "design": sds}});
    if let Some((okn, why)) = allow {
        d["overlap_ok"] = json!(okn);
        d["overlap_why"] = json!(why);
    }
    // Release hash (Director t373u, docs/spec/AGENTS-HASH.md): print AGENTS.md and PROMPT.md
    // from this very entry, and record their sha256 in it. A later copy that hashes
    // differently is invalid. The templates have no slot for these two fields, so adding
    // them does not change the text they pin.
    // Director t378u: when the AGENTS.md this pass would print is byte-identical to the latest
    // released one on the page (same hash), print no new copy; record which pass it reuses.
    // A changed text is printed new and hashed. PROMPT.md is per pass (it names the pass,
    // pack hash, entry, branch), so it is always printed and hashed.
    let mut released = x.clone();
    released.pack = Some(d.clone());
    let agents_hash = sha(&render::agents(p, &released)?);
    if let Some((from, _)) = render::latest_agents(p, n).filter(|(_, h)| *h == agents_hash) {
        d["agents_from"] = json!(from);
    }
    d["agents_hash"] = json!(agents_hash);
    released.pack = Some(d.clone());
    d["prompt_hash"] = json!(sha(&render::prompt(p, &released)?));
    p.add(who, pack_role, "pack", d)?;
    print!("{}", chars::escape_text(&render::prompt(p, p.pass(n)?)?));
    Ok(())
}

pub fn claim(p: &mut Page, root: &Path, a: &Args, who: &str) -> Res<()> {
    p.lock_block(who, Some("05"))?;
    not_halted(p)?;
    if crate::page_set::is_set_sub_lead(root, p, who)? {
        return Err("refused: a page-set sub-lead may not claim; workers build inside the set".into());
    }
    let n = nn(a, 1)?;
    let x = p.pass(n)?;
    if let Some(c) = &x.claim {
        // Pass 11: same worker retry → already_done 6; other worker → refused 3.
        if c == who {
            return Err(format!(
                "(already done): 05.{n:02} already claimed by {}",
                chars::escape_line(c)
            ));
        }
        return Err(format!(
            "refused: 05.{n:02} is already claimed by {} (first claim wins)",
            chars::escape_line(c)
        ));
    }
    tail_is(x, &["pack"])?;
    let pk = x.pack.as_ref().ok_or_else(|| no_part(n, "pack"))?;
    let iss = x.issue.as_ref().ok_or("refused: Prime has not issued this pass yet; run ws issue <page> <NN> --as Prime")?;
    need(s(iss, "pack_hash") == s(pk, "pack_hash"), "refused: the issue entry does not match this pack")?;
    if let Some(why) = p.open_claim_block(n) {
        return Err(why);
    }
    p.add(who, "builder", "claim", json!({"pass": n}))?;
    println!("claimed 05.{n:02}. Read pages/{}/05.{n:02}/PROMPT.md and {}", p.addr, render::agents_file(p, p.pass(n)?));
    Ok(())
}

/// Prime takes back a packed pass that nobody has claimed. The pass stays in the log
/// with tail withdrawn, so a later claim is refused and the pass no longer holds its files.
pub fn issue(p: &mut Page, root: &Path, a: &Args, who: &str) -> Res<()> {
    p.lock_block(who, Some("05"))?;
    let role = crate::page_set::must_may_prime_work(root, p, who, "issue")?;
    not_halted(p)?;
    let n = nn(a, 1)?;
    let x = p.pass(n)?.clone();
    tail_is(&x, &["pack"])?;
    need(x.issue.is_none(), format!("refused: 05.{n:02} was already issued"))?;
    let pk = x.pack.clone().ok_or_else(|| no_part(n, "pack"))?;
    p.add(
        who,
        role,
        "issue",
        json!({
            "pass": n,
            "pack_hash": s(&pk, "pack_hash"),
            "prompt_hash": s(&pk, "prompt_hash"),
            "branch": s(&pk, "branch"),
            "by": who,
        }),
    )?;
  println!(
        "issued 05.{n:02}. Next: a builder runs ws claim {} {n} --as <name>",
        p.addr
    );
    Ok(())
}

/// Read-only: print the sealed prompt for a packed pass (no log entry).
pub fn builder_prompt(p: &Page, a: &Args) -> Res<()> {
    let n = nn(a, 1)?;
    let x = p.pass(n)?;
    let pk = x.pack.as_ref().ok_or_else(|| format!("refused: 05.{n:02} is not packed yet; run ws pack first"))?;
    need(!s(pk, "branch").is_empty(), "refused: the packed pass has no branch on record")?;
    need(!s(pk, "start").is_empty(), "refused: the packed pass has no start commit on record")?;
    if s(pk, "branch") == "returns" {
        need(
            !s(pk, "remote").trim().is_empty(),
            "refused: the packed pass has no kit remote on record"
        )?;
    }
    print!("{}", chars::escape_text(&render::prompt(p, x)?));
    Ok(())
}

pub fn unclaim(p: &mut Page, a: &Args, who: &str) -> Res<()> {
    must_be(p, who, "prime")?;
    p.lock_block(who, Some("05"))?;
    let n = nn(a, 1)?;
    let x = p.pass(n)?;
    tail_is(x, &["open"])?;
    let builder = x.claim.clone().ok_or("refused: no open claim to unclaim")?;
    let why = why_ref(a.req("why")?, "why")?;
    p.add(who, "prime", "unclaim", json!({"pass": n, "why": why, "builder": builder}))?;
    println!("unclaimed 05.{n:02}. Another builder may claim after issue.");
    Ok(())
}

pub fn withdraw(p: &mut Page, a: &Args, who: &str) -> Res<()> {
    must_be(p, who, "prime")?;
    let n = nn(a, 1)?;
    let x = p.pass(n)?;
    tail_is(x, &["pack"])?;
    need(x.claim.is_none(), format!("refused: 05.{n:02} already has a claim"))?;
    let why = why_ref(a.req("why")?, "why")?;
    p.add(who, "prime", "withdraw", json!({"pass": n, "why": why}))?;
    println!("withdrew 05.{n:02}. The pass stays in the log. A later claim is refused.");
    Ok(())
}

/// The book identity page: the work address with the last dotted part replaced by 0000.
/// The identity page's own book parent is itself, so that case is missing and is not loaded.
fn book_addr(addr: &str) -> Option<String> {
    let (head, _) = addr.rsplit_once('.')?;
    if head.is_empty() {
        return None;
    }
    Some(format!("{head}.0000"))
}

/// Small may-touch rules for check-tier light (D159).
fn may_touch_allows_light(paths: &[String]) -> bool {
    if paths.is_empty() {
        return false;
    }
    for p in paths {
        if p.starts_with("src/") || p.contains("tests/") {
            return false;
        }
    }
    if paths.iter().all(|p| p.starts_with("docs/")) {
        return true;
    }
    paths.len() == 1 && !paths[0].ends_with(".rs")
}

fn book_page(p: &Page) -> Res<Option<Page>> {
    let Some(id) = book_addr(&p.addr) else {
        return Ok(None);
    };
    if id == p.addr {
        return Ok(None);
    }
    let Some(pages) = p.dir.parent() else {
        return Ok(None);
    };
    let dir = pages.join(id);
    if !dir.join("log.jsonl").is_file() {
        return Ok(None);
    }
    Page::load(&dir).map(Some)
}

/// Who may override, and the basis a new release records for that decision.
/// `revision` is the book log entry that installed the current Prime.
/// Replay does not call this: a later Prime must not rewrite an earlier decision.
pub(crate) struct LiveAuthority {
    pub role: &'static str,
    pub basis: Value,
}

enum BookState {
    MissingBook { book: Option<String>, person: String },
    MissingPrime { book: String, person: String },
    Ready { book: String, revision: u64, prime: String, person: String },
}

fn book_state(p: &Page) -> Res<BookState> {
    let looked = book_addr(&p.addr).filter(|id| id != &p.addr);
    match book_page(p)? {
        Some(book) => {
            let person = if book.person.is_empty() {
                p.person.clone()
            } else {
                book.person.clone()
            };
            if book.prime.is_empty() {
                return Ok(BookState::MissingPrime {
                    book: book.addr,
                    person,
                });
            }
            let revision = book.primes.last().map(|(_, from, _)| *from).unwrap_or(0);
            Ok(BookState::Ready {
                book: book.addr,
                revision,
                prime: book.prime,
                person,
            })
        }
        None => {
            // Pass 11: this page *is* the book when there is no separate .0000 parent:
            // plain `pNNNNNN` addresses, the .0000 identity page itself, or the first
            // page recorded by `ws init` in `.ws/book.json`. Workshop work pages that
            // merely lack a created .0000 stay MissingBook (lab_0423).
            let self_book = book_addr(&p.addr).is_none()
                || book_addr(&p.addr).as_deref() == Some(p.addr.as_str())
                || is_ws_init_first_page(p);
            if self_book && !p.prime.is_empty() {
                let revision = p.primes.last().map(|(_, from, _)| *from).unwrap_or(0);
                Ok(BookState::Ready {
                    book: p.addr.clone(),
                    revision,
                    prime: p.prime.clone(),
                    person: p.person.clone(),
                })
            } else {
                Ok(BookState::MissingBook {
                    book: looked,
                    person: p.person.clone(),
                })
            }
        }
    }
}

/// True when `.ws/book.json` names this page as `first_page` (plain / workshop `ws init`).
fn is_ws_init_first_page(p: &Page) -> bool {
    let Some(pages) = p.dir.parent() else {
        return false;
    };
    let Some(root) = pages.parent() else {
        return false;
    };
    let Ok(text) = std::fs::read_to_string(root.join(".ws/book.json")) else {
        return false;
    };
    let Ok(v) = serde_json::from_str::<Value>(&text) else {
        return false;
    };
    v.get("first_page").and_then(|x| x.as_str()) == Some(p.addr.as_str())
}

fn basis_value(state: &BookState) -> Value {
    match state {
        BookState::MissingBook { book, person } => {
            let mut m = Map::new();
            if let Some(book) = book {
                m.insert("book".into(), json!(book));
            }
            m.insert("fallback".into(), json!("missing-book"));
            m.insert("person".into(), json!(person));
            Value::Object(m)
        }
        BookState::MissingPrime { book, person } => json!({
            "book": book,
            "fallback": "missing-prime",
            "person": person,
        }),
        BookState::Ready { book, revision, prime, person } => json!({
            "book": book,
            "person": person,
            "prime": prime,
            "revision": revision,
        }),
    }
}

/// Who may override an abandoned lockout.
/// Missing book: only the person.
/// Missing book Prime: the person, or this page's prime after `set-prime` (Pass 10 / trap 5).
pub(crate) fn live_authority(p: &Page, who: &str) -> Res<LiveAuthority> {
    let state = book_state(p)?;
    let (role, basis) = match &state {
        BookState::MissingBook { person, .. } => {
            need(
                who == person,
                "refused: the book Prime is missing; only the person may override",
            )?;
            ("person", basis_value(&state))
        }
        BookState::MissingPrime { person, .. } => {
            if who == person {
                ("person", basis_value(&state))
            } else if !p.prime.is_empty() && who == p.prime {
                // Work-page prime may override when the book has no prime yet (set-prime fixes this).
                let mut m = basis_value(&state)
                    .as_object()
                    .cloned()
                    .unwrap_or_default();
                m.insert("page_prime".into(), json!(p.prime.clone()));
                ("prime", Value::Object(m))
            } else {
                return Err(format!(
                    "refused: the book Prime is missing; set-prime on the book (or this page), or override as the person ({})",
                    chars::escape_line(person)
                ));
            }
        }
        BookState::Ready { prime, person, .. } => {
            if who == prime {
                ("prime", basis_value(&state))
            } else if who == person {
                ("person", basis_value(&state))
            } else {
                return Err(format!(
                    "refused: only the book's Prime ({}) or the person ({}) may override",
                    chars::escape_line(prime),
                    chars::escape_line(person)
                ));
            }
        }
    };
    Ok(LiveAuthority { role, basis })
}

pub fn lockout(p: &mut Page, a: &Args, who: &str) -> Res<()> {
    let face = a.pos.get(1).map(|s| s.as_str()).unwrap_or("");
    need(matches!(face, "01" | "04" | "05"), format!("refused: face '{face}' cannot be locked; lockout is 01, 04 or 05"))?;
    let reason = nonblank(a.req("reason")?, "reason")?;
    if let Some(h) = &p.hold {
        if h.worker == who && h.face == face {
            return Err(format!(
                "(already done): face {face} already locked by {}",
                chars::escape_line(who)
            ));
        }
        return Err(format!(
            "refused: face {} is locked by {}",
            h.face,
            chars::escape_line(&h.worker)
        ));
    }
    let mut data = json!({"face": face, "reason": reason});
    if let Some(sess) = a.flag("session") {
        check_text(sess, "session")?;
        need(sess == "issue", "refused: the only session lock today is --session issue")?;
        data["session"] = json!(sess);
    }
    p.add(who, "worker", "lockout", data)?;
    if a.flag("session").is_some() {
        println!("locked issue session on face {face}. Next: ws try-out {} before work.", p.addr);
    } else {
        println!("locked face {face}. Next: ws try-out {} before work.", p.addr);
    }
    Ok(())
}

/// Read only. Does not apply or release a lock.
pub fn try_out(p: &Page, who: &str) -> Res<()> {
    match &p.hold {
        None => println!("no lockout holds"),
        Some(h) if h.worker == who => {
            println!("lock holds on face {}", h.face);
            println!("worker: {}", chars::escape_line(&h.worker));
            println!("reason: {}", chars::escape_line(&h.reason));
            println!("since: {}", chars::escape_line(&h.time));
            println!("other workers are refused");
        }
        Some(h) => {
            println!("you would be refused");
            println!("face {} is locked by {}", h.face, chars::escape_line(&h.worker));
            println!("reason: {}", chars::escape_line(&h.reason));
            println!("since: {}", chars::escape_line(&h.time));
        }
    }
    Ok(())
}

pub fn release(p: &mut Page, a: &Args, who: &str) -> Res<()> {
    let Some(h) = p.hold.clone() else {
        return Err("(already done): already released; no lockout holds".into());
    };
    if a.flag("session").is_some_and(|s| s == "issue") {
        need(h.session.as_deref() == Some("issue"), "refused: no issue session is active")?;
        need(who == h.worker, format!("refused: face {} is locked by {}", h.face, chars::escape_line(&h.worker)))?;
        p.add(
            who,
            "worker",
            "release",
            json!({"face": h.face, "lockout": h.seq, "session": "issue"}),
        )?;
        println!("released the issue session. The page has no holder.");
        return Ok(());
    }
    if a.flag("override").is_some() {
        let reason = nonblank(a.req("reason")?, "reason")?;
        let live = live_authority(p, who)?;
        p.add(who, live.role, "release", json!({
            "face": h.face,
            "lockout": h.seq,
            "holder": h.worker,
            "override": true,
            "reason": reason,
            "basis": live.basis,
        }))?;
        println!("override released face {} held by {}. The page has no holder.", h.face, chars::escape_line(&h.worker));
    } else {
        need(who == h.worker, format!("refused: face {} is locked by {}", h.face, chars::escape_line(&h.worker)))?;
        p.add(who, "worker", "release", json!({"face": h.face, "lockout": h.seq}))?;
        println!("released face {}. The page has no holder.", h.face);
    }
    Ok(())
}

fn ret_change_paths(r: &Value) -> Vec<String> {
    r["changed"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| {
                    if let Some(s) = v.as_str() {
                        Some(s.to_string())
                    } else {
                        let path = s(v, "path");
                        if path.is_empty() { None } else { Some(path) }
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Check a return file's text. Returns the job lines (w01 -> "done ...").
pub fn parse_return(text: &str, x: &Pass, pack_hash: &str) -> Res<Map<String, Value>> {
    let f = fields(text);
    need(f.get("pack").and_then(|v| v.as_str()) == Some(pack_hash), "the return's 'pack:' line must be this pack's hash")?;
    for k in RETURN_KEYS {
        let v = f.get(k).and_then(|v| v.as_str()).unwrap_or("");
        need(!v.is_empty() && !v.starts_with('<'), format!("the return has no '{k}:' line filled in"))?;
    }
    let ver = x.pack.as_ref().and_then(|pk| pk.get("templates")).and_then(|v| v.as_str()).unwrap_or("1");
    if matches!(ver, "4" | "5" | "6") {
        let v = f.get("design review").and_then(|v| v.as_str()).unwrap_or("");
        need(!v.is_empty() && !v.starts_with('<'), "the return has no 'design review:' line filled in. t416u: novel work is reviewed against the design documents before the return is complete")?;
    }
    let texts: Vec<(String, String)> = jobs(&x.fields)
        .iter()
        .map(|(k, _)| (k.clone(), f.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string()))
        .collect();
    // Versions 5+ use the why-block. A one-line job has no why, so it is refused.
    // Versions 1 to 4 keep the first-word rule.
    let why_first = matches!(ver, "5" | "6");
    if why_first {
        why_first::require_pack_review(f.get("pack review").and_then(|v| v.as_str()))?;
    }
    let mut out = Map::new();
    for (k, v) in texts {
        if why_first {
            if why_first::is_legacy_job(&v) {
                return Err(format!("job {} has no 'why:' line filled in", chars::escape_line(&k)));
            }
            let job = why_first::parse_job(&k, &v)?;
            out.insert(k, job.canonical().into());
        } else {
            let st = v.split_whitespace().next().unwrap_or("");
            need(["done", "need", "blocked"].contains(&st), format!("job {} must start with done, need or blocked", chars::escape_line(&k)))?;
            out.insert(k, v.into());
        }
    }
    apply_pack_typos(&f, &mut out)?;
    Ok(out)
}

/// D157: `pack-typo: wNN | blocking=yes/no | note: …` on the return (or `none`).
pub fn validate_pack_typo_answer(raw: &str) -> Res<()> {
    let raw = raw.trim();
    if raw.is_empty() || raw.eq_ignore_ascii_case("none") {
        return Ok(());
    }
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('|').map(str::trim).collect();
        need(
            parts.len() >= 2,
            format!(
                "pack-typo line must be wNN | blocking=yes/no | note: …, got {}",
                chars::escape_line(line)
            ),
        )?;
        let blocking = parts[1].strip_prefix("blocking=").unwrap_or(parts[1]).trim();
        need(
            blocking == "yes" || blocking == "no",
            format!(
                "pack-typo blocking must be yes or no, got {}",
                chars::escape_line(blocking)
            ),
        )?;
    }
    Ok(())
}

fn apply_pack_typos(f: &Map<String, Value>, out: &mut Map<String, Value>) -> Res<()> {
    let raw = f.get("pack-typo").and_then(|v| v.as_str()).unwrap_or("");
    validate_pack_typo_answer(raw)?;
    let raw = raw.trim();
    if raw.is_empty() || raw.eq_ignore_ascii_case("none") {
        return Ok(());
    }
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('|').map(str::trim).collect();
        let job = parts[0].trim();
        let blocking = parts[1].strip_prefix("blocking=").unwrap_or(parts[1]).trim();
        if blocking == "yes" {
            if let Some(v) = out.get_mut(job) {
                let text = v.as_str().unwrap_or("").to_string();
                let downgraded = if text.contains("status: done") {
                    text.replace("status: done", "status: need")
                } else if text.starts_with("done ") {
                    text.replacen("done ", "need ", 1)
                } else {
                    format!("need pack-typo blocking=yes (was: {text})")
                };
                *v = json!(downgraded);
            }
        }
    }
    Ok(())
}

pub fn ret(p: &mut Page, root: &Path, a: &Args, who: &str) -> Res<()> {
    p.lock_block(who, Some("05"))?;
    let n = nn(a, 1)?;
    let x = p.pass(n)?.clone();
    // Pass 3: after a failed check (tail review), the builder may file a new return;
    // a re-check is refused until that new return lands (failed check stands).
    let redo_after_fail = x.tail == "review"
        && x.check
            .as_ref()
            .is_some_and(|(_, c)| s(c, "verdict") == "fail");
    if !redo_after_fail {
        tail_is(&x, &["open"])?;
    }
    need(x.claim.as_deref() == Some(who), format!("refused: only the claim holder ({}) may return", chars::escape_line(&x.claim.clone().unwrap_or_default())))?;
    let pk = x.pack.clone().ok_or_else(|| no_part(n, "pack"))?;
    let (branch, file, sha_in) = (a.req("branch")?.to_string(), a.req("file")?.to_string(), a.req("commit")?.to_string());
    let push = a.flag("push").is_some();
    if push {
        need(branch == s(&pk, "branch"), format!("branch must be {}", chars::escape_line(&s(&pk, "branch"))))?;
        merge_into_shared(&repo(root, &x), &branch, &sha_in, who)?;
    }
    let checked = (|| -> Res<(String, String, Vec<git::Change>, Map<String, Value>)> {
        need(branch == s(&pk, "branch"), format!("branch must be {}", chars::escape_line(&s(&pk, "branch"))))?;
        need(file == s(&pk, "return_file"), format!("return file must be {}", chars::escape_line(&s(&pk, "return_file"))))?;
        let r = repo(root, &x);
        let c = git::commit(&r, &sha_in)?;
        let tip = git::branch_tip(&r, &branch)?;
        need(git::is_ancestor(&r, &c, &tip), format!("commit {} is not on {branch}", short(&c)))?;
        need(git::is_ancestor(&r, &s(&pk, "start"), &c), "the commit does not start from the pack's start commit")?;
        let text = git::show(&r, &c, &file)?;
        let scope = split_list(x.fields["may touch"].as_str().unwrap_or(""));
        let changed = git::changed(&r, &s(&pk, "start"), &c)?;
        let out: Vec<String> = changed.iter().filter(|ch| ch.path != file && !inside(&ch.path, &scope)).map(|ch| ch.tag()).collect();
        need(out.is_empty(), format!("{} outside may touch. Send a new commit without it, or end the job `need` and say why",
            out.join(", ")))?;
        let jobs = parse_return(&text, &x, &s(&pk, "pack_hash"))?;
        Ok((c, text, changed, jobs))
    })();
    match checked {
        Err(why) => {
            p.add("wf", "tool", "return-refused", json!({"pass": n, "by": who, "commit": sha_in, "why": why}))?;
            // Pass 11: refused return is exit 3 (policy), not generic error 1.
            Err(format!("refused: return recorded: {why}"))
        }
        Ok((c, text, changed, jobs)) => {
            let git_changed: Vec<Value> = changed.iter().map(|ch| json!({"letter": ch.letter.to_string(), "path": ch.path})).collect();
            p.add(who, "builder", "return", json!({"pass": n, "branch": branch, "commit": c, "file": file, "hash": sha(&text),
                "text": text, "changed": git_changed, "jobs": jobs}))?;
            for (k, v) in &jobs {
                let text = v.as_str().unwrap_or("");
                // done stays put. declined, partly-done, need, and blocked elevate.
                if job_word(v) != "done" {
                    p.add("wf", "tool", "elevate", json!({"pass": n, "to": "prime", "item": format!("{k} {text}")}))?;
                }
            }
            println!(
                "return filed on 05.{n:02}. Next: ws lockout {} 05 --reason check --as <checker>; ws check {} {n} --note <text> --as <checker>; ws release {} --as <checker> (checker must not be the builder who claimed)",
                p.addr, p.addr, p.addr
            );
            if push {
                crate::render::write(p)?;
                push_log(p, &repo(root, &x), &branch, n, who)?;
            }
            Ok(())
        }
    }
}

/// `return --push`, step 1: put the builder's commit on the shared branch (t401u).
/// Fetch, check out the branch at origin's tip, merge the commit (a merge keeps its SHA, which
/// the return records). Simplest thing that works (t402u); a conflict stops with a plain message.
///
/// Always pass a committer identity (`who`): on GitHub Actions (and other clean images) git has
/// no user.name/email, so a merge commit fails with "Committer identity unknown". That used to
/// surface as "does not merge cleanly", which hid the published-log prefix refusal (lab/page 0423).
fn merge_into_shared(r: &Path, branch: &str, sha_in: &str, who: &str) -> Res<()> {
    let c = git::commit(r, sha_in)?;
    git::git(r, &["fetch", "origin", branch])?;
    git::git(r, &["checkout", "-q", "-B", branch, &format!("origin/{branch}")])?;
    if git::git_as(r, who, &["merge", "-q", "--no-edit", &c]).is_err() {
        let _ = git::git(r, &["merge", "--abort"]);
        return Err(format!("refused: your commit {} does not merge cleanly into {branch}. Nothing was pushed. Tell Prima.", short(&c)));
    }
    Ok(())
}

const PREFIX_REFUSAL: &str = "refused: the published log is not a prefix of this page's log. Intake the published log and return again so new events append.";

/// Raw `git show` bytes. `git::git` trims, which can treat a shorter line as a prefix.
fn git_bytes(repo: &Path, args: &[&str]) -> Res<std::process::Output> {
    Command::new("git").arg("-C").arg(repo).args(args).output().map_err(|e| format!("cannot run git: {e}"))
}

/// The published log blob, or empty when that path is not on the branch yet.
fn published_bytes(repo: &Path, branch: &str, rel: &str) -> Res<Vec<u8>> {
    let spec = format!("origin/{branch}:{rel}");
    let out = git_bytes(repo, &["show", &spec])?;
    if out.status.success() {
        return Ok(out.stdout);
    }
    let err = String::from_utf8_lossy(&out.stderr);
    let low = err.to_lowercase();
    if low.contains("does not exist") || low.contains("exists on disk, but not in") {
        return Ok(Vec::new());
    }
    Err(format!("git show {}: {}", chars::escape_line(&spec), chars::escape_line(err.trim())))
}

/// True when the index differs from HEAD for `rel`. Exit 1 is a diff, not a failure.
fn cached_diff(repo: &Path, rel: &str) -> Res<bool> {
    let out = git_bytes(repo, &["diff", "--cached", "--quiet", "--", rel])?;
    match out.status.code() {
        Some(0) => Ok(false),
        Some(1) => Ok(true),
        _ => Err(format!("git diff --cached --quiet: {}", chars::escape_line(String::from_utf8_lossy(&out.stderr).trim()))),
    }
}

/// `return --push`, step 2: the published log must be a byte prefix of the local log.
/// A lost push fetches and checks again. It does not pull-merge, and it never force-pushes.
fn push_log(p: &Page, r: &Path, branch: &str, n: u32, who: &str) -> Res<()> {
    let rel = format!(".workshop/logs/{}/log.jsonl", p.addr);
    let dest = r.join(&rel);
    let local = fs::read(p.dir.join("log.jsonl")).map_err(|e| format!("cannot read the log: {e}"))?;
    let mut last = String::new();
    for _ in 0..3 {
        git::git(r, &["fetch", "origin", branch])?;
        let published = published_bytes(r, branch, &rel)?;
        if published == local {
            // Nothing new in the log. Still push the branch so the code merge is published.
        } else if local.starts_with(&published) {
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            fs::write(&dest, &local).map_err(|e| format!("cannot copy the log: {e}"))?;
            git::git(r, &["add", "--", &rel])?;
            if cached_diff(r, &rel)? {
                // Same GHA identity requirement as merge_into_shared.
                git::git_as(
                    r,
                    who,
                    &[
                        "commit",
                        "-q",
                        "-m",
                        &format!("ws: return {} (log)", pass_name(p, n)),
                        "--",
                        &rel,
                    ],
                )?;
            }
        } else {
            return Err(PREFIX_REFUSAL.into());
        }
        match git::git(r, &["push", "-q", "origin", &format!("HEAD:refs/heads/{branch}")]) {
            Ok(_) => {
                println!("pushed {branch}: your commit, the return file and the page log. Prima picks it up with ws intake.");
                return Ok(());
            }
            Err(e) => last = e,
        }
    }
    Err(format!("return recorded locally but the push failed 3 times ({last}). Nothing was forced. Run: git -C {} push origin HEAD:{branch}", r.display()))
}

/// `wf publish-pack <page> [<NN>]` (Prima): commit pages/<page> by path on the packs checkout
/// and push it to `packs`. Never force pushes.
pub fn publish_pack(p: &Page, root: &Path, addr: &str, a: &Args, who: &str) -> Res<()> {
    crate::page_set::must_may_publish(root, p, who)?;
    let head = git::git(root, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    need(head == "packs", format!("refused: the run folder is on '{}', not packs. Check out packs first.", chars::escape_line(&head)))?;
    let rel = format!("pages/{addr}");
    let what = match a.pos.get(1) {
        Some(nn) => format!("{addr}.05.{:02}", parse_pass(nn, "give a pass number, like 3 or 05.03")?),
        None => addr.to_string(),
    };
    git::git(root, &["add", "--", &rel])?;
    if git::git(root, &["diff", "--cached", "--quiet", "--", &rel]).is_ok() {
        println!("nothing new to publish under {rel}");
    } else {
        git::git(root, &["commit", "-q", "-m", &format!("ws: publish {what}"), "--", &rel])?;
    }
    git::git(root, &["push", "-q", "origin", "HEAD:refs/heads/packs"]).map_err(|e| format!("push to packs failed (nothing was forced): {e}"))?;
    println!("published {what} to packs ({})", git::git(root, &["rev-parse", "--short", "HEAD"])?);
    Ok(())
}

/// `ws intake [--repo work] [--branch returns]` (Prima): fetch the shared returns branch and bring
/// each page's new log entries into the run folder. A returned log is taken only when the local log
/// is an exact prefix of it. TODO (t402u, later): check against the packs head as an outside record.
pub fn intake(root: &Path, a: &Args) -> Res<()> {
    let r = root.join(a.flag("repo").unwrap_or("work"));
    let branch = a.flag("branch").unwrap_or("returns");
    git::git(&r, &["fetch", "-q", "origin", branch])?;
    let tip = format!("origin/{branch}");
    let list = git::git(&r, &["ls-tree", "-r", "--name-only", &tip, "--", ".workshop/logs/"]).unwrap_or_default();
    let mut refused = Vec::new();
    let mut ready = Vec::new();
    for path in list.lines().filter(|l| l.ends_with("/log.jsonl")) {
        let addr = path.trim_start_matches(".workshop/logs/").trim_end_matches("/log.jsonl").to_string();
        if check_addr(&addr).is_err() {
            refused.push(format!("{}: not a page address", chars::escape_line(&addr)));
            continue;
        }
        let dir = root.join("pages").join(&addr);
        let local_path = dir.join("log.jsonl");
        let Ok(local) = fs::read_to_string(&local_path) else {
            refused.push(format!("{addr}: no such page in this run folder"));
            continue;
        };
        let remote = git::git(&r, &["show", &format!("{tip}:{path}")])? + "\n";
        if remote == local {
            continue;
        }
        if !remote.starts_with(&local) {
            refused.push(format!("{addr}: the returned log does not continue this run folder's log; nothing taken"));
            continue;
        }
        let _l = crate::Lock::take(&dir)?;
        let before = Page::load(&dir)?;
        let edited = render::edited(&before)?;
        if !edited.is_empty() {
            refused.push(format!("{addr}: {}; nothing taken", edited.report()));
            continue;
        }
        fs::write(&local_path, &remote).map_err(|e| e.to_string())?;
        match Page::load(&dir) {
            Ok(p) => {
                render::write(&p)?;
                let n = remote.lines().count() - local.lines().count();
                println!("{addr}: took {n} new log entries");
                for x in p.passes.values().filter(|x| x.tail == "return") {
                    ready.push(format!("{addr} 05.{:02}: ws check {addr} {} --as <checker>", x.nn, x.nn));
                }
            }
            Err(e) => {
                fs::write(&local_path, &local).map_err(|e| e.to_string())?;
                refused.push(format!("{addr}: the returned log does not load ({e}); nothing taken"));
            }
        }
    }
    if ready.is_empty() {
        println!("ready to check: none");
    } else {
        println!("ready to check:");
        ready.iter().for_each(|l| println!("  {l}"));
    }
    if refused.is_empty() {
        Ok(())
    } else {
        Err(format!("intake refused: {}", refused.join("; ")))
    }
}

fn refuse_passed(p: &Page, n: u32, ret: &Value, named: &[String], has_note: bool) -> Res<()> {
    let not_done = jobs_not_done(ret);
    let missing: Vec<&String> = not_done.iter().filter(|j| !named.contains(j)).collect();
    need(missing.is_empty(), format!(
        "refused: cannot sign off 'passed' while jobs not done: {}. Name each in --cards and give --note \"<why> (ref)\"",
        missing.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")
    ))?;
    let open: Vec<String> = p.elevs.iter()
        .filter(|e| e.pass == n && e.to == "person" && e.answer.is_none())
        .map(|e| e.seq.to_string())
        .collect();
    need(open.is_empty(), format!(
        "refused: cannot sign off 'passed' while elevation {} to person has no answer",
        open.join(", ")
    ))?;
    let drifted = face01_drift(p, p.pass(n)?.pack.as_ref().ok_or("refused: this pass has no pack")?).is_some();
    need(!drifted || has_note, "refused: cannot sign off 'passed' while face 01 has changed since pack; give --note \"<why> (ref)\"")
}

fn check_report(p: &Page, pk: &Value, r: &Value, results: &[(String, (bool, String))], frame_ok: bool, note: Option<&str>, fail: Option<&str>) -> String {
    let mut rep = String::new();
    for (c, (ok, out)) in results {
        rep += &format!("  check {}: {c}\n", if *ok { "ok" } else { "FAIL" });
        if !out.is_empty() {
            for line in out.lines() {
                rep += &format!("    {line}\n");
            }
        }
    }
    rep += &format!("  frame {}: changed {}\n", if frame_ok { "ok" } else { "FAIL" }, render::git_changed_text(r));
    // Q5. The report prints the job, including why and status. A fake why is not a failed check.
    for (k, v) in r["jobs"].as_object().cloned().unwrap_or_default() {
        rep += &format!("  job {}: {}\n", chars::escape_line(&k), chars::escape_line(v.as_str().unwrap_or("")));
    }
    let not_done = jobs_not_done(r);
    if !not_done.is_empty() {
        rep += &format!("  jobs not done: {}\n", not_done.iter().map(|s| chars::escape_line(s)).collect::<Vec<_>>().join(", "));
    }
    let dw = s(pk, "done_when");
    if dw != "none" && !dw.is_empty() {
        for l in dw.lines() {
            rep += &format!("  done when (01): {} -> {}\n", chars::escape_line(l), if results.iter().all(|r| r.1 .0) { "checks ok; the checker judges the rest" } else { "not met" });
        }
    }
    if let Some(now) = face01_drift(p, pk) {
        rep += &format!("  drift: face 01 changed since pack (now {now})\n");
    }
    if let Some(note) = note {
        rep += &format!("  checker note: {}\n", chars::escape_line(note));
    }
    if let Some(f) = fail {
        rep += &format!("  checker fail: {}\n", chars::escape_line(f));
    }
    rep
}

pub fn check(p: &mut Page, root: &Path, a: &Args, who: &str) -> Res<()> {
    p.lock_block(who, Some("05"))?;
    let n = nn(a, 1)?;
    if let Some(note) = a.flag("note") {
        check_text(note, "note")?;
    }
    if let Some(fail) = a.flag("fail") {
        check_text(fail, "fail")?;
    }
    let x = p.pass(n)?.clone();
    tail_is(&x, &["return", "review"])?;
    need(x.claim.as_deref() != Some(who), "refused: the builder may not check its own work")?;
    if let Some(iss) = &x.issue {
        need(s(iss, "by") != who, "refused: the issuing sub-lead may not check its own issued pass")?;
    }
    let dry = a.flag("dry-run").is_some();
    if let (false, Some((who, at, d))) = (dry, &x.signoff) {
        return Err(format!("refused: 05.{n:02} was signed off by {} at entry {at} (outcome {}), so it cannot be checked again; nothing was written. Next: ws close {} {n}",
            chars::escape_line(who), chars::escape_line(&s(d, "outcome")), p.addr));
    }
    if !dry {
        if let Some((_, c)) = &x.check {
            if s(c, "verdict") == "fail" {
                if failed_check_stands(p, n) {
                    return Err(format!(
                        "refused: failed check stands on 05.{n:02} until a new return"
                    ));
                }
            } else {
                return Err(format!(
                    "refused: this pass already passed its check (already done)"
                ));
            }
        }
    }
    let pk = x.pack.clone().ok_or_else(|| no_part(n, "pack"))?;
    let r = x.ret.clone().ok_or_else(|| no_part(n, "return"))?;
    let pack_hash = s(&pk, "pack_hash");
    let return_hash = s(&r, "hash");
    let tail0 = x.tail.clone();
    let check0 = x.check.clone();
    let commit = s(&r, "commit");
    let cmds: Vec<String> = if a.flag("raise-full").is_some() {
        let full = x.fields.get("full-checks").and_then(|v| v.as_str()).unwrap_or("").trim();
        need(!full.is_empty(), "refused: --raise-full needs full-checks: named on the pack")?;
        full.split(';').map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect()
    } else {
        x.fields["checks"].as_str().unwrap_or("").split(';').map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect()
    };
    need(!cmds.is_empty() || dry, "refused: a check must run at least one command; never skip check")?;
    let results = git::in_worktree(
        &repo(root, &x),
        &commit,
        |dir| {
            cmds.iter()
                .map(|c| (c.clone(), git::run_check(dir, c)))
                .collect::<Vec<_>>()
        },
    )?;
    let scope = split_list(x.fields["may touch"].as_str().unwrap_or(""));
    let frame_ok = ret_change_paths(&r).iter().all(|f| *f == s(&r, "file") || inside(f, &scope));
    let pass = results.iter().all(|r| r.1 .0) && frame_ok && a.flag("fail").is_none();
    let verdict = if pass { "pass" } else { "fail" };
    if dry {
        let rep = check_report(p, &pk, &r, &results, frame_ok, a.flag("note"), a.flag("fail"));
        emit_check_result(a, n, verdict, &rep, true);
        if verdict == "fail" {
            // Trap 1: exit 5. Dry-run holds no page lock.
            std::process::exit(5);
        }
        return Ok(());
    }
    let lock = crate::Lock::take(&p.dir)?;
    *p = Page::load(&p.dir)?;
    let edited = render::edited(p)?;
    need(edited.is_empty(), format!("refused: {}. Nobody writes page files directly. Run ws verify {} --fix to reprint missing and changed views from the log.", edited.report(), p.addr))?;
    let x2 = p.pass(n)?.clone();
    let still = x2.tail == tail0
        && x2.signoff.is_none()
        && s(x2.pack.as_ref().unwrap_or(&Value::Null), "pack_hash") == pack_hash
        && s(x2.ret.as_ref().unwrap_or(&Value::Null), "hash") == return_hash
        && x2.check == check0;
    if let Some((who, at, d)) = &x2.signoff {
        return Err(format!("refused: 05.{n:02} was signed off by {} at entry {at} (outcome {}), so it cannot be checked again; nothing was written. Next: ws close {} {n}",
            chars::escape_line(who), chars::escape_line(&s(d, "outcome")), p.addr));
    }
    need(still, format!("refused: 05.{n:02} changed while the checks ran (it is now at '{}', last entry {}); nothing was written. Run ws check {} {n} again",
        x2.tail, x2.last_seq, p.addr))?;
    if let Some((_, c)) = &x2.check {
        if s(c, "verdict") == "fail" {
            if failed_check_stands(p, n) {
                return Err(format!(
                    "refused: failed check stands on 05.{n:02} until a new return"
                ));
            }
        } else {
            return Err(format!(
                "refused: this pass already passed its check (already done)"
            ));
        }
    }
    need(x2.claim.as_deref() != Some(who), "refused: the builder may not check its own work")?;
    let pk = x2.pack.as_ref().ok_or_else(|| no_part(n, "pack"))?;
    let r = x2.ret.as_ref().ok_or_else(|| no_part(n, "return"))?;
    let rep = check_report(p, pk, r, &results, frame_ok, a.flag("note"), a.flag("fail"));
    p.add(who, "checker", "check", json!({"pass": n, "commit": commit, "verdict": verdict, "report": rep,
        "results": results.iter().map(|(c, (ok, out))| json!({"cmd": c, "ok": ok, "out": git::clip_check_out(out, 40)})).collect::<Vec<_>>()}))?;
    let fails = p.events.iter().filter(|e| e.kind == "check" && e.data["pass"] == n && s(&e.data, "verdict") == "fail").count();
    if fails >= 2 {
        p.add("wf", "tool", "elevate", json!({"pass": n, "to": "prime", "item": format!("second failed check on 05.{n:02}")}))?;
    }
    render::write_after_append(p)?;
    emit_check_result(a, n, verdict, &rep, false);
    if verdict == "fail" {
        // Trap 1: pass/fail in the exit code (0 pass, 5 fail). Drop the page lock
        // first — process::exit skips Drop, which left .wf-lock behind and broke
        // every test that plants a failing check then calls release.
        drop(lock);
        std::process::exit(5);
    }
    drop(lock);
    Ok(())
}

fn emit_check_result(a: &Args, n: u32, verdict: &str, rep: &str, dry: bool) {
    if a.flag("json").is_some() {
        let obj = serde_json::json!({
            "ok": verdict == "pass",
            "command": "check",
            "pass": n,
            "verdict": verdict,
            "dry_run": dry,
            "exit_code": if verdict == "pass" { 0 } else { 5 },
            "report": rep,
        });
        println!("{}", serde_json::to_string_pretty(&obj).unwrap_or_else(|_| "{}".into()));
    } else {
        let dry_note = if dry { " (dry-run: nothing written)" } else { "" };
        print!(
            "check 05.{n:02}: {verdict}{dry_note}\n{}",
            chars::escape_text(rep)
        );
    }
}

pub fn signoff(p: &mut Page, a: &Args, who: &str) -> Res<()> {
    p.lock_block(who, Some("05"))?;
    must_be(p, who, "prime")?;
    let n = nn(a, 1)?;
    let x = p.pass(n)?.clone();
    tail_is(&x, &["review"])?;
    let outcome = a.req("outcome")?;
    need(OUTCOMES.contains(&outcome), format!("outcome must be one of {}", OUTCOMES.join(", ")))?;
    let verdict = x.check.as_ref().map(|c| s(&c.1, "verdict")).unwrap_or_default();
    need(outcome != "passed" || verdict == "pass", "refused: cannot sign off 'passed' when the check failed")?;
    let ret = x.ret.as_ref().ok_or_else(|| no_part(n, "return"))?;
    let not_done = jobs_not_done(ret);
    let named: Vec<String> = split_list(a.flag("cards").unwrap_or(""))
        .iter()
        .map(|kv| kv.split_once('=').map(|(k, _)| k.trim().to_string()).unwrap_or_default())
        .filter(|k| !k.is_empty())
        .collect();
    let drifted = face01_drift(p, x.pack.as_ref().ok_or_else(|| no_part(n, "pack"))?).is_some();
    if outcome == "passed" {
        refuse_passed(p, n, ret, &named, a.flag("note").is_some())?;
    }
    let mut cards = Map::new();
    for (k, v) in ret["jobs"].as_object().cloned().unwrap_or_default() {
        let word = job_word(&v);
        let done = word == "done";
        // Q8. A declined or partly-done job defaults to carried, even on a passed outcome.
        let w = if matches!(word, "declined" | "partly-done") {
            "carried"
        } else {
            match outcome {
                "passed" => "accepted",
                "failed" => "discarded",
                _ if done => "accepted",
                _ => "carried",
            }
        };
        cards.insert(k, w.into());
    }
    let defaults = cards.clone();
    for kv in split_list(a.flag("cards").unwrap_or("")) {
        let (k, v) = kv.split_once('=').ok_or("cards look like w01=accepted,w02=carried")?;
        need(cards.contains_key(k.trim()) && CARD_WORDS.contains(&v.trim()), format!("bad card '{kv}' (words: {})", CARD_WORDS.join(", ")))?;
        cards.insert(k.trim().into(), v.trim().into());
    }
    let changed_default = cards.iter().any(|(k, v)| defaults.get(k) != Some(v));
    let need_note = (outcome == "passed" && (!not_done.is_empty() || drifted)) || changed_default;
    let note = if need_note {
        why_ref(a.flag("note").unwrap_or(""), "note")?
    } else {
        let n = a.flag("note").unwrap_or("none");
        check_text(n, "note")?;
        n
    };
    p.add(who, "prime", "signoff", json!({"pass": n, "outcome": outcome, "cards": cards, "note": note}))?;
    println!("signed off 05.{n:02} {outcome}. Next: ws close {} {n}", p.addr);
    Ok(())
}

pub fn close(p: &mut Page, a: &Args, who: &str) -> Res<()> {
    p.lock_block(who, Some("05"))?;
    must_be(p, who, "prime")?;
    let n = nn(a, 1)?;
    let x = p.pass(n)?.clone();
    tail_is(&x, &["review"])?;
    let (signer, seq, d) = x.signoff.clone().ok_or("refused: Prime has not signed off this pass")?;
    need(p.prime_at(seq) == signer, format!("refused: {} was not prime at entry {seq}", chars::escape_line(&signer)))?;
    let (pk, r, (checker, c)) = (x.pack.clone().ok_or_else(|| no_part(n, "pack"))?, x.ret.clone().ok_or_else(|| no_part(n, "return"))?, x.check.clone().ok_or_else(|| no_part(n, "check"))?);
    if s(&d, "outcome") == "passed" {
        let named: Vec<String> = d["cards"].as_object().map(|m| m.keys().cloned().collect()).unwrap_or_default();
        refuse_passed(p, n, &r, &named, why_ref(&s(&d, "note"), "note").is_ok())?;
        let f01 = p.faces.get("01").map(|f| f.seq).unwrap_or(0);
        need(f01 <= seq, "refused: cannot close 'passed' while face 01 changed after the signoff entry")?;
    }
    let sum = c["results"].as_array().map(|v| v.iter().map(|r| format!("{} {}", chars::escape_line(&s(r, "cmd")), if r["ok"] == true { "ok" } else { "FAIL" })).collect::<Vec<_>>().join("; ")).unwrap_or_default();
    let mut record = fill(T_CLOSE, &[("pass", pass_name(p, n)), ("pack_hash", s(&pk, "pack_hash")), ("return_hash", s(&r, "hash")),
        ("commit", chars::escape_line(&s(&r, "commit"))), ("branch", chars::escape_line(&s(&r, "branch"))), ("checker", chars::escape_line(&checker)), ("check_summary", format!("{} ({sum})", chars::escape_line(&s(&c, "verdict")))),
        ("signer", chars::escape_line(&signer)), ("sign_seq", seq.to_string()), ("outcome", chars::escape_line(&s(&d, "outcome"))), ("cards", chars::escape_line(&render::cards_text(&d["cards"]))), ("note", chars::escape_line(&s(&d, "note")))])?;
    let git = render::git_changed_text(&r);
    if !git.is_empty() {
        if !record.ends_with('\n') {
            record.push('\n');
        }
        record.push_str(&format!("git: {git}\n"));
    }
    p.add(who, "prime", "close", json!({"pass": n, "outcome": s(&d, "outcome"), "cards": d["cards"], "record": record, "record_hash": sha(&record)}))?;
    print!("{}", chars::escape_text(&record));
    Ok(())
}

/// Q3. Prime or the person records an override of a decline.
/// The kind override-decline is not in src/page.rs yet, so the append is refused.
/// The lines that would seat it are in docs/returns/wf-why-first-impl-PAGE-HOOK.md.
/// This does not rewrite the old job line.
pub fn override_decline(p: &mut Page, a: &Args, who: &str) -> Res<()> {
    let role = prime_or_person(p, who)?;
    let n = nn(a, 1)?;
    p.pass(n)?;
    let job = a.req("job")?;
    need(job.len() == 3 && job.starts_with('w'), "give --job wNN")?;
    let status = a.req("status")?;
    need(why_first::STATUSES.contains(&status), format!("status must be one of {}", why_first::STATUSES.join(", ")))?;
    let why = why_ref(a.req("why")?, "why")?;
    p.add(who, role, "override-decline", json!({"pass": n, "job": job, "status": status, "why": why}))
}

pub fn elevate(p: &mut Page, a: &Args, who: &str) -> Res<()> {
    let n = nn(a, 1)?;
    p.pass(n)?;
    let to = a.req("to")?;
    need(to == "prime" || (to == "person" && who == p.prime), "refused: --to prime (anyone), or --to person (only Prime sends it up)")?;
    let item = a.req("item")?;
    no_ctrl(item, "item")?;
    // Pass 11: identical unanswered elevate is already_done — no duplicate question.
    if let Some(prev) = p.elevs.iter().find(|e| {
        e.pass == n && e.to == to && e.item == item && e.answer.is_none()
    }) {
        return Err(format!(
            "(already done): elevation {} already open for 05.{n:02} to {to}: {}",
            prev.seq,
            chars::escape_line(item)
        ));
    }
    p.add(who, if who == p.prime { "prime" } else { "builder" }, "elevate", json!({"pass": n, "to": to, "item": item}))?;
    let seq = p.events.last().map(|e| e.seq).unwrap_or(0);
    // Pass 4: ask/elevate must print a result (not silence).
    println!(
        "elevated 05.{n:02} to {to} at entry {seq}: {}",
        chars::escape_line(item)
    );
    Ok(())
}

pub fn answer(p: &mut Page, a: &Args, who: &str) -> Res<()> {
    let seq: u64 = a.pos.get(1).and_then(|x| x.parse().ok()).ok_or("give the elevation's entry number")?;
    let e = p.elevs.iter().find(|e| e.seq == seq).ok_or(format!("no elevation at entry {seq}"))?.clone();
    must_be(p, who, &e.to)?;
    // Pass 4: retry is already_done — never a duplicate log line.
    if e.answer.is_some() {
        return Err(format!("elevation {seq} already answered (already done)"));
    }
    let text = nonblank(a.req("text")?, "text")?;
    p.add(who, &e.to, "answer", json!({"elevation": seq, "text": text}))?;
    let at = p.events.last().map(|e| e.seq).unwrap_or(0);
    println!(
        "answered elevation {seq} at entry {at}: {}",
        chars::escape_line(text)
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    /// A pass state the log order rules now keep out of any loaded page; the commands still refuse it, not panic.
    #[test]
    fn write_commands_refuse_missing_parts_without_a_panic() {
        use crate::page::{Hold, Page, Pass};
        let dir = std::env::temp_dir().join(format!("wf-cmd-noparts-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut p = Page { dir: dir.clone(), addr: "1.2.3.4".into(), prime: "pri".into(), person: "mat".into(), ..Default::default() };
        p.primes.push(("pri".into(), 1, 1));
        let a = |v: &[&str]| crate::Args::parse(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        let hold = |worker: &str| {
            Some(Hold {
                seq: 1,
                face: "05".into(),
                worker: worker.into(),
                reason: "test".into(),
                time: "1970-01-01T00:00:00Z".into(),
                session: None,
            })
        };
        p.passes.insert(1, Pass { nn: 1, tail: "open".into(), claim: Some("bob".into()), ..Default::default() });
        p.hold = hold("bob");
        let err = super::ret(&mut p, &dir, &a(&["1.2.3.4", "1", "--branch", "b", "--commit", "c", "--file", "f"]), "bob").unwrap_err();
        assert!(err.contains("05.01 has no pack in the log"), "{err}");
        p.passes.insert(1, Pass { nn: 1, tail: "return".into(), ..Default::default() });
        p.hold = hold("cat");
        let err = super::check(&mut p, &dir, &a(&["1.2.3.4", "1"]), "cat").unwrap_err();
        assert!(err.contains("05.01 has no pack in the log"), "{err}");
        p.passes.insert(1, Pass { nn: 1, tail: "review".into(), ..Default::default() });
        p.hold = hold("pri");
        let err = super::signoff(&mut p, &a(&["1.2.3.4", "1", "--outcome", "failed"]), "pri").unwrap_err();
        assert!(err.contains("05.01 has no return in the log"), "{err}");
        p.passes.insert(1, Pass { nn: 1, tail: "review".into(), signoff: Some(("pri".into(), 1, serde_json::json!({"outcome": "failed"}))), ..Default::default() });
        p.hold = hold("pri");
        let err = super::close(&mut p, &a(&["1.2.3.4", "1"]), "pri").unwrap_err();
        assert!(err.contains("05.01 has no pack in the log"), "{err}");
        assert!(!dir.join("log.jsonl").exists(), "nothing was written");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fields_join_indented_lines() {
        let f = super::fields("w01: one\n  two\nChecks: a; b\n");
        assert_eq!(f["w01"], "one\ntwo");
        assert_eq!(f["checks"], "a; b");
    }

    #[test]
    fn pin_text_pads_pass_number() {
        let v = serde_json::json!({"pass": 1, "entry": 11});
        assert_eq!(super::pin_text(&v), "05.01 closed at entry 11");
    }

    #[test]
    fn why_ref_needs_a_reason_and_parenthetical() {
        assert_eq!(super::why_ref("shared files (t275u)", "why").unwrap(), "shared files (t275u)");
        assert!(super::why_ref("", "why").unwrap_err().contains("--why needs a reason and a (ref)"));
        assert!(super::why_ref("(t275u)", "note").unwrap_err().contains("--note needs a reason"));
        assert!(super::why_ref("shared files", "why").unwrap_err().contains("--why needs a reason and a (ref)"));
        assert!(super::why_ref("shared files ()", "why").is_err());
        assert!(super::why_ref("ok ( )", "why").is_err());
        assert!(super::why_ref("ok (\t)", "note").is_err());
        assert_eq!(super::nonblank(" t275u ", "ref").unwrap(), "t275u");
        assert!(super::nonblank(" ", "ref").unwrap_err().contains("--ref must have non-blank text"));
        assert!(super::nonblank("\t", "text").unwrap_err().contains("--text must have non-blank text"));
    }

    #[test]
    fn check_text_refuses_each_class_and_keeps_newlines_only_when_asked() {
        use crate::chars::{check_text, check_text_nl};
        assert!(check_text("ok name", "as").is_ok());
        assert!(check_text("wait for Matthew (t301u)", "note").is_ok());
        for (name, ch) in [
            ("C0 ESC", '\u{001B}'),
            ("C0 tab", '\t'),
            ("C0 newline", '\n'),
            ("C0 CR", '\r'),
            ("DEL", '\u{007F}'),
            ("C1 NEL", '\u{0085}'),
            ("U+2028", '\u{2028}'),
            ("U+2029", '\u{2029}'),
            ("bidi RLO", '\u{202E}'),
            ("bidi FSI", '\u{2066}'),
            ("LTR mark", '\u{200E}'),
            ("RTL mark", '\u{200F}'),
            ("ALM", '\u{061C}'),
            ("soft hyphen", '\u{00AD}'),
            ("function application", '\u{2061}'),
            ("language tag", '\u{E0001}'),
            ("Hangul filler", '\u{3164}'),
            ("zero-width space", '\u{200B}'),
            ("word joiner", '\u{2060}'),
            ("BOM", '\u{FEFF}'),
        ] {
            let s = format!("x{ch}y");
            let err = check_text(&s, "as").unwrap_err();
            assert!(err.contains("--as"), "{name}: {err}");
            if ch == '\n' {
                assert!(check_text_nl(&s, "file").is_ok(), "{name}");
            } else {
                assert!(check_text_nl(&s, "file").is_err(), "{name} should fail multiline");
            }
        }
        assert!(check_text_nl("Goal: a.\nDone when: checks pass.", "file").is_ok());
        assert!(check_text("Goal: a.\nDone when: checks pass.", "text").is_err());
        assert!(check_text("\u{0301}\u{0301}", "as").unwrap_err().contains("only combining marks"));
    }

    fn pass_on(templates: Option<&str>) -> crate::page::Pass {
        let mut fields = serde_json::Map::new();
        fields.insert("w01".into(), serde_json::json!("set a"));
        crate::page::Pass {
            nn: 1,
            tail: "open".into(),
            fields,
            pins: serde_json::Value::Null,
            pack: templates.map(|t| serde_json::json!({"templates": t})),
            claim: None,
            ret: None,
            refusals: vec![],
            check: None,
            signoff: None,
            close: None,
            issue: None,
            last_seq: 0,
        }
    }

    fn filled_return(review: Option<&str>) -> String {
        let mut t = "pack: abc\ndone: d\nchanged: c\nnoticed: n\nw01: done - x\nproof: p\n".to_string();
        if let Some(r) = review {
            t.push_str(&format!("design review: {r}\n"));
        }
        t.push_str("not done: none\nunprompted: none\noverflow: none\n");
        t
    }

    #[test]
    fn v4_return_needs_a_filled_design_review_and_v3_does_not() {
        let msg = "the return has no 'design review:' line filled in. t416u: novel work is reviewed against the design documents before the return is complete";
        let v4 = pass_on(Some("4"));
        let missing = super::parse_return(&filled_return(None), &v4, "abc").unwrap_err();
        assert_eq!(missing, msg);
        let empty = super::parse_return(&filled_return(Some("")), &v4, "abc").unwrap_err();
        assert_eq!(empty, msg);
        let placeholder = super::parse_return(&filled_return(Some("<docs/AXIOMS.md")), &v4, "abc").unwrap_err();
        assert_eq!(placeholder, msg);
        let ok = super::parse_return(&filled_return(Some("docs/AXIOMS.md and docs/DESIGN.md match")), &v4, "abc").unwrap();
        assert_eq!(ok["w01"], "done - x");
        let v3 = super::parse_return(&filled_return(None), &pass_on(Some("3")), "abc").unwrap();
        assert_eq!(v3["w01"], "done - x");
    }

    #[test]
    fn v5_why_block_is_parsed_and_a_legacy_line_is_refused() {
        let mut fields = serde_json::Map::new();
        fields.insert("w01".into(), serde_json::json!("set a"));
        fields.insert("w02".into(), serde_json::json!("set b"));
        let mut pass = pass_on(Some("5"));
        pass.fields = fields;
        let block = "pack: abc\ndone: d\nchanged: c\nnoticed: n\n\
w01:\n  why: The first job records the reason.\n  status: declined\n  did: none\n  issues: the ask is incomplete\n\
w02:\n  why: The next job can still finish.\n  status: done\n  did: src/a.rs\n  issues: none\n\
pack review: w01 declined, w02 done\nproof: p\ndesign review: docs/AXIOMS.md matches\n\
not done: w01\nunprompted: none\noverflow: none\n";
        let jobs = super::parse_return(&block, &pass, "abc").unwrap();
        assert!(jobs["w01"].as_str().unwrap().starts_with("declined why:"), "{}", jobs["w01"]);
        assert!(jobs["w02"].as_str().unwrap().starts_with("done why:"), "{}", jobs["w02"]);
        let ret = serde_json::json!({"jobs": jobs});
        let not_done = super::jobs_not_done(&ret);
        assert_eq!(not_done, vec!["w01".to_string()]);
        let missing = "pack: abc\ndone: d\nchanged: c\nnoticed: n\n\
w01:\n  status: done\n  did: src/a.rs\n  issues: none\n\
pack review: none\nproof: p\ndesign review: docs/AXIOMS.md matches\n\
not done: none\nunprompted: none\noverflow: none\n";
        let err = super::parse_return(&missing, &pass_on(Some("5")), "abc").unwrap_err();
        assert!(err.contains("has no 'why:'"), "{err}");
        let no_review = block.replace("pack review: w01 declined, w02 done\n", "");
        let err = super::parse_return(&no_review, &pass, "abc").unwrap_err();
        assert!(err.contains("pack review"), "{err}");
        let mut legacy_text = filled_return(Some("docs/AXIOMS.md and docs/DESIGN.md match"));
        legacy_text = legacy_text.replace("proof: p\n", "pack review: the job has no why\nproof: p\n");
        let err = super::parse_return(&legacy_text, &pass_on(Some("5")), "abc").unwrap_err();
        assert!(err.contains("has no 'why:'"), "{err}");
    }

    #[test]
    fn pack_templates_defaults_to_6_and_refuses_an_unknown_value() {
        let mut plain = serde_json::Map::new();
        assert_eq!(super::pack_templates(&plain).unwrap(), "6");
        plain.insert("templates".into(), serde_json::json!(""));
        assert_eq!(super::pack_templates(&plain).unwrap(), "6");
        plain.insert("templates".into(), serde_json::json!("5"));
        assert_eq!(super::pack_templates(&plain).unwrap(), "5");
        plain.insert("templates".into(), serde_json::json!("6"));
        assert_eq!(super::pack_templates(&plain).unwrap(), "6");
        plain.insert("templates".into(), serde_json::json!("4"));
        assert_eq!(super::pack_templates(&plain).unwrap(), "4");
        plain.insert("templates".into(), serde_json::json!("9"));
        let err = super::pack_templates(&plain).unwrap_err();
        assert!(err.contains("not 1, 2, 3, 4, 5, or 6"), "{err}");
    }

    #[test]
    fn override_decline_is_refused_until_the_kind_is_seated() {
        let dir = std::env::temp_dir().join(format!("wf-cmd-override-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut p = crate::page::Page { dir: dir.clone(), addr: "1.2.3.4".into(), prime: "pri".into(), person: "mat".into(), ..Default::default() };
        p.passes.insert(1, crate::page::Pass { nn: 1, tail: "return".into(), ..Default::default() });
        let a = crate::Args::parse(&["1.2.3.4", "1", "--job", "w01", "--status", "done", "--why", "rework landed (t638u)"].map(str::to_string).to_vec());
        let err = super::override_decline(&mut p, &a, "pri").unwrap_err();
        assert!(err.contains("override-decline"), "{err}");
        assert!(err.contains("not the init"), "{err}");
        assert!(!dir.join("log.jsonl").exists(), "nothing was written");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn pass_number_ok_allows_01_to_98_and_refuses_0_and_99() {
        assert!(super::pass_number_ok(1).is_ok());
        assert!(super::pass_number_ok(98).is_ok());
        assert_eq!(super::pass_number_ok(0).unwrap_err(), "refused: pass 0 is not allowed (R9)");
        assert_eq!(
            super::pass_number_ok(99).unwrap_err(),
            "counter 98 reached: after 98 is open (QD16); ask Prime"
        );
        assert_eq!(
            super::pass_number_ok(100).unwrap_err(),
            "counter 98 reached: after 98 is open (QD16); ask Prime"
        );
    }
}

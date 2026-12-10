//! Read-only views built fresh from the log: status (now strip, board, feed) and observe.

use crate::chars::escape_line;
use crate::log::{iso, now, short};
use crate::page::{face01_drift, s, Page};
use crate::render::cards_text;

/// Who may resume a halted page, and how. Used by status and by refusals.
pub fn how_to_resume(p: &Page) -> String {
    format!("Prime ({}) or the person ({}) resumes it: wf resume {} --note \"why (ref)\"", escape_line(&p.prime), escape_line(&p.person), p.addr)
}

/// Closed and withdrawn are final. Neither is the open pass.
fn live(x: &crate::page::Pass) -> bool {
    x.tail != "closed" && x.tail != "withdrawn"
}

fn next_step(p: &Page) -> String {
    if p.halt.is_some() {
        return format!("halted. {}", how_to_resume(p));
    }
    match p.passes.values().filter(|x| live(x)).max_by_key(|x| x.nn) {
        None => format!("Prime writes a 06 note, then wf draft {}", p.addr),
        Some(x) => pass_next(p, x),
    }
}

/// User-facing pass state for display. Log tail stays `pack` until claimed.
pub fn display_tail(x: &crate::page::Pass) -> &str {
    match x.tail.as_str() {
        "pack" if x.issue.is_some() => "ready",
        "pack" => "packed",
        _ => &x.tail,
    }
}

/// The next step for one pass. Withdrawn is final: the next act is a new draft, not signoff.
pub fn pass_next(p: &Page, x: &crate::page::Pass) -> String {
    let n = x.nn;
    match x.tail.as_str() {
        "draft" => format!("Prime releases it: wf pack {} {n}", p.addr),
        "pack" if x.issue.is_some() => format!("a builder claims it: wf claim {} {n} --as <name>", p.addr),
        "pack" => format!("Prime issues it: wf issue {} {n} --as {}", p.addr, escape_line(&p.prime)),
        "open" => format!("{} pushes the work, then wf return {} {n}", escape_line(x.claim.as_deref().unwrap_or("?")), p.addr),
        "return" => format!("a checker (not the builder) runs wf check {} {n}", p.addr),
        "withdrawn" => format!("the next act is a new 06 note, then wf draft {}", p.addr),
        _ if x.signoff.is_some() => format!("wf close {} {n}", p.addr),
        _ => format!("Prime ({}) reads the check report, then wf signoff {} {n}", escape_line(&p.prime), p.addr),
    }
}

pub fn status(p: &Page) -> String {
    // Every name and text here comes from the log, so it is escaped (chars.rs), like observe and board.
    let mut o = format!("NOW  page {} ({})  prime: {}  person: {}\n", p.addr, escape_line(&p.title), escape_line(&p.prime), escape_line(&p.person));
    let open: Vec<String> = p.passes.values().filter(|x| live(x))
        .map(|x| format!("05.{:02} {} {}", x.nn, display_tail(x), x.claim.as_deref().map(|c| format!("(held by {})", escape_line(c))).unwrap_or_default())).collect();
    o += &format!("  active:  {}\n", if open.is_empty() { "none".into() } else { open.join("; ") });
    // Withdrawn stays in the log (one space, same phrase as the old active line) but is not active.
    // tests/page_0408.rs:28 looks for "05.01 withdrawn" and this pack cannot edit that file.
    let final_wd: Vec<String> = p.passes.values().filter(|x| x.tail == "withdrawn").map(|x| format!("05.{:02} {}", x.nn, x.tail)).collect();
    if !final_wd.is_empty() {
        o += &format!("  final:   {}\n", final_wd.join("; "));
    }
    let waiting: Vec<String> = p.elevs.iter().filter(|e| e.answer.is_none()).map(|e| format!("entry {} 05.{:02} {} -> {}: {}", e.seq, e.pass, escape_line(&e.by), escape_line(&e.to), escape_line(&e.item))).collect();
    o += &format!("  waiting: {}\n", if waiting.is_empty() { "nothing".into() } else { waiting.join("\n           ") });
    if let Some((who, t, note, seq)) = &p.halt {
        o += &format!("  halted:  by {} at {} (entry {seq}): {}\n", escape_line(who), iso(*t), escape_line(note));
    }
    for l in crate::render::rule_locks(p) {
        o += &format!("  locked:  {l}\n");
    }
    o += &format!("  next:    {}\n", next_step(p));
    o += &format!("  log:     {} entries, last {}, head {}\n", p.events.len(), p.events.last().map(|e| iso(e.time)).unwrap_or_default(), short(&p.head));
    if !p.findings.is_empty() {
        o += &format!("  observer findings: {} (latest: {})\n", p.findings.len(), escape_line(&p.findings.last().unwrap().2));
    }
    o += "\nBOARD\n  pass   tail     outcome          claim        checker      cards\n";
    for x in p.passes.values() {
        let outcome = x.close.as_ref().map(|c| escape_line(&s(c, "outcome"))).unwrap_or("-".into());
        let cards = x.close.as_ref().map(|c| escape_line(&cards_text(&c["cards"]))).unwrap_or("-".into());
        let checker = x.check.as_ref().map(|c| escape_line(&c.0)).unwrap_or("-".into());
        let claim = escape_line(x.claim.as_deref().unwrap_or("-"));
        o += &format!("  05.{:02}  {:<8} {:<16} {:<12} {:<12} {}\n", x.nn, display_tail(x), outcome, claim, checker, cards);
    }
    o += "\nFEED (newest first)\n";
    for e in p.events.iter().rev().take(10) {
        let pass = e.data["pass"].as_u64().map(|n| format!(" 05.{n:02}")).unwrap_or_default();
        o += &format!("  {:>3} {} {:<14}{} by {} ({})\n", e.seq, iso(e.time), escape_line(&e.kind), pass, escape_line(&e.actor), escape_line(&e.role));
    }
    o
}

/// One face that changed under a packed pass that is still live (not closed, not withdrawn).
/// `was` and `now` name the face's entry ("7" for 04; "v1 entry 3" for 01).
pub struct Drift {
    pub face: &'static str,
    pub was: String,
    pub now: String,
}

/// Faces 04 and 01 that changed since the pass was packed. Shared by observe and board.
pub fn drift(p: &Page, x: &crate::page::Pass) -> Vec<Drift> {
    let Some(pk) = x.pack.as_ref().filter(|_| live(x)) else { return vec![] };
    let mut out = vec![];
    let now04 = p.faces.get("04").map(|g| g.seq).unwrap_or(0);
    let pinned = x.pins["04"]["entry"].as_u64().unwrap_or(0);
    if now04 != pinned {
        out.push(Drift { face: "04", was: pinned.to_string(), now: now04.to_string() });
    }
    if let Some(v01) = face01_drift(p, pk) {
        let src = s(&pk["sources"], "01");
        let was = src.split(" hash ").next().unwrap_or("").to_string();
        out.push(Drift { face: "01", was: if was.is_empty() { "unknown (not in the log)".into() } else { was }, now: v01 });
    }
    out
}

/// Signals that the lead may be drifting, looping or stalled. Read only.
pub fn observe(p: &Page, stall_hours: u64) -> Vec<String> {
    let mut f = vec![];
    let n = p.passes.len();
    if n >= 6 {
        f.push(format!("{n} passes on this page: halt advised before the next release (the observer stops nothing)"));
    } else if n >= 4 {
        f.push(format!("{n} passes on this page: ask the why questions"));
    }
    let mut seen: Vec<(String, u32)> = vec![];
    for x in p.passes.values() {
        for (k, v) in x.ret.as_ref().and_then(|r| r["jobs"].as_object().cloned()).unwrap_or_default() {
            let v = v.as_str().unwrap_or("").to_lowercase();
            if v.starts_with("done") {
                continue;
            }
            let item = v.splitn(2, ' ').nth(1).unwrap_or("").trim_start_matches(['-', ' ']).to_string();
            if let Some((_, first)) = seen.iter().find(|(i, _)| *i == item) {
                f.push(format!("same blocker again: 05.{first:02} and 05.{:02} {}: {}", x.nn, escape_line(&k), escape_line(&item)));
            }
            seen.push((item, x.nn));
        }
    }
    let outs: Vec<String> = p.passes.values().filter_map(|x| x.close.as_ref().map(|c| s(c, "outcome"))).collect();
    if outs.len() >= 2 && outs[outs.len() - 2..].iter().all(|o| o != "passed") {
        f.push(format!("loop: the last two closed passes ended {} and {}", escape_line(&outs[outs.len() - 2]), escape_line(&outs[outs.len() - 1])));
    }
    if let Some(last) = p.events.last() {
        let h = now().saturating_sub(last.time) / 3600;
        if last.time > 0 && h >= stall_hours && p.halt.is_none() && p.passes.values().any(live) {
            f.push(format!("stalled: nothing has moved for {h} hours (entry {})", last.seq));
        }
    }
    for x in p.passes.values() {
        for d in drift(p, x) {
            f.push(match d.face {
                "04" => format!("drift: 05.{:02} was packed against face 04 entry {}; face 04 is now entry {}", x.nn, d.was, d.now),
                _ => format!("drift: 05.{:02} was packed against an older face 01 (now {})", x.nn, d.now),
            });
        }
    }
    for e in p.elevs.iter().filter(|e| e.answer.is_none()) {
        f.push(format!("unanswered: entry {} to {}: {}", e.seq, escape_line(&e.to), escape_line(&e.item)));
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::Pass;
    use serde_json::json;

    fn pack(issued: bool) -> Pass {
        let mut x = Pass {
            nn: 1,
            tail: "pack".into(),
            last_seq: 1,
            ..Default::default()
        };
        if issued {
            x.issue = Some(json!({"pass": 1}));
        }
        x
    }

    #[test]
    fn display_tail_splits_packed_and_ready() {
        assert_eq!(display_tail(&pack(false)), "packed");
        assert_eq!(display_tail(&pack(true)), "ready");
        let mut o = pack(false);
        o.tail = "open".into();
        assert_eq!(display_tail(&o), "open");
    }
}

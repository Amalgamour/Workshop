//! Page-set grant on the band door (D153). Sub-lead may draft, pack, issue, and publish-pack inside the set.

use crate::chars::escape_line;
use crate::log::Res;
use crate::page::{list, s, split_list, Page};
use crate::Args;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

/// Live assignment folded from the band door log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivePageSet {
    pub sub_lead: String,
    pub pages: Vec<String>,
    pub blanks: Vec<String>,
    pub blank_paths: Vec<String>,
    pub branch_prefix: String,
    pub set_ref: String,
}

/// Band head `…NN00` (not book `…0000`).
pub fn is_band_door(addr: &str) -> bool {
    let Some((_, page)) = addr.rsplit_once('.') else {
        return false;
    };
    if page.len() != 4 || !page.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let Ok(p) = page.parse::<u16>() else {
        return false;
    };
    p >= 100 && p % 100 == 0
}

pub fn book_addr(addr: &str) -> Option<String> {
    let (head, page) = addr.rsplit_once('.')?;
    if head.is_empty() || page.len() != 4 || !page.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let Ok(p) = page.parse::<u16>() else {
        return None;
    };
    if p < 100 {
        return None;
    }
    let bh = p - p % 100;
    Some(format!("{head}.{bh:04}"))
}

pub fn page_in_set(work: &Page, set: &ActivePageSet) -> bool {
    if set.pages.iter().any(|a| a == &work.addr) {
        return true;
    }
    work.from_set.is_some() && set.blanks.iter().any(|a| a == &work.addr)
}

pub fn load_door(root: &Path, work: &Page) -> Res<Option<Page>> {
    let Some(door_addr) = book_addr(&work.addr) else {
        return Ok(None);
    };
    if door_addr == work.addr {
        return Ok(None);
    }
    let dir = root.join("pages").join(&door_addr);
    if !dir.join("log.jsonl").is_file() {
        return Ok(None);
    }
    Ok(Some(Page::load(&dir)?))
}

pub fn active_set_for_work(root: &Path, work: &Page) -> Res<Option<ActivePageSet>> {
    let Some(door) = load_door(root, work)? else {
        return Ok(None);
    };
    Ok(door.page_set.clone())
}

pub fn live_set_for_sub_lead(root: &Path, who: &str) -> Res<Option<ActivePageSet>> {
    let pages = root.join("pages");
    let Ok(rd) = fs::read_dir(pages) else {
        return Ok(None);
    };
    for ent in rd.flatten() {
        let path = ent.path();
        if !path.join("log.jsonl").is_file() {
            continue;
        }
        let Ok(door) = Page::load(&path) else {
            continue;
        };
        if !is_band_door(&door.addr) {
            continue;
        }
        if let Some(set) = door.page_set.clone() {
            if set.sub_lead == who {
                return Ok(Some(set));
            }
        }
    }
    Ok(None)
}

pub fn is_set_sub_lead(root: &Path, work: &Page, who: &str) -> Res<bool> {
    let Some(set) = live_set_for_sub_lead(root, who)? else {
        return Ok(false);
    };
    Ok(page_in_set(work, &set))
}

/// Prime on the page, or the live set sub-lead for pages inside the set.
pub fn must_may_prime_work(root: &Path, work: &Page, who: &str, act: &str) -> Res<&'static str> {
    if who == work.prime {
        return Ok("prime");
    }
    if let Some(set) = live_set_for_sub_lead(root, who)? {
        if page_in_set(work, &set) {
            return Ok("delegate");
        }
        return Err(format!(
            "refused: page {} is outside the page-set granted to {}",
            escape_line(&work.addr),
            escape_line(who)
        ));
    }
    let sub = active_set_for_work(root, work)?
        .map(|s| s.sub_lead)
        .unwrap_or_else(|| "none".into());
    Err(format!(
        "refused: only the prime ({}) or the page-set sub-lead ({}) may {act} on this page, not {}",
        escape_line(&work.prime),
        escape_line(&sub),
        escape_line(who)
    ))
}

pub fn refuse_outside_set(root: &Path, work: &Page, who: &str, act: &str) -> Res<()> {
    if who == work.prime {
        return Ok(());
    }
    if is_set_sub_lead(root, work, who)? {
        return Ok(());
    }
    if let Some(set) = active_set_for_work(root, work)? {
        if set.sub_lead == who {
            return Err(format!(
                "refused: page {} is outside the page-set granted to {}",
                escape_line(&work.addr),
                escape_line(&who)
            ));
        }
    }
    Err(format!(
        "refused: only the prime ({}) may {act} here, not {}",
        escape_line(&work.prime),
        escape_line(who)
    ))
}

pub fn must_may_publish(root: &Path, work: &Page, who: &str) -> Res<()> {
    if who == work.prime {
        return Ok(());
    }
    if is_set_sub_lead(root, work, who)? {
        return Ok(());
    }
    Err(format!(
        "refused: only the prime ({}) or the set sub-lead may publish-pack for this page, not {}",
        escape_line(&work.prime),
        escape_line(who)
    ))
}

pub fn check_entry(actor: &str, role: &str, d: &Value) -> Res<()> {
    if d["revoke"].as_bool() == Some(true) {
        let reference = d["ref"].as_str().unwrap_or("").trim();
        if reference.is_empty() {
            return Err("refused: page-set revoke needs --ref".into());
        }
        return Ok(());
    }
    let sub = d["sub_lead"].as_str().unwrap_or("").trim();
    if sub.is_empty() {
        return Err("refused: page-set needs --sub-lead".into());
    }
    crate::chars::check_text(sub, "sub-lead")?;
    if d["ref"].as_str().unwrap_or("").trim().is_empty() {
        return Err("refused: page-set needs --ref".into());
    }
    if role != "prime" && role != "person" {
        return Err(format!(
            "refused: only the person or prime may assign a page-set, not {}",
            escape_line(actor)
        ));
    }
    let _ = list(&d["pages"]);
    let _ = list(&d["blanks"]);
    let _ = list(&d["blank_paths"]);
    Ok(())
}

pub fn fold(door: &mut Page, d: &Value) {
    if d["revoke"].as_bool() == Some(true) {
        door.page_set = None;
        return;
    }
    door.page_set = Some(ActivePageSet {
        sub_lead: s(d, "sub_lead"),
        pages: list(&d["pages"]),
        blanks: list(&d["blanks"]),
        blank_paths: list(&d["blank_paths"]),
        branch_prefix: s(d, "branch_prefix"),
        set_ref: s(d, "ref"),
    });
}

pub fn assign_set(p: &mut Page, a: &Args, who: &str) -> Res<()> {
    need(is_band_door(&p.addr), "refused: assign-set belongs on the band door page (…NN00)")?;
    let role = if who == p.person {
        "person"
    } else if who == p.prime {
        "prime"
    } else {
        return Err(format!(
            "refused: only the person ({}) or the prime ({}) may assign a page-set, not {}",
            escape_line(&p.person),
            escape_line(&p.prime),
            escape_line(who)
        ));
    };
    let reference = a.req("ref")?.trim();
    crate::chars::check_text(reference, "ref")?;
    if a.flag("revoke").is_some() {
        need(p.page_set.is_some(), "refused: no page-set is live to revoke")?;
        let data = json!({"revoke": true, "ref": reference});
        check_entry(who, role, &data)?;
        p.add(who, role, "page-set", data)?;
        println!("revoked the page-set on {}.", p.addr);
        return Ok(());
    }
    need(p.page_set.is_none(), "refused: a page-set is already live; revoke it first")?;
    let sub_lead = a.req("sub-lead")?.trim();
    crate::chars::check_text(sub_lead, "sub-lead")?;
    let pages = split_list(a.req("pages")?);
    need(!pages.is_empty(), "refused: page-set needs at least one page in --pages")?;
    for addr in &pages {
        crate::page::check_addr(addr)?;
    }
    let blanks = split_list(a.flag("blanks").unwrap_or(""));
    for addr in &blanks {
        crate::page::check_addr(addr)?;
    }
    let blank_paths = split_list(a.req("blank-paths")?);
    need(!blank_paths.is_empty(), "refused: page-set needs --blank-paths for init-blank grants")?;
    let branch_prefix = a.flag("branch-prefix").unwrap_or("");
    if !branch_prefix.is_empty() {
        crate::chars::check_text(branch_prefix, "branch-prefix")?;
    }
    let data = json!({
        "sub_lead": sub_lead,
        "pages": pages,
        "blanks": blanks,
        "blank_paths": blank_paths,
        "branch_prefix": branch_prefix,
        "ref": reference,
    });
    check_entry(who, role, &data)?;
    let n_pages = list(&data["pages"]).len();
    p.add(who, role, "page-set", data)?;
    println!("page-set on {} names sub-lead {} for {n_pages} page(s).", p.addr, escape_line(sub_lead));
    Ok(())
}

fn need(ok: bool, msg: &str) -> Res<()> {
    if ok {
        Ok(())
    } else {
        Err(msg.into())
    }
}
//! A pack-only delegate. The page Prime stays Prime.
//! The Prime, or one live delegate, may pack. The delegate may not close,
//! sign off, set prime, withdraw, grant, or publish-pack.

use crate::chars::{self, escape_line};
use crate::log::Res;
use crate::page::Page;
use crate::Args;
use serde_json::{json, Value};

/// True for the page Prime, or for the live pack-delegate. False for anyone else.
pub fn may_pack(p: &Page, who: &str) -> bool {
    !who.is_empty() && (who == p.prime || p.pack_delegate.as_deref() == Some(who))
}

/// The check `pack()` should use. Prime, page-set sub-lead, or pack-delegate may pack.
pub fn must_may_pack(p: &Page, root: &std::path::Path, who: &str) -> Res<()> {
    if who == p.prime {
        return Ok(());
    }
    if crate::page_set::is_set_sub_lead(root, p, who).unwrap_or(false) {
        return Ok(());
    }
    if may_pack(p, who) {
        return Ok(());
    }
    let live = p.pack_delegate.as_deref().unwrap_or("none");
    Err(format!(
        "refused: only the prime ({}) or the pack-delegate ({}) may pack, not {}",
        escape_line(&p.prime),
        escape_line(live),
        escape_line(who)
    ))
}

/// A live delegate who is not the Prime and not the person may not do `act`.
pub(crate) fn refuse_if_delegate(p: &Page, who: &str, act: &str) -> Res<()> {
    if p.pack_delegate.as_deref() == Some(who) && who != p.prime && who != p.person {
        return Err(format!(
            "refused: a pack-delegate ({}) may pack, and may not {act}",
            escape_line(who)
        ));
    }
    Ok(())
}

/// Replay rule for one `pack-delegate` entry. The past entry is not rewritten.
pub(crate) fn check_entry(p: &Page, actor: &str, d: &Value) -> Res<()> {
    if actor != p.person && actor != p.prime {
        return Err(format!(
            "refused: only the person ({}) or the prime ({}) may set a pack-delegate, not {}",
            escape_line(&p.person),
            escape_line(&p.prime),
            escape_line(actor)
        ));
    }
    let name = d["name"].as_str().unwrap_or("").trim();
    if name.is_empty() {
        return Err("refused: a pack-delegate needs a name".into());
    }
    if name != d["name"].as_str().unwrap_or("") {
        return Err("refused: a pack-delegate name must not start or end with a space".into());
    }
    chars::check_text(name, "name")?;
    let reference = d["ref"].as_str().unwrap_or("").trim();
    if reference.is_empty() {
        return Err("refused: a pack-delegate needs a ref".into());
    }
    if reference != d["ref"].as_str().unwrap_or("") {
        return Err("refused: a pack-delegate ref must not start or end with a space".into());
    }
    chars::check_text(reference, "ref")?;
    let revoke = match d.get("revoke") {
        None => false,
        Some(v) => v.as_bool().ok_or("refused: a pack-delegate revoke flag must be true or false")?,
    };
    if revoke {
        if p.pack_delegate.as_deref() != Some(name) {
            return Err(format!(
                "refused: {} is not the live pack-delegate",
                escape_line(name)
            ));
        }
        return Ok(());
    }
    if name == p.prime {
        return Err(format!(
            "refused: the prime ({}) already may pack; do not record the prime as a pack-delegate",
            escape_line(&p.prime)
        ));
    }
    if let Some(live) = p.pack_delegate.as_deref() {
        return Err(format!(
            "refused: pack-delegate {} is already live; revoke that name first",
            escape_line(live)
        ));
    }
    Ok(())
}

/// Fold one accepted `pack-delegate` entry. A revoke clears only the live name.
pub(crate) fn fold(p: &mut Page, d: &Value) {
    let name = d["name"].as_str().unwrap_or("").trim().to_string();
    let revoke = d.get("revoke").and_then(|v| v.as_bool()).unwrap_or(false);
    if revoke {
        if p.pack_delegate.as_deref() == Some(name.as_str()) {
            p.pack_delegate = None;
        }
    } else if !name.is_empty() {
        p.pack_delegate = Some(name);
    }
}

/// `wf set-pack-delegate <page> <name> --ref tNNNu [--revoke] --as <prime-or-person>`
pub fn set_pack_delegate(p: &mut Page, a: &Args, who: &str) -> Res<()> {
    let name = a.pos.get(1).map(|s| s.trim()).filter(|s| !s.is_empty()).ok_or("give the pack-delegate's name")?;
    chars::check_text(name, "name")?;
    let reference = a.req("ref")?.trim();
    if reference.is_empty() {
        return Err("missing --ref".into());
    }
    chars::check_text(reference, "ref")?;
    let revoke = a.flag("revoke").is_some();
    let data = json!({"name": name, "ref": reference, "revoke": revoke});
    check_entry(p, who, &data)?;
    // set-prime records the grant as role person, even when the prime runs it.
    p.add(who, "person", "pack-delegate", data)?;
    if revoke {
        println!(
            "ended pack-delegate {} on {}. {} stays prime.",
            escape_line(name),
            escape_line(&p.addr),
            escape_line(&p.prime)
        );
    } else {
        println!(
            "pack-delegate {} may pack {}. {} stays prime. A pack-delegate may not close or sign off.",
            escape_line(name),
            escape_line(&p.addr),
            escape_line(&p.prime)
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn page(name: &str) -> Page {
        let dir = std::env::temp_dir().join(format!("wf-pack-delegate-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let data = json!({
            "address": "90.50.10.0701",
            "title": "t",
            "person": "Matthew",
            "prime": "prima",
            "grant": ["src/"],
            "grant_ref": "t0701"
        });
        crate::log::append(&dir.join("log.jsonl"), "0", 1, "Matthew", "person", "init", data).unwrap();
        Page::load(&dir).unwrap()
    }

    fn args(v: &[&str]) -> Args {
        Args::parse(&v.iter().map(|s| (*s).to_string()).collect::<Vec<_>>())
    }

    fn grant(p: &mut Page, who: &str, name: &str) {
        let a = args(&["90.50.10.0701", name, "--ref", "t643u", "--as", who]);
        set_pack_delegate(p, &a, who).unwrap();
    }

    #[test]
    fn prime_may_pack_and_a_stranger_may_not() {
        let p = page("prime");
        assert!(may_pack(&p, "prima"));
        assert!(!may_pack(&p, "Codex"));
        assert!(!may_pack(&p, "bob"));
        assert!(!may_pack(&p, ""));
        assert!(p.pack_delegate.is_none());
        let _ = std::fs::remove_dir_all(&p.dir);
    }

    #[test]
    fn grant_lets_the_delegate_pack_and_prime_stays_prime() {
        let mut p = page("grant");
        grant(&mut p, "prima", "Codex");
        assert_eq!(p.prime, "prima");
        assert_eq!(p.pack_delegate.as_deref(), Some("Codex"));
        assert!(may_pack(&p, "prima"));
        assert!(may_pack(&p, "Codex"));
        assert!(!may_pack(&p, "bob"));
        let again = args(&["90.50.10.0701", "Ada", "--ref", "t644u", "--as", "prima"]);
        let err = set_pack_delegate(&mut p, &again, "prima").unwrap_err();
        assert!(err.contains("already live"), "{err}");
        assert_eq!(p.pack_delegate.as_deref(), Some("Codex"));
        let as_prime = args(&["90.50.10.0701", "prima", "--ref", "t640u", "--as", "Matthew"]);
        let err = set_pack_delegate(&mut p, &as_prime, "Matthew").unwrap_err();
        assert!(err.contains("already may pack"), "{err}");
        assert_eq!(p.prime, "prima");
        let _ = std::fs::remove_dir_all(&p.dir);
    }

    #[test]
    fn revoke_ends_the_delegate_and_keeps_the_grant_line() {
        let mut p = page("revoke");
        grant(&mut p, "Matthew", "Codex");
        let dir = p.dir.clone();
        let a = args(&["90.50.10.0701", "Codex", "--revoke", "--ref", "t645u", "--as", "prima"]);
        set_pack_delegate(&mut p, &a, "prima").unwrap();
        assert!(p.pack_delegate.is_none());
        assert!(may_pack(&p, "prima"));
        assert!(!may_pack(&p, "Codex"));
        assert_eq!(p.prime, "prima");
        let log = std::fs::read_to_string(dir.join("log.jsonl")).unwrap();
        let lines: Vec<&str> = log.lines().filter(|l| l.contains("\"kind\":\"pack-delegate\"")).collect();
        assert_eq!(lines.len(), 2, "{log}");
        assert!(lines[0].contains("\"revoke\":false"), "{log}");
        assert!(lines[1].contains("\"revoke\":true"), "{log}");
        assert!(!log.lines().any(|l| l.contains("\"kind\":\"prime\"")));
        let _ = std::fs::remove_dir_all(&p.dir);
    }

    #[test]
    fn stranger_cannot_grant_or_revoke() {
        let mut p = page("stranger");
        let a = args(&["90.50.10.0701", "Codex", "--ref", "t643u", "--as", "bob"]);
        let err = set_pack_delegate(&mut p, &a, "bob").unwrap_err();
        assert!(err.contains("only the person"), "{err}");
        assert!(p.pack_delegate.is_none());
        assert_eq!(std::fs::read_to_string(p.log_path()).unwrap().lines().count(), 1);
        grant(&mut p, "prima", "Codex");
        let a = args(&["90.50.10.0701", "Codex", "--revoke", "--ref", "t645u", "--as", "bob"]);
        let err = set_pack_delegate(&mut p, &a, "bob").unwrap_err();
        assert!(err.contains("only the person"), "{err}");
        assert_eq!(p.pack_delegate.as_deref(), Some("Codex"));
        let a = args(&["90.50.10.0701", "Codex", "--as", "prima"]);
        let err = set_pack_delegate(&mut p, &a, "prima").unwrap_err();
        assert!(err.contains("missing --ref") || err.contains("needs a ref"), "{err}");
        let _ = std::fs::remove_dir_all(&p.dir);
    }

    #[test]
    fn delegate_is_refused_for_signoff_close_set_prime_withdraw_grant_and_publish_pack() {
        let mut p = page("powers");
        grant(&mut p, "prima", "Codex");
        for act in ["signoff", "close", "set-prime", "withdraw", "grant", "publish-pack"] {
            let err = refuse_if_delegate(&p, "Codex", act).unwrap_err();
            assert!(err.contains("may not") && err.contains(act), "{act}: {err}");
            assert!(refuse_if_delegate(&p, "prima", act).is_ok(), "{act}");
            assert!(refuse_if_delegate(&p, "Matthew", act).is_ok(), "{act}");
            assert!(refuse_if_delegate(&p, "bob", act).is_ok(), "{act}");
        }
        assert_eq!(p.prime, "prima");
        let _ = std::fs::remove_dir_all(&p.dir);
    }

    #[test]
    fn grant_reloads_and_a_page_with_no_entry_still_loads() {
        let mut p = page("reload");
        grant(&mut p, "prima", "Codex");
        let again = Page::load(&p.dir).unwrap();
        assert_eq!(again.prime, "prima");
        assert_eq!(again.pack_delegate.as_deref(), Some("Codex"));
        assert!(may_pack(&again, "Codex"));
        assert!(may_pack(&again, "prima"));
        assert!(!may_pack(&again, "bob"));
        let old = page("old-log");
        assert!(Page::load(&old.dir).is_ok());
        assert!(old.pack_delegate.is_none());
        assert!(may_pack(&old, "prima"));
        assert!(!may_pack(&old, "Codex"));
        let _ = std::fs::remove_dir_all(&p.dir);
        let _ = std::fs::remove_dir_all(&old.dir);
    }

    #[test]
    fn a_forged_delegate_by_a_stranger_does_not_load() {
        let p = page("forge");
        let data = json!({"name": "Codex", "ref": "t643u", "revoke": false});
        crate::log::append(&p.log_path(), &p.head, 2, "bob", "person", "pack-delegate", data).unwrap();
        let err = match Page::load(&p.dir) {
            Err(e) => e,
            Ok(_) => panic!("a forged pack-delegate loaded"),
        };
        assert!(err.contains("only the person"), "{err}");
        assert!(err.contains("cannot be read"), "{err}");
        let _ = std::fs::remove_dir_all(&p.dir);
    }
}

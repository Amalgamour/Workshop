mod common;

use common::{Env, PG};

fn load(e: &Env) -> workstation::page::Page {
    workstation::page::Page::load(&e.page()).unwrap()
}

#[test]
fn help_names_pack_delegate_and_says_no_close() {
    let e = Env::new("help-del");
    let help = e.ok(&["help"]);
    assert!(help.contains("set-pack-delegate <page> <name> --ref tNNNu [--revoke]"), "{help}");
    assert!(help.contains("prime or a pack-delegate"), "{help}");
    assert!(help.contains("may not close or sign off"), "{help}");
    assert!(help.contains("a pack-delegate may not"), "{help}");
}

#[test]
fn prime_still_packs() {
    let e = Env::ready("prime-packs");
    e.draft("src/a.rs", "cargo --version");
    let out = e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    assert!(out.contains("PROMPT") || e.log().contains("\"kind\":\"pack\""), "{out}");
    assert!(e.log().contains("\"kind\":\"pack\""));
    let p = load(&e);
    assert_eq!(p.prime, "pri");
    assert!(workstation::pack_delegate::may_pack(&p, "pri"));
    assert!(!workstation::pack_delegate::may_pack(&p, "bob"));
    e.held_no("05", "bob", &["pack", PG, "1", "--as", "bob"], "only the prime");
}

#[test]
fn grant_revoke_and_stranger_refused() {
    let e = Env::ready("grant-del");
    e.no(&["set-pack-delegate", PG, "Codex", "--as", "pri"], "missing --ref");
    e.no(&["set-pack-delegate", PG, "Codex", "--ref", "t643u", "--as", "bob"], "only the person");
    assert!(load(&e).pack_delegate.is_none());
    let out = e.ok(&["set-pack-delegate", PG, "Codex", "--ref", "t643u", "--as", "pri"]);
    assert!(out.contains("may not close or sign off"), "{out}");
    assert!(out.contains("stays prime"), "{out}");
    let p = load(&e);
    assert_eq!(p.prime, "pri");
    assert_eq!(p.pack_delegate.as_deref(), Some("Codex"));
    assert!(workstation::pack_delegate::may_pack(&p, "Codex"));
    assert!(workstation::pack_delegate::may_pack(&p, "pri"));
    assert!(!workstation::pack_delegate::may_pack(&p, "bob"));
    e.no(&["set-pack-delegate", PG, "Ada", "--ref", "t644u", "--as", "Codex"], "only the person");
    let end = e.ok(&["set-pack-delegate", PG, "Codex", "--revoke", "--ref", "t645u", "--as", "mat"]);
    assert!(end.contains("ended pack-delegate"), "{end}");
    let p = load(&e);
    assert!(p.pack_delegate.is_none());
    assert_eq!(p.prime, "pri");
    assert!(!workstation::pack_delegate::may_pack(&p, "Codex"));
    assert!(workstation::pack_delegate::may_pack(&p, "pri"));
    let log = e.log();
    let lines: Vec<&str> = log.lines().filter(|l| l.contains("\"kind\":\"pack-delegate\"")).collect();
    assert_eq!(lines.len(), 2, "{log}");
    assert!(lines[0].contains("\"revoke\":false"), "{log}");
    assert!(lines[1].contains("\"revoke\":true"), "{log}");
    assert!(!log.lines().any(|l| l.contains("\"kind\":\"prime\"")), "{log}");
}

#[test]
fn delegate_may_pack_and_cannot_signoff_close_set_prime_withdraw_grant_or_publish_pack() {
    let e = Env::ready("powers-del");
    e.draft("src/a.rs", "cargo --version");
    e.ok(&["set-pack-delegate", PG, "Codex", "--ref", "t643u", "--as", "pri"]);
    let p = load(&e);
    assert!(workstation::pack_delegate::may_pack(&p, "Codex"));
    assert!(!workstation::pack_delegate::may_pack(&p, "bob"));
    assert_eq!(p.prime, "pri");
    let out = e.held("05", "Codex", &["pack", PG, "1", "--as", "Codex"]);
    assert!(out.contains("PROMPT") || e.log().contains("\"kind\":\"pack\""), "{out}");
    assert!(e.log().contains("\"kind\":\"pack\""));
    e.held_no("05", "bob", &["pack", PG, "1", "--as", "bob"], "only the prime");
    e.no(&["signoff", PG, "1", "--outcome", "passed", "--as", "Codex"], "may not signoff");
    e.no(&["close", PG, "1", "--as", "Codex"], "may not close");
    e.no(&["set-prime", PG, "Codex", "--ref", "t640u", "--as", "Codex"], "may not set-prime");
    e.no(&["withdraw", PG, "1", "--why", "delegate must not (t643u)", "--as", "Codex"], "may not withdraw");
    e.no(&["grant", PG, "--paths", "tests/", "--ref", "t301u", "--as", "Codex"], "may not grant");
    e.no(&["publish-pack", PG, "1", "--as", "Codex"], "may not publish-pack");
    let p = load(&e);
    assert_eq!(p.prime, "pri");
    assert_eq!(p.pack_delegate.as_deref(), Some("Codex"));
    assert!(workstation::pack_delegate::may_pack(&p, "pri"));
}

#[test]
fn page_0701_prima_stays_prime_codex_may_pack_and_cannot_close() {
    let e = Env::new("p0701");
    let page = "90.50.10.0701";
    e.ok(&[
        "init-page",
        page,
        "--title",
        "0701 lab",
        "--person",
        "Matthew",
        "--prime",
        "prima",
        "--grant",
        "src/",
        "--grant-ref",
        "t0701",
        "--as",
        "Matthew",
    ]);
    let out = e.ok(&["set-pack-delegate", page, "Codex", "--ref", "t643u", "--as", "prima"]);
    assert!(out.contains("stays prime"), "{out}");
    assert!(out.contains("may not close or sign off"), "{out}");
    let dir = e.root.join("pages").join(page);
    let p = workstation::page::Page::load(&dir).unwrap();
    assert_eq!(p.prime, "prima");
    assert_eq!(p.person, "Matthew");
    assert_eq!(p.pack_delegate.as_deref(), Some("Codex"));
    assert!(workstation::pack_delegate::may_pack(&p, "prima"));
    assert!(workstation::pack_delegate::may_pack(&p, "Codex"));
    assert!(!workstation::pack_delegate::may_pack(&p, "bob"));
    e.no(&["close", page, "1", "--as", "Codex"], "may not close");
    e.no(&["signoff", page, "1", "--outcome", "passed", "--as", "Codex"], "may not signoff");
    e.no(&["set-prime", page, "Codex", "--ref", "t640u", "--as", "Codex"], "may not set-prime");
    e.no(&["withdraw", page, "1", "--why", "not the prime (t643u)", "--as", "Codex"], "may not withdraw");
    e.no(&["grant", page, "--paths", "tests/", "--ref", "t301u", "--as", "Codex"], "may not grant");
    e.no(&["publish-pack", page, "--as", "Codex"], "may not publish-pack");
    let p = workstation::page::Page::load(&dir).unwrap();
    assert_eq!(p.prime, "prima");
    assert_eq!(p.pack_delegate.as_deref(), Some("Codex"));
    assert!(!p.events.iter().any(|ev| ev.kind == "prime"));
}

#[test]
fn a_page_with_no_delegate_entry_still_loads() {
    let e = Env::ready("no-del");
    let p = load(&e);
    assert!(p.pack_delegate.is_none());
    assert_eq!(p.prime, "pri");
    assert!(workstation::pack_delegate::may_pack(&p, "pri"));
    assert!(!workstation::pack_delegate::may_pack(&p, "Codex"));
    assert!(e.log().lines().all(|l| !l.contains("\"kind\":\"pack-delegate\"")));
}

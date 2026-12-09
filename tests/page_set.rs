//! Page-set grant on the band door (0447-05.05).

mod common;

use common::Env;
use std::fs;
use std::process::Command;
use wf::page::Page;

const DOOR: &str = "90.50.10.0400";
const WORK: &str = "90.50.10.0401";
const BLANK: &str = "90.50.10.0402";
const OUT: &str = "10.10.10.0403";
const SUB: &str = "SubLead";
const PRI: &str = "Prima";

fn packs_checkout(e: &Env) {
    let root = &e.root;
    let git_cfg = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let o = Command::new("git")
        .current_dir(root)
        .args(git_cfg)
        .args(["init", "-q", "-b", "packs"])
        .output()
        .unwrap();
    assert!(o.status.success(), "init: {}", String::from_utf8_lossy(&o.stderr));
    Command::new("git")
        .current_dir(root)
        .args(git_cfg)
        .args(["add", "pages"])
        .status()
        .unwrap();
    Command::new("git")
        .current_dir(root)
        .args(git_cfg)
        .args(["commit", "-q", "-m", "pages"])
        .status()
        .unwrap();
    let bare = root.join("packs-remote.git");
    Command::new("git")
        .args(["init", "--bare", "-q", bare.to_str().unwrap()])
        .status()
        .unwrap();
    Command::new("git")
        .current_dir(root)
        .args(git_cfg)
        .args(["remote", "add", "origin", bare.to_str().unwrap()])
        .status()
        .unwrap();
    Command::new("git")
        .current_dir(root)
        .args(git_cfg)
        .args(["push", "-q", "origin", "HEAD:refs/heads/packs"])
        .status()
        .unwrap();
}

fn sync_band_door(e: &Env) {
    e.ok(&["verify", DOOR, "--fix"]);
}

fn door_init(e: &Env) {
    e.ok(&[
        "init-page",
        DOOR,
        "--title",
        "door",
        "--person",
        "mat",
        "--prime",
        PRI,
        "--grant",
        "src/",
        "--grant-ref",
        "t0",
        "--system",
        "--system-ref",
        "tdoor",
        "--as",
        "mat",
    ]);
}

fn work_ready(e: &Env, addr: &str, sync_door: bool) {
    e.ok(&[
        "init-page",
        addr,
        "--title",
        "work",
        "--person",
        "mat",
        "--prime",
        PRI,
        "--grant",
        "src/",
        "--grant-ref",
        "t1",
        "--as",
        "mat",
    ]);
    held_addr(
        e,
        addr,
        "04",
        PRI,
        &[
            "face-write",
            addr,
            "04",
            "--section",
            "goals",
            "--text",
            "a works",
            "--as",
            PRI,
        ],
    );
    e.ok(&["lockout", addr, "01", "--reason", "work", "--as", PRI]);
    e.ok(&[
        "face-write",
        addr,
        "01",
        "--text",
        "Goal: a.\nDone when: checks pass.",
        "--as",
        PRI,
    ]);
    e.ok(&["face-write", addr, "06", "--text", "read 04", "--as", PRI]);
    e.ok(&["release", addr, "--as", PRI]);
    if sync_door {
        sync_band_door(e);
    }
}

fn assign_live(e: &Env) {
    held_addr(
        e,
        DOOR,
        "04",
        PRI,
        &[
            "assign-set",
            DOOR,
            "--sub-lead",
            SUB,
            "--pages",
            WORK,
            "--blanks",
            BLANK,
            "--blank-paths",
            "src/",
            "--ref",
            "tset",
            "--as",
            PRI,
        ],
    );
}

fn write_pack(e: &Env, addr: &str) -> String {
    let f = e.root.join("pack.txt");
    fs::write(
        &f,
        "repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: b must change\ndone-when: checks pass.\n",
    )
    .unwrap();
    held_addr(
        e,
        addr,
        "04",
        PRI,
        &[
            "draft",
            addr,
            "--file",
            f.to_str().unwrap(),
            "--as",
            PRI,
        ],
    );
    f.to_str().unwrap().to_string()
}

fn page_dir(e: &Env, addr: &str) -> std::path::PathBuf {
    e.root.join("pages").join(addr)
}

fn held_addr(e: &Env, addr: &str, face: &str, who: &str, cmd: &[&str]) -> String {
    e.ok(&["lockout", addr, face, "--reason", "work", "--as", who]);
    let out = e.ok(cmd);
    e.ok(&["release", addr, "--as", who]);
    out
}

fn held_no_addr(e: &Env, addr: &str, face: &str, who: &str, cmd: &[&str], want: &str) {
    e.ok(&["lockout", addr, face, "--reason", "work", "--as", who]);
    e.no(cmd, want);
    e.ok(&["release", addr, "--as", who]);
}

#[test]
fn assign_set_and_revoke() {
    let e = Env::new("set-revoke");
    door_init(&e);
    work_ready(&e, WORK, true);
    assign_live(&e);
    let door = Page::load(&page_dir(&e, DOOR)).unwrap();
    assert_eq!(door.page_set.as_ref().unwrap().sub_lead, SUB);
    held_addr(
        &e,
        DOOR,
        "04",
        PRI,
        &[
            "assign-set",
            DOOR,
            "--revoke",
            "--ref",
            "trevoke",
            "--as",
            PRI,
        ],
    );
    let door = Page::load(&page_dir(&e, DOOR)).unwrap();
    assert!(door.page_set.is_none());
    let log = fs::read_to_string(page_dir(&e, DOOR).join("log.jsonl")).unwrap();
    assert!(log.contains("\"kind\":\"page-set\"") && log.contains("\"revoke\":true"), "{log}");
}

#[test]
fn init_blank_listed_ok() {
    let e = Env::new("init-blank");
    door_init(&e);
    assign_live(&e);
    e.ok(&["init-blank", BLANK, "--title", "blank page", "--as", SUB]);
    let p = Page::load(&page_dir(&e, BLANK)).unwrap();
    assert_eq!(p.prime, PRI);
    assert_eq!(p.from_set.as_deref(), Some(DOOR));
}

#[test]
fn init_blank_unlisted_refused() {
    let e = Env::new("init-unlisted");
    door_init(&e);
    assign_live(&e);
    e.no(
        &["init-blank", "90.50.10.0499", "--as", SUB],
        "not a listed blank",
    );
}

#[test]
fn sublead_draft_outside_set_refused() {
    let e = Env::new("draft-out");
    door_init(&e);
    work_ready(&e, WORK, true);
    assign_live(&e);
    work_ready(&e, OUT, false);
    let f = e.root.join("pack-out.txt");
    fs::write(
        &f,
        "repo: game\nstart: main\noutcome: x\nw01: x\nmay touch: src/a.rs\nchecks: true\nstop if: x\ndone-when: x\n",
    )
    .unwrap();
    held_no_addr(
        &e,
        OUT,
        "04",
        SUB,
        &[
            "draft",
            OUT,
            "--file",
            f.to_str().unwrap(),
            "--as",
            SUB,
        ],
        "outside the page-set",
    );
}

#[test]
fn sublead_draft_pack_issue_inside_ok() {
    let e = Env::new("set-inside");
    door_init(&e);
    work_ready(&e, WORK, true);
    assign_live(&e);
    write_pack(&e, WORK);
    held_addr(&e, WORK, "05", SUB, &["pack", WORK, "1", "--as", SUB]);
    let log = fs::read_to_string(page_dir(&e, WORK).join("log.jsonl")).unwrap();
    assert!(
        log.contains("\"kind\":\"pack\"") && log.contains("\"role\":\"delegate\""),
        "{log}"
    );
    held_addr(&e, WORK, "05", SUB, &["issue", WORK, "1", "--as", SUB]);
}

#[test]
fn publish_pack_set_sublead_ok() {
    let e = Env::new("pub-sub");
    door_init(&e);
    work_ready(&e, WORK, true);
    assign_live(&e);
    write_pack(&e, WORK);
    held_addr(&e, WORK, "05", PRI, &["pack", WORK, "1", "--as", PRI]);
    packs_checkout(&e);
    let out = e.ok(&["publish-pack", WORK, "1", "--as", SUB]);
    assert!(out.contains("published"), "{out}");
}

#[test]
fn publish_pack_outside_set_refused() {
    let e = Env::new("pub-out");
    door_init(&e);
    work_ready(&e, WORK, true);
    assign_live(&e);
    write_pack(&e, WORK);
    held_addr(&e, WORK, "05", PRI, &["pack", WORK, "1", "--as", PRI]);
    packs_checkout(&e);
    e.no(&["publish-pack", WORK, "1", "--as", "stranger"], "only the prime");
}

#[test]
fn sublead_issue_outside_set_refused() {
    let e = Env::new("issue-out");
    door_init(&e);
    work_ready(&e, WORK, true);
    assign_live(&e);
    work_ready(&e, OUT, false);
    write_pack(&e, OUT);
    held_addr(&e, OUT, "05", PRI, &["pack", OUT, "1", "--as", PRI]);
    held_no_addr(
        &e,
        OUT,
        "05",
        SUB,
        &["issue", OUT, "1", "--as", SUB],
        "outside the page-set",
    );
}

#[test]
fn sublead_pack_logs_delegate_role() {
    let e = Env::new("deleg-pack");
    door_init(&e);
    work_ready(&e, WORK, true);
    assign_live(&e);
    write_pack(&e, WORK);
    held_addr(&e, WORK, "05", SUB, &["pack", WORK, "1", "--as", SUB]);
    let log = fs::read_to_string(page_dir(&e, WORK).join("log.jsonl")).unwrap();
    assert!(log.lines().any(|l| l.contains("\"kind\":\"pack\"") && l.contains("\"role\":\"delegate\"")), "{log}");
}

#[test]
fn close_still_prime_only() {
    let e = Env::new("close-set");
    door_init(&e);
    work_ready(&e, WORK, true);
    assign_live(&e);
    write_pack(&e, WORK);
    held_addr(&e, WORK, "05", SUB, &["pack", WORK, "1", "--as", SUB]);
    held_addr(&e, WORK, "05", SUB, &["issue", WORK, "1", "--as", SUB]);
    held_no_addr(
        &e,
        WORK,
        "05",
        SUB,
        &["claim", WORK, "1", "--as", SUB],
        "sub-lead may not claim",
    );
    held_addr(&e, WORK, "05", "bob", &["claim", WORK, "1", "--as", "bob"]);
    let name = format!("{WORK}.05.01");
    e.git(&["checkout", "-q", "-B", &format!("pass/{name}"), "main"]);
    fs::write(e.root.join("game/src/a.rs"), "a = 2\n").unwrap();
    fs::create_dir_all(e.root.join("game/.workshop/returns")).unwrap();
    let hash = {
        let prompt = fs::read_to_string(page_dir(&e, WORK).join("05.01/PROMPT.md")).unwrap();
        prompt
            .lines()
            .find_map(|l| l.strip_prefix("Pack hash: "))
            .unwrap()
            .split(' ')
            .next()
            .unwrap()
            .to_string()
    };
    fs::write(
        e.root.join(format!("game/.workshop/returns/{name}.md")),
        format!(
            "pack: {hash}\ndone: a\nchanged: src/a.rs\nnoticed: none\nw01:\n  why: t\n  status: done\n  did: a\n  issues: none\npack review: none\nproof: t\ndesign review: t\nnot done: none\nunprompted: none\noverflow: none\n"
        ),
    )
    .unwrap();
    e.git(&["add", "-A"]);
    e.git(&["commit", "-q", "-m", "work"]);
    let sha = e.git(&["rev-parse", "HEAD"]);
    e.git(&["checkout", "-q", "main"]);
    let file = format!(".workshop/returns/{name}.md");
    held_addr(
        &e,
        WORK,
        "05",
        "bob",
        &[
            "return",
            WORK,
            "1",
            "--branch",
            &format!("pass/{name}"),
            "--commit",
            &sha,
            "--file",
            &file,
            "--as",
            "bob",
        ],
    );
    held_addr(&e, WORK, "05", "cat", &["check", WORK, "1", "--as", "cat"]);
    held_addr(
        &e,
        WORK,
        "05",
        PRI,
        &["signoff", WORK, "1", "--outcome", "passed", "--as", PRI],
    );
    held_no_addr(
        &e,
        WORK,
        "05",
        SUB,
        &["close", WORK, "1", "--as", SUB],
        "only the prime",
    );
    held_addr(&e, WORK, "05", PRI, &["close", WORK, "1", "--as", PRI]);
    let log = fs::read_to_string(page_dir(&e, WORK).join("log.jsonl")).unwrap();
    assert!(log.contains("\"kind\":\"close\"") && log.contains("\"role\":\"prime\""), "{log}");
}

fn setup_packed_issued(name: &str) -> Env {
    let e = Env::new(name);
    door_init(&e);
    work_ready(&e, WORK, true);
    assign_live(&e);
    write_pack(&e, WORK);
    held_addr(&e, WORK, "05", SUB, &["pack", WORK, "1", "--as", SUB]);
    held_addr(&e, WORK, "05", SUB, &["issue", WORK, "1", "--as", SUB]);
    e
}

#[test]
fn sublead_cannot_claim_in_own_set() {
    let e = setup_packed_issued("claim-ban");
    held_no_addr(
        &e,
        WORK,
        "05",
        SUB,
        &["claim", WORK, "1", "--as", SUB],
        "sub-lead may not claim",
    );
}

#[test]
fn ordinary_builder_claim_ok() {
    let e = setup_packed_issued("bob-claim");
    held_addr(&e, WORK, "05", "bob", &["claim", WORK, "1", "--as", "bob"]);
    let p = Page::load(&page_dir(&e, WORK)).unwrap();
    assert_eq!(p.pass(1).unwrap().claim.as_deref(), Some("bob"));
}

#[test]
fn sublead_cannot_check_own_issue() {
    let e = setup_packed_issued("sub-no-check");
    held_addr(&e, WORK, "05", "bob", &["claim", WORK, "1", "--as", "bob"]);
    let name = format!("{WORK}.05.01");
    e.git(&["checkout", "-q", "-B", &format!("pass/{name}"), "main"]);
    fs::write(e.root.join("game/src/a.rs"), "a = 2\n").unwrap();
    fs::create_dir_all(e.root.join("game/.workshop/returns")).unwrap();
    let hash = {
        let prompt = fs::read_to_string(page_dir(&e, WORK).join("05.01/PROMPT.md")).unwrap();
        prompt
            .lines()
            .find_map(|l| l.strip_prefix("Pack hash: "))
            .unwrap()
            .split(' ')
            .next()
            .unwrap()
            .to_string()
    };
    fs::write(
        e.root.join(format!("game/.workshop/returns/{name}.md")),
        format!(
            "pack: {hash}\ndone: a\nchanged: src/a.rs\nnoticed: none\nw01:\n  why: t\n  status: done\n  did: a\n  issues: none\npack review: none\nproof: t\ndesign review: t\nnot done: none\nunprompted: none\noverflow: none\n"
        ),
    )
    .unwrap();
    e.git(&["add", "-A"]);
    e.git(&["commit", "-q", "-m", "work"]);
    let sha = e.git(&["rev-parse", "HEAD"]);
    e.git(&["checkout", "-q", "main"]);
    held_addr(
        &e,
        WORK,
        "05",
        "bob",
        &[
            "return",
            WORK,
            "1",
            "--branch",
            &format!("pass/{name}"),
            "--commit",
            &sha,
            "--file",
            &format!(".workshop/returns/{name}.md"),
            "--as",
            "bob",
        ],
    );
    held_no_addr(
        &e,
        WORK,
        "05",
        SUB,
        &["check", WORK, "1", "--as", SUB],
        "issuing sub-lead may not check",
    );
}

#[test]
fn other_checker_still_ok() {
    let e = setup_packed_issued("cat-check");
    held_addr(&e, WORK, "05", "bob", &["claim", WORK, "1", "--as", "bob"]);
    let name = format!("{WORK}.05.01");
    e.git(&["checkout", "-q", "-B", &format!("pass/{name}"), "main"]);
    fs::write(e.root.join("game/src/a.rs"), "a = 2\n").unwrap();
    fs::create_dir_all(e.root.join("game/.workshop/returns")).unwrap();
    let hash = {
        let prompt = fs::read_to_string(page_dir(&e, WORK).join("05.01/PROMPT.md")).unwrap();
        prompt
            .lines()
            .find_map(|l| l.strip_prefix("Pack hash: "))
            .unwrap()
            .split(' ')
            .next()
            .unwrap()
            .to_string()
    };
    fs::write(
        e.root.join(format!("game/.workshop/returns/{name}.md")),
        format!(
            "pack: {hash}\ndone: a\nchanged: src/a.rs\nnoticed: none\nw01:\n  why: t\n  status: done\n  did: a\n  issues: none\npack review: none\nproof: t\ndesign review: t\nnot done: none\nunprompted: none\noverflow: none\n"
        ),
    )
    .unwrap();
    e.git(&["add", "-A"]);
    e.git(&["commit", "-q", "-m", "work"]);
    let sha = e.git(&["rev-parse", "HEAD"]);
    e.git(&["checkout", "-q", "main"]);
    held_addr(
        &e,
        WORK,
        "05",
        "bob",
        &[
            "return",
            WORK,
            "1",
            "--branch",
            &format!("pass/{name}"),
            "--commit",
            &sha,
            "--file",
            &format!(".workshop/returns/{name}.md"),
            "--as",
            "bob",
        ],
    );
    held_addr(&e, WORK, "05", "cat", &["check", WORK, "1", "--as", "cat"]);
}

/// D160: unclaim is Prime-only; set sub-lead has no proxy.
#[test]
fn unclaim_refuses_set_sublead() {
    let e = Env::new("unclaim-sub");
    door_init(&e);
    work_ready(&e, WORK, true);
    assign_live(&e);
    write_pack(&e, WORK);
    held_addr(&e, WORK, "05", PRI, &["pack", WORK, "1", "--as", PRI]);
    held_addr(&e, WORK, "05", PRI, &["issue", WORK, "1", "--as", PRI]);
    held_addr(&e, WORK, "05", "bob", &["claim", WORK, "1", "--as", "bob"]);
    held_no_addr(
        &e,
        WORK,
        "05",
        SUB,
        &["unclaim", WORK, "1", "--why", "stuck (t1)", "--as", SUB],
        "only the prime",
    );
    let p = Page::load(&page_dir(&e, WORK)).unwrap();
    assert_eq!(p.pass(1).unwrap().claim.as_deref(), Some("bob"));
}
mod common;

use common::{add_held, Env, PG};
use std::fs;

/// A version 5 return with why, status, did, issues, and pack review is accepted.
#[test]
fn v5_return_with_why_status_did_issues_and_pack_review_is_accepted() {
    let e = Env::ready("yf-ok");
    open_one(&e, "w01: set a to 2");
    let printed = fs::read_to_string(e.page().join("05.01/RETURN-TEMPLATE.md")).unwrap();
    assert!(printed.contains("why:"), "{printed}");
    assert!(printed.contains("status:"), "{printed}");
    assert!(printed.contains("did:"), "{printed}");
    assert!(printed.contains("issues:"), "{printed}");
    let review = printed.find("pack review:").expect("pack review");
    let proof = printed.find("proof:").expect("proof");
    assert!(review < proof, "{printed}");
    let hash = pack_hash(&e);
    let jobs = block(
        "w01",
        "The job exists so the return records the reason before the status.",
        "done",
        "src/a.rs",
        "none",
    );
    let sha = commit_return(&e, &body(&hash, &jobs, Some("the why matches the ask")));
    let (ok, out) = e.ret(1, &sha, "bob");
    assert!(ok, "{out}");
    let log = e.log();
    assert!(log.contains("\"kind\":\"return\""), "{log}");
    assert!(log.contains("done why:"), "{log}");
}

/// A version 5 why-block with no why is refused, and the log records return-refused.
#[test]
fn v5_return_missing_why_is_refused_and_logged() {
    let e = Env::ready("yf-nowhy");
    open_one(&e, "w01: set a to 2");
    let hash = pack_hash(&e);
    let jobs = "w01:\n  status: done\n  did: src/a.rs\n  issues: none\n";
    let sha = commit_return(&e, &body(&hash, jobs, Some("no why on the job")));
    let (ok, out) = e.ret(1, &sha, "bob");
    assert!(!ok, "{out}");
    assert!(out.contains("has no 'why:'"), "{out}");
    assert!(!out.contains("must start with done, need or blocked"), "{out}");
    assert!(out.contains("return refused (recorded)"), "{out}");
    assert!(e.log().contains("\"kind\":\"return-refused\""), "{}", e.log());
}

/// A version 4 pack still accepts the old first-word job line.
#[test]
fn v4_return_in_the_old_shape_is_accepted() {
    let e = Env::ready("yf-v4");
    open_old(&e, "4");
    let hash = "hash-4";
    let body = format!(
        "pack: {hash}\ndone: set a\nchanged: modify src/a.rs\nnoticed: none\nw01: done - a is 2\nproof: tests\ndesign review: docs/AXIOMS.md and docs/DESIGN.md match\nnot done: none\nunprompted: none\noverflow: none\n"
    );
    let sha = commit_return(&e, &body);
    let (ok, out) = e.ret(1, &sha, "bob");
    assert!(ok, "{out}");
    assert!(e.log().contains("\"kind\":\"return\""), "{}", e.log());
}

/// A declined job is not done. Check still passes. A passed signoff without cards is refused.
#[test]
fn declined_job_is_not_done_and_blocks_passed_signoff() {
    let e = Env::ready("yf-decline");
    open_one(&e, "w01: set a to 2");
    let hash = pack_hash(&e);
    let jobs = block("w01", "The ask is incomplete, so the job should not be forced.", "declined", "none", "the task is bad");
    let sha = commit_return(&e, &body(&hash, &jobs, Some("declined the bad ask")));
    assert!(e.ret(1, &sha, "bob").0, "return");
    let out = e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
    assert!(out.contains("check 05.01: pass"), "{out}");
    assert!(out.contains("jobs not done: w01"), "{out}");
    e.held_no(
        "05",
        "pri",
        &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"],
        "jobs not done: w01",
    );
}

/// Prime may pass a declined job only with --cards and --note. The card word is carried.
#[test]
fn passed_signoff_of_a_declined_job_allows_cards_and_note() {
    let e = Env::ready("yf-cards");
    open_one(&e, "w01: set a to 2");
    let hash = pack_hash(&e);
    let jobs = block("w01", "The ask is incomplete, so the job should not be forced.", "declined", "none", "the task is bad");
    let sha = commit_return(&e, &body(&hash, &jobs, Some("declined the bad ask")));
    assert!(e.ret(1, &sha, "bob").0, "return");
    e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
    e.held_no(
        "05",
        "pri",
        &["signoff", PG, "1", "--outcome", "passed", "--cards", "w01=carried", "--as", "pri"],
        "--note needs a reason and a (ref)",
    );
    e.held(
        "05",
        "pri",
        &[
            "signoff",
            PG,
            "1",
            "--outcome",
            "passed",
            "--cards",
            "w01=carried",
            "--note",
            "carry the bad ask (t638u)",
            "--as",
            "pri",
        ],
    );
    let log = e.log();
    assert!(log.contains("\"w01\":\"carried\""), "{log}");
    assert!(log.contains("carry the bad ask (t638u)"), "{log}");
}

/// A why-block return with no pack review is refused.
#[test]
fn pack_review_missing_refuses_the_return() {
    let e = Env::ready("yf-nopack");
    open_one(&e, "w01: set a to 2");
    let hash = pack_hash(&e);
    let jobs = block("w01", "The job exists so the reason is written first.", "done", "src/a.rs", "none");
    let sha = commit_return(&e, &body(&hash, &jobs, None));
    let (ok, out) = e.ret(1, &sha, "bob");
    assert!(!ok, "{out}");
    assert!(out.contains("pack review"), "{out}");
    assert!(out.contains("return refused (recorded)"), "{out}");
    assert!(e.log().contains("\"kind\":\"return-refused\""), "{}", e.log());
}

/// A declined job does not stop the next job in the same return from being done.
#[test]
fn after_a_declined_job_the_next_job_can_still_be_done() {
    let e = Env::ready("yf-next");
    open_one(&e, "w01: set a to 2\nw02: leave the rest");
    let hash = pack_hash(&e);
    let jobs = format!(
        "{}{}",
        block("w01", "The first ask is incomplete.", "declined", "none", "the task is bad"),
        block("w02", "The second ask can still be finished.", "done", "src/a.rs", "none")
    );
    let sha = commit_return(&e, &body(&hash, &jobs, Some("w01 declined and w02 done")));
    let (ok, out) = e.ret(1, &sha, "bob");
    assert!(ok, "{out}");
    let log = e.log();
    assert!(log.contains("declined why:"), "{log}");
    assert!(log.contains("\"w02\":\"done why:"), "{log}");
    assert!(log.contains("\"item\":\"w01 declined"), "{log}");
    assert!(!log.contains("\"item\":\"w02 "), "{log}");
}

fn open_one(e: &Env, jobs: &str) {
    e.draft_jobs("src/a.rs", "cargo --version", jobs);
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);
}

fn open_old(e: &Env, ver: &str) {
    let start = e.git(&["rev-parse", "HEAD"]);
    let name = format!("{PG}.05.01");
    let mut page = wf::page::Page::load(&e.page()).unwrap();
    let mut fields = serde_json::Map::new();
    for (k, v) in [
        ("repo", "game"),
        ("may touch", "src/a.rs"),
        ("w01", "set a to 2"),
        ("checks", "cargo --version"),
        ("stop if", "b must change"),
        ("outcome", "a = 2"),
        ("start", "main"),
    ] {
        fields.insert(k.into(), serde_json::json!(v));
    }
    add_held(&mut page, "pri", "prime", "draft", serde_json::json!({"pass": 1, "fields": fields, "pins": {}}));
    let seq = page.events.len() as u64 + 1;
    let mut d = serde_json::json!({
        "pass": 1,
        "templates": ver,
        "pack_hash": format!("hash-{ver}"),
        "branch": format!("pass/{name}"),
        "return_file": format!(".workshop/returns/{name}.md"),
        "start": start,
        "seq": seq,
        "time": "2020-01-01T00:00:00Z",
        "face01": "Goal: a.\nDone when: checks pass.",
        "done_when": "Done when: checks pass.",
        "pack_text": format!("pack {ver}\n"),
        "sources": {"01": "v1", "axioms": "h", "design": "h"}
    });
    if ver == "3" || ver == "4" {
        d["links"] = serde_json::json!([]);
    }
    if ver == "2" || ver == "3" || ver == "4" {
        let mut preview = page.pass(1).unwrap().clone();
        preview.pack = Some(d.clone());
        d["agents_hash"] = serde_json::json!(wf::log::sha(&wf::render::agents(&page, &preview).unwrap()));
        preview.pack = Some(d.clone());
        d["prompt_hash"] = serde_json::json!(wf::log::sha(&wf::render::prompt(&page, &preview).unwrap()));
    }
    add_held(&mut page, "pri", "prime", "pack", d);
    add_held(&mut page, "bob", "builder", "claim", serde_json::json!({"pass": 1}));
    wf::render::write(&page).unwrap();
}

fn pack_hash(e: &Env) -> String {
    let prompt = fs::read_to_string(e.page().join("05.01/PROMPT.md")).unwrap();
    prompt.lines().find_map(|l| l.strip_prefix("Pack hash: ")).unwrap().split(' ').next().unwrap().to_string()
}

fn block(id: &str, why: &str, status: &str, did: &str, issues: &str) -> String {
    format!("{id}:\n  why: {why}\n  status: {status}\n  did: {did}\n  issues: {issues}\n")
}

fn body(hash: &str, jobs: &str, pack_review: Option<&str>) -> String {
    let mut t = format!("pack: {hash}\ndone: set a\nchanged: modify src/a.rs\nnoticed: none\n{jobs}");
    if let Some(p) = pack_review {
        t.push_str(&format!("pack review: {p}\n"));
    }
    t.push_str("proof: cargo --version\ndesign review: docs/AXIOMS.md and docs/DESIGN.md match; no difference\nnot done: none\nunprompted: none\noverflow: none\n");
    t
}

fn commit_return(e: &Env, body: &str) -> String {
    let name = format!("{PG}.05.01");
    e.git(&["checkout", "-q", "-B", &format!("pass/{name}"), "main"]);
    fs::write(e.root.join("game/src/a.rs"), "a = 2\n").unwrap();
    let rel = format!(".workshop/returns/{name}.md");
    fs::create_dir_all(e.root.join("game/.workshop/returns")).unwrap();
    fs::write(e.root.join("game").join(&rel), body).unwrap();
    e.git(&["add", "--", "src/a.rs", &rel]);
    e.git(&["commit", "-q", "-m", "work"]);
    let sha = e.git(&["rev-parse", "HEAD"]);
    e.git(&["checkout", "-q", "main"]);
    sha
}

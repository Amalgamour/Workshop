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
    assert!(
        out.contains("refused: return recorded") || out.contains("return refused (recorded)"),
        "{out}"
    );
    assert!(e.log().contains("\"kind\":\"return-refused\""), "{}", e.log());
}

/// A plain draft records template 6 (Pass 11). Naming 5 still packs as 5.
#[test]
fn plain_draft_packs_as_6() {
    let plain = Env::ready("yf-t6d");
    plain.draft("src/a.rs", "cargo --version");
    plain.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    assert!(plain.log().contains("\"templates\":\"6\""), "{}", plain.log());
}

#[test]
fn draft_naming_4_still_packs_as_4() {
    let plain = Env::ready("yf-t4");
    plain.draft_jobs("src/a.rs", "cargo --version", "templates: 4\nw01: set a to 2");
    plain.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    assert!(plain.log().contains("\"templates\":\"4\""), "{}", plain.log());
}

#[test]
fn pack_print_includes_pack_mistakes() {
    let e = Env::ready("yf-pkm");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let pack = fs::read_to_string(e.page().join("05.01/PACK.md")).unwrap();
    assert!(pack.contains("pack-mistakes:"), "{pack}");
    assert!(pack.contains("pack-typo"), "{pack}");
}

#[test]
fn pack_typo_nonblocking_accepted() {
    let e = Env::ready("yf-pt-nb");
    open_one(&e, "w01: set a to 2");
    let hash = pack_hash(&e);
    let jobs = block("w01", "because tests need it", "done", "src/a.rs", "none");
    let mut body = body(&hash, &jobs, Some("ok"));
    body = body.replace(
        "pack review:",
        "pack-typo: w01 | blocking=no | note: sealed checks typo\npack review:",
    );
    let sha = commit_return(&e, &body);
    let (ok, out) = e.ret(1, &sha, "bob");
    assert!(ok, "{out}");
    assert!(e.log().contains("\"w01\":\"done why:"), "{}", e.log());
}

#[test]
fn pack_typo_blocking_not_done() {
    let e = Env::ready("yf-pt-b");
    open_one(&e, "w01: set a to 2");
    let hash = pack_hash(&e);
    let jobs = block("w01", "because tests need it", "done", "src/a.rs", "none");
    let mut body = body(&hash, &jobs, Some("ok"));
    body = body.replace(
        "pack review:",
        "pack-typo: w01 | blocking=yes | note: wrong may-touch\npack review:",
    );
    let sha = commit_return(&e, &body);
    let (ok, out) = e.ret(1, &sha, "bob");
    assert!(ok, "{out}");
    assert!(e.log().contains("\"w01\":\"need why:"), "{}", e.log());
    assert!(e.log().contains("\"item\":\"w01 need"), "{}", e.log());
}

#[test]
fn no_repack_command() {
    let e = Env::ready("yf-norepack");
    e.no(
        &["re-pack", PG, "1", "--as", "pri"],
        "no workstation re-pack",
    );
}

#[test]
fn override_decline_seated_in_kinds() {
    let e = Env::ready("ov-decline");
    e.open("src/a.rs", "cargo --version");
    e.held(
        "05",
        "pri",
        &[
            "override-decline",
            PG,
            "1",
            "--job",
            "w01",
            "--status",
            "done",
            "--why",
            "Director overrode (t1)",
            "--as",
            "pri",
        ],
    );
    assert!(e.log().contains("\"kind\":\"override-decline\""), "{}", e.log());
}

#[test]
fn override_decline_does_not_rewrite_job() {
    let e = Env::ready("ov-job");
    open_one(&e, "w01: set a to 2");
    let hash = pack_hash(&e);
    let jobs = block("w01", "The job was declined.", "declined", "none", "bad scope");
    let sha = commit_return(&e, &body(&hash, &jobs, Some("declined on purpose")));
    assert!(e.ret(1, &sha, "bob").0);
    e.held(
        "05",
        "mat",
        &[
            "override-decline",
            PG,
            "1",
            "--job",
            "w01",
            "--status",
            "need",
            "--why",
            "retry allowed (t1)",
            "--as",
            "mat",
        ],
    );
    assert!(e.log().contains("\"status\":\"need\""), "{}", e.log());
    assert!(e.log().contains("declined why:"), "{}", e.log());
}

#[test]
fn draft_naming_bad_template_is_refused() {
    let bad = Env::ready("yf-t9");
    bad.draft_jobs("src/a.rs", "cargo --version", "templates: 9\nw01: set a to 2");
    bad.held_no("05", "pri", &["pack", PG, "1", "--as", "pri"], "not 1, 2, 3, 4, 5, or 6");
}

/// A version 5 return with one old job line is refused, and the log records return-refused.
#[test]
fn v5_return_with_one_legacy_line_is_refused_and_logged() {
    let e = Env::ready("yf-legacy");
    open_one(&e, "w01: set a to 2");
    let hash = pack_hash(&e);
    let sha = commit_return(
        &e,
        &body(&hash, "w01: done - a is 2\n", Some("the job has no why block")),
    );
    let (ok, out) = e.ret(1, &sha, "bob");
    assert!(!ok, "{out}");
    assert!(out.contains("has no 'why:'"), "{out}");
    assert!(out.contains("refused: return recorded") || out.contains("return refused (recorded)"), "{out}");
    assert!(e.log().contains("\"kind\":\"return-refused\""), "{}", e.log());
}

/// A version 4 return with no pack review is still judged by the old first-word rule.
#[test]
fn v4_return_without_pack_review_uses_the_v4_rule() {
    let e = Env::ready("yf-v4rule");
    open_old(&e, "4");
    let body = "pack: hash-4\ndone: set a\nchanged: modify src/a.rs\nnoticed: none\nw01: finished\nproof: tests\ndesign review: docs/AXIOMS.md and docs/DESIGN.md match\nnot done: none\nunprompted: none\noverflow: none\n";
    let sha = commit_return(&e, body);
    let (ok, out) = e.ret(1, &sha, "bob");
    assert!(!ok, "{out}");
    assert!(out.contains("must start with done, need or blocked"), "{out}");
    assert!(!out.contains("pack review"), "{out}");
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

/// A partly-done job with a real why is accepted, stays not-done, and a passed signoff needs cards and a note.
#[test]
fn partly_done_job_is_not_done_and_passed_signoff_needs_cards_and_note() {
    let e = Env::ready("yf-part");
    open_one(&e, "w01: set a to 2");
    let hash = pack_hash(&e);
    let jobs = block("w01", "The job was started and is not finished.", "partly-done", "src/a.rs", "the rest is still open");
    let sha = commit_return(&e, &body(&hash, &jobs, Some("partly done, with a why")));
    assert!(e.ret(1, &sha, "bob").0, "return");
    let out = e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
    assert!(out.contains("jobs not done: w01"), "{out}");
    e.held_no(
        "05",
        "pri",
        &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"],
        "jobs not done: w01",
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
            "carry the unfinished ask (t638u)",
            "--as",
            "pri",
        ],
    );
    let log = e.log();
    assert!(log.contains("\"w01\":\"carried\""), "{log}");
    assert!(log.contains("partly-done why:"), "{log}");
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
    assert!(out.contains("refused: return recorded") || out.contains("return refused (recorded)"), "{out}");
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
    e.draft_jobs("src/a.rs", "cargo --version", &format!("templates: 5\n{jobs}"));
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.held("05", "pri", &["issue", PG, "1", "--as", "pri"]);
    e.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);
}

fn open_old(e: &Env, ver: &str) {
    let start = e.git(&["rev-parse", "HEAD"]);
    let name = format!("{PG}.05.01");
    let mut page = workstation::page::Page::load(&e.page()).unwrap();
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
        d["agents_hash"] = serde_json::json!(workstation::log::sha(&workstation::render::agents(&page, &preview).unwrap()));
        preview.pack = Some(d.clone());
        d["prompt_hash"] = serde_json::json!(workstation::log::sha(&workstation::render::prompt(&page, &preview).unwrap()));
    }
    add_held(&mut page, "pri", "prime", "pack", d);
    add_held(&mut page, "bob", "builder", "claim", serde_json::json!({"pass": 1}));
    workstation::reprint_views(&page).unwrap();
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

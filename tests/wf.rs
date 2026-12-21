//! End-to-end tests: each one runs the wf binary against a temp folder and a temp git repo.

mod common;
use common::*;

use std::fs;
use std::path::PathBuf;
use std::process::Command;
// Unix-only: set_mode and symlink come from std::os::unix; that module is not on Windows.
#[cfg(unix)]
use std::os::unix::fs::{self as unix_fs, MetadataExt, PermissionsExt};


#[test]
fn full_pass_closes_with_a_record() {
    let e = Env::checked("full");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"]);
    let rec = e.held("05", "pri", &["close", PG, "1", "--as", "pri"]);
    assert!(rec.contains("signed off: pri, face 00 prime at entry"));
    assert!(rec.contains("cards:      w01 accepted"));
    let st = e.ok(&["status", PG]);
    assert!(st.contains("05.01  closed   passed"), "{st}");
    assert!(e.ok(&["verify", PG]).contains("ok: log chain holds"));
    let face05 = fs::read_to_string(e.page().join("05.md")).unwrap();
    assert!(face05.contains("close record 10.10.10.0401.05.01"));
}

#[test]
fn pack_prints_prompt_and_pins_axioms_and_design() {
    let e = Env::ready("pack");
    e.draft("src/a.rs", "cargo --version");
    let out = e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    assert!(out.contains("=== WORKSHOP JOB 10.10.10.0401.05.01 ===") && out.contains("May touch: src/a.rs"));
    let agents = fs::read_to_string(e.page().join("05.01/AGENTS.md")).unwrap();
    assert!(agents.contains("kit docs/AXIOMS.md") && agents.contains("kit docs/DESIGN.md") && agents.contains("sha256 "), "{agents}");
    // v3 (t379u): the goal is reached through link 1 and printed in the job box, not in AGENTS.md.
    let log = e.log();
    let face01 = entry_seqs(&log, Some("face"), None, Some("01"))[0];
    assert!(agents.contains(&format!("| 1 | face 01, goal and done-when | pages/10.10.10.0401/log.jsonl entry {face01}, face 01 v1 text (01.md is its view) |")), "{agents}");
    assert!(out.contains("Goal (face 01):\nGoal: a."), "{out}");
    assert!(!agents.contains("cold set") && !agents.contains("Axioms named by this pack"), "{agents}");
    let pack = fs::read_to_string(e.page().join("05.01/PACK.md")).unwrap();
    let face04 = entry_seqs(&log, Some("face"), None, Some("04"))[0];
    assert!(pack.contains(&format!("face 04:        entry {face04}")) && pack.contains("last closed 05: none"));
    assert!(pack.contains("done-when:\nchecks pass."), "{pack}");
    assert!(out.contains("Done when: checks pass."), "{out}");
}

#[test]
fn draft_needs_a_06_note_after_the_last_close() {
    let e = Env::new("note");
    e.ok(&["init-page", PG, "--title", "t", "--person", "mat", "--prime", "pri", "--grant", "src/", "--grant-ref", "t1", "--as", "mat"]);
    let f = e.root.join("p.txt");
    fs::write(&f, "w01: x\n").unwrap();
    e.held_no("04", "pri", &["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"], "write a 06 note");
}

#[test]
fn stale_pin_is_refused_until_redrafted() {
    let e = Env::ready("stale");
    e.draft("src/a.rs", "cargo --version");
    e.held("04", "mat", &["face-write", PG, "04", "--section", "responses", "--text", "too slow", "--as", "mat"]);
    e.held_no("05", "pri", &["pack", PG, "1", "--as", "pri"], "stale pin 04");
    e.held_no("05", "pri", &["pack", PG, "1", "--as", "pri"], "Write a new 06 note and redraft");
    e.held("04", "pri", &["draft", PG, "--pass", "1", "--file", e.root.join("pack.txt").to_str().unwrap(), "--as", "pri"]);
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
}

#[test]
fn pack_return_file_listed_outside_grant_ok() {
    let e = Env::ready("ret-pack");
    let ret = format!(".workshop/returns/{PG}.05.01.md");
    e.draft_jobs(&format!("{ret}, src/a.rs"), "cargo --version", "w01: set a to 2");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
}

#[test]
fn return_file_still_exempt_at_return() {
    let e = Env::ready("ret-exempt");
    e.open("src/a.rs", "cargo --version");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    assert!(e.ret(1, &sha, "bob").0);
}

#[test]
fn may_touch_outside_grant_is_refused() {
    let e = Env::ready("grant");
    e.draft("docs/x.md", "cargo --version");
    e.held_no("05", "pri", &["pack", PG, "1", "--as", "pri"], "outside the grant");
}

#[test]
fn draft_waits_while_a_pass_is_open_so_files_cannot_overlap() {
    // w03: a second pass cannot be drafted while 05.01 is open, so two passes never hold the same files.
    let e = Env::ready("ov-ref");
    e.open("src/a.rs", "cargo --version");
    e.lock("04", "pri");
    let before = e.log();
    let f = e.root.join("pack.txt");
    e.no(&["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"], "refused: 05.01 is at 'open' and not closed");
    assert_eq!(e.log(), before, "a refused draft must not append");
    e.unlock("pri");
}

#[test]
fn pack_allows_overlap_after_other_closes() {
    let e = Env::checked("ov-close");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"]);
    e.held("05", "pri", &["close", PG, "1", "--as", "pri"]);
    e.held("04", "pri", &["face-write", PG, "06", "--text", "read 04 and closed 05.01", "--as", "pri"]);
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "2", "--as", "pri"]);
}

#[test]
fn overlap_ok_refuses_a_pass_that_is_not_open() {
    let e = Env::ready("ov-bad");
    e.draft("src/a.rs", "cargo --version");
    e.held_no("05", "pri", &["pack", PG, "1", "--overlap-ok", "9", "--why", "none yet (t275u)", "--as", "pri"], "--overlap-ok 05.09 is not open (no such pass)");
    let e = Env::checked("ov-closed");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"]);
    e.held("05", "pri", &["close", PG, "1", "--as", "pri"]);
    e.held("04", "pri", &["face-write", PG, "06", "--text", "read 04 and closed 05.01", "--as", "pri"]);
    e.draft("src/a.rs", "cargo --version");
    e.held_no("05", "pri", &["pack", PG, "2", "--overlap-ok", "1", "--why", "none yet (t275u)", "--as", "pri"], "--overlap-ok 05.01 is not open (tail is closed)");
}

#[test]
fn pin_text_in_pack_is_05_01() {
    let e = Env::checked("pin-pad");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"]);
    e.held("05", "pri", &["close", PG, "1", "--as", "pri"]);
    e.held("04", "pri", &["face-write", PG, "06", "--text", "read 04 and closed 05.01", "--as", "pri"]);
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "2", "--as", "pri"]);
    let pack = fs::read_to_string(e.page().join("05.02/PACK.md")).unwrap();
    assert!(pack.contains("last closed 05: 05.01 closed at entry"), "{pack}");
}

#[test]
fn check_dry_run_prints_full_output_and_writes_nothing() {
    let e = Env::ready("dry");
    e.open("src/a.rs", "printf '%s\\n' 'running 2 tests' 'test result: ok. 2 passed' 'running 23 tests' 'test result: ok. 23 passed'");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    assert!(e.ret(1, &sha, "bob").0);
    e.lock("05", "cat");
    let before = e.log();
    let out = e.ok(&["check", PG, "1", "--dry-run", "--as", "cat"]);
    assert!(out.contains("running 2 tests") && out.contains("running 23 tests"), "{out}");
    assert!(out.contains("test result: ok. 2 passed") && out.contains("test result: ok. 23 passed"), "{out}");
    assert!(out.contains("dry-run: nothing written"), "{out}");
    assert_eq!(e.log(), before);
    assert!(!before.contains("\"kind\":\"check\""));
    e.unlock("cat");
    let filed = e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
    assert!(filed.contains("running 2 tests") && filed.contains("running 23 tests"), "{filed}");
    assert!(e.log().contains("\"kind\":\"check\""));
}

#[test]
fn help_lists_overlap_ok_and_check_flags() {
    let e = Env::new("help");
    let out = e.ok(&["help"]);
    assert!(out.contains("pack <page> <NN> [--overlap-ok NN --why T]"), "{out}");
    assert!(out.contains("set-prime <page> <name> --ref tNNNu"), "{out}");
    assert!(out.contains("check <page> <NN> [--note T] [--fail T] [--dry-run]"), "{out}");
}

#[test]
fn only_prime_drafts_and_packs() {
    let e = Env::ready("roles");
    e.draft("src/a.rs", "cargo --version");
    e.held_no("05", "bob", &["pack", PG, "1", "--as", "bob"], "only the prime");
}

#[test]
fn first_claim_wins_and_only_holder_returns() {
    let e = Env::ready("claim");
    e.open("src/a.rs", "cargo --version");
    e.held_no("05", "eve", &["claim", PG, "1", "--as", "eve"], "already claimed by bob");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    let (ok, out) = e.ret(1, &sha, "eve");
    assert!(!ok && out.contains("only the claim holder"), "{out}");
}

#[test]
fn out_of_frame_return_is_refused_and_recorded() {
    let e = Env::ready("frame");
    e.open("src/a.rs", "cargo --version");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n"), ("src/b.rs", "b = 2\n")], "w01: done - a");
    let (ok, out) = e.ret(1, &sha, "bob");
    assert!(!ok && out.contains("src/b.rs outside may touch"), "{out}");
    assert!(e.log().contains("\"kind\":\"return-refused\""));
    assert!(e.ok(&["status", PG]).contains("05.01  open"));
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    assert!(e.ret(1, &sha, "bob").0);
}

#[test]
fn return_with_missing_parts_is_refused() {
    let e = Env::ready("parts");
    e.open("src/a.rs", "cargo --version");
    let name = format!("{PG}.05.01");
    let hash = fs::read_to_string(e.page().join("05.01/PROMPT.md"))
        .unwrap()
        .lines()
        .find_map(|l| l.strip_prefix("Pack hash: "))
        .unwrap()
        .split(' ')
        .next()
        .unwrap()
        .to_string();
    e.git(&["checkout", "-q", "-B", &format!("pass/{name}"), "main"]);
    fs::create_dir_all(e.root.join("game/.workshop/returns")).unwrap();
    // templates 5: one-line jobs are refused (why-first / 0448-05.02).
    let ret = format!(
        "pack: {hash}\ndone: x\nchanged: modify src/a.rs\nnoticed: none\nw01: finished\npack review: none\nproof: t\ndesign review: docs/AXIOMS.md and docs/DESIGN.md match\nnot done: none\nunprompted: none\noverflow: none\n"
    );
    fs::write(e.root.join(format!("game/.workshop/returns/{name}.md")), ret).unwrap();
    e.git(&["add", "-A"]);
    e.git(&["commit", "-q", "-m", "work"]);
    let sha = e.git(&["rev-parse", "HEAD"]);
    e.git(&["checkout", "-q", "main"]);
    let (ok, out) = e.ret(1, &sha, "bob");
    assert!(!ok && out.contains("has no 'why:' line"), "{out}");
}

#[test]
fn need_item_goes_up_to_prime_and_prime_answers() {
    let e = Env::ready("need");
    e.open("src/a.rs", "cargo --version");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: need - b must change");
    assert!(e.ret(1, &sha, "bob").0);
    let st = e.ok(&["status", PG]);
    assert!(st.contains("w01 need") && st.contains("b must change"), "{st}");
    let seq = e.log().lines().position(|l| l.contains("\"kind\":\"elevate\"")).unwrap() + 1;
    e.no(&["answer", PG, &seq.to_string(), "--text", "no", "--as", "bob"], "only the prime");
    e.no(&["elevate", PG, "1", "--to", "person", "--item", "x", "--as", "bob"], "only Prime sends it up");
    let elev_out = e.ok(&["elevate", PG, "1", "--to", "person", "--item", "may b change?", "--as", "pri"]);
    assert!(
        elev_out.contains("elevated") || elev_out.contains("elevation"),
        "elevate must print a result: {elev_out}"
    );
    let up = e.log().lines().count();
    let ans_out = e.ok(&["answer", PG, &seq.to_string(), "--text", "sent up", "--as", "pri"]);
    assert!(
        ans_out.contains("answered") || ans_out.contains("answer"),
        "answer must print a result: {ans_out}"
    );
    e.ok(&["grant", PG, "--paths", "lib/", "--ref", "t2", "--answers", &up.to_string(), "--as", "mat"]);
    let st = e.ok(&["status", PG]);
    assert!(st.contains("waiting: nothing"), "{st}");
    assert!(fs::read_to_string(e.page().join("00.md")).unwrap().contains("src/, lib/ (from t1, t2)"));
}

/// Pass 5: generated RETURN-TEMPLATE leads with Did/Blocked/Need.
#[test]
fn pass5_return_template_leads_with_disposition() {
    let e = Env::ready("p5ret");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let t = fs::read_to_string(e.page().join("05.01/RETURN-TEMPLATE.md")).unwrap();
    let body = t
        .lines()
        .skip_while(|l| l.starts_with('#') || l.trim().is_empty())
        .collect::<Vec<_>>();
    assert!(
        !body.is_empty() && body[0].starts_with("disposition:"),
        "RETURN-TEMPLATE must lead with disposition: {t}"
    );
    assert!(
        body[0].contains("Did") && body[0].contains("Blocked") && body[0].contains("Need"),
        "disposition line must name Did/Blocked/Need: {}",
        body[0]
    );
}

/// Pass 4: page answer prints a result; retry is already_done=6 and does not duplicate the log.
#[test]
fn pass4_page_answer_prints_and_is_idempotent() {
    let e = Env::ready("p4ans");
    e.open("src/a.rs", "cargo --version");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    assert!(e.ret(1, &sha, "bob").0);
    let elev = e.ok(&["elevate", PG, "1", "--to", "person", "--item", "ok to close?", "--as", "pri"]);
    assert!(elev.to_ascii_lowercase().contains("elevat"), "elevate prints: {elev}");
    let seq = e
        .log()
        .lines()
        .position(|l| l.contains("\"kind\":\"elevate\"") && l.contains("ok to close?"))
        .unwrap()
        + 1;
    let before = e.log();
    let n_before = before.lines().filter(|l| !l.is_empty()).count();
    let out = e.ok(&["answer", PG, &seq.to_string(), "--text", "yes proceed", "--as", "mat"]);
    assert!(out.to_ascii_lowercase().contains("answer"), "answer prints: {out}");
    let mid = e.log();
    let n_mid = mid.lines().filter(|l| !l.is_empty()).count();
    assert_eq!(n_mid, n_before + 1, "one answer entry written");
    let (code, retry) = e.wf_code(&["answer", PG, &seq.to_string(), "--text", "yes again", "--as", "mat"]);
    assert_eq!(code, 6, "re-answer must exit already_done=6: {retry}");
    assert!(
        retry.contains("already answered") || retry.contains("already done"),
        "{retry}"
    );
    let after = e.log();
    assert_eq!(
        after.lines().filter(|l| !l.is_empty()).count(),
        n_mid,
        "re-answer must not append a duplicate log line"
    );
    assert_eq!(after, mid, "page log unchanged on idempotent answer");
}

#[test]
fn builder_cannot_check_own_work() {
    let e = Env::ready("own");
    e.open("src/a.rs", "cargo --version");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    assert!(e.ret(1, &sha, "bob").0);
    e.held_no("05", "bob", &["check", PG, "1", "--as", "bob"], "may not check its own work");
}

/// Pass 3: page engine exit 6 (already_done) vs 3 (refused), same table as gate.
#[test]
fn pass3_page_exit_codes_already_done_vs_refused() {
    let e = Env::ready("p3exits");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.issue_pass(1);
    // already issued (still at pack) → 6
    e.lock("05", "pri");
    let (code, out) = e.wf_code(&["issue", PG, "1", "--as", "pri"]);
    e.unlock("pri");
    assert_eq!(code, 6, "already issued must exit 6: {out}");
    assert!(out.contains("already issued"), "{out}");
    e.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);
    // Pass 11: other worker claim → refused 3 (not already_done 6)
    e.lock("05", "eve");
    let (code, out) = e.wf_code(&["claim", PG, "1", "--as", "eve"]);
    e.unlock("eve");
    assert_eq!(code, 3, "other worker claim must exit refused=3: {out}");
    assert!(out.contains("already claimed"), "{out}");
    assert!(out.starts_with("refused:") || out.contains("refused:"), "{out}");
    // same worker retry → already_done 6
    e.lock("05", "bob");
    let (code, out) = e.wf_code(&["claim", PG, "1", "--as", "bob"]);
    e.unlock("bob");
    assert_eq!(code, 6, "same worker re-claim must exit already_done=6: {out}");
    // builder self-check → 3
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    assert!(e.ret(1, &sha, "bob").0);
    e.lock("05", "bob");
    let (code, out) = e.wf_code(&["check", PG, "1", "--as", "bob"]);
    e.unlock("bob");
    assert_eq!(code, 3, "self-check must exit refused=3: {out}");
    assert!(out.contains("may not check its own work"), "{out}");
    // first check fails → 5; re-check without new return → 3 (stands)
    let e2 = Env::ready("p3stand");
    e2.open("src/a.rs", "cargo metadata --no-deps");
    let sha = e2.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    assert!(e2.ret(1, &sha, "bob").0);
    e2.lock("05", "cat");
    let (code, out) = e2.wf_code(&["check", PG, "1", "--as", "cat"]);
    e2.unlock("cat");
    assert_eq!(code, 5, "check fail must exit 5: {out}");
    e2.lock("05", "cat");
    let (code, out) = e2.wf_code(&["check", PG, "1", "--as", "cat"]);
    e2.unlock("cat");
    assert_eq!(code, 3, "failed check stands must exit refused=3: {out}");
    assert!(out.contains("failed check stands"), "{out}");
    // already passed check → 6
    let e3 = Env::checked("p3pass");
    e3.lock("05", "cat");
    let (code, out) = e3.wf_code(&["check", PG, "1", "--as", "cat"]);
    e3.unlock("cat");
    assert_eq!(code, 6, "already passed check must exit 6: {out}");
    assert!(out.contains("already done") || out.contains("already passed"), "{out}");
}

#[test]
fn failed_check_twice_goes_up_and_blocks_passed_signoff() {
    let e = Env::ready("fail");
    e.open("src/a.rs", "cargo metadata --no-deps");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    assert!(e.ret(1, &sha, "bob").0);
    assert!(e.held("05", "cat", &["check", PG, "1", "--as", "cat"]).contains("check FAIL: cargo metadata --no-deps"));
    // Pass 3: failed check stands — no overwrite without a new return.
    e.held_no(
        "05",
        "cat",
        &["check", PG, "1", "--as", "cat"],
        "failed check stands",
    );
    let sha2 = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a (retry)");
    assert!(e.ret(1, &sha2, "bob").0, "builder may return again after fail");
    e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
    assert!(e.ok(&["status", PG]).contains("second failed check"));
    e.held_no("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"], "check failed");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "failed", "--as", "pri"]);
    assert!(e.held("05", "pri", &["close", PG, "1", "--as", "pri"]).contains("w01 discarded"));
}

#[test]
fn non_prime_cannot_sign_off_and_close_needs_signoff() {
    let e = Env::checked("sign");
    e.held_no("05", "pri", &["close", PG, "1", "--as", "pri"], "has not signed off");
    e.held_no("05", "mat", &["signoff", PG, "1", "--outcome", "passed", "--as", "mat"], "only the prime");
    e.held_no("05", "cat", &["signoff", PG, "1", "--outcome", "passed", "--as", "cat"], "only the prime");
}

#[test]
fn prime_change_is_kept_and_old_prime_cannot_sign() {
    let e = Env::checked("handover");
    e.ok(&["set-prime", PG, "neo", "--ref", "t275u", "--as", "mat"]);
    e.held_no("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"], "only the prime (neo)");
    e.held("05", "neo", &["signoff", PG, "1", "--outcome", "passed", "--as", "neo"]);
    e.held("05", "neo", &["close", PG, "1", "--as", "neo"]);
    let f00 = fs::read_to_string(e.page().join("00.md")).unwrap();
    let from = entry_seqs(&e.log(), Some("init"), None, None)[0];
    assert!(f00.contains("prime:   neo") && f00.contains(&format!("  - pri: entries {from}-")), "{f00}");
}

#[test]
fn face_writes_follow_roles() {
    let e = Env::ready("faces");
    e.held_no("04", "pri", &["face-write", PG, "04", "--section", "responses", "--text", "x", "--as", "pri"], "only the person");
    e.held_no("01", "mat", &["face-write", PG, "01", "--text", "x", "--as", "mat"], "only the prime");
    e.no(&["face-write", PG, "03", "--text", "x", "--as", "pri"], "printed by ws");
    e.no(&["face-write", PG, "05", "--text", "x", "--as", "pri"], "printed by ws");
    e.held("04", "mat", &["face-write", PG, "04", "--section", "responses", "--text", "ok", "--as", "mat"]);
}

#[test]
fn hand_edited_face_is_refused_then_reprinted() {
    let e = Env::ready("edit");
    let f = e.page().join("01.md");
    fs::write(&f, "Goal: something else\n").unwrap();
    e.no(&["face-write", PG, "06", "--text", "x", "--as", "pri"], "view files differ from the log (hand edit or a failed reprint): 01.md");
    e.no(&["verify", PG], "view files differ from the log (hand edit or a failed reprint): 01.md");
    e.ok(&["verify", PG, "--fix"]);
    assert!(fs::read_to_string(&f).unwrap().contains("Goal: a."));
    e.held("04", "pri", &["face-write", PG, "06", "--text", "x", "--as", "pri"]);
}

#[test]
fn log_tamper_is_detected() {
    let e = Env::ready("tamper");
    let log = e.page().join("log.jsonl");
    let t = e.log().replacen("\"prime\":\"pri\"", "\"prime\":\"eve\"", 1);
    fs::write(&log, t).unwrap();
    e.no(&["status", PG], "log chain broken at line 2");
    e.no(&["verify", PG], "log chain broken");
}

#[test]
fn last_line_tamper_shows_in_the_stamp() {
    let e = Env::ready("tail");
    // After lockout helpers, ready() ends on a release. Make a face write the last line again
    // so a last-line tamper still shows as view drift (not a chain break at a later release).
    e.lock("04", "pri");
    e.ok(&["face-write", PG, "06", "--text", "read 04 again", "--as", "pri"]);
    let log = e.page().join("log.jsonl");
    let t = e.log().replace("read 04 again", "read nothing");
    fs::write(&log, t).unwrap();
    e.no(&["verify", PG], "view files differ from the log (hand edit or a failed reprint)");
}

#[test]
fn observer_reports_and_files_but_prime_cannot() {
    let e = Env::ready("obs");
    e.open("src/a.rs", "cargo --version");
    let later = e.wf_at(&["observe", PG, "--as", "olly"], Some(4_000_000_000)).1;
    assert!(later.contains("stalled: nothing has moved"), "{later}");
    e.held("04", "pri", &["face-write", PG, "04", "--section", "goals", "--text", "b works too", "--as", "pri"]);
    assert!(e.ok(&["observe", PG]).contains("drift: 05.01 was packed against face 04"));
    e.no(&["observe", PG, "--record", "x", "--as", "pri"], "Prime cannot file observer findings");
    e.ok(&["observe", PG, "--record", "goals moved under an open pass", "--as", "olly"]);
    assert!(e.ok(&["status", PG]).contains("observer findings: 1"));
}

#[test]
fn page_needs_its_person_to_start_it() {
    let e = Env::new("init");
    e.no(&["init-page", PG, "--title", "t", "--person", "mat", "--prime", "pri", "--grant", "src/", "--grant-ref", "t1", "--as", "pri"], "the person starts");
    e.no(&["init-page", "../x", "--as", "mat"], "bad page address");
    e.no(&["status", PG], "no page");
}

/// The value of the first JSON string field `"key":"..."` in a log line, with escapes undone.
fn json_str(line: &str, key: &str) -> String {
    let pat = format!("\"{key}\":\"");
    let start = line.find(&pat).unwrap_or_else(|| panic!("no {key} in {line}")) + pat.len();
    let mut out = String::new();
    let mut chars = line[start..].chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(n) => out.push(n),
                None => break,
            }
        } else if c == '"' {
            break;
        } else {
            out.push(c);
        }
    }
    out
}

const REAL_FACE_01: &str = "Goal: the workflow kit (wf) any model can pull and run. MVP: every step of a pass runs through wf; refusals hold; README and AGENTS.md are enough for a fresh model. Done when: cargo test passes and the new behaviour has a test. Source: t267u, t268u, t270u.";
#[allow(dead_code)]
const REAL_DONE_WHEN: &str = "cargo test passes and the new behaviour has a test. Source: t267u, t268u, t270u.";

#[test]
fn pack_reads_inline_done_when_from_real_face_01() {
    let e = Env::new("dw-inline");
    e.ok(&["init-page", PG, "--title", "t", "--person", "mat", "--prime", "pri", "--grant", "src/", "--grant-ref", "t1", "--as", "mat"]);
    e.held("04", "pri", &["face-write", PG, "04", "--section", "goals", "--text", "a works", "--as", "pri"]);
    e.held("01", "pri", &["face-write", PG, "01", "--text", REAL_FACE_01, "--as", "pri"]);
    e.held("04", "pri", &["face-write", PG, "06", "--text", "read 04", "--as", "pri"]);
    e.draft("src/a.rs", "cargo --version");
    let out = e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    // 0447-05.03: done-when comes from the pack field, not a face-01 scrape (default pack draft).
    let pack = fs::read_to_string(e.page().join("05.01/PACK.md")).unwrap();
    assert!(pack.contains("done-when:\nchecks pass."), "{pack}");
    let prompt = fs::read_to_string(e.page().join("05.01/PROMPT.md")).unwrap();
    assert!(
        prompt.contains("Done when (face 01): checks pass."),
        "{prompt}"
    );
    assert!(
        !pack.contains("cargo test passes and the new behaviour has a test"),
        "pack done-when must not be scraped from face 01: {pack}"
    );
    assert!(out.contains("=== END JOB ==="), "{out}");
}

#[test]
fn pack_warns_on_stderr_when_face_01_has_no_done_when() {
    // 0447-05.03: empty pack done-when is refused; face 01 alone is not the source.
    let e = Env::new("dw-none");
    e.ok(&["init-page", PG, "--title", "t", "--person", "mat", "--prime", "pri", "--grant", "src/", "--grant-ref", "t1", "--as", "mat"]);
    e.held("04", "pri", &["face-write", PG, "04", "--section", "goals", "--text", "a works", "--as", "pri"]);
    e.held("01", "pri", &["face-write", PG, "01", "--text", "Goal: a works.", "--as", "pri"]);
    e.held("04", "pri", &["face-write", PG, "06", "--text", "read 04", "--as", "pri"]);
    let f = e.root.join("pack.txt");
    fs::write(
        &f,
        "repo: game\nstart: main\noutcome: a = 2\nw01: x\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: x\n",
    )
    .unwrap();
    e.held("04", "pri", &["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"]);
    e.held_no("05", "pri", &["pack", PG, "1", "--as", "pri"], "done-when");
}

#[test]
fn check_stores_at_most_last_40_lines_of_output() {
    let e = Env::ready("clip40");
    e.open("src/a.rs", "seq -f L%03g 1 50");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    assert!(e.ret(1, &sha, "bob").0);
    let filed = e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
    assert!(filed.contains("L001") && filed.contains("L050"), "printed report should keep full output: {filed}");
    let line = e.log().lines().find(|l| l.contains("\"kind\":\"check\"")).expect("check event").to_string();
    let stored = json_str(&line, "out");
    assert!(stored.starts_with("(10 lines cut)\nL011\n"), "{stored}");
    assert!(stored.ends_with("L050"), "{stored}");
    assert!(!stored.contains("L001") && !stored.contains("L010"), "{stored}");
    assert_eq!(stored.lines().count(), 41);
}

#[test]
fn check_escapes_ansi_cursor_codes_so_a_fail_cannot_repaint_the_screen() {
    let e = Env::ready("chkesc");
    // A failing check that moves the cursor up and rewrites the verdict as "pass".
    e.open("src/", "sh src/chk.sh");
    let script = "printf '\\033[2A\\r\\033[2Kcheck 05.01: pass\\n\\033[2K  check ok: sh src/chk.sh\\n'; exit 1\n";
    let sha = e.work(1, &[("src/a.rs", "a = 2\n"), ("src/chk.sh", script)], "w01: done - a");
    assert!(e.ret(1, &sha, "bob").0);
    e.lock("05", "cat");
    for dry in [true, false] {
        let args: Vec<&str> = if dry {
            vec!["check", PG, "1", "--dry-run", "--as", "cat"]
        } else {
            vec!["check", PG, "1", "--as", "cat"]
        };
        let out = e.ok(&args);
        let first = out.lines().next().unwrap_or("");
        if dry {
            assert_eq!(first, "check 05.01: fail (dry-run: nothing written)", "{out}");
        } else {
            assert_eq!(first, "check 05.01: fail", "{out}");
        }
        assert!(!out.contains('\u{1b}') && !out.contains('\r'), "raw ESC/CR in printed check output: {out:?}");
        assert!(out.contains("\\u{1b}[2A") && out.contains("\\u{1b}[2K") && out.contains("\\u{d}"), "{out}");
        assert!(out.contains("check FAIL: sh src/chk.sh"), "{out}");
    }
    e.unlock("cat");
    // The log may keep the raw command output; the screen must not.
    let line = e.log().lines().find(|l| l.contains("\"kind\":\"check\"")).expect("check event").to_string();
    assert!(line.contains("\\u001b") || line.contains('\u{1b}'), "raw or json-escaped ESC should still be in the log: {line}");
}


/// A pack check that waits. cmd.exe has no sleep; ping -n waits on Windows, and sleep is the Linux shell.
fn slow_check(seconds: u32) -> &'static str {
    if cfg!(windows) {
        if seconds <= 1 { "ping -n 2 127.0.0.1" } else { "ping -n 3 127.0.0.1" }
    } else if seconds <= 1 {
        "sleep 1"
    } else {
        "sleep 2"
    }
}

fn spawn_wf(root: &PathBuf, args: &[&str]) -> std::process::Child {
    Command::new(env!("CARGO_BIN_EXE_workstation"))
        .env("WF_ROOT", root)
        .args(args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap()
}

fn wait_out(child: std::process::Child) -> (bool, String) {
    let o = child.wait_with_output().unwrap();
    (o.status.success(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
}

#[test]
fn eight_init_page_runs_leave_one_init() {
    let e = Env::new("init8");
    let args = ["init-page", PG, "--title", "t", "--person", "mat", "--prime", "pri", "--grant", "src/", "--grant-ref", "t1", "--as", "mat"];
    let kids: Vec<_> = (0..8).map(|_| spawn_wf(&e.root, &args)).collect();
    let results: Vec<_> = kids.into_iter().map(wait_out).collect();
    let wins = results.iter().filter(|(ok, _)| *ok).count();
    assert_eq!(wins, 1, "{results:?}");
    for (ok, out) in &results {
        if !*ok {
            assert!(out.contains("already exists") || out.contains("another workstation command is writing"), "{out}");
        }
    }
    let log = e.log();
    assert_eq!(log.lines().filter(|l| l.contains("\"kind\":\"init\"")).count(), 1, "{log}");
    assert_eq!(log.lines().count(), 1, "{log}");
    assert!(e.ok(&["verify", PG]).contains("ok: log chain holds"));
    assert!(!e.page().join(".wf-lock").exists());
}

#[test]
fn eight_claim_runs_leave_one_claim() {
    let e = Env::ready("claim8");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.issue_pass(1);
    let names: Vec<String> = (0..8).map(|i| format!("b{i}")).collect();
    // One winner through lockout: each racer takes face 05, claims, then releases.
    let kids: Vec<_> = names
        .iter()
        .map(|n| {
            let root = e.root.clone();
            let name = n.clone();
            std::thread::spawn(move || claim_with_lockout(&root, &name))
        })
        .collect();
    let results: Vec<_> = kids.into_iter().map(|t| t.join().unwrap()).collect();
    let wins = results.iter().filter(|(ok, _)| *ok).count();
    assert_eq!(wins, 1, "{results:?}");
    for (ok, out) in &results {
        if !*ok {
            assert!(
                out.contains("already claimed")
                    || out.contains("another workstation command is writing")
                    || out.contains("is locked by")
                    || out.contains("lockout first")
                    || out.contains("has not issued"),
                "{out}"
            );
        }
    }
    let log = e.log();
    assert_eq!(log.lines().filter(|l| l.contains("\"kind\":\"claim\"")).count(), 1, "{log}");
    assert!(e.ok(&["verify", PG]).contains("ok: log chain holds"));
    assert!(!e.page().join(".wf-lock").exists());
}

/// Lock face 05, claim, release. Used by the claim race so one holder wins through lockout.
fn claim_with_lockout(root: &PathBuf, who: &str) -> (bool, String) {
    let bin = env!("CARGO_BIN_EXE_workstation");
    let lock = Command::new(bin)
        .env("WF_ROOT", root)
        .args(["lockout", PG, "05", "--reason", "work", "--as", who])
        .output()
        .unwrap();
    let lock_out = format!("{}{}", String::from_utf8_lossy(&lock.stdout), String::from_utf8_lossy(&lock.stderr));
    if !lock.status.success() {
        return (false, lock_out);
    }
    let claim = Command::new(bin)
        .env("WF_ROOT", root)
        .args(["claim", PG, "1", "--as", who])
        .output()
        .unwrap();
    let claim_out = format!("{}{}", String::from_utf8_lossy(&claim.stdout), String::from_utf8_lossy(&claim.stderr));
    let _ = Command::new(bin)
        .env("WF_ROOT", root)
        .args(["release", PG, "--as", who])
        .output();
    (claim.status.success(), claim_out)
}

#[test]
fn read_only_commands_run_while_a_lock_file_exists() {
    let e = Env::ready("nolock");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    fs::write(e.page().join(".wf-lock"), "").unwrap();
    assert!(e.ok(&["status", PG]).contains("05.01"));
    assert!(e.ok(&["verify", PG]).contains("ok: log chain holds"));
    let (ok, out) = e.wf(&["observe", PG]);
    assert!(ok, "{out}");
    fs::remove_file(e.page().join(".wf-lock")).unwrap();
    e.issue_pass(1);
    e.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);
}

#[test]
fn check_reads_done_when_from_the_pack_and_notes_drift() {
    let e = Env::ready("dwpack");
    e.open("src/a.rs", "cargo --version");
    e.held("01", "pri", &["face-write", PG, "01", "--text", "Goal: a.\nDone when: a is 3 and b is 9.", "--as", "pri"]);
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a is 2");
    assert!(e.ret(1, &sha, "bob").0);
    let out = e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
    assert!(out.contains("done when (01): checks pass. -> checks ok; the checker judges the rest"), "{out}");
    assert!(!out.contains("Done when: a is 3 and b is 9."), "{out}");
    assert!(out.contains("drift: face 01 changed since pack (now v2 entry "), "{out}");
    let obs = e.ok(&["observe", PG]);
    assert!(obs.contains("packed against an older face 01 (now v2 entry "), "{obs}");
}

#[test]
fn check_lists_jobs_not_done_apart_from_checks_ok() {
    let e = Env::ready("notdone");
    e.draft_jobs("src/a.rs", "cargo --version", "w01: set a to 2\nw02: leave b alone");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.held("05", "pri", &["issue", PG, "1", "--as", "pri"]);
    e.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a is 2\nw02: blocked - b is outside may touch");
    assert!(e.ret(1, &sha, "bob").0);
    let out = e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
    assert!(out.contains("check 05.01: pass"), "{out}");
    assert!(out.contains("job w01: done") && out.contains("a is 2"), "{out}");
    assert!(out.contains("job w02: blocked") && out.contains("b is outside may touch"), "{out}");
    assert!(out.contains("jobs not done: w02"), "{out}");
}

#[test]
fn signoff_passed_refuses_unfinished_jobs_until_named() {
    let e = Env::ready("so-jobs");
    e.draft_jobs("src/a.rs", "cargo --version", "w01: set a to 2\nw02: leave b alone");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.held("05", "pri", &["issue", PG, "1", "--as", "pri"]);
    e.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a is 2\nw02: blocked - b is outside may touch");
    assert!(e.ret(1, &sha, "bob").0);
    e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
    e.held_no("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"], "jobs not done: w02");
    e.held_no("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--cards", "w02=carried", "--as", "pri"], "--note needs a reason and a (ref)");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--cards", "w02=carried", "--note", "carry b (t275u)", "--as", "pri"]);
    let rec = e.held("05", "pri", &["close", PG, "1", "--as", "pri"]);
    assert!(rec.contains("w01 accepted") && rec.contains("w02 carried"), "{rec}");
}

#[test]
fn signoff_passed_refuses_unanswered_person_elevation_and_drift() {
    let e = Env::ready("so-elev");
    e.open("src/a.rs", "cargo --version");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a is 2");
    assert!(e.ret(1, &sha, "bob").0);
    e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
    e.ok(&["elevate", PG, "1", "--to", "person", "--item", "may we accept this?", "--as", "pri"]);
    e.held_no("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"], "to person has no answer");
    let seq = e.log().lines().enumerate().find(|(_, l)| l.contains("\"to\":\"person\"")).map(|(i, _)| i + 1).unwrap();
    e.ok(&["answer", PG, &seq.to_string(), "--text", "yes", "--as", "mat"]);
    // face 01 drift still blocks a passed signoff without a note
    e.held("01", "pri", &["face-write", PG, "01", "--text", "Goal: a.\nDone when: something new.", "--as", "pri"]);
    e.held_no("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"], "face 01 has changed since pack");
    e.held_no("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--note", "no ref here", "--as", "pri"], "--note needs a reason and a (ref)");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--note", "same goal (t275u)", "--as", "pri"]);
}

#[test]
fn overlap_ok_needs_why_and_set_prime_needs_ref() {
    let e = Env::ready("whyref");
    e.draft("src/a.rs", "cargo --version");
    e.held_no("05", "pri", &["pack", PG, "1", "--overlap-ok", "1", "--as", "pri"], "missing --why");
    e.held_no("05", "pri", &["pack", PG, "1", "--overlap-ok", "1", "--why", "no ref", "--as", "pri"], "--why needs a reason and a (ref)");
    e.held_no("05", "pri", &["pack", PG, "1", "--overlap-ok", "1", "--why", "ok ( )", "--as", "pri"], "--why needs a reason and a (ref)");
    e.held_no("05", "pri", &["pack", PG, "1", "--overlap-ok", "1", "--why", "shared files (t275u)", "--as", "pri"], "--overlap-ok 05.01 is not open (tail is draft)");
    let e = Env::checked("setref");
    e.no(&["set-prime", PG, "neo", "--as", "mat"], "missing --ref");
    e.no(&["set-prime", PG, "neo", "--ref", " ", "--as", "mat"], "--ref must have non-blank text");
    e.ok(&["set-prime", PG, "neo", "--ref", "t275u", "--as", "mat"]);
    // changing a default card on a fully done passed pass needs --note
    e.held_no("05", "neo", &["signoff", PG, "1", "--outcome", "passed", "--cards", "w01=carried", "--as", "neo"], "--note needs a reason and a (ref)");
    e.held("05", "neo", &["signoff", PG, "1", "--outcome", "passed", "--cards", "w01=carried", "--note", "hold for later (t275u)", "--as", "neo"]);
}

#[test]
fn check_commands_run_without_holding_the_page_lock() {
    let e = Env::ready("ckunlock");
    e.open("src/a.rs", slow_check(2));
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    assert!(e.ret(1, &sha, "bob").0);
    // Check needs the face lockout. It must not take the old .wf-lock file for the whole command.
    // A second writer cannot hold another face at the same time (one holder). Reads still run.
    e.lock("05", "cat");
    let slow = spawn_wf(&e.root, &["check", PG, "1", "--as", "cat"]);
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert!(!e.page().join(".wf-lock").exists(), "check held .wf-lock while its command was running");
    let start = std::time::Instant::now();
    assert!(e.ok(&["status", PG]).contains("05.01"));
    let (ok_obs, obs) = e.wf(&["observe", PG]);
    assert!(ok_obs, "{obs}");
    assert!(
        start.elapsed() < std::time::Duration::from_millis(800),
        "a read during a check took {:?}; expected well under 1s",
        start.elapsed()
    );
    let (ok, out) = wait_out(slow);
    assert!(ok, "{out}");
    assert!(out.contains("check 05.01: pass"), "{out}");
    assert!(e.log().contains("\"kind\":\"check\""));
    e.unlock("cat");
}

#[test]
fn answer_text_must_be_nonblank() {
    let e = Env::checked("ansblank");
    e.ok(&["elevate", PG, "1", "--to", "person", "--item", "may we accept this?", "--as", "pri"]);
    let seq = e.log().lines().enumerate().find(|(_, l)| l.contains("\"to\":\"person\"")).map(|(i, _)| i + 1).unwrap();
    e.no(&["answer", PG, &seq.to_string(), "--text", " ", "--as", "mat"], "--text must have non-blank text");
    e.held_no("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"], "to person has no answer");
    e.ok(&["answer", PG, &seq.to_string(), "--text", "yes", "--as", "mat"]);
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"]);
}

#[test]
fn close_passed_reruns_signoff_refusals() {
    let e = Env::checked("close-re");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"]);
    e.ok(&["elevate", PG, "1", "--to", "person", "--item", "a late question", "--as", "pri"]);
    e.held_no("05", "pri", &["close", PG, "1", "--as", "pri"], "to person has no answer");
    let seq = e.log().lines().enumerate().find(|(_, l)| l.contains("\"to\":\"person\"")).map(|(i, _)| i + 1).unwrap();
    e.ok(&["answer", PG, &seq.to_string(), "--text", "yes", "--as", "mat"]);
    e.held("01", "pri", &["face-write", PG, "01", "--text", "Goal: a.\nDone when: something new.", "--as", "pri"]);
    e.held_no("05", "pri", &["close", PG, "1", "--as", "pri"], "face 01 has changed since pack");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--note", "same goal (t275u)", "--as", "pri"]);
    let rec = e.held("05", "pri", &["close", PG, "1", "--as", "pri"]);
    assert!(rec.contains("cards:      w01 accepted"), "{rec}");
}

#[test]
fn check_report_includes_drift_that_happens_during_the_check() {
    // One holder. The empty-hold sentence is "lockout first". While check holds face 05
    // the live refusal is "face 05 is locked by cat". The write does not land, so the
    // report does not invent drift. check_report does not print the commit; the check entry does.
    let e = Env::ready("ckdrift");
    e.open("src/a.rs", slow_check(2));
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    assert!(e.ret(1, &sha, "bob").0);
    let before = entry_seqs(&e.log(), Some("face"), None, Some("01")).len();
    e.lock("05", "cat");
    let slow = spawn_wf(&e.root, &["check", PG, "1", "--as", "cat"]);
    std::thread::sleep(std::time::Duration::from_millis(200));
    let (wrote, wout) = e.wf(&["face-write", PG, "01", "--text", "Goal: a.\nDone when: something new.", "--as", "pri"]);
    assert!(!wrote, "{wout}");
    assert!(wout.contains("refused: face 05 is locked by cat"), "{wout}");
    let (ok, out) = wait_out(slow);
    assert!(ok, "{out}");
    assert_eq!(out.matches("check 05.01:").count(), 1, "{out}");
    assert!(!out.contains("drift:"), "{out}");
    e.unlock("cat");
    let log = e.log();
    assert_eq!(entry_seqs(&log, Some("check"), Some(1), None).len(), 1, "{log}");
    let line = log.lines().find(|l| l.contains("\"kind\":\"check\"")).expect("check event");
    assert!(line.contains(&format!("\"commit\":\"{sha}\"")), "{line}");
    assert!(!line.contains("drift:"), "{line}");
    assert_eq!(entry_seqs(&log, Some("face"), None, Some("01")).len(), before, "{log}");
    assert!(!log.contains("something new"), "{log}");
}

#[test]
fn check_refuses_if_another_check_is_filed_first() {
    let e = Env::ready("ckrace");
    e.open("src/a.rs", slow_check(1));
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    assert!(e.ret(1, &sha, "bob").0);
    // One winner through lockout: each checker locks face 05, runs check, releases.
    let a = {
        let root = e.root.clone();
        std::thread::spawn(move || check_with_lockout(&root, "cat"))
    };
    let b = {
        let root = e.root.clone();
        std::thread::spawn(move || check_with_lockout(&root, "kit"))
    };
    let results = vec![a.join().unwrap(), b.join().unwrap()];
    let wins = results.iter().filter(|(ok, _)| *ok).count();
    assert_eq!(wins, 1, "{results:?}");
    for (ok, out) in &results {
        if !*ok {
            assert!(
                out.contains("changed while the checks ran (it is now at 'review'")
                    || out.contains("already passed its check")
                    || out.contains("is locked by")
                    || out.contains("lockout first"),
                "{out}"
            );
        }
    }
    let log = e.log();
    assert_eq!(log.lines().filter(|l| l.contains("\"kind\":\"check\"")).count(), 1, "{log}");
}

fn check_with_lockout(root: &PathBuf, who: &str) -> (bool, String) {
    let bin = env!("CARGO_BIN_EXE_workstation");
    let lock = Command::new(bin)
        .env("WF_ROOT", root)
        .args(["lockout", PG, "05", "--reason", "work", "--as", who])
        .output()
        .unwrap();
    let lock_out = format!("{}{}", String::from_utf8_lossy(&lock.stdout), String::from_utf8_lossy(&lock.stderr));
    if !lock.status.success() {
        return (false, lock_out);
    }
    let check = Command::new(bin)
        .env("WF_ROOT", root)
        .args(["check", PG, "1", "--as", who])
        .output()
        .unwrap();
    let check_out = format!("{}{}", String::from_utf8_lossy(&check.stdout), String::from_utf8_lossy(&check.stderr));
    let _ = Command::new(bin)
        .env("WF_ROOT", root)
        .args(["release", PG, "--as", who])
        .output();
    (check.status.success(), check_out)
}

// Unix-only: set_mode (std::os::unix) makes 04.md unreadable. Windows permissions do not.
#[cfg(unix)]
#[test]
fn verify_reports_missing_unreadable_and_changed_views() {
    let e = Env::ready("views");
    let page = e.page();
    fs::remove_file(page.join("01.md")).unwrap();
    fs::write(page.join("06.md"), "hand edited\n").unwrap();
    let un = page.join("04.md");
    let mut perms = fs::metadata(&un).unwrap().permissions();
    perms.set_mode(0o000);
    fs::set_permissions(&un, perms).unwrap();

    let (ok, out) = e.wf(&["verify", PG]);
    assert!(!ok, "{out}");
    assert!(out.contains("missing view files: 01.md"), "{out}");
    assert!(out.contains("unreadable view files: 04.md"), "{out}");
    assert!(out.contains("view files differ from the log (hand edit or a failed reprint): 06.md"), "{out}");

    e.no(&["face-write", PG, "06", "--text", "x", "--as", "pri"], "missing view files: 01.md");
    e.no(&["face-write", PG, "06", "--text", "x", "--as", "pri"], "unreadable view files: 04.md");
    e.no(&["face-write", PG, "06", "--text", "x", "--as", "pri"], "view files differ from the log (hand edit or a failed reprint): 06.md");

    let (ok, out) = e.wf(&["verify", PG, "--fix"]);
    assert!(!ok, "{out}");
    assert!(out.contains("reprinted from the log: 01.md, 06.md"), "{out}");
    assert!(out.contains("unreadable view files: 04.md"), "{out}");
    assert!(page.join("01.md").is_file());
    assert!(fs::read_to_string(page.join("06.md")).unwrap().contains("read 04"));

    let mut perms = fs::metadata(&un).unwrap().permissions();
    perms.set_mode(0o644);
    fs::set_permissions(&un, perms).unwrap();
    let out = e.ok(&["verify", PG]);
    assert!(out.contains("every view matches the log"), "{out}");
}

#[test]
fn return_refuses_a_rename_out_of_scope() {
    let e = Env::ready("ren");
    e.open("src/a.rs,src/c.rs", "cargo --version");
    let name = format!("{PG}.05.01");
    let prompt = fs::read_to_string(e.page().join("05.01/PROMPT.md")).unwrap();
    let hash = prompt.lines().find_map(|l| l.strip_prefix("Pack hash: ")).unwrap().split(' ').next().unwrap().to_string();
    e.git(&["checkout", "-q", "-B", &format!("pass/{name}"), "main"]);
    e.git(&["mv", "src/b.rs", "src/c.rs"]);
    fs::write(e.root.join("game/src/a.rs"), "a = 2\n").unwrap();
    fs::create_dir_all(e.root.join("game/.workshop/returns")).unwrap();
    let ret = format!("pack: {hash}\ndone: renamed b to c\nchanged: create src/c.rs, modify src/a.rs\nnoticed: none\nw01: done - a is 2\nproof: tests\ndesign review: kit docs compared (test)\nnot done: none\nunprompted: none\noverflow: none\n");
    fs::write(e.root.join(format!("game/.workshop/returns/{name}.md")), ret).unwrap();
    e.git(&["add", "-A"]);
    e.git(&["commit", "-q", "-m", "work"]);
    let sha = e.git(&["rev-parse", "HEAD"]);
    e.git(&["checkout", "-q", "main"]);
    let (ok, out) = e.ret(1, &sha, "bob");
    assert!(!ok && out.contains("src/b.rs outside may touch"), "{out}");
    assert!(e.log().contains("\"kind\":\"return-refused\""));
}

#[test]
fn return_keeps_git_letters_and_prints_them_as_evidence() {
    let e = Env::checked("gitlist");
    let face05 = fs::read_to_string(e.page().join("05.md")).unwrap();
    assert!(face05.contains("git: A .workshop/returns/10.10.10.0401.05.01.md, M src/a.rs"), "{face05}");
    assert!(face05.contains("changed: modify src/a.rs"), "{face05}");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"]);
    let rec = e.held("05", "pri", &["close", PG, "1", "--as", "pri"]);
    assert!(rec.contains("git: A .workshop/returns/10.10.10.0401.05.01.md, M src/a.rs"), "{rec}");
}

#[test]
fn torn_last_log_line_is_named_and_left_alone() {
    let e = Env::ready("torn");
    let log = e.page().join("log.jsonl");
    let before = e.log();
    let n = before.lines().count();
    let cut = before.rfind(',').expect("comma in last line");
    let torn = format!("{}\n", &before[..cut]).into_bytes();
    fs::write(&log, &torn).unwrap();
    let msg = format!("last line is half written: entry {n}; nothing was changed");
    e.no(&["verify", PG], &msg);
    e.no(&["verify", PG, "--fix"], &msg);
    e.no(&["status", PG], &msg);
    e.no(&["face-write", PG, "06", "--text", "x", "--as", "pri"], &msg);
    assert_eq!(fs::read(&log).unwrap(), torn);
}

#[test]
fn close_passed_refuses_face_01_change_after_signoff_even_with_a_stored_note() {
    let e = Env::checked("close-after");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--cards", "w01=carried", "--note", "hold for later (t275u)", "--as", "pri"]);
    e.held("01", "pri", &["face-write", PG, "01", "--text", "Goal: a.\nDone when: something new.", "--as", "pri"]);
    e.held_no("05", "pri", &["close", PG, "1", "--as", "pri"], "face 01 changed after the signoff entry");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--cards", "w01=carried", "--note", "same goal (t275u)", "--as", "pri"]);
    let rec = e.held("05", "pri", &["close", PG, "1", "--as", "pri"]);
    assert!(rec.contains("w01 carried"), "{rec}");
}

#[test]
fn grant_ref_must_be_nonblank() {
    let e = Env::ready("grantref");
    e.no(&["grant", PG, "--paths", "lib/", "--ref", " ", "--as", "mat"], "--ref must have non-blank text");
    e.ok(&["grant", PG, "--paths", "lib/", "--ref", "t275u", "--as", "mat"]);
    assert!(e.log().contains("\"ref\":\"t275u\""));
}

#[test]
fn log_without_trailing_newline_is_named_and_left_alone() {
    let e = Env::ready("nonewline");
    let log = e.page().join("log.jsonl");
    let before = e.log();
    let n = before.lines().count();
    assert!(before.ends_with('\n'), "{before:?}");
    let stripped = before.trim_end_matches('\n');
    fs::write(&log, stripped).unwrap();
    let msg = format!("last line has no newline: entry {n}; nothing was changed");
    e.no(&["verify", PG], &msg);
    e.no(&["verify", PG, "--fix"], &msg);
    e.no(&["status", PG], &msg);
    e.no(&["face-write", PG, "06", "--text", "x", "--as", "pri"], &msg);
    assert_eq!(fs::read_to_string(&log).unwrap(), stripped);
}

#[test]
fn log_append_source_writes_one_record_and_syncs_new_dir() {
    let src = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/log.rs"));
    let append = src.split("pub fn append").nth(1).and_then(|s| s.split("fn write_record").next()).unwrap_or("");
    assert!(!src.contains("writeln!(f"), "append must not use writeln! (it writes the line and the newline separately)");
    assert!(append.contains("write_record") && src.contains("write_all"), "append should write the JSON line and its newline in one write");
    assert!(append.contains("sync_all"), "append should sync the log file");
    assert!(
        append.contains("sync_dir") || append.contains("parent()"),
        "when append creates log.jsonl it should sync the page folder"
    );
}

// Unix-only: std::os::unix::fs::symlink. Windows symlinks need a different API and extra rights.
#[cfg(unix)]
#[test]
fn verify_reports_a_view_symlink_and_fix_replaces_it_without_writing_through() {
    let e = Env::ready("symlink");
    let page = e.page();
    let outside = e.root.join("outside-01.md");
    let original = fs::read_to_string(page.join("01.md")).unwrap();
    fs::write(&outside, &original).unwrap();
    fs::remove_file(page.join("01.md")).unwrap();
    unix_fs::symlink(&outside, page.join("01.md")).unwrap();
    assert!(page.join("01.md").is_symlink());

    let dangling_target = e.root.join("missing-06.md");
    fs::remove_file(page.join("06.md")).unwrap();
    unix_fs::symlink(&dangling_target, page.join("06.md")).unwrap();
    assert!(!dangling_target.exists());

    let (ok, out) = e.wf(&["verify", PG]);
    assert!(!ok, "{out}");
    assert!(out.contains("view files differ from the log (hand edit or a failed reprint): 01.md"), "{out}");
    assert!(out.contains("06.md"), "{out}");

    e.no(&["face-write", PG, "06", "--text", "x", "--as", "pri"], "view files differ from the log (hand edit or a failed reprint): 01.md");

    let out = e.ok(&["verify", PG, "--fix"]);
    assert!(out.contains("reprinted from the log: 01.md"), "{out}");
    assert!(out.contains("06.md"), "{out}");
    assert!(page.join("01.md").is_file() && !page.join("01.md").is_symlink(), "01.md should be a regular file");
    assert!(page.join("06.md").is_file() && !page.join("06.md").is_symlink(), "06.md should be a regular file");
    assert_eq!(fs::read_to_string(&outside).unwrap(), original, "must not write through the symlink");
    assert!(!dangling_target.exists(), "must not create a file at the dangling target");
    assert!(e.ok(&["verify", PG]).contains("every view matches the log"));
}

#[test]
fn return_accepts_git_paths_with_spaces_tabs_newlines_and_non_ascii() {
    let e = Env::ready("qpath");
    e.git(&["config", "core.quotepath", "true"]);
    e.open("src/", "cargo --version");
    let name = format!("{PG}.05.01");
    let prompt = fs::read_to_string(e.page().join("05.01/PROMPT.md")).unwrap();
    let hash = prompt.lines().find_map(|l| l.strip_prefix("Pack hash: ")).unwrap().split(' ').next().unwrap().to_string();
    e.git(&["checkout", "-q", "-B", &format!("pass/{name}"), "main"]);
    let game = e.root.join("game");
    fs::write(game.join("src/a space.rs"), "space\n").unwrap();
    // NTFS rejects TAB/LF in filenames (Windows error 123); Unix git paths still covered below.
    #[cfg(unix)]
    {
        fs::write(game.join("src/a\tb.rs"), "tab\n").unwrap();
        fs::write(game.join("src/a\nb.rs"), "newline\n").unwrap();
    }
    fs::write(game.join("src/é.rs"), "eacute\n").unwrap();
    fs::create_dir_all(game.join(".workshop/returns")).unwrap();
    let ret = format!(
        "pack: {hash}\ndone: unusual names\nchanged: create src/a space.rs\nnoticed: none\nw01:\n  why: test harness\n  status: done\n  did: names\n  issues: none\npack review: none\nproof: tests\ndesign review: docs/AXIOMS.md and docs/DESIGN.md match\nnot done: none\nunprompted: none\noverflow: none\n"
    );
    fs::write(game.join(format!(".workshop/returns/{name}.md")), ret).unwrap();
    e.git(&["add", "-A"]);
    e.git(&["commit", "-q", "-m", "work"]);
    let sha = e.git(&["rev-parse", "HEAD"]);
    e.git(&["checkout", "-q", "main"]);
    let name_ret = format!("{PG}.05.01");
    e.lock("05", "bob");
    let (ok, out) = e.wf_git(
        &["return", PG, "1", "--branch", &format!("pass/{name_ret}"), "--commit", &sha, "--file", &format!(".workshop/returns/{name_ret}.md"), "--as", "bob"],
        "core.quotePath",
        "true",
    );
    assert!(ok, "{out}");
    e.unlock("bob");
    let log = e.log();
    assert!(log.contains("src/a space.rs"), "{log}");
    #[cfg(unix)]
    {
        assert!(log.contains("src/a\\tb.rs"), "{log}");
        assert!(log.contains("src/a\\nb.rs"), "{log}");
    }
    assert!(log.contains("src/é.rs"), "{log}");
}

// Unix-only: std::os::unix::fs::symlink. Windows symlinks need a different API and extra rights.
#[cfg(unix)]
#[test]
fn verify_reports_a_symlinked_pass_folder_and_fix_refuses_without_writing_through() {
    let e = Env::ready("symdir");
    e.open("src/a.rs", "cargo --version");
    let page = e.page();
    let outside = e.root.join("ext-0501");
    fs::rename(page.join("05.01"), &outside).unwrap();
    unix_fs::symlink(&outside, page.join("05.01")).unwrap();
    assert!(page.join("05.01").is_symlink());

    let pack = outside.join("PACK.md");
    let original = fs::read_to_string(&pack).unwrap();

    let (ok, out) = e.wf(&["verify", PG]);
    assert!(!ok, "{out}");
    assert!(out.contains("view files differ from the log (hand edit or a failed reprint):"), "{out}");
    assert!(out.contains("05.01/PACK.md"), "{out}");
    assert!(out.contains("05.01/AGENTS.md"), "{out}");

    let (ok, out) = e.wf(&["verify", PG, "--fix"]);
    assert!(!ok, "{out}");
    assert!(out.contains("linked folder: 05.01"), "{out}");
    assert!(out.contains("nothing was changed"), "{out}");
    assert_eq!(fs::read_to_string(&pack).unwrap(), original, "must not write through the linked folder");
    assert!(page.join("05.01").is_symlink(), "must not replace the linked folder");

    e.no(
        &["face-write", PG, "06", "--text", "x", "--as", "pri"],
        "view files differ from the log (hand edit or a failed reprint):",
    );
    assert_eq!(fs::read_to_string(&pack).unwrap(), original, "a write must not touch the outside folder");
    assert_eq!(fs::read_to_string(outside.join("PACK.md")).unwrap(), original);
}

// Unix-only: nlink() is std::os::unix::fs::MetadataExt. Windows names that count differently.
#[cfg(unix)]
#[test]
fn reprint_replaces_a_hardlinked_view_without_writing_through() {
    let e = Env::ready("hardlink");
    let page = e.page();
    let view = page.join("06.md");
    let outside = e.root.join("hard-06.md");
    let original = fs::read_to_string(&view).unwrap();
    fs::hard_link(&view, &outside).unwrap();
    assert_eq!(fs::metadata(&view).unwrap().nlink(), 2);

    e.held("04", "pri", &["face-write", PG, "06", "--text", "new note", "--as", "pri"]);

    assert_eq!(fs::read_to_string(&outside).unwrap(), original, "must not write through the hard link");
    assert!(view.is_file() && !view.is_symlink(), "06.md should stay a regular file");
    assert_eq!(fs::metadata(&view).unwrap().nlink(), 1, "the hard link should be replaced");
    assert!(fs::read_to_string(&view).unwrap().contains("new note"), "the view should have the new text");
    assert!(!fs::read_to_string(&outside).unwrap().contains("new note"));
}

#[test]
fn draft_refuses_pass_0() {
    let e = Env::ready("pass0");
    let f = e.root.join("pack.txt");
    fs::write(&f, "repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: b must change\n").unwrap();
    let file = f.to_str().unwrap();
    e.held_no("04", "pri", &["draft", PG, "--pass", "0", "--file", file, "--as", "pri"], "refused: pass 0 is not allowed (R9)");
    e.held_no("04", "pri", &["draft", PG, "--pass", "00", "--file", file, "--as", "pri"], "refused: pass 0 is not allowed (R9)");
    e.held_no("04", "pri", &["draft", PG, "--pass", "05.00", "--file", file, "--as", "pri"], "refused: pass 0 is not allowed (R9)");
    assert!(!e.log().contains("\"kind\":\"draft\""), "pass 0 must not be logged");
}

#[test]
fn draft_refuses_a_99th_pass() {
    let start = std::time::Instant::now();
    let e = Env::ready("pass98");
    seed_closed_passes(&e, 98);
    let f = e.root.join("pack.txt");
    fs::write(&f, with_done_when("repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: b must change\n")).unwrap();
    let file = f.to_str().unwrap();
    let st = e.ok(&["status", PG]);
    assert!(st.contains("05.98  closed"), "{st}");
    // One hold covers the three refusals. The lock sits outside the snapshot: a refusal must not append.
    e.lock("04", "pri");
    let before = e.log();
    e.no(&["draft", PG, "--file", file, "--as", "pri"], "counter 98 reached: after 98 is open (QD16); ask Prime");
    assert_eq!(e.log(), before, "a refused 99th draft must not append");
    e.no(&["draft", PG, "--pass", "99", "--file", file, "--as", "pri"], "counter 98 reached: after 98 is open (QD16); ask Prime");
    e.no(&["draft", PG, "--pass", "05.99", "--file", file, "--as", "pri"], "counter 98 reached: after 98 is open (QD16); ask Prime");
    e.unlock("pri");
    let elapsed = start.elapsed();
    // Windows runners need more wall time for 98+ sequential in-process passes (subprocess overhead).
    #[cfg(not(windows))]
    assert!(
        elapsed < std::time::Duration::from_secs(10),
        "99-pass test took {elapsed:?}, want under 10 s"
    );
    #[cfg(windows)]
    assert!(
        elapsed < std::time::Duration::from_secs(240),
        "99-pass test took {elapsed:?}, want under 240 s on Windows"
    );
}

// Unix-only: std::os::unix::fs::symlink. Windows symlinks need a different API and extra rights.
#[cfg(unix)]
#[test]
fn reprint_failure_after_append_says_logged_as() {
    let e = Env::ready("loggedas");
    e.draft("src/a.rs", "cargo --version");
    let page = e.page();
    let outside = e.root.join("ext-0501");
    fs::create_dir_all(&outside).unwrap();
    unix_fs::symlink(&outside, page.join("05.01")).unwrap();
    e.lock("05", "pri");
    let n = e.log().lines().count() + 1;
    let (ok, out) = e.wf(&["pack", PG, "1", "--as", "pri"]);
    assert!(!ok, "{out}");
    assert!(
        out.contains(&format!("logged as entry {n}; views not reprinted ("))
            && out.contains("linked folder: 05.01")
            && out.contains(&format!("run ws verify {PG} --fix")),
        "{out}"
    );
    assert_eq!(e.log().lines().count(), n, "the pack must have been logged");
    assert!(e.log().contains("\"kind\":\"pack\""), "{}", e.log());
    assert!(page.join("05.01").is_symlink(), "must not replace the pre-made link");
    assert!(fs::read_dir(&outside).unwrap().next().is_none(), "must not write through the linked folder");
    // Catch 16: release refuses when views were left unprinted on purpose. Cleanup only.
    let _ = e.try_unlock("pri");
}

#[test]
fn reprint_failure_when_temp_path_is_a_directory_says_logged_as() {
    let e = Env::ready("tmptmp");
    // Lock before the temp directory exists: lockout reprints 06.md, and that reprint uses the same temp path.
    e.lock("04", "pri");
    fs::create_dir(e.page().join(".06.md.wf-tmp")).unwrap();
    let n = e.log().lines().count() + 1;
    let (ok, out) = e.wf(&["face-write", PG, "06", "--text", "x", "--as", "pri"]);
    assert!(!ok, "{out}");
    assert!(
        out.contains(&format!("logged as entry {n}; views not reprinted ("))
            && out.contains("cannot write")
            && out.contains(&format!("run ws verify {PG} --fix")),
        "{out}"
    );
    assert!(!out.contains("nothing was changed"), "{out}");
    assert_eq!(e.log().lines().count(), n, "the face write must have been logged");
    fs::remove_dir(e.page().join(".06.md.wf-tmp")).unwrap();
    // The face write is in the log and 06.md was not reprinted. Release refuses a dirty view, so reprint from the log first. The assertion text above is unchanged.
    e.ok(&["verify", PG, "--fix"]);
    e.unlock("pri");
}

#[test]
fn write_atomic_source_opens_temp_with_create_new() {
    let src = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/render.rs"));
    let body = src.split("fn write_atomic").nth(1).and_then(|s| s.split("pub fn edited").next()).unwrap_or("");
    assert!(body.contains("create_new(true)"), "write_atomic should open the temp file with create_new");
    assert!(!body.contains("File::create"), "write_atomic must not use File::create (it follows a symlink at the temp path)");
}

#[test]
fn halt_and_resume_need_prime_or_person_and_a_note_with_ref() {
    let e = Env::ready("halt");
    e.no(&["halt", PG, "--note", "stop (t1)", "--as", "bob"], "only Prime (pri) or the person (mat)");
    e.no(&["halt", PG, "--as", "pri"], "--note needs a reason and a (ref)");
    e.no(&["halt", PG, "--note", "stop", "--as", "pri"], "--note needs a reason and a (ref)");
    e.no(&["halt", PG, "--note", "  (t1)", "--as", "pri"], "--note needs a reason and a (ref)");
    e.ok(&["halt", PG, "--note", "wait for Matthew (t301u)", "--as", "mat"]);
    assert!(e.log().contains("\"kind\":\"halt\"") && e.log().contains("wait for Matthew (t301u)"), "{}", e.log());
    e.no(&["halt", PG, "--note", "again (t1)", "--as", "pri"], "already halted");
    e.no(&["resume", PG, "--note", "go", "--as", "pri"], "--note needs a reason and a (ref)");
    e.no(&["resume", PG, "--note", "go (t1)", "--as", "bob"], "only Prime (pri) or the person (mat)");
    e.ok(&["resume", PG, "--note", "answered (t302u)", "--as", "pri"]);
    assert!(e.log().contains("\"kind\":\"resume\"") && e.log().contains("answered (t302u)"), "{}", e.log());
    e.no(&["resume", PG, "--note", "again (t1)", "--as", "pri"], "is not halted");
    assert!(e.ok(&["help"]).contains("halt <page> --note"));
    assert!(e.ok(&["verify", PG]).contains("ok: log chain holds"));
}

#[test]
fn halt_is_refused_while_a_pass_is_open() {
    let e = Env::ready("halt-open-pack");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.no(&["halt", PG, "--note", "stop (t1)", "--as", "pri"], "refused: 05.01 is at 'pack'; halt only when no pass is open");
    e.issue_pass(1);
    e.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);
    e.no(&["halt", PG, "--note", "stop (t1)", "--as", "mat"], "refused: 05.01 is at 'open'");
    let e = Env::checked("halt-review");
    let before = e.log();
    e.no(&["halt", PG, "--note", "stop (t1)", "--as", "pri"], "refused: 05.01 is at 'review'");
    assert_eq!(e.log(), before, "a refused halt must not append");
}

#[test]
fn halted_page_shows_in_status_and_stops_draft_pack_claim() {
    let e = Env::ready("halted");
    e.draft("src/a.rs", "cargo --version");
    e.ok(&["halt", PG, "--note", "wait for Matthew (t301u)", "--as", "pri"]);
    let st = e.ok(&["status", PG]);
    assert!(st.contains("halted:  by pri at ") && st.contains("wait for Matthew (t301u)"), "{st}");
    assert!(st.contains("next:    halted. Prime (pri) or the person (mat) resumes it: ws resume 10.10.10.0401 --note"), "{st}");
    let f = e.root.join("pack.txt");
    let file = f.to_str().unwrap();
    // Draft, pack and claim need different holds, so each refusal keeps its own snapshot.
    e.lock("04", "pri");
    let before = e.log();
    let draft = ["draft", PG, "--pass", "1", "--file", file, "--as", "pri"];
    e.no(&draft, "refused: page 10.10.10.0401 is halted (by pri, entry ");
    e.no(&draft, "Prime (pri) or the person (mat) resumes it: ws resume 10.10.10.0401");
    assert_eq!(e.log(), before, "refusals on a halted page must not append");
    e.unlock("pri");
    e.lock("05", "pri");
    let before = e.log();
    let pack = ["pack", PG, "1", "--as", "pri"];
    e.no(&pack, "refused: page 10.10.10.0401 is halted (by pri, entry ");
    e.no(&pack, "Prime (pri) or the person (mat) resumes it: ws resume 10.10.10.0401");
    assert_eq!(e.log(), before, "refusals on a halted page must not append");
    e.unlock("pri");
    e.lock("05", "bob");
    let before = e.log();
    let claim = ["claim", PG, "1", "--as", "bob"];
    e.no(&claim, "refused: page 10.10.10.0401 is halted (by pri, entry ");
    e.no(&claim, "Prime (pri) or the person (mat) resumes it: ws resume 10.10.10.0401");
    assert_eq!(e.log(), before, "refusals on a halted page must not append");
    e.unlock("bob");
    let later = e.wf_at(&["observe", PG], Some(4_000_000_000)).1;
    assert!(!later.contains("stalled"), "{later}");
    e.ok(&["resume", PG, "--note", "answered (t302u)", "--as", "mat"]);
    assert!(!e.ok(&["status", PG]).contains("halted"));
    assert!(e.wf_at(&["observe", PG], Some(4_000_000_000)).1.contains("stalled"));
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.held("05", "pri", &["issue", PG, "1", "--as", "pri"]);
    e.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);
}

#[test]
fn draft_is_refused_while_an_earlier_pass_is_not_closed() {
    let e = Env::ready("draft-open");
    let f = e.root.join("pack.txt");
    let file = f.to_str().unwrap().to_string();
    let refused = |tail: &str, next: &str| {
        e.lock("04", "pri");
        let before = e.log();
        e.no(&["draft", PG, "--file", &file, "--as", "pri"], &format!("refused: 05.01 is at '{tail}' and not closed"));
        e.no(&["draft", PG, "--file", &file, "--as", "pri"], next);
        assert_eq!(e.log(), before, "a refused draft must not append");
        e.unlock("pri");
    };
    e.draft("src/a.rs", "cargo --version");
    refused("draft", "Next for 05.01: Prime releases it: ws pack 10.10.10.0401 1, or redraft it: ws draft 10.10.10.0401 --pass 1");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    refused("pack", "Next for 05.01: Prime issues it: ws issue 10.10.10.0401 1 --as pri");
    e.issue_pass(1);
    refused("pack", "Next for 05.01: a builder claims it: ws claim 10.10.10.0401 1");
    e.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);
    refused("open", "Next for 05.01: bob pushes the work, then ws return 10.10.10.0401 1");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a is 2");
    assert!(e.ret(1, &sha, "bob").0);
    refused("return", "Next for 05.01: a checker (not the builder) runs ws check 10.10.10.0401 1");
    e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
    refused("review", "Next for 05.01: Prime (pri) reads the check report, then ws signoff 10.10.10.0401 1");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"]);
    refused("review", "Next for 05.01: ws close 10.10.10.0401 1");
    e.held("05", "pri", &["close", PG, "1", "--as", "pri"]);
    e.held("04", "pri", &["face-write", PG, "06", "--text", "read 04 and closed 05.01", "--as", "pri"]);
    assert!(e.held("04", "pri", &["draft", PG, "--file", &file, "--as", "pri"]).contains("drafted 05.02"));
}

#[test]
fn draft_overlap_ok_lets_prime_draft_while_a_pass_is_open() {
    let e = Env::ready("draft-ov");
    e.open("src/a.rs", "cargo --version");
    let f = e.root.join("p2.txt");
    fs::write(&f, with_done_when("repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/b.rs\nchecks: cargo --version\nstop if: b must change\n")).unwrap();
    let file = f.to_str().unwrap();
    e.lock("04", "pri");
    let before = e.log();
    e.no(&["draft", PG, "--file", file, "--as", "pri"], "refused: 05.01 is at 'open' and not closed");
    assert_eq!(e.log(), before, "a refused draft must not append");
    e.unlock("pri");
    let out = e.held("04", "pri", &[
        "draft", PG, "--file", file, "--overlap-ok", "1", "--why", "several models can work one page (t262u)", "--as", "pri",
    ]);
    assert!(out.contains("drafted 05.02"), "{out}");
    assert!(e.log().contains("\"overlap_ok\":1") && e.log().contains("several models can work one page (t262u)"), "{}", e.log());
    // a pass still at draft cannot be overlapped
    let f3 = e.root.join("p3.txt");
    fs::write(&f3, with_done_when("repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/b.rs\nchecks: cargo --version\nstop if: b must change\n")).unwrap();
    e.held_no("04", "pri", 
        &["draft", PG, "--file", f3.to_str().unwrap(), "--overlap-ok", "1", "--why", "again (t262u)", "--as", "pri"],
        "refused: 05.02 is at 'draft' and not closed",
    );
    e.held_no("04", "pri", 
        &["draft", PG, "--file", f3.to_str().unwrap(), "--overlap-ok", "2", "--why", "again (t262u)", "--as", "pri"],
        "--overlap-ok 05.02 is not open (tail is draft)",
    );

    let plan = with_done_when("repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/b.rs\nchecks: cargo --version\nstop if: b must change\n");
    let e = Env::ready("draft-ov-pack");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let f = e.root.join("p2.txt");
    fs::write(&f, &plan).unwrap();
    assert!(e.held("04", "pri", &[
        "draft", PG, "--file", f.to_str().unwrap(), "--overlap-ok", "1", "--why", "several models can work one page (t262u)", "--as", "pri",
    ]).contains("drafted 05.02"));

    let e = Env::checked("draft-ov-rev");
    let f = e.root.join("p2.txt");
    fs::write(&f, &plan).unwrap();
    assert!(e.held("04", "pri", &[
        "draft", PG, "--file", f.to_str().unwrap(), "--overlap-ok", "1", "--why", "several models can work one page (t262u)", "--as", "pri",
    ]).contains("drafted 05.02"));
}

#[test]
fn pack_refuses_overlapping_may_touch() {
    let e = Env::ready("ov-ref");
    e.open("src/a.rs", "cargo --version");
    let f = e.root.join("pack.txt");
    fs::write(&f, with_done_when("repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/\nchecks: cargo --version\nstop if: b must change\n")).unwrap();
    e.held("04", "pri", &[
        "draft", PG, "--file", f.to_str().unwrap(), "--overlap-ok", "1", "--why", "shared files (t275u)", "--as", "pri",
    ]);
    let (ok, out) = e.held_wf("05", "pri", &["pack", PG, "2", "--as", "pri"]);
    assert!(!ok, "{out}");
    assert!(out.contains("overlaps open pass 05.01") && out.contains("src/") && out.contains("src/a.rs"), "{out}");
}

#[test]
fn pack_allows_overlap_with_flag() {
    let e = Env::ready("ov-ok");
    e.open("src/a.rs", "cargo --version");
    let f = e.root.join("pack.txt");
    fs::write(&f, with_done_when("repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: b must change\n")).unwrap();
    e.held("04", "pri", &[
        "draft", PG, "--file", f.to_str().unwrap(), "--overlap-ok", "1", "--why", "shared files (t275u)", "--as", "pri",
    ]);
    e.held_no("05", "pri", &["pack", PG, "2", "--overlap-ok", "1", "--as", "pri"], "missing --why");
    e.held_no("05", "pri", &["pack", PG, "2", "--overlap-ok", "1", "--why", "no ref", "--as", "pri"], "--why needs a reason and a (ref)");
    e.held("05", "pri", &["pack", PG, "2", "--overlap-ok", "1", "--why", "shared files (t275u)", "--as", "pri"]);
    assert!(e.log().contains("\"overlap_ok\":1") && e.log().contains("shared files (t275u)"), "{}", e.log());
}

#[test]
fn plus_one_is_not_read_as_pass_1() {
    let e = Env::ready("plus1");
    e.draft("src/a.rs", "cargo --version");
    let f = e.root.join("pack.txt");
    let file = f.to_str().unwrap();
    e.lock("04", "pri");
    let before = e.log();
    e.no(&["draft", PG, "--pass", "+1", "--file", file, "--as", "pri"], "bad --pass");
    assert_eq!(e.log(), before, "+1 must not be accepted as pass 1");
    e.unlock("pri");
    e.lock("05", "pri");
    let before = e.log();
    e.no(&["pack", PG, "+1", "--as", "pri"], "give the pass number, like 3 or 05.03");
    assert_eq!(e.log(), before, "+1 must not be accepted as pass 1");
    e.unlock("pri");
    // a real pack of pass 1 still works, so the earlier +1 did not consume it
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
}

#[test]
fn pass_100_is_not_printed_as_05_100() {
    let e = Env::ready("p100");
    let (ok, out) = e.held_wf("05", "pri", &["pack", PG, "100", "--as", "pri"]);
    assert!(!ok, "{out}");
    assert!(out.contains("no pass 100 on this page"), "{out}");
    assert!(!out.contains("05.100"), "{out}");
}

#[test]
fn halt_note_refuses_a_newline() {
    let e = Env::ready("halt-nl");
    let before = e.log();
    e.no(
        &["halt", PG, "--note", "wait for Matthew (t301u)\nnext: draft", "--as", "pri"],
        "--note cannot contain control characters",
    );
    e.no(&["halt", PG, "--note", "wait\there (t1)", "--as", "pri"], "--note cannot contain control characters");
    e.no(&["halt", PG, "--note", "wait\rhere (t1)", "--as", "pri"], "--note cannot contain control characters");
    assert_eq!(e.log(), before, "a refused halt must not append");
    let st = e.ok(&["status", PG]);
    assert!(!st.lines().any(|l| l.trim() == "next: draft"), "{st}");
    assert!(!st.contains("halted:"), "{st}");
    e.ok(&["halt", PG, "--note", "wait for Matthew (t301u)", "--as", "pri"]);
    e.no(&["resume", PG, "--note", "go\non (t1)", "--as", "pri"], "--note cannot contain control characters");
    let log = e.log();
    assert!(log.contains("\"kind\":\"halt\""), "{log}");
    assert!(!log.contains("\"kind\":\"resume\""), "{log}");
}

#[test]
fn job_box_names_axioms_in_the_kit_folder() {
    let e = Env::ready("kitpath");
    e.draft("src/a.rs", "cargo --version");
    let out = e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    assert!(out.contains("kit folder") && out.contains("docs/AXIOMS.md") && out.contains("not the run folder that holds pages/"), "{out}");
    let agents = fs::read_to_string(e.page().join("05.01/AGENTS.md")).unwrap();
    assert!(agents.contains("kit docs/AXIOMS.md") && agents.contains("not the run folder with pages/"), "{agents}");
    let pack = fs::read_to_string(e.page().join("05.01/PACK.md")).unwrap();
    assert!(pack.contains("in the kit folder") && pack.contains("docs/DESIGN.md"), "{pack}");
}


/// Copies of the three real pages live in-repo under tests/fixtures/real-pages.
/// A missing fixture is a hard failure (never a silent skip).
fn real_pages_dir() -> PathBuf {
    if let Ok(p) = std::env::var("WF_TEST_PAGES") {
        let p = PathBuf::from(p);
        assert!(
            p.join("90.10.00.0001/log.jsonl").is_file(),
            "WF_TEST_PAGES={}: missing 90.10.00.0001/log.jsonl",
            p.display()
        );
        return p;
    }
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/real-pages");
    assert!(
        fixture.join("90.10.00.0001/log.jsonl").is_file(),
        "missing real-pages fixture at {} (expected tests/fixtures/real-pages)",
        fixture.display()
    );
    fixture
}

fn copy_dir(src: &PathBuf, dst: &PathBuf) {
    fs::create_dir_all(dst).unwrap();
    for ent in fs::read_dir(src).unwrap() {
        let ent = ent.unwrap();
        let name = ent.file_name();
        if name == ".wf-lock" {
            continue;
        }
        let from = ent.path();
        let to = dst.join(&name);
        let meta = fs::symlink_metadata(&from).unwrap();
        if meta.is_dir() {
            copy_dir(&from, &to);
        } else if meta.file_type().is_file() {
            fs::copy(&from, &to).unwrap();
        }
    }
}

fn file_bytes(dir: &PathBuf) -> std::collections::BTreeMap<String, Vec<u8>> {
    let mut out = std::collections::BTreeMap::new();
    fn walk(base: &PathBuf, cur: &PathBuf, out: &mut std::collections::BTreeMap<String, Vec<u8>>) {
        for ent in fs::read_dir(cur).unwrap() {
            let ent = ent.unwrap();
            let p = ent.path();
            if p.is_dir() {
                walk(base, &p, out);
            } else if p.is_file() {
                let rel = p.strip_prefix(base).unwrap().to_string_lossy().to_string();
                out.insert(rel, fs::read(&p).unwrap());
            }
        }
    }
    walk(dir, dir, &mut out);
    out
}

/// w01: copies of the three real pages still verify with the current templates.
/// Past packs have no template version, so they must reprint from the v1 (8eb1fdb) text.
#[test]
fn past_packed_pages_still_verify() {
    let src = real_pages_dir();
    let root = std::env::temp_dir().join(format!("wf-test-{}-realpages", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("pages")).unwrap();
    let addrs = ["90.10.00.0001", "90.20.00.0001", "90.30.00.0001"];
    for addr in addrs {
        copy_dir(&src.join(addr), &root.join("pages").join(addr));
    }
    let bin = env!("CARGO_BIN_EXE_workstation");
    for addr in addrs {
        let before = file_bytes(&root.join("pages").join(addr));
        let v = Command::new(bin).env("WF_ROOT", &root).args(["verify", addr]).output().unwrap();
        let out = format!("{}{}", String::from_utf8_lossy(&v.stdout), String::from_utf8_lossy(&v.stderr));
        assert!(v.status.success(), "verify {addr} failed: {out}");
        assert!(out.contains("ok: log chain holds"), "verify {addr}: {out}");
        let fix = Command::new(bin).env("WF_ROOT", &root).args(["verify", addr, "--fix"]).output().unwrap();
        let fout = format!("{}{}", String::from_utf8_lossy(&fix.stdout), String::from_utf8_lossy(&fix.stderr));
        assert!(fix.status.success(), "verify --fix {addr} failed: {fout}");
        assert!(fout.contains("ok: log chain holds"), "verify --fix {addr} should be a no-op: {fout}");
        assert!(!fout.contains("reprinted"), "verify --fix {addr} must change no file: {fout}");
        let after = file_bytes(&root.join("pages").join(addr));
        assert_eq!(before, after, "verify --fix changed a file on {addr}");
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn new_pack_records_template_version_4() {
    let e = Env::ready("tmpl-ver");
    let f = e.root.join("pack.txt");
    fs::write(
        &f,
        "repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: b must change\ntemplates: 4\ndone-when: checks pass.\n",
    )
    .unwrap();
    e.held("04", "pri", &["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"]);
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let log = e.log();
    assert!(log.contains("\"templates\":\"4\""), "{log}");
    let agents = fs::read_to_string(e.page().join("05.01/AGENTS.md")).unwrap();
    // v3: the build rule lives in the kit rules, reached by hashed link 4.
    assert!(agents.contains("| 4 | kit AGENTS.md, roles and commands | kit AGENTS.md |"), "{agents}");
    assert!(include_str!("../AGENTS.md").contains("cargo clean -p wf"));
}

/// w02: plant each refused class through --as, --title and a note.
#[test]
fn printed_fields_refuse_every_unsafe_char_class() {
    let e = Env::ready("safe-txt");
    let classes: &[(&str, char)] = &[
        ("C0 ESC", '\u{001B}'),
        ("DEL", '\u{007F}'),
        ("C1 NEL", '\u{0085}'),
        ("U+2028", '\u{2028}'),
        ("U+2029", '\u{2029}'),
        ("bidi RLO", '\u{202E}'),
        ("zero-width space", '\u{200B}'),
        ("LTR mark", '\u{200E}'),
        ("RTL mark", '\u{200F}'),
        ("ALM", '\u{061C}'),
        ("soft hyphen", '\u{00AD}'),
        ("function application", '\u{2061}'),
        ("language tag", '\u{E0001}'),
        ("Hangul filler", '\u{3164}'),
        ("choseong filler", '\u{115F}'),
        ("jungseong filler", '\u{1160}'),
    ];
    let before = e.log();
    for (name, ch) in classes {
        let planted = format!("x{ch}y");
        e.no(&["halt", PG, "--note", "wait (t1)", "--as", &planted], "--as cannot contain control characters");
        e.no(
            &["init-page", "10.10.10.0403", "--title", &planted, "--person", "mat", "--prime", "pri", "--grant", "src/", "--grant-ref", "t1", "--as", "mat"],
            "--title cannot contain control characters",
        );
        e.no(&["halt", PG, "--note", &format!("wait{ch} (t1)"), "--as", "pri"], "--note cannot contain control characters");
        let _ = name;
    }
    assert_eq!(e.log(), before, "a refused command must not append");
    // Face text from --file keeps newlines but refuses the rest.
    let f = e.root.join("face01.txt");
    fs::write(&f, "Goal: a.\nDone when: checks pass.\n").unwrap();
    e.held("01", "pri", &["face-write", PG, "01", "--file", f.to_str().unwrap(), "--as", "pri"]);
    fs::write(&f, "Goal: a.\u{001B}hidden\nDone when: checks pass.\n").unwrap();
    e.no(&["face-write", PG, "01", "--file", f.to_str().unwrap(), "--as", "pri"], "--file cannot contain control characters");
    // Mid-text BOM still refused (Pass 2: only one *leading* BOM is stripped).
    fs::write(&f, "Goal: a.\u{FEFF}hidden\nDone when: checks pass.\n").unwrap();
    e.no(&["face-write", PG, "01", "--file", f.to_str().unwrap(), "--as", "pri"], "--file cannot contain control characters");
    // Leading BOM + CRLF are normalized on --file (trap 2); with a lock they write.
    fs::write(&f, "\u{FEFF}Goal: a.\r\nDone when: checks pass.\r\n").unwrap();
    e.held("01", "pri", &["face-write", PG, "01", "--file", f.to_str().unwrap(), "--as", "pri"]);
    e.no(&["halt", PG, "--note", "\u{0301}\u{0301} (t1)", "--as", "pri"], "--note cannot be only combining marks");
    e.no(&["halt", PG, "--note", "wait (t1)", "--as", "\u{0301}\u{0301}"], "--as cannot be only combining marks");
}

#[test]
fn agents_overlap_line_cites_t262u() {
    let t = include_str!("../AGENTS.md");
    let line = t.lines().find(|l| l.contains("overlap-ok")).expect("overlap line");
    assert!(line.contains("t262u"), "{line}");
    assert!(line.contains("sometimes multiple models can sit at this"), "{line}");
    assert!(!t.contains("(t285u)"), "{t}");
}

#[test]
fn job_agents_template_has_clean_and_touch() {
    let t = include_str!("../templates/agents.txt");
    assert!(t.contains("cargo clean -p wf") && t.contains("touch the sources"), "{t}");
}


/// A hostile return job line is logged as evidence, but status, observe and 05.md show it escaped.
#[test]
fn planted_return_job_line_is_escaped_on_status_observe_and_views() {
    let e = Env::ready("esc-job");
    e.open("src/", "cargo --version");
    let hostile = "w01: need - x\u{1b}[2K\r  next: draft";
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], hostile);
    assert!(e.ret(1, &sha, "bob").0, "a hostile return must still be logged");
    let st = e.ok(&["status", PG]);
    assert!(!st.contains('\u{1b}'), "status must not show raw ESC: {st}");
    assert!(!st.contains('\r'), "status must not show raw CR: {st}");
    assert!(!st.lines().any(|l| l.trim() == "next: draft"), "status must not show a fake next line: {st}");
    assert!(st.contains("\\u{1b}"), "status should show escaped ESC: {st}");
    let ob = e.ok(&["observe", PG]);
    assert!(!ob.contains('\u{1b}') && !ob.contains('\r'), "observe must not show raw ESC/CR: {ob}");
    assert!(ob.contains("\\u{1b}") || st.contains("\\u{1b}"), "{ob}");
    let face = fs::read_to_string(e.page().join("05.md")).unwrap();
    assert!(!face.contains('\u{1b}'), "05.md must not show raw ESC: {face}");
    assert!(!face.contains('\r'), "05.md must not show raw CR: {face}");
    assert!(face.contains("\\u{1b}"), "05.md should show escaped ESC: {face}");
    assert!(e.log().contains("\\u001b") || e.log().contains("\u{1b}"), "{}", e.log());
}

/// Changed file names with ESC, bidi and U+2028 are escaped in 05.md.
#[test]
fn planted_file_names_are_escaped_in_views() {
    let e = Env::ready("esc-name");
    e.open("src/", "cargo --version");
    let name = format!("{PG}.05.01");
    let prompt = fs::read_to_string(e.page().join("05.01/PROMPT.md")).unwrap();
    let hash = prompt.lines().find_map(|l| l.strip_prefix("Pack hash: ")).unwrap().split(' ').next().unwrap().to_string();
    e.git(&["checkout", "-q", "-B", &format!("pass/{name}"), "main"]);
    let game = e.root.join("game");
    #[cfg(unix)]
    let fname = "src/x\u{1b}y\u{202e}z\u{2028}w.rs";
    #[cfg(windows)]
    let fname = "src/xy\u{202e}z\u{2028}w.rs";
    fs::write(game.join("src/a.rs"), "a = 2\n").unwrap();
    fs::write(game.join(fname), "plant\n").unwrap();
    fs::create_dir_all(game.join(".workshop/returns")).unwrap();
    let ret = format!(
        "pack: {hash}\ndone: plant a name\nchanged: modify src/a.rs, create a planted name\nnoticed: none\nw01:\n  why: test harness\n  status: done\n  did: names\n  issues: none\npack review: none\nproof: tests\ndesign review: docs/AXIOMS.md and docs/DESIGN.md match\nnot done: none\nunprompted: none\noverflow: none\n"
    );
    fs::write(game.join(format!(".workshop/returns/{name}.md")), ret).unwrap();
    e.git(&["add", "-A"]);
    e.git(&["commit", "-q", "-m", "work"]);
    let sha = e.git(&["rev-parse", "HEAD"]);
    e.git(&["checkout", "-q", "main"]);
    let (ok, out) = e.ret(1, &sha, "bob");
    assert!(ok, "{out}");
    let face = fs::read_to_string(e.page().join("05.md")).unwrap();
    assert!(!face.contains('\u{202e}'), "05.md raw bidi: {face}");
    assert!(!face.contains('\u{2028}'), "05.md raw U+2028: {face}");
    #[cfg(unix)]
    {
        assert!(!face.contains('\u{1b}'), "05.md raw ESC: {face}");
        assert!(face.contains("\\u{1b}") && face.contains("\\u{202e}") && face.contains("\\u{2028}"), "{face}");
    }
    #[cfg(windows)]
    {
        assert!(face.contains("\\u{202e}") && face.contains("\\u{2028}"), "{face}");
    }
}

#[test]
fn draft_field_keys_are_checked() {
    let e = Env::ready("dkey");
    let f = e.root.join("pack.txt");
    fs::write(&f, "repo: game\nstart: main\noutcome: a = 2\nw01: set a\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: none\nw0\u{1b}1: hidden\n").unwrap();
    e.held_no("04", "pri", &["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"], "--field cannot contain control characters");
    // Mid-text BOM in a field value is refused (leading BOM on --file is stripped).
    fs::write(&f, "repo: game\nstart: main\noutcome: a =\u{FEFF}2\nw01: set a\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: none\n").unwrap();
    e.held_no("04", "pri", &["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"], "--outcome cannot contain control characters");
    // CRLF in --file packs is normalized to LF (trap 2); draft accepts.
    fs::write(&f, "repo: game\r\nstart: main\r\noutcome: a = 2\r\nw01: set a\r\nmay touch: src/a.rs\r\nchecks: cargo --version\r\nstop if: none\r\n").unwrap();
    e.held("04", "pri", &["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"]);
}

// ---- wf board (docs/design/WF-BOARD.md): read only, built from the log ----

/// sha256 of every file under `dir` (relative path -> hex).
fn sha_map(dir: &PathBuf) -> std::collections::BTreeMap<String, String> {
    use sha2::{Digest, Sha256};
    file_bytes(dir).into_iter().map(|(k, v)| (k, Sha256::digest(&v).iter().map(|b| format!("{b:02x}")).collect())).collect()
}

/// Log entries written through the tool's own append (Page::add), then views reprinted.
/// Stands in for old log entries and for states the commands cannot reach today.
fn seed(e: &Env, page: &str, evs: &[(&str, &str, &str, serde_json::Value)]) {
    let mut p = workstation::page::Page::load(&e.root.join("pages").join(page)).unwrap();
    for (actor, role, kind, data) in evs {
        add_held(&mut p, actor, role, kind, data.clone());
    }
    workstation::reprint_views(&p).unwrap();
}


fn seed_draft(nn: u32) -> serde_json::Value {
    serde_json::json!({"pass": nn, "fields": {"outcome": format!("outcome {nn}"), "repo": "game", "start": "main", "w01": "x", "may touch": "src/b.rs", "checks": "cargo --version", "stop if": "none"}, "pins": {}})
}

/// Lines between "ATTENTION" and "COLUMNS".
fn attention_lines(b: &str) -> Vec<String> {
    b.lines().skip_while(|l| !l.starts_with("ATTENTION")).skip(1).take_while(|l| !l.starts_with("COLUMNS")).map(String::from).collect()
}

#[test]
fn board_writes_nothing() {
    let e = Env::checked("board-ro");
    e.ok(&["elevate", PG, "1", "--to", "person", "--item", "may we widen", "--as", "pri"]);
    let before = sha_map(&e.page());
    let log = e.log();
    for args in [vec!["board", PG], vec!["board", PG, "--all"], vec!["board", PG, "--card", "1"], vec!["board", PG, "--stall-hours", "0"], vec!["board"]] {
        let out = e.ok(&args);
        assert!(!out.is_empty(), "{args:?}");
        assert!(!e.page().join(".wf-lock").exists(), "{args:?} made a lock file");
    }
    assert_eq!(sha_map(&e.page()), before, "the board changed a page file");
    assert_eq!(e.log(), log);
    assert!(e.ok(&["verify", PG]).contains("ok: log chain holds"));
    e.no(&["board", PG, "--stall-hours", "x"], "--stall-hours must be a whole number");
    e.no(&["board", PG, "--card", "7"], "no pass 05.07");
    assert!(e.ok(&["help"]).contains("board [<page>]"));
}

#[test]
fn board_puts_each_tail_in_its_column() {
    let e = Env::checked("board-cols"); // 05.01 at review
    let mut evs = closed_chain(2, "failed");
    evs[0].3 = seed_draft(2);
    seed(&e, PG, &evs);
    seed(&e, PG, &[
        ("pri", "prime", "draft", seed_draft(3)), ("pri", "prime", "pack", seed_pack(3)), ("bob", "builder", "claim", serde_json::json!({"pass": 3})),
        ("bob", "builder", "return", serde_json::json!({"pass": 3, "commit": "c3".repeat(20), "file": "f", "jobs": {"w01": "done - x"}})),
        ("pri", "prime", "draft", seed_draft(4)), ("pri", "prime", "pack", seed_pack(4)), ("ann", "builder", "claim", serde_json::json!({"pass": 4})),
        ("pri", "prime", "draft", seed_draft(5)), ("pri", "prime", "pack", seed_pack(5)),
        ("pri", "prime", "draft", seed_draft(6)), ("pri", "prime", "draft", seed_draft(7)),
        ("pri", "prime", "pack", seed_pack(7)), ("pri", "prime", "issue", serde_json::json!({"pass": 7})),
    ]);
    let b = e.ok(&["board", PG]);
    let lines: Vec<&str> = b.lines().collect();
    for (col, nn) in [("Draft [estimate]: 1", 6), ("Packed [sealed, not issued]: 1", 5), ("Ready [ready for a bay]: 1", 7), ("Working [in the bay]: 1", 4),
                      ("Waiting check [waiting QC]: 1", 3), ("Checked [QC done]: 1", 1), ("Closed [delivered]: 1 (passed 0, failed 1", 2)] {
        let i = lines.iter().position(|l| l.starts_with(&format!("  {col}"))).unwrap_or_else(|| panic!("{col}: {b}"));
        assert!(lines[i + 1].starts_with(&format!("    05.{nn:02}")), "{col}: {b}");
    }
    assert!(b.contains("held by ann | next: ann pushes the work"), "{b}");
    assert!(b.contains("WAITING CHECK 05.03") && b.contains("CHECKED 05.01: verdict pass by cat"), "{b}");
}

#[test]
fn board_attention_puts_person_questions_first_and_the_halt_second() {
    let e = Env::ready("board-order");
    e.close_one(1);
    e.ok(&["elevate", PG, "1", "--to", "prime", "--item", "which path", "--as", "bob"]);
    e.ok(&["elevate", PG, "1", "--to", "person", "--item", "may we widen", "--as", "pri"]);
    e.ok(&["halt", PG, "--note", "wait for Matthew (t301u)", "--as", "pri"]);
    let a = attention_lines(&e.ok(&["board", PG]));
    assert!(a[0].starts_with("  QUESTION for the person (mat): entry") && a[0].contains("may we widen"), "{a:?}");
    assert!(a[1].starts_with("  HALTED by pri") && a[1].contains("ws resume"), "{a:?}");
    assert!(a[2].starts_with("  QUESTION for Prime (pri)") && a[2].contains("which path"), "{a:?}");
}

#[test]
fn board_cap_never_cuts_person_questions_or_the_halt() {
    let e = Env::ready("board-cap");
    seed_closed_passes(&e, 20);
    let mut evs = vec![];
    for i in 0..5 {
        evs.push(("pri", "prime", "elevate", serde_json::json!({"pass": 20, "to": "person", "item": format!("person q {i}")})));
    }
    for i in 0..40 {
        evs.push(("bob", "builder", "elevate", serde_json::json!({"pass": 20, "to": "prime", "item": format!("prime q {i}")})));
    }
    seed(&e, PG, &evs);
    e.ok(&["halt", PG, "--note", "wait for Matthew (t301u)", "--as", "pri"]);
    let b = e.ok(&["board", PG]);
    assert!(b.lines().count() <= 40, "{} lines: {b}", b.lines().count());
    assert_eq!(b.matches("QUESTION for the person").count(), 5, "{b}");
    assert!(b.contains("HALTED by pri"), "{b}");
    let all = e.ok(&["board", PG, "--all"]);
    let optional = attention_lines(&all).len() - 6;
    let shown = attention_lines(&b).len() - 6;
    assert!(b.contains(&format!("not shown: {} attention lines, 3 cards, 17 older closed cards", optional - shown)), "{b}");
    assert_eq!(all.matches("(closed at entry").count(), 20);
    assert!(all.contains("footer: nothing cut"), "{all}");
}

#[test]
fn board_marks_a_waiting_pass_and_drift_as_stale() {
    let e = Env::ready("board-stale");
    e.open("src/a.rs", "cargo --version");
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let (ok, b) = e.wf_at(&["board", PG], Some(now));
    assert!(ok && !b.contains("STALE"), "{b}");
    let (ok, b) = e.wf_at(&["board", PG], Some(now + 25 * 3600));
    // The board's last entry is the claim (pass.last_seq), not the release after it.
    let claim = entry_seqs(&e.log(), Some("claim"), Some(1), None)[0];
    assert!(ok && b.contains("(open)  STALE") && b.contains(&format!("STALE 05.01: wait: no log entry for 25h (last entry {claim}; limit 24h)")), "{b}");
    let (_, b) = e.wf_at(&["board", PG, "--stall-hours", "48"], Some(now + 25 * 3600));
    assert!(!b.contains("STALE"), "{b}");
    e.held("04", "pri", &["face-write", PG, "04", "--section", "goals", "--text", "b works too", "--as", "pri"]);
    e.held("01", "pri", &["face-write", PG, "01", "--text", "Goal: a and b.\nDone when: checks pass.", "--as", "pri"]);
    let b = e.ok(&["board", PG, "--card", "1"]);
    let log = e.log();
    let f04 = entry_seqs(&log, Some("face"), None, Some("04"));
    let f01 = entry_seqs(&log, Some("face"), None, Some("01"));
    assert!(b.contains(&format!("drift: packed against face 04 entry {}; face 04 is now entry {}", f04[0], f04[1])), "{b}");
    assert!(b.contains(&format!("drift: packed against face 01 v1 entry {}; face 01 is now v2 entry {}", f01[0], f01[1])), "{b}");
}

#[test]
fn board_marks_a_check_on_another_commit_and_an_old_signoff() {
    let e = Env::ready("board-oldcheck");
    e.open("src/a.rs", "false");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a is 2");
    assert!(e.ret(1, &sha, "bob").0);
    e.held("05", "cat", &["check", PG, "1", "--as", "cat"]); // fails; lockout lines place it later than old entry 9
    let c = e.ok(&["board", PG, "--card", "1"]);
    assert!(c.contains("stale:      none found in the log"), "{c}");
    // Pass 3: failed check stands — seed a re-check only after a new return.
    let sha2 = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a is 2 (retry)");
    assert!(e.ret(1, &sha2, "bob").0);
    seed(&e, PG, &[("cat", "checker", "check", serde_json::json!({"pass": 1, "commit": "d".repeat(40), "verdict": "pass", "report": ""}))]);
    let b = e.ok(&["board", PG]);
    // The seeded check is the last check. The latest return is the retry.
    let log = e.log();
    let check_n = *entry_seqs(&log, Some("check"), Some(1), None).last().unwrap();
    let ret_n = *entry_seqs(&log, Some("return"), Some(1), None).last().unwrap();
    assert!(b.contains(&format!("check on another commit: check entry {check_n} names {}, a commit no return names; the latest return (entry {ret_n}) is commit {sha2}", "d".repeat(40))), "{b}");
    assert!(!b.contains("old check"), "{b}");
    // Pass 3: a second return without a new check after a *passed* check cannot load
    // (tail review + last check passed). After a *failed* check, a new return is allowed.
    let dir = e.root.join("pages/6.0.0.1");
    write_log(&dir, &[("init", init_data("6.0.0.1"), Some(1)), ev("draft", 1), ev("pack", 1), ev("claim", 1), ev("return", 1), ev("check", 1), ev("return", 1)]);
    let (code, out) = run_code(&e, &["board", "6.0.0.1"]);
    let hand = fs::read_to_string(dir.join("log.jsonl")).unwrap();
    let ret2 = entry_seqs(&hand, Some("return"), Some(1), None)[1];
    assert!(code == Some(1) && out.contains(&format!("log entry {ret2} is out of order: a return for 05.01, which is at 'review'")), "{out}");

    let e = Env::checked("board-oldsign");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"]);
    e.held("01", "pri", &["face-write", PG, "01", "--text", "Goal: a, new.\nDone when: checks pass.", "--as", "pri"]);
    let b = e.ok(&["board", PG]);
    let log = e.log();
    let so = entry_seqs(&log, Some("signoff"), Some(1), None)[0];
    let face_now = *entry_seqs(&log, Some("face"), None, Some("01")).last().unwrap();
    assert!(b.contains(&format!("old signoff: face 01 changed at entry {face_now}, after the signoff entry {so}")), "{b}");
}

#[test]
fn board_prints_from_the_log_over_a_hand_edit() {
    let e = Env::checked("board-edit");
    let face = e.page().join("05.md");
    let mut t = fs::read_to_string(&face).unwrap();
    t.push_str("hand edit\n");
    fs::write(&face, &t).unwrap();
    let before = sha_map(&e.page());
    let b = e.ok(&["board", PG]);
    assert!(b.contains("VIEWS DIFFER from the log") && b.contains("05.md") && b.contains("the log wins; run ws verify 10.10.10.0401 --fix"), "{b}");
    assert!(b.contains("Checked [QC done]: 1"), "{b}");
    assert_eq!(sha_map(&e.page()), before);
    assert_eq!(fs::read_to_string(&face).unwrap(), t);
}

#[test]
fn board_escapes_hostile_log_text_everywhere() {
    let e = Env::ready("board-esc");
    e.open("src/", "cargo --version");
    let name = format!("{PG}.05.01");
    let prompt = fs::read_to_string(e.page().join("05.01/PROMPT.md")).unwrap();
    let hash = prompt.lines().find_map(|l| l.strip_prefix("Pack hash: ")).unwrap().split(' ').next().unwrap().to_string();
    e.git(&["checkout", "-q", "-B", &format!("pass/{name}"), "main"]);
    let game = e.root.join("game");
    fs::write(game.join("src/a.rs"), "a = 2\n").unwrap();
    #[cfg(unix)]
    fs::write(game.join("src/x\u{1b}y\u{202e}z\u{2028}w.rs"), "plant\n").unwrap();
    #[cfg(windows)]
    fs::write(game.join("src/xy\u{202e}z\u{2028}w.rs"), "plant\n").unwrap();
    fs::create_dir_all(game.join(".workshop/returns")).unwrap();
    let ret = format!(
        "pack: {hash}\ndone: plant\nchanged: names\nnoticed: none\nw01:\n  why: hostile test\n  status: need\n  did: x\u{1b}[2K\r  next: draft\n  issues: none\npack review: none\nproof: tests\ndesign review: docs/AXIOMS.md and docs/DESIGN.md match\nnot done: none\nunprompted: none\noverflow: none\n"
    );
    fs::write(game.join(format!(".workshop/returns/{name}.md")), ret).unwrap();
    e.git(&["add", "-A"]);
    e.git(&["commit", "-q", "-m", "work"]);
    let sha = e.git(&["rev-parse", "HEAD"]);
    e.git(&["checkout", "-q", "main"]);
    // Old log entries written before the input check: hostile names and items.
    let bad = "q\u{85}r\u{e0001}s\u{3164}t\u{2028}u\u{202e}v";
    seed(&e, PG, &[("wf", "tool", "return-refused", serde_json::json!({"pass": 1, "by": bad, "commit": "c", "why": format!("bad file src/\u{1b}]0;title\u{7}.rs {bad}")}))]);
    assert!(e.ret(1, &sha, "bob").0);
    seed(&e, PG, &[(bad, "prime", "elevate", serde_json::json!({"pass": 1, "to": "person", "item": bad}))]);
    let out = [e.ok(&["board", PG]), e.ok(&["board", PG, "--all"]), e.ok(&["board", PG, "--card", "1"]), e.ok(&["board"])].concat();
    for c in ['\u{1b}', '\r', '\u{7}', '\u{2028}', '\u{85}', '\u{202e}', '\u{e0001}', '\u{3164}'] {
        assert!(!out.contains(c), "raw U+{:04X} in board output: {out}", c as u32);
    }
    for want in ["\\u{1b}[2K", "\\u{202e}", "\\u{2028}", "\\u{85}", "\\u{e0001}", "\\u{3164}", "\\u{1b}]0;title\\u{7}"] {
        assert!(out.contains(want), "missing {want}: {out}");
    }
    assert!(!out.lines().any(|l| l.trim() == "next: draft"), "{out}");
}

#[test]
fn board_card_names_evidence_paths_that_exist() {
    let e = Env::checked("board-card");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"]);
    e.held("05", "pri", &["close", PG, "1", "--as", "pri"]);
    let c = e.ok(&["board", PG, "--card", "01"]);
    let files: Vec<&str> = c.lines().filter_map(|l| l.trim().strip_prefix("file:")).map(|f| f.trim()).collect();
    assert_eq!(files.len(), 4, "{c}");
    assert!(files.iter().any(|f| f.ends_with("05.01/PACK.md")), "{c}");
    for f in files {
        assert!(e.root.join(f).is_file(), "{f} does not exist: {c}");
    }
    assert!(e.root.join("pages").join(PG).join("05.md").is_file());
    for want in ["report:   pages/10.10.10.0401/05.md section \"## 05.01\"", "record:   pages/10.10.10.0401/05.md section \"## 05.01\"",
                 "open:     git -C game show", ":.workshop/returns/10.10.10.0401.05.01.md", "close:      entry", "signoff:    entry", "links printed, not checked"] {
        assert!(c.contains(want), "missing {want}: {c}");
    }
    let open = e.ok(&["board", PG, "--card", "05.01"]);
    assert_eq!(open, c, "--card 05.01 and --card 01 are the same card");
    for card in [c, Env::ready("board-card-draft").card_of_a_draft()] {
        for l in card.lines() {
            assert!(names_source(l), "card line names no path, command or log entry: {l}\n{card}");
        }
    }
}

/// A card line names a path (pages/...), a command (git -C, wf ...) or a log entry number.
fn names_source(l: &str) -> bool {
    let entry = ["entry ", "entries "].iter().any(|w| l.match_indices(w).any(|(i, _)| l[i + w.len()..].starts_with(|c: char| c.is_ascii_digit())));
    // "wf " remains: real-page fixture cards still name historical wf text (M07).
    entry || l.contains("pages/") || l.contains("git -C ") || l.contains("ws ") || l.contains("wf ")
}

impl Env {
    fn card_of_a_draft(&self) -> String {
        self.draft_jobs("src/a.rs", "cargo --version", "w01: set a\nw02: set b");
        self.ok(&["board", PG, "--card", "1"])
    }
}

/// Write a log with a valid chain by hand (an old or foreign log the tool did not write).
/// `time` None leaves out time_s.
fn write_log(dir: &PathBuf, evs: &[(&str, serde_json::Value, Option<u64>)]) {
    use sha2::{Digest, Sha256};
    fs::create_dir_all(dir).unwrap();
    let (mut prev, mut text) = ("0".to_string(), String::new());
    for (i, (kind, data, time)) in evs.iter().enumerate() {
        let mut v = serde_json::json!({"seq": i + 1, "actor": "pri", "role": "prime", "kind": kind, "data": data, "prev": prev});
        if let Some(t) = time {
            v["time_s"] = serde_json::json!(t);
        }
        if kind.is_empty() {
            v.as_object_mut().unwrap().remove("kind");
        }
        let line = v.to_string();
        prev = Sha256::digest(line.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
        text += &line;
        text.push('\n');
    }
    fs::write(dir.join("log.jsonl"), text).unwrap();
}

fn init_data(addr: &str) -> serde_json::Value {
    serde_json::json!({"address": addr, "title": "foreign", "person": "mat", "prime": "pri", "grant": ["src/"], "grant_ref": "t1"})
}

/// Must-fix 1: an entry for a never-drafted pass is an error, not a panic, everywhere.
#[test]
fn entry_for_a_missing_pass_is_unreadable_not_a_panic() {
    let e = Env::ready("board-nopass");
    let bad = e.root.join("pages/1.2.3.8");
    write_log(&bad, &[("init", init_data("1.2.3.8"), Some(1)), ("claim", serde_json::json!({"pass": 3}), Some(2)),
                      ("close", serde_json::json!({"pass": 3, "outcome": "passed"}), Some(3))]);
    let bin = env!("CARGO_BIN_EXE_workstation");
    for args in [vec!["board", "1.2.3.8"], vec!["board", "1.2.3.8", "--card", "3"], vec!["status", "1.2.3.8"], vec!["observe", "1.2.3.8"], vec!["verify", "1.2.3.8"]] {
        let o = Command::new(bin).env("WF_ROOT", &e.root).args(&args).output().unwrap();
        let err = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(1), "{args:?} must refuse, not panic: {err}");
        let claim = entry_seqs(&fs::read_to_string(bad.join("log.jsonl")).unwrap(), Some("claim"), Some(3), None)[0];
        assert!(err.contains(&format!("log entry {claim} is out of order: a claim for 05.03, which was never drafted; the page cannot be read")), "{args:?}: {err}");
        assert!(!err.contains("panicked"), "{args:?}: {err}");
    }
    let b = e.ok(&["board"]);
    let claim = entry_seqs(&fs::read_to_string(bad.join("log.jsonl")).unwrap(), Some("claim"), Some(3), None)[0];
    assert!(b.contains(&format!("  1.2.3.8  unreadable: log entry {claim} is out of order: a claim for 05.03, which was never drafted")), "{b}");
    let ready_n = entry_seqs(&e.log(), None, None, None).len();
    assert!(b.contains(&format!("  10.10.10.0401  t  entries {ready_n}")), "the other page still shows: {b}");
}

/// Also-fix 4 and 7: no time_s reads as unknown age and never stale; an empty log is unreadable.
#[test]
fn board_handles_a_log_without_times_and_an_empty_log() {
    let e = Env::ready("board-notime");
    let dir = e.root.join("pages/1.2.3.9");
    write_log(&dir, &[("init", init_data("1.2.3.9"), None), ("draft", serde_json::json!({"pass": 1, "fields": {"outcome": "o"}, "pins": {}}), None),
                      ("pack", serde_json::json!({"pass": 1, "pack_text": "p", "pack_hash": "h", "templates": "1", "sources": {}}), None),
                      ("claim", serde_json::json!({"pass": 1}), None)]);
    let far = 4_000_000_000u64;
    let (ok, b) = e.wf_at(&["board", "1.2.3.9", "--stall-hours", "0"], Some(far));
    assert!(ok, "{b}");
    assert!(b.contains("age unknown (no time in the log)") && b.contains("last entry unknown (no time in the log)"), "{b}");
    assert!(!b.contains("STALE") && !b.contains("stalled") && !b.contains("h |"), "{b}");
    let (ok, c) = e.wf_at(&["board", "1.2.3.9", "--card", "1"], Some(far));
    let since = *entry_seqs(&fs::read_to_string(dir.join("log.jsonl")).unwrap(), Some("claim"), Some(1), None).last().unwrap();
    assert!(ok && c.contains(&format!("age:        unknown (no time in the log) since entry {since}")), "{c}");
    let (_, ob) = e.wf_at(&["observe", "1.2.3.9", "--stall-hours", "0"], Some(far));
    assert!(!ob.contains("stalled"), "{ob}");
    let empty = e.root.join("pages/1.2.3.7");
    fs::create_dir_all(&empty).unwrap();
    fs::write(empty.join("log.jsonl"), "").unwrap();
    e.no(&["board", "1.2.3.7"], "page 1.2.3.7 is unreadable: the log is empty (no init entry)");
    let book = e.ok(&["board"]);
    assert!(book.contains("  1.2.3.7  unreadable: the log is empty (no init entry)"), "{book}");
    assert!(!book.lines().any(|l| l.starts_with("    ") || l.starts_with("   (")), "{book}");
}

/// Also-fix 6: unknown flags and extra arguments are refused; the book board refuses --card.
#[test]
fn board_refuses_unknown_flags_and_extra_arguments() {
    let e = Env::ready("board-flags");
    let before = sha_map(&e.page());
    e.no(&["board", PG, "--as", "pri"], "ws board takes only --all, --card NN and --stall-hours H, not --as");
    e.no(&["board", PG, "--cards", "1"], "not --cards");
    e.no(&["board", PG, "1"], "at most one page, got 2 arguments");
    e.no(&["board", "--card", "1"], "the book board has no cards");
    e.no(&["board", "--all", PG], "--all takes no value");
    e.no(&["board", PG, "--card", "05.x"], "--card needs a pass number like 4, 04 or 05.04");
    assert_eq!(sha_map(&e.page()), before);
}

#[test]
fn book_board_lists_pages_and_shows_an_unreadable_one() {
    let e = Env::ready("board-book");
    e.ok(&["init-page", "10.10.10.0402", "--title", "second", "--person", "mat", "--prime", "pri", "--grant", "src/", "--grant-ref", "t1", "--as", "mat"]);
    fs::create_dir_all(e.root.join("pages/1.2.3.6")).unwrap();
    fs::write(e.root.join("pages/1.2.3.6/log.jsonl"), "not json\n{}\n").unwrap();
    fs::create_dir_all(e.root.join("pages/1.2.3.7")).unwrap();
    let (ok, b) = e.wf(&["board"]);
    assert!(ok, "{b}");
    assert!(b.contains("BOOK BOARD  4 pages under"), "{b}");
    let ready_n = entry_seqs(&e.log(), None, None, None).len();
    let second_n = entry_seqs(&fs::read_to_string(e.root.join("pages/10.10.10.0402/log.jsonl")).unwrap(), None, None, None).len();
    assert!(b.contains(&format!("  10.10.10.0401  t  entries {ready_n}")), "{b}");
    assert!(b.contains(&format!("  10.10.10.0402  second  entries {second_n}")), "{b}");
    assert!(b.contains("  1.2.3.6  unreadable: log line 1 is not JSON"), "{b}");
    assert!(b.contains("  1.2.3.7  unreadable: no log.jsonl"), "{b}");
}

/// Tests 11 and 12: copies of the three real pages print, every hash stays the same,
/// and the default 90.10 board is 40 lines or fewer.
#[test]
fn board_on_real_pages_is_read_only_and_short() {
    let src = real_pages_dir();
    let root = std::env::temp_dir().join(format!("wf-test-{}-board-real", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let addrs = ["90.10.00.0001", "90.20.00.0001", "90.30.00.0001"];
    for addr in addrs {
        copy_dir(&src.join(addr), &root.join("pages").join(addr));
    }
    let before = sha_map(&root.join("pages"));
    let bin = env!("CARGO_BIN_EXE_workstation");
    let run = |args: &[&str]| {
        let o = Command::new(bin).env("WF_ROOT", &root).args(args).output().unwrap();
        let out = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        assert!(o.status.success(), "{args:?}: {out}");
        out
    };
    for addr in addrs {
        let b = run(&["board", addr]);
        assert!(b.starts_with(&format!("BOARD  page {addr}")), "{b}");
        assert!(!b.contains("VIEWS"), "{addr}: {b}");
        run(&["board", addr, "--all"]);
        let card = run(&["board", addr, "--card", "05.01"]);
        assert!(card.lines().all(names_source), "{addr}: {card}");
    }
    let short = run(&["board", "90.10.00.0001"]);
    assert!(short.lines().count() <= 40, "{} lines: {short}", short.lines().count());
    assert!(run(&["board"]).contains("BOOK BOARD  3 pages"));
    assert_eq!(sha_map(&root.join("pages")), before, "the board changed a real page file");
    let _ = fs::remove_dir_all(&root);
}

// ---- log hardening: forged or wrong-order entries ----

/// One pass's entries for a hand-written log, by kind: (kind, data, time).
fn ev(kind: &'static str, nn: u64) -> (&'static str, serde_json::Value, Option<u64>) {
    let d = match kind {
        "draft" => serde_json::json!({"pass": nn, "fields": {"outcome": "o", "repo": "game", "start": "main", "w01": "x", "may touch": "src/a.rs", "checks": "cargo --version", "stop if": "none"}, "pins": {}}),
        "pack" => serde_json::json!({"pass": nn, "pack_text": "p", "pack_hash": "h", "branch": "b", "return_file": "f", "start": "0", "templates": "1", "sources": {}}),
        "return" => serde_json::json!({"pass": nn, "commit": "ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12", "file": "f", "hash": "h", "jobs": {"w01": "done - x"}}),
        "check" => serde_json::json!({"pass": nn, "commit": "ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12", "verdict": "pass", "report": ""}),
        "signoff" => serde_json::json!({"pass": nn, "outcome": "passed", "cards": {}, "note": "none"}),
        "close" => serde_json::json!({"pass": nn, "outcome": "passed"}),
        "halt" | "resume" => serde_json::json!({"note": "why (t1)"}),
        _ => serde_json::json!({"pass": nn}),
    };
    (kind, d, Some(1_795_456_800))
}

fn forged(e: &Env, addr: &str, kinds: &[(&'static str, u64)]) -> PathBuf {
    let dir = e.root.join("pages").join(addr);
    let mut evs = vec![("init", init_data(addr), Some(1_795_456_800))];
    evs.extend(kinds.iter().map(|(k, n)| ev(k, *n)));
    write_log(&dir, &evs);
    dir
}

fn run_code(e: &Env, args: &[&str]) -> (Option<i32>, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_workstation")).env("WF_ROOT", &e.root).args(args).output().unwrap();
    (o.status.code(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
}

/// Lock and release a page that is not `PG`, through the real wf commands.
fn lock_code(e: &Env, page: &str, face: &str, who: &str) {
    let (code, out) = run_code(e, &["lockout", page, face, "--reason", "work", "--as", who]);
    assert_eq!(code, Some(0), "{out}");
}
fn unlock_code(e: &Env, page: &str, who: &str) {
    let (code, out) = run_code(e, &["release", page, "--as", who]);
    assert_eq!(code, Some(0), "{out}");
}

/// Item 1: write commands on forged wrong-state logs refuse with exit 1, leave the log as it was and no lock.
#[test]
fn write_commands_on_forged_logs_refuse_without_a_panic() {
    let e = Env::ready("forged-writes");
    let cases: [(&str, &[(&'static str, u64)], Vec<&str>); 4] = [
        ("9.0.0.1", &[("draft", 1), ("claim", 1)], vec!["return", "9.0.0.1", "1", "--branch", "b", "--commit", "c", "--file", "f", "--as", "pri"]),
        ("9.0.0.2", &[("draft", 1), ("claim", 1), ("return", 1)], vec!["check", "9.0.0.2", "1", "--as", "cat"]),
        ("9.0.0.3", &[("draft", 1), ("check", 1)], vec!["signoff", "9.0.0.3", "1", "--outcome", "failed", "--as", "pri"]),
        ("9.0.0.4", &[("draft", 1), ("signoff", 1), ("close", 1)], vec!["close", "9.0.0.4", "1", "--as", "pri"]),
    ];
    for (addr, kinds, args) in cases {
        let dir = forged(&e, addr, kinds);
        let before = fs::read(dir.join("log.jsonl")).unwrap();
        let (code, out) = run_code(&e, &args);
        assert_eq!(code, Some(1), "{args:?}: {out}");
        assert!(out.contains("is out of order") && out.contains("the page cannot be read") && !out.contains("panicked"), "{args:?}: {out}");
        assert_eq!(fs::read(dir.join("log.jsonl")).unwrap(), before, "{args:?} changed the log");
        assert!(!dir.join(".wf-lock").exists(), "{args:?} left a lock");
    }
}

/// Item 2: wrong-order entries make the page unreadable, with the entry and the reason.
#[test]
fn wrong_order_entries_make_the_page_unreadable() {
    let e = Env::ready("order");
    let full: &[(&'static str, u64)] = &[("draft", 1), ("pack", 1), ("claim", 1), ("return", 1), ("check", 1), ("signoff", 1), ("close", 1)];
    let mut after_close = full.to_vec();
    after_close.push(("claim", 1));
    let mut redraft = full.to_vec();
    redraft.push(("draft", 1));
    // kind, pass filter, nth match, then the words after "log entry N ".
    // Halt and resume carry no pass. A missing kind is "".
    let cases: Vec<(&str, Vec<(&'static str, u64)>, &str, Option<u32>, usize, &str)> = vec![
        ("8.0.0.1", vec![("draft", 1), ("pack", 1), ("claim", 1), ("close", 1)], "close", Some(1), 0, "is out of order: a close for 05.01, which is at 'open'; a close needs review"),
        ("8.0.0.2", vec![("draft", 1), ("pack", 1), ("claim", 1), ("check", 1)], "check", Some(1), 0, "is out of order: a check for 05.01, which is at 'open'; a check needs return or review"),
        ("8.0.0.3", after_close, "claim", Some(1), 1, "is out of order: a claim for 05.01, which is at 'closed'; a claim needs pack"),
        ("8.0.0.4", redraft, "draft", Some(1), 1, "is out of order: a re-draft for 05.01, which is at 'closed'; a draft needs draft"),
        ("8.0.0.5", vec![("draft", 1), ("", 1)], "", Some(1), 0, "is out of order: the entry has no kind"),
        ("8.0.0.6", vec![("draft", 1), ("teleport", 1)], "teleport", Some(1), 0, "is out of order: 'teleport' is not a wf entry kind"),
        ("8.0.0.7", vec![("init", 1)], "init", None, 1, ""),
        ("8.0.0.8", vec![("draft", 1), ("pack", 1), ("claim", 1), ("return", 1), ("check", 1), ("close", 1)], "close", Some(1), 0, "is out of order: a close for 05.01 with no signoff"),
        ("8.0.0.9", vec![("halt", 0), ("halt", 0)], "halt", None, 1, "is out of order: a halt while the page is already halted"),
        ("8.0.1.0", vec![("resume", 0)], "resume", None, 0, "is out of order: a resume while the page is not halted"),
        ("8.0.1.1", vec![("halt", 0), ("draft", 1)], "draft", Some(1), 0, "is out of order: a draft for 05.01 while the page is halted"),
    ];
    for (addr, kinds, kind, pass, nth, tail) in &cases {
        let mut evs = vec![("init", init_data(addr), Some(1_795_456_800))];
        evs.extend(kinds.iter().map(|(k, n)| if *k == "init" { ("init", init_data(addr), Some(1)) } else { ev(k, *n) }));
        let dir = e.root.join("pages").join(addr);
        write_log(&dir, &evs);
        let log = fs::read_to_string(dir.join("log.jsonl")).unwrap();
        let n = entry_seqs(&log, Some(*kind), *pass, None)[*nth];
        let want = if *addr == "8.0.0.7" {
            let first = entry_seqs(&log, Some("init"), None, None)[0];
            format!("log entry {n} is out of order: a second init: only entry {first} starts the page")
        } else {
            format!("log entry {n} {tail}")
        };
        for cmd in ["verify", "status", "board"] {
            let (code, out) = run_code(&e, &[cmd, addr]);
            assert_eq!(code, Some(1), "{cmd} {addr}: {out}");
            assert!(out.contains(&want), "{cmd} {addr}: want '{want}' in {out}");
        }
    }
    // A log whose first entry is not the init.
    let dir = e.root.join("pages/8.0.2.0");
    write_log(&dir, &[ev("draft", 1)]);
    let (code, out) = run_code(&e, &["verify", "8.0.2.0"]);
    let first = entry_seqs(&fs::read_to_string(dir.join("log.jsonl")).unwrap(), Some("draft"), Some(1), None)[0];
    assert!(code == Some(1) && out.contains(&format!("log entry {first} is out of order: the first entry is a draft, not the init")), "{out}");
    let book = e.ok(&["board"]);
    let close_n = entry_seqs(&fs::read_to_string(e.root.join("pages/8.0.0.1/log.jsonl")).unwrap(), Some("close"), Some(1), None)[0];
    let ready_n = entry_seqs(&e.log(), None, None, None).len();
    assert!(book.contains(&format!("  8.0.0.1  unreadable: log entry {close_n} is out of order")) && book.contains(&format!("  10.10.10.0401  t  entries {ready_n}")), "{book}");
    // The full chain itself loads.
    forged(&e, "8.1.0.0", full);
    let (code, out) = run_code(&e, &["status", "8.1.0.0"]);
    assert_eq!(code, Some(0), "{out}");
}

/// Item 3: pass numbers outside 01-98 are refused, never wrapped (4294967297 is not pass 1).
#[test]
fn pass_numbers_outside_01_98_are_refused_not_wrapped() {
    let e = Env::ready("wrap");
    for (addr, pass_n) in [("7.0.0.1", 4_294_967_297u64), ("7.0.0.2", 0), ("7.0.0.3", 99)] {
        forged(&e, addr, &[("draft", pass_n)]);
        let (code, out) = run_code(&e, &["status", addr]);
        assert_eq!(code, Some(1), "{out}");
        // 4294967297 is not a u32, so the pass filter stays open and the draft line is still found.
        let seq = entry_seqs(&fs::read_to_string(e.root.join("pages").join(addr).join("log.jsonl")).unwrap(), Some("draft"), None, None)[0];
        assert!(out.contains(&format!("log entry {seq} is out of order: a draft for pass {pass_n}, outside 01-98 (R9)")), "{out}");
    }
    let dir = forged(&e, "7.0.0.4", &[("draft", 1)]);
    let mut evs = vec![("init", init_data("7.0.0.4"), Some(1)), ev("draft", 1), ev("pack", 4_294_967_297)];
    evs[2].1["pass"] = serde_json::json!(4_294_967_297u64);
    write_log(&dir, &evs);
    let (code, out) = run_code(&e, &["board", "7.0.0.4"]);
    assert!(code == Some(1) && out.contains("a pack for pass 4294967297, outside 01-98 (R9)"), "{out}");
    e.lock("04", "pri");
    let before = e.log();
    let mut p = workstation::page::Page::load(&e.page()).unwrap();
    let err = p.add("pri", "prime", "draft", serde_json::json!({"pass": 4_294_967_297u64, "fields": {}, "pins": {}})).unwrap_err();
    assert!(err.contains("outside 01-98 (R9)"), "{err}");
    assert_eq!(e.log(), before);
    e.unlock("pri");
    e.held_no("05", "bob", &["claim", PG, "4294967297", "--as", "bob"], "give the pass number");
}

/// Item 4: a refused write through the tool's append says the write is refused and why.
#[test]
fn refused_append_says_nothing_was_written_and_why() {
    let e = Env::ready("append-guard");
    e.lock("05", "bob");
    let before = e.log();
    let mut p = workstation::page::Page::load(&e.page()).unwrap();
    let err = p.add("bob", "builder", "claim", serde_json::json!({"pass": 5})).unwrap_err();
    assert_eq!(err, "refused, nothing written: a claim for 05.05, which was never drafted");
    let err = p.add("mat", "person", "init", serde_json::json!({"address": PG})).unwrap_err();
    let init = entry_seqs(&before, Some("init"), None, None)[0];
    assert_eq!(err, format!("refused, nothing written: a second init: only entry {init} starts the page"));
    assert_eq!(e.log(), before);
    e.unlock("bob");
    assert!(!err.contains("cannot be read"));
    assert!(e.ok(&["verify", PG]).contains("ok: log chain holds"));
}

/// Item 5: --card with --all is refused; a bad typed address is shown escaped.
#[test]
fn board_card_with_all_is_refused_and_bad_addresses_are_escaped() {
    let e = Env::checked("item5");
    e.no(&["board", PG, "--card", "1", "--all"], "give one of them");
    e.no(&["board", PG, "--all", "--card", "1"], "give one of them");
    for cmd in ["status", "board", "verify"] {
        let (ok, out) = e.wf(&[cmd, "a\u{1b}[2Kb\u{202e}"]);
        assert!(!ok, "{out}");
        assert!(!out.contains('\u{1b}') && !out.contains('\u{202e}'), "{cmd}: raw char in {out}");
        assert!(out.contains("bad page address 'a\\u{1b}[2Kb\\u{202e}'"), "{cmd}: {out}");
    }
}

/// Fix 4: an overlap error for pass 100 does not print 05.100.
#[test]
fn overlap_ok_error_for_pass_100_does_not_print_05_100() {
    let e = Env::ready("ovl100");
    let f = e.root.join("pack.txt");
    fs::write(&f, "repo: game\nstart: main\noutcome: a = 2\nw01: set a\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: none\n").unwrap();
    let (ok, out) = e.held_wf("04", "pri", &["draft", PG, "--file", f.to_str().unwrap(), "--overlap-ok", "100", "--why", "shared files (t262u)", "--as", "pri"]);
    assert!(!ok && out.contains("--overlap-ok pass 100 is not open (no such pass)") && !out.contains("05.100"), "{out}");
    let (ok, out) = e.held_wf("04", "pri", &["draft", PG, "--file", f.to_str().unwrap(), "--overlap-ok", "005", "--why", "shared files (t262u)", "--as", "pri"]);
    assert!(!ok && out.contains("--overlap-ok 05.05 is not open (no such pass)"), "{out}");
    e.draft("src/a.rs", "cargo --version");
    assert_eq!(e.ok(&["board", PG, "--card", "001"]), e.ok(&["board", PG, "--card", "05.01"]));
    e.no(&["board", PG, "--card", "100"], "no pass 100 on this page");
}

/// Fix 5: a check with no verdict is refused when the log loads.
#[test]
fn check_with_no_verdict_makes_the_page_unreadable() {
    let e = Env::ready("noverdict");
    let dir = e.root.join("pages/6.0.0.2");
    let mut evs = vec![("init", init_data("6.0.0.2"), Some(1)), ev("draft", 1), ev("pack", 1), ev("claim", 1), ev("return", 1), ev("check", 1)];
    evs[5].1.as_object_mut().unwrap().remove("verdict");
    write_log(&dir, &evs);
    let (code, out) = run_code(&e, &["verify", "6.0.0.2"]);
    let check_n = entry_seqs(&fs::read_to_string(dir.join("log.jsonl")).unwrap(), Some("check"), Some(1), None)[0];
    assert!(code == Some(1) && out.contains(&format!("log entry {check_n} is out of order: a check for 05.01 with no verdict; the page")), "{out}");
    for bad in [serde_json::json!("maybe"), serde_json::json!(true), serde_json::json!("")] {
        evs[5].1["verdict"] = bad;
        write_log(&dir, &evs);
        let (code, out) = run_code(&e, &["status", "6.0.0.2"]);
        assert!(code == Some(1) && out.contains("a check for 05.01 with a verdict that is not pass or fail"), "{out}");
    }
    evs[5].1["verdict"] = serde_json::json!("pass");
    for bad in [None, Some(serde_json::json!("")), Some(serde_json::json!(7)), Some(serde_json::json!(" ")), Some(serde_json::json!("\t\n")),
                Some(serde_json::json!("not-a-hash")), Some(serde_json::json!("AB12CD34EF56AB12CD34EF56AB12CD34EF56AB12")), Some(serde_json::json!("ab12cd34"))] {
        match bad {
            None => { evs[5].1.as_object_mut().unwrap().remove("commit"); }
            Some(v) => evs[5].1["commit"] = v,
        }
        write_log(&dir, &evs);
        let (code, out) = run_code(&e, &["board", "6.0.0.2"]);
        assert!(code == Some(1) && out.contains("a check for 05.01 whose commit is not a 40- or 64-character lowercase hex hash"), "{out}");
    }
}

/// G4: load matches ws check (a re-check only after a failed check, never after a signoff).
/// A second signoff still loads: re-signing is how Prime answers a face 01 change before close.
#[test]
fn recheck_only_after_a_failed_check_and_resignoff_still_loads() {
    let e = Env::ready("recheck");
    let base: Vec<(&'static str, u64)> = vec![("draft", 1), ("pack", 1), ("claim", 1), ("return", 1), ("check", 1)];
    let cases: Vec<(&str, Vec<(&'static str, u64)>, &str)> = vec![
        ("6.1.0.1", [base.clone(), vec![("check", 1)]].concat(), "is out of order: a re-check of 05.01, whose last check passed"),
    ];
    forged(&e, "6.1.0.2", &[base.clone(), vec![("signoff", 1), ("signoff", 1), ("close", 1)]].concat());
    let (code, out) = run_code(&e, &["status", "6.1.0.2"]);
    assert!(code == Some(0) && out.contains("05.01  closed"), "{out}");
    for (addr, kinds, tail) in cases {
        forged(&e, addr, &kinds);
        let (code, out) = run_code(&e, &["verify", addr]);
        let n = entry_seqs(&fs::read_to_string(e.root.join("pages").join(addr).join("log.jsonl")).unwrap(), Some("check"), Some(1), None)[1];
        let want = format!("log entry {n} {tail}");
        assert!(code == Some(1) && out.contains(&want), "{addr}: {out}");
    }
    // Pass 3: a re-check right after a failed check (no new return) does not load.
    let mut evs = vec![
        ("init", init_data("6.1.0.3"), Some(1)),
        ev("draft", 1),
        ev("pack", 1),
        ev("claim", 1),
        ev("return", 1),
        ev("check", 1),
        ev("check", 1),
    ];
    evs[5].1["verdict"] = serde_json::json!("fail");
    write_log(&e.root.join("pages/6.1.0.3"), &evs);
    let (code, out) = run_code(&e, &["status", "6.1.0.3"]);
    let n = entry_seqs(
        &fs::read_to_string(e.root.join("pages/6.1.0.3/log.jsonl")).unwrap(),
        Some("check"),
        Some(1),
        None,
    )[1];
    assert!(
        code == Some(1)
            && out.contains(&format!(
                "log entry {n} is out of order: a re-check of 05.01 while a failed check still stands"
            )),
        "{out}"
    );
    // After a new return, a second fail loads; a check after signoff still does not.
    let mut evs = vec![
        ("init", init_data("6.1.0.4"), Some(1)),
        ev("draft", 1),
        ev("pack", 1),
        ev("claim", 1),
        ev("return", 1),
        ev("check", 1),
        ev("return", 1),
        ev("check", 1),
        ev("signoff", 1),
        ev("check", 1),
    ];
    evs[5].1["verdict"] = serde_json::json!("fail");
    evs[7].1["verdict"] = serde_json::json!("fail");
    write_log(&e.root.join("pages/6.1.0.4"), &evs);
    let (code, out) = run_code(&e, &["status", "6.1.0.4"]);
    let n = *entry_seqs(
        &fs::read_to_string(e.root.join("pages/6.1.0.4/log.jsonl")).unwrap(),
        Some("check"),
        Some(1),
        None,
    )
    .last()
    .unwrap();
    assert!(
        code == Some(1)
            && out.contains(&format!(
                "log entry {n} is out of order: a check of 05.01 after its signoff"
            )),
        "{out}"
    );
}

/// R2: a check after a signoff says what state the pass is in and what to do next.
#[test]
fn check_after_a_signoff_says_signed_off_and_next_close() {
    let e = Env::ready("check-after-sign");
    e.open("src/a.rs", "false");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    assert!(e.ret(1, &sha, "bob").0);
    e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "failed", "--as", "pri"]);
    e.lock("05", "cat");
    let before = e.log();
    let so = entry_seqs(&before, Some("signoff"), Some(1), None)[0];
    e.no(&["check", PG, "1", "--as", "cat"], &format!("refused: 05.01 was signed off by pri at entry {so} (outcome failed), so it cannot be checked again; nothing was written. Next: ws close 10.10.10.0401 1"));
    assert_eq!(e.log(), before);
    e.unlock("cat");
    assert!(!e.page().join(".wf-lock").exists());
}

/// G2: return and check share one commit rule: 40 or 64 lowercase hex. A refused return is not checked.
#[test]
fn return_and_check_commits_must_be_40_or_64_hex() {
    let e = Env::ready("commit-rule");
    let h64 = "0a".repeat(32);
    let mut evs = vec![("init", init_data("5.0.0.1"), Some(1)), ev("draft", 1), ev("pack", 1), ev("claim", 1),
                       ("return-refused", serde_json::json!({"pass": 1, "by": "bob", "commit": "not a hash \u{1b}", "why": "w"}), Some(1)),
                       ev("return", 1), ev("check", 1), ev("signoff", 1), ev("close", 1)];
    evs[5].1["commit"] = serde_json::json!(h64);
    evs[6].1["commit"] = serde_json::json!(h64);
    let dir = e.root.join("pages/5.0.0.1");
    write_log(&dir, &evs);
    let (code, out) = run_code(&e, &["status", "5.0.0.1"]);
    assert!(code == Some(0) && out.contains("05.01  closed"), "64-hex commits and a raw refused return load: {out}");
    for bad in ["".to_string(), " ".into(), "\t\n".into(), "c3".into(), "0A".repeat(32), "0a".repeat(31), "0a".repeat(33), "g".repeat(40)] {
        let mut v = evs.clone();
        v[5].1["commit"] = serde_json::json!(bad);
        write_log(&dir, &v);
        let (code, out) = run_code(&e, &["verify", "5.0.0.1"]);
        let n = entry_seqs(&fs::read_to_string(dir.join("log.jsonl")).unwrap(), Some("return"), Some(1), None)[0];
        assert!(code == Some(1) && out.contains(&format!("log entry {n} is out of order: a return for 05.01 whose commit is not a 40- or 64-character lowercase hex hash")), "{bad:?}: {out}");
    }
}

/// R2a: a signoff outcome must be one ws signoff accepts.
#[test]
fn signoff_outcome_must_be_one_wf_accepts() {
    let e = Env::ready("outcome-rule");
    let dir = e.root.join("pages/5.0.0.2");
    let mut evs = vec![("init", init_data("5.0.0.2"), Some(1)), ev("draft", 1), ev("pack", 1), ev("claim", 1), ev("return", 1), ev("check", 1), ev("signoff", 1)];
    for ok in ["passed", "failed", "blocked", "needs-authority"] {
        evs[6].1["outcome"] = serde_json::json!(ok);
        write_log(&dir, &evs);
        assert_eq!(run_code(&e, &["status", "5.0.0.2"]).0, Some(0), "{ok}");
    }
    for bad in [serde_json::json!("maybe"), serde_json::json!(""), serde_json::json!(1)] {
        evs[6].1["outcome"] = bad;
        write_log(&dir, &evs);
        let (code, out) = run_code(&e, &["status", "5.0.0.2"]);
        let n = entry_seqs(&fs::read_to_string(dir.join("log.jsonl")).unwrap(), Some("signoff"), Some(1), None)[0];
        assert!(code == Some(1) && out.contains(&format!("log entry {n} is out of order: a signoff for 05.01 whose outcome is not passed, failed, blocked, needs-authority")), "{out}");
    }
}

/// R2a: the signed-off refusal escapes the signer and outcome it reads from the log.
#[test]
fn signed_off_refusal_escapes_log_text() {
    let e = Env::ready("signed-esc");
    let dir = e.root.join("pages/5.0.0.3");
    let mut evs = vec![("init", init_data("5.0.0.3"), Some(1)), ev("draft", 1), ev("pack", 1), ev("claim", 1), ev("return", 1), ev("check", 1), ev("signoff", 1)];
    evs[5].1["verdict"] = serde_json::json!("fail");
    write_log(&dir, &evs);
    // write_log writes actor "pri"; make the signoff actor hostile by hand, then rechain.
    let text = fs::read_to_string(dir.join("log.jsonl")).unwrap();
    let mut out = String::new();
    let mut prev = "0".to_string();
    for line in text.lines() {
        let mut v: serde_json::Value = serde_json::from_str(line).unwrap();
        v["prev"] = serde_json::json!(prev);
        if v["kind"] == "signoff" {
            v["actor"] = serde_json::json!("p\u{1b}[2Kri\u{202e}");
        }
        let l = v.to_string();
        use sha2::{Digest, Sha256};
        prev = Sha256::digest(l.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
        out += &l;
        out.push('\n');
    }
    fs::write(dir.join("log.jsonl"), out).unwrap();
    run_code(&e, &["verify", "5.0.0.3", "--fix"]); // print the views from the log, so check reaches the signoff test
    lock_code(&e, "5.0.0.3", "05", "cat");
    let (code, msg) = run_code(&e, &["check", "5.0.0.3", "1", "--as", "cat"]);
    assert_eq!(code, Some(3), "signed-off re-check → refused=3: {msg}");
    let n = entry_seqs(&fs::read_to_string(dir.join("log.jsonl")).unwrap(), Some("signoff"), Some(1), None)[0];
    assert!(msg.contains(&format!("was signed off by p\\u{{1b}}[2Kri\\u{{202e}} at entry {n}")), "{msg}");
    assert!(!msg.contains('\u{1b}') && !msg.contains('\u{202e}'), "{msg}");
    unlock_code(&e, "5.0.0.3", "cat");
}

/// G2: a SHA-256 git repo (64-hex commits) runs return, check, signoff and close, and the page loads.
#[test]
fn sha256_repo_runs_a_full_pass_and_loads() {
    let root = std::env::temp_dir().join(format!("wf-test-{}-sha256", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("game/src")).unwrap();
    let e = Env { root };
    let init = Command::new("git").current_dir(e.root.join("game")).args(["init", "-q", "-b", "main", "--object-format=sha256"]).output().unwrap();
    if !init.status.success() {
        eprintln!("skipping sha256_repo_runs_a_full_pass_and_loads: this git has no sha256 support: {}", String::from_utf8_lossy(&init.stderr));
        return;
    }
    fs::write(e.root.join("game/src/a.rs"), "a = 1\n").unwrap();
    e.git(&["add", "."]);
    e.git(&["commit", "-q", "-m", "start"]);
    e.ok(&["init-page", PG, "--title", "t", "--person", "mat", "--prime", "pri", "--grant", "src/", "--grant-ref", "t1", "--as", "mat"]);
    e.held("04", "pri", &["face-write", PG, "04", "--section", "goals", "--text", "a works", "--as", "pri"]);
    e.held("01", "pri", &["face-write", PG, "01", "--text", "Goal: a.\nDone when: checks pass.", "--as", "pri"]);
    e.held("04", "pri", &["face-write", PG, "06", "--text", "read 04", "--as", "pri"]);
    e.open("src/a.rs", "cargo --version");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a is 2");
    assert_eq!(sha.len(), 64, "{sha}");
    let (ok, out) = e.ret(1, &sha, "bob");
    assert!(ok, "{out}");
    e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"]);
    e.held("05", "pri", &["close", PG, "1", "--as", "pri"]);
    assert!(e.ok(&["verify", PG]).contains("ok: log chain holds"));
    assert!(e.ok(&["status", PG]).contains("05.01  closed   passed"));
    assert!(e.ok(&["board", PG, "--card", "1"]).contains(&sha));
}

/// Rewrite the actor of every entry of one kind, then rechain the log (a forged log).
fn set_actor(dir: &PathBuf, kind: &str, actor: &str) {
    use sha2::{Digest, Sha256};
    let text = fs::read_to_string(dir.join("log.jsonl")).unwrap();
    let (mut out, mut prev) = (String::new(), "0".to_string());
    for line in text.lines() {
        let mut v: serde_json::Value = serde_json::from_str(line).unwrap();
        v["prev"] = serde_json::json!(prev);
        if v["kind"] == kind {
            v["actor"] = serde_json::json!(actor);
        }
        let l = v.to_string();
        prev = Sha256::digest(l.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
        out += &l;
        out.push('\n');
    }
    fs::write(dir.join("log.jsonl"), out).unwrap();
}

/// wf status escapes names from the log (a forged signer with ESC, CR and U+202E), like observe and board.
#[test]
fn status_escapes_a_forged_signer_name() {
    let e = Env::ready("status-esc");
    let dir = e.root.join("pages/5.0.0.4");
    let evs = vec![("init", init_data("5.0.0.4"), Some(1)), ev("draft", 1), ev("pack", 1), ev("claim", 1), ev("return", 1), ev("check", 1), ev("signoff", 1)];
    write_log(&dir, &evs);
    let bad = "p\u{1b}[2K\rri\u{202e}";
    set_actor(&dir, "signoff", bad);
    set_actor(&dir, "check", bad);
    let (code, out) = run_code(&e, &["status", "5.0.0.4"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("signoff        05.01 by p\\u{1b}[2K\\u{d}ri\\u{202e}"), "{out}");
    assert!(!out.contains('\u{1b}') && !out.contains('\r') && !out.contains('\u{202e}'), "{out}");
}

/// ws return --commit with hostile input: the 'not found' error shows it escaped.
#[test]
fn return_escapes_a_hostile_commit_in_its_error() {
    let e = Env::ready("ret-esc");
    e.open("src/a.rs", "cargo --version");
    e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a is 2");
    let (ok, out) = e.ret(1, "\u{1b}]0;title\u{7}\r\u{202e}x", "bob");
    assert!(!ok, "{out}");
    assert!(out.contains("commit \\u{1b}]0;title\\u{7}\\u{d}\\u{202e}x not found in"), "{out}");
    assert!(!out.contains('\u{1b}') && !out.contains('\u{7}') && !out.contains('\r') && !out.contains('\u{202e}'), "{out}");
}

/// board --card shows the check's commit in full, like the return line above it.
#[test]
fn board_card_shows_full_commits_on_return_and_check() {
    let e = Env::ready("card-full");
    e.open("src/a.rs", "cargo --version");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a is 2");
    assert!(e.ret(1, &sha, "bob").0);
    e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
    let card = e.ok(&["board", PG, "--card", "1"]);
    let line = |k: &str| card.lines().find(|l| l.trim_start().starts_with(k)).unwrap_or_else(|| panic!("{k}: {card}")).to_string();
    assert!(line("return:").contains(&format!("commit {sha};")), "{card}");
    assert!(line("check:").contains(&format!("commit {sha};")), "{card}");
}

/// wf observe escapes the Prime name and an elevation target read from a forged log.
#[test]
fn observe_escapes_a_forged_prime_and_elevation_target() {
    let e = Env::ready("observe-esc");
    let dir = e.root.join("pages/5.0.0.5");
    let bad = "p\u{1b}[2K\rri\u{202e}";
    let mut init = init_data("5.0.0.5");
    init["prime"] = serde_json::json!(bad);
    let evs = vec![("init", init, Some(1)), ev("draft", 1),
                   ("elevate", serde_json::json!({"pass": 1, "to": bad, "item": "q"}), Some(1))];
    write_log(&dir, &evs);
    run_code(&e, &["verify", "5.0.0.5", "--fix"]); // print the views from the log
    let (code, out) = run_code(&e, &["observe", "5.0.0.5"]);
    assert_eq!(code, Some(0), "{out}");
    let esc = "p\\u{1b}[2K\\u{d}ri\\u{202e}";
    assert!(out.contains(&format!("(prime: {esc})")), "{out}");
    let n = entry_seqs(&fs::read_to_string(dir.join("log.jsonl")).unwrap(), Some("elevate"), Some(1), None)[0];
    assert!(out.contains(&format!("unanswered: entry {n} to {esc}: q")), "{out}");
    assert!(!out.contains('\u{1b}') && !out.contains('\r') && !out.contains('\u{202e}'), "{out}");
}

/// wf observe escapes forged close outcomes in its 'loop' line (no load rule for close outcomes: parked).
#[test]
fn observe_escapes_forged_close_outcomes_in_the_loop_line() {
    let e = Env::ready("loop-esc");
    let bad = "f\u{1b}[2K\rail\u{202e}";
    let mut evs = vec![];
    for nn in 1..=2 {
        let mut c = closed_chain(nn, "failed");
        c[6].3["outcome"] = serde_json::json!(bad);
        evs.extend(c);
    }
    seed(&e, PG, &evs);
    let out = e.ok(&["observe", PG]);
    let esc = "f\\u{1b}[2K\\u{d}ail\\u{202e}";
    assert!(out.contains(&format!("loop: the last two closed passes ended {esc} and {esc}")), "{out}");
    assert!(!out.contains('\u{1b}') && !out.contains('\r') && !out.contains('\u{202e}'), "{out}");
}

/// Rewrites every log line with `f`, then rehashes the chain (a forged log).
fn patch_log(dir: &PathBuf, f: impl Fn(&mut serde_json::Value)) {
    use sha2::{Digest, Sha256};
    let text = fs::read_to_string(dir.join("log.jsonl")).unwrap();
    let (mut out, mut prev) = (String::new(), "0".to_string());
    for line in text.lines() {
        let mut v: serde_json::Value = serde_json::from_str(line).unwrap();
        v["prev"] = serde_json::json!(prev);
        f(&mut v);
        let l = v.to_string();
        prev = Sha256::digest(l.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
        out += &l;
        out.push('\n');
    }
    fs::write(dir.join("log.jsonl"), out).unwrap();
}

fn no_raw_ctrl(out: &str) {
    assert!(!out.contains('\u{1b}') && !out.contains('\r') && !out.contains('\u{202e}'), "{out}");
}

/// Draft/pack/claim refusals escape a forged halt name and note (cmd.rs not_halted).
#[test]
fn halted_refusal_escapes_forged_halt_name_and_note() {
    let e = Env::ready("halt-esc");
    let dir = e.root.join("pages/7.2.0.1");
    let bad = "x\u{1b}[2K\rZ\u{202e}";
    let mut halt = ev("halt", 1);
    halt.1["note"] = serde_json::json!(bad);
    write_log(&dir, &[("init", init_data("7.2.0.1"), Some(1)), halt]);
    set_actor(&dir, "halt", bad);
    run_code(&e, &["verify", "7.2.0.1", "--fix"]);
    lock_code(&e, "7.2.0.1", "05", "bob");
    let (code, out) = run_code(&e, &["claim", "7.2.0.1", "1", "--as", "bob"]);
    assert_eq!(code, Some(3), "halted claim → refused=3: {out}");
    let esc = "x\\u{1b}[2K\\u{d}Z\\u{202e}";
    let n = entry_seqs(&fs::read_to_string(dir.join("log.jsonl")).unwrap(), Some("halt"), None, None)[0];
    assert!(out.contains(&format!("refused: page 7.2.0.1 is halted (by {esc}, entry {n}: {esc})")), "{out}");
    no_raw_ctrl(&out);
    unlock_code(&e, "7.2.0.1", "bob");
}

/// Role refusals escape a forged Prime and person (must_be and prime_or_person).
#[test]
fn role_refusals_escape_a_forged_prime_and_person() {
    let e = Env::ready("role-esc");
    let dir = e.root.join("pages/7.2.0.2");
    let bad = "x\u{1b}[2K\rZ\u{202e}";
    let mut init = init_data("7.2.0.2");
    init["prime"] = serde_json::json!(bad);
    init["person"] = serde_json::json!(bad);
    write_log(&dir, &[("init", init, Some(1))]);
    run_code(&e, &["verify", "7.2.0.2", "--fix"]);
    let esc = "x\\u{1b}[2K\\u{d}Z\\u{202e}";
    lock_code(&e, "7.2.0.2", "04", "zed");
    let (code, out) = run_code(&e, &["face-write", "7.2.0.2", "06", "--text", "n", "--as", "zed"]);
    assert_eq!(code, Some(3), "role refuse → refused=3: {out}");
    assert!(out.contains(&format!("refused: only the prime ({esc}) may do this, not zed")), "{out}");
    no_raw_ctrl(&out);
    unlock_code(&e, "7.2.0.2", "zed");
    let (code, out) = run_code(&e, &["halt", "7.2.0.2", "--note", "why (t1)", "--as", "zed"]);
    assert_eq!(code, Some(3), "role refuse halt → refused=3: {out}");
    assert!(out.contains(&format!("refused: only Prime ({esc}) or the person ({esc}) may do this, not zed")), "{out}");
    no_raw_ctrl(&out);
}

/// Second-claim and return-by-other refusals escape a forged claim holder.
#[test]
fn claim_refusals_escape_a_forged_holder() {
    let e = Env::ready("claim-esc");
    let dir = e.root.join("pages/7.2.0.3");
    let bad = "x\u{1b}[2K\rZ\u{202e}";
    write_log(&dir, &[("init", init_data("7.2.0.3"), Some(1)), ev("draft", 1), ev("pack", 1), ev("claim", 1)]);
    set_actor(&dir, "claim", bad);
    run_code(&e, &["verify", "7.2.0.3", "--fix"]);
    let esc = "x\\u{1b}[2K\\u{d}Z\\u{202e}";
    lock_code(&e, "7.2.0.3", "05", "ann");
    let (code, out) = run_code(&e, &["claim", "7.2.0.3", "1", "--as", "ann"]);
    // Pass 11: other worker → refused 3 (same-worker retry stays already_done 6).
    assert_eq!(code, Some(3), "other worker claim → refused=3: {out}");
    assert!(out.contains(&format!("refused: 05.01 is already claimed by {esc} (first claim wins)")), "{out}");
    no_raw_ctrl(&out);
    let (code, out) = run_code(&e, &["return", "7.2.0.3", "1", "--branch", "b", "--commit", "ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12", "--file", "f", "--as", "ann"]);
    assert_eq!(code, Some(3), "not holder → refused=3: {out}");
    assert!(out.contains(&format!("refused: only the claim holder ({esc}) may return")), "{out}");
    no_raw_ctrl(&out);
    unlock_code(&e, "7.2.0.3", "ann");
}

/// Return's branch and return-file refusals escape forged pack fields.
#[test]
fn return_refusals_escape_forged_pack_branch_and_file() {
    let e = Env::ready("retpack-esc");
    let dir = e.root.join("pages/7.2.0.4");
    let bad = "b\u{1b}[2K\rf\u{202e}";
    let mut pack = ev("pack", 1);
    pack.1["branch"] = serde_json::json!(bad);
    pack.1["return_file"] = serde_json::json!(bad);
    write_log(&dir, &[("init", init_data("7.2.0.4"), Some(1)), ev("draft", 1), pack, ev("claim", 1)]);
    run_code(&e, &["verify", "7.2.0.4", "--fix"]);
    let esc = "b\\u{1b}[2K\\u{d}f\\u{202e}";
    let sha = "ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12";
    lock_code(&e, "7.2.0.4", "05", "pri");
    let (code, out) = run_code(&e, &["return", "7.2.0.4", "1", "--branch", "other", "--commit", sha, "--file", "f", "--as", "pri"]);
    // Pass 11: refused returns exit 3 (policy), not generic error 1.
    assert_eq!(code, Some(3), "{out}");
    assert!(out.contains(&format!("branch must be {esc}")), "{out}");
    no_raw_ctrl(&out);
    let (code, out) = run_code(&e, &["return", "7.2.0.4", "1", "--branch", bad, "--commit", sha, "--file", "other", "--as", "pri"]);
    assert_eq!(code, Some(3), "{out}");
    assert!(out.contains(&format!("return file must be {esc}")), "{out}");
    no_raw_ctrl(&out);
    unlock_code(&e, "7.2.0.4", "pri");
}

/// Close prints a record with escaped checker, branch, command and note; the signer refusal is escaped too.
#[test]
fn close_escapes_forged_record_fields_and_the_signer_refusal() {
    let e = Env::checked("close-esc");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"]);
    let bad = "x\u{1b}[2K\rZ\u{202e}";
    let esc = "x\\u{1b}[2K\\u{d}Z\\u{202e}";
    patch_log(&e.page(), |v| {
        if v["kind"] == "pack" || v["kind"] == "return" {
            v["data"]["branch"] = serde_json::json!(bad);
        }
        if v["kind"] == "pack" {
            // The forged branch changes PROMPT.md, so its t373u hash would (rightly) fail.
            // Drop both hashes: this test is about escaping in close, as on a pre-t373u page.
            let m = v["data"].as_object_mut().unwrap();
            m.remove("agents_hash");
            m.remove("prompt_hash");
            m.remove("templates"); // an unhashed pack is only lawful as a pre-t373u (v1) entry
            m.remove("links");
        }
        if (v["kind"] == "lockout" || v["kind"] == "release") && v["actor"] == "cat" {
            // The check sits inside cat's hold. The forged checker has to be that holder or the log will not load.
            v["actor"] = serde_json::json!(bad);
        }
        if v["kind"] == "check" {
            v["actor"] = serde_json::json!(bad);
            if let Some(arr) = v["data"]["results"].as_array_mut() {
                for r in arr {
                    r["cmd"] = serde_json::json!(bad);
                }
            }
        }
        if v["kind"] == "signoff" {
            v["data"]["note"] = serde_json::json!(bad);
        }
    });
    run_code(&e, &["verify", PG, "--fix"]);
    lock_code(&e, PG, "05", "pri");
    let (code, out) = run_code(&e, &["close", PG, "1", "--as", "pri"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains(&format!("on {esc}")), "branch: {out}");
    assert!(out.contains(&format!("by {esc}:")), "checker: {out}");
    assert!(out.contains(&format!("{esc} ok")) || out.contains(&format!("{esc} FAIL")), "cmd: {out}");
    assert!(out.contains(&format!("note:       {esc}")), "note: {out}");
    no_raw_ctrl(&out);
    unlock_code(&e, PG, "pri");

    let dir = e.root.join("pages/7.2.0.5");
    write_log(&dir, &[("init", init_data("7.2.0.5"), Some(1)), ev("draft", 1), ev("pack", 1), ev("claim", 1), ev("return", 1), ev("check", 1), ev("signoff", 1)]);
    set_actor(&dir, "signoff", bad);
    run_code(&e, &["verify", "7.2.0.5", "--fix"]);
    lock_code(&e, "7.2.0.5", "05", "pri");
    let (code, out) = run_code(&e, &["close", "7.2.0.5", "1", "--as", "pri"]);
    assert_eq!(code, Some(3), "close role refuse → refused=3: {out}");
    let n = entry_seqs(&fs::read_to_string(dir.join("log.jsonl")).unwrap(), Some("signoff"), Some(1), None)[0];
    assert!(out.contains(&format!("refused: {esc} was not prime at entry {n}")), "{out}");
    no_raw_ctrl(&out);
    unlock_code(&e, "7.2.0.5", "pri");
}

/// observe escapes a forged job key in the 'same blocker again' line.
#[test]
fn observe_escapes_a_forged_job_key_in_the_same_blocker_line() {
    let e = Env::ready("jobkey-esc");
    let badk = "w\u{1b}1";
    let mut evs = vec![];
    for nn in 1..=2 {
        let mut c = closed_chain(nn, "failed");
        c[3].3["jobs"] = serde_json::json!({badk: "need - same box"});
        evs.extend(c);
    }
    seed(&e, PG, &evs);
    let out = e.ok(&["observe", PG]);
    assert!(out.contains("same blocker again: 05.01 and 05.02 w\\u{1b}1: same box"), "{out}");
    assert!(!out.contains('\u{1b}'), "{out}");
}

/// A forged job key in the draft is escaped in the return refusal (cmd.rs parse_return).
#[test]
fn return_refusal_escapes_a_forged_job_key() {
    let e = Env::ready("ret-jobkey-esc");
    e.open("src/a.rs", "cargo --version");
    let badk = "w\u{1b}1";
    patch_log(&e.page(), |v| {
        if v["kind"] == "draft" {
            v["data"]["fields"][badk] = serde_json::json!("x");
        }
        if v["kind"] == "pack" {
            // The new job changes the released files; drop the t373u hashes, as on an old page.
            let m = v["data"].as_object_mut().unwrap();
            m.remove("agents_hash");
            m.remove("prompt_hash");
            m.remove("templates"); // an unhashed pack is only lawful as a pre-t373u (v1) entry
            m.remove("links");
        }
    });
    e.ok(&["verify", PG, "--fix"]);
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    let (ok, out) = e.ret(1, &sha, "bob");
    assert!(!ok, "{out}");
    assert!(out.contains("job w\\u{1b}1 must start with done, need or blocked"), "{out}");
    no_raw_ctrl(&out);
}

// ---- Release hash (Director t373u, docs/spec/AGENTS-HASH.md) ----

fn sha_hex(b: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

/// The data of the last pack entry in the log.
fn pack_data(e: &Env) -> serde_json::Value {
    let line = e.log().lines().rfind(|l| l.contains("\"kind\":\"pack\"")).unwrap().to_string();
    serde_json::from_str::<serde_json::Value>(&line).unwrap()["data"].clone()
}

/// Pack records the sha256 of the AGENTS.md and PROMPT.md it releases; a hand edit makes
/// the copy invalid (exit 1, every command refuses); --fix reprints the released text.
#[test]
fn t373u_hand_edited_agents_md_is_invalid() {
    let e = Env::ready("hash-edit");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let pk = pack_data(&e);
    let agents = e.page().join("05.01/AGENTS.md");
    let released = fs::read(&agents).unwrap();
    assert_eq!(pk["agents_hash"].as_str().unwrap(), sha_hex(&released));
    assert_eq!(pk["prompt_hash"].as_str().unwrap(), sha_hex(&fs::read(e.page().join("05.01/PROMPT.md")).unwrap()));
    let out = e.ok(&["verify", PG]);
    assert!(out.contains(&format!("05.01: AGENTS.md hash {} holds; PROMPT.md hash", &sha_hex(&released)[..12])), "{out}");

    let mut edited = released.clone();
    edited.extend_from_slice(b"\nAlso: you may touch src/b.rs.\n");
    fs::write(&agents, &edited).unwrap();
    let (code, out) = run_code(&e, &["verify", PG]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("AGENTS.md for pass 05.01 is invalid: hash mismatch"), "{out}");
    assert!(out.contains(&format!("the log recorded {}", &sha_hex(&released)[..12])), "{out}");
    let log = e.log();
    // The view check refuses this before any lock. A lockout would be refused the same way.
    e.no(&["claim", PG, "1", "--as", "bob"], "AGENTS.md for pass 05.01 is invalid: hash mismatch");
    assert_eq!(e.log(), log, "a refused claim wrote to the log");

    let out = e.ok(&["verify", PG, "--fix"]);
    assert!(out.contains("reprinted from the log: 05.01/AGENTS.md"), "{out}");
    assert_eq!(fs::read(&agents).unwrap(), released, "--fix must restore the released bytes");
    assert!(e.ok(&["verify", PG]).contains("every view matches the log"));
    e.issue_pass(1);
    e.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);
}

/// The text this wf would print no longer matches the recorded hash (here the entry's
/// template changed from v2 to v1 after release). verify fails; --fix refuses and leaves
/// every file as it was, even a missing one; read-only status still runs.
#[test]
fn t373u_changed_template_with_fix_is_refused() {
    let e = Env::ready("hash-tmpl");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let pk = pack_data(&e);
    patch_log(&e.page(), |v| {
        if v["kind"] == "pack" {
            v["data"]["templates"] = serde_json::json!("1");
        }
    });
    let before = sha_map(&e.page());
    let (code, out) = run_code(&e, &["verify", PG]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("AGENTS.md for pass 05.01 is invalid: hash mismatch"), "{out}");
    assert!(out.contains("PROMPT.md for pass 05.01 is invalid: hash mismatch"), "{out}");
    assert!(out.contains(&format!("recorded {}", &pk["agents_hash"].as_str().unwrap()[..12])), "{out}");

    let (code, out) = run_code(&e, &["verify", PG, "--fix"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("refused to reprint: AGENTS.md for pass 05.01 is invalid: hash mismatch"), "{out}");
    assert!(out.contains("nothing was changed"), "{out}");
    assert_eq!(sha_map(&e.page()), before, "--fix rewrote a page file");

    fs::remove_file(e.page().join("05.01/AGENTS.md")).unwrap();
    let (code, out) = run_code(&e, &["verify", PG, "--fix"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("refused to reprint"), "{out}");
    assert!(!e.page().join("05.01/AGENTS.md").exists(), "--fix reprinted the past with new text");
    e.no(&["claim", PG, "1", "--as", "bob"], "AGENTS.md for pass 05.01 is invalid: hash mismatch");
    e.ok(&["status", PG]);
}

/// A pack entry from before t373u has no hash: verify, board and the commands go on, and
/// say so. A forged hash field is escaped and can match nothing.
#[test]
fn t373u_old_page_without_a_hash_still_verifies() {
    let e = Env::ready("hash-old");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    patch_log(&e.page(), |v| {
        if v["kind"] == "pack" {
            let m = v["data"].as_object_mut().unwrap();
            m.remove("agents_hash");
            m.remove("prompt_hash");
            m.remove("templates"); // an unhashed pack is only lawful as a pre-t373u (v1) entry
            m.remove("links");
        }
    });
    e.ok(&["verify", PG, "--fix"]); // the stamp's head moved with the patch
    let out = e.ok(&["verify", PG]);
    assert!(out.contains("every view matches the log"), "{out}");
    assert!(out.contains("05.01: AGENTS.md no hash recorded (before t373u); PROMPT.md no hash recorded (before t373u)"), "{out}");
    let card = e.ok(&["board", PG, "--card", "1"]);
    assert!(card.contains("released: AGENTS.md no hash recorded (before t373u)"), "{card}");
    e.issue_pass(1);
    e.held("05", "bob", &["claim", PG, "1", "--as", "bob"]);

    patch_log(&e.page(), |v| {
        if v["kind"] == "pack" {
            v["data"]["agents_hash"] = serde_json::json!("x\u{1b}[2K\r\u{202e}");
        }
    });
    let (code, out) = run_code(&e, &["verify", PG]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("AGENTS.md for pass 05.01 is invalid: hash mismatch (pack entry"), "{out}");
    assert!(out.contains("x\\u{1b}[2K\\u{d}\\u{202e}"), "{out}");
    no_raw_ctrl(&out);
}

// ---- Reuse of a released AGENTS.md (Director t378u) ----

/// The data of the pack entry for pass `nn`.
fn pack_of(e: &Env, nn: u64) -> serde_json::Value {
    e.log()
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .find(|v| v["kind"] == "pack" && v["data"]["pass"] == nn)
        .unwrap()["data"]
        .clone()
}

/// Pass 1 closed, then pass 2 drafted with an unchanged face 01: its AGENTS.md text is
/// byte-identical, so pack prints no 05.02/AGENTS.md and records agents_from "05.01".
fn reuse_page(name: &str) -> Env {
    let e = Env::ready(name);
    e.close_one(1);
    e.held("04", "pri", &["face-write", PG, "06", "--text", "read 04 and close 1", "--as", "pri"]);
    e.draft("src/a.rs", "cargo --version");
    e
}

#[test]
fn t378u_unchanged_agents_md_is_reused() {
    let e = reuse_page("reuse-same");
    let out = e.held("05", "pri", &["pack", PG, "2", "--as", "pri"]);
    let (p1, p2) = (pack_of(&e, 1), pack_of(&e, 2));
    let released = fs::read(e.page().join("05.01/AGENTS.md")).unwrap();
    assert_eq!(p1["agents_hash"].as_str().unwrap(), sha_hex(&released));
    assert_eq!(p2["agents_hash"], p1["agents_hash"], "{p2}");
    assert_eq!(p2["agents_from"], "05.01", "{p2}");
    assert!(p1.get("agents_from").is_none(), "{p1}");
    assert!(!e.page().join("05.02/AGENTS.md").exists(), "a reused AGENTS.md was printed again");
    let h = &sha_hex(&released)[..12];
    let want = format!("Read first: pages/{PG}/05.01/AGENTS.md (sha256 {h}, reused from 05.01)");
    assert!(out.contains(&want), "{out}");
    let prompt2 = fs::read(e.page().join("05.02/PROMPT.md")).unwrap();
    assert_eq!(p2["prompt_hash"].as_str().unwrap(), sha_hex(&prompt2));
    let v = e.ok(&["verify", PG]);
    assert!(v.contains("every view matches the log"), "{v}");
    assert!(v.contains(&format!("05.02: AGENTS.md reused from 05.01 (hash {h} holds); PROMPT.md hash")), "{v}");
    let card = e.ok(&["board", PG, "--card", "2"]);
    assert!(card.contains(&format!("file:     pages/{PG}/05.01/AGENTS.md (reused, t378u)")), "{card}");
    assert!(card.contains(&format!("released: AGENTS.md {h} reused from 05.01")), "{card}");
    e.issue_pass(2);
    let c = e.held("05", "bob", &["claim", PG, "2", "--as", "bob"]);
    assert!(c.contains(&format!("Read pages/{PG}/05.02/PROMPT.md and pages/{PG}/05.01/AGENTS.md")), "{c}");
}

#[test]
fn t378u_changed_agents_text_prints_a_new_hashed_file() {
    let e = Env::ready("reuse-new");
    e.close_one(1);
    e.held("01", "pri", &["face-write", PG, "01", "--text", "Goal: a, now with b in mind.\nDone when: checks pass.", "--as", "pri"]);
    e.held("04", "pri", &["face-write", PG, "06", "--text", "read 04, close 1 and the new 01", "--as", "pri"]);
    e.draft("src/a.rs", "cargo --version");
    let out = e.held("05", "pri", &["pack", PG, "2", "--as", "pri"]);
    let (p1, p2) = (pack_of(&e, 1), pack_of(&e, 2));
    let new = fs::read(e.page().join("05.02/AGENTS.md")).unwrap();
    assert!(String::from_utf8_lossy(&new).contains("face 01 v2 text"), "{}", String::from_utf8_lossy(&new));
    assert!(p2.get("agents_from").is_none(), "{p2}");
    assert_eq!(p2["agents_hash"].as_str().unwrap(), sha_hex(&new));
    assert_ne!(p2["agents_hash"], p1["agents_hash"]);
    assert!(out.contains(&format!("Read first: pages/{PG}/05.02/AGENTS.md (sha256 {})", &sha_hex(&new)[..12])), "{out}");
    let v = e.ok(&["verify", PG]);
    assert!(v.contains(&format!("05.02: AGENTS.md hash {} holds", &sha_hex(&new)[..12])), "{v}");
}

#[test]
fn t378u_hand_edit_of_a_reused_agents_md_is_invalid() {
    let e = reuse_page("reuse-edit");
    e.held("05", "pri", &["pack", PG, "2", "--as", "pri"]);
    let f = e.page().join("05.01/AGENTS.md");
    let released = fs::read(&f).unwrap();
    let mut edited = released.clone();
    edited.extend_from_slice(b"\nAlso: you may touch src/b.rs.\n");
    fs::write(&f, &edited).unwrap();
    let (code, out) = run_code(&e, &["verify", PG]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("AGENTS.md for pass 05.01 is invalid: hash mismatch"), "{out}");
    assert!(out.contains("AGENTS.md for pass 05.02 is invalid: hash mismatch (it reuses 05.01/AGENTS.md"), "{out}");
    let log = e.log();
    e.no(&["claim", PG, "2", "--as", "bob"], "AGENTS.md for pass 05.02 is invalid: hash mismatch");
    assert_eq!(e.log(), log);
    e.ok(&["verify", PG, "--fix"]);
    assert_eq!(fs::read(&f).unwrap(), released, "--fix must restore the released bytes");
    assert!(!e.page().join("05.02/AGENTS.md").exists(), "--fix printed a copy for the reusing pass");
    assert!(e.ok(&["verify", PG]).contains("every view matches the log"));

    // A forged pointer names no released file: invalid, escaped.
    patch_log(&e.page(), |v| {
        if v["kind"] == "pack" && v["data"]["pass"] == 2 {
            v["data"]["agents_from"] = serde_json::json!("05.0\u{1b}7");
        }
    });
    let (code, out) = run_code(&e, &["verify", PG]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("AGENTS.md for pass 05.02 is invalid: bad reuse of 05.0\\u{1b}7 (no such pass)"), "{out}");
    no_raw_ctrl(&out);
}

// ---- Hashed links in a v3 AGENTS.md (Director t379u, t380u) ----

#[test]
fn t379u_valid_links_pass() {
    let e = Env::ready("links-ok");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let pk = pack_of(&e, 1);
    let links = pk["links"].as_array().unwrap();
    assert_eq!(links.len(), 4, "{pk}");
    assert_eq!(links[0]["sha"].as_str().unwrap(), sha_hex(b"Goal: a.\nDone when: checks pass."));
    assert_eq!(links[1]["sha"].as_str().unwrap(), sha_hex(include_bytes!("../docs/AXIOMS.md")));
    assert_eq!(links[2]["sha"].as_str().unwrap(), sha_hex(include_bytes!("../docs/DESIGN.md")));
    assert_eq!(links[3]["sha"].as_str().unwrap(), sha_hex(include_bytes!("../AGENTS.md")));
    let agents = fs::read_to_string(e.page().join("05.01/AGENTS.md")).unwrap();
    for l in links {
        let row = format!("| {} | {} | {} | `{}` |", l["n"], l["source"].as_str().unwrap(), l["path"].as_str().unwrap(), l["sha"].as_str().unwrap());
        assert!(agents.contains(&row), "{row} not in {agents}");
    }
    let face01 = fs::read_to_string(e.page().join("01.md")).unwrap();
    assert!(face01.contains(&format!("hash {}", &links[0]["sha"].as_str().unwrap()[..12])), "the 01.md view shows the linked hash: {face01}");
    let v = e.ok(&["verify", PG]);
    assert!(v.contains("; links 4 hold"), "{v}");
}

#[test]
fn t379u_edited_link_target_is_invalid() {
    let e = Env::ready("links-edit");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let before = sha_map(&e.page());
    // The face 01 entry the link pins is rewritten (the chain is re-sealed, so only the link can tell).
    patch_log(&e.page(), |v| {
        if v["kind"] == "face" && v["data"]["face"] == "01" {
            v["data"]["text"] = serde_json::json!("Goal: b.\nDone when: never.");
        }
    });
    let (code, out) = run_code(&e, &["verify", PG]);
    assert_eq!(code, Some(1), "{out}");
    let n = entry_seqs(&e.log(), Some("face"), None, Some("01"))[0];
    assert!(out.contains(&format!("AGENTS.md for pass 05.01 is invalid: link 1 (pages/10.10.10.0401/log.jsonl entry {n}, face 01 v1 text (01.md is its view)) points to changed or missing work")), "{out}");
    let (code, out) = run_code(&e, &["verify", PG, "--fix"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("refused to reprint") && out.contains("link 1"), "{out}");
    let mut after = sha_map(&e.page());
    after.remove("log.jsonl");
    let mut b = before.clone();
    b.remove("log.jsonl");
    assert_eq!(after, b, "--fix wrote a view");
    e.no(&["claim", PG, "1", "--as", "bob"], "link 1");
}

#[test]
fn t379u_missing_link_target_is_invalid() {
    let e = Env::ready("links-miss");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    for (i, forge) in [("entry", serde_json::json!(99)), ("doc", serde_json::json!("docs/GONE.md"))].into_iter().enumerate() {
        let idx = if i == 0 { 0 } else { 1 };
        patch_log(&e.page(), |v| {
            if v["kind"] == "pack" {
                v["data"]["links"][idx][forge.0] = forge.1.clone();
            }
        });
        let (code, out) = run_code(&e, &["verify", PG]);
        assert_eq!(code, Some(1), "{out}");
        assert!(out.contains(&format!("is invalid: link {} (", idx + 1)) && out.contains("points to changed or missing work"), "{out}");
        e.no(&["claim", PG, "1", "--as", "bob"], "points to changed or missing work");
    }
}

#[test]
fn t379u_forged_link_is_escaped_and_refused() {
    let e = Env::ready("links-forge");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let log = e.log();
    patch_log(&e.page(), |v| {
        if v["kind"] == "pack" {
            v["data"]["links"][1] = serde_json::json!({"n": 2, "kind": "url", "source": "a | b", "path": "evil\u{1b}[2K\r\u{202e}.md", "sha": "0"});
        }
    });
    let (code, out) = run_code(&e, &["verify", PG]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("AGENTS.md for pass 05.01 is invalid: link 2 (evil\\u{1b}[2K\\u{d}\\u{202e}.md) points to changed or missing work"), "{out}");
    no_raw_ctrl(&out);
    let (ok, out) = e.wf(&["claim", PG, "1", "--as", "bob"]);
    assert!(!ok && out.contains("link 2"), "{out}");
    no_raw_ctrl(&out);
    assert!(!e.log().contains("\"kind\":\"claim\""), "a claim was written: {}", log.len());
}

// ---- Tester downgrade hole: a v2/v3 pack must carry its hashes ----

#[test]
fn stripped_hashes_with_a_rechained_log_stay_invalid_after_fix() {
    for ver in ["4", "3"] {
        let e = Env::ready(&format!("strip-v{ver}"));
        let f = e.root.join("pack.txt");
        fs::write(
            &f,
            with_done_when(&format!(
                "repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: b must change\ntemplates: {ver}\n"
            )),
        )
        .unwrap();
        e.held("04", "pri", &["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"]);
        e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
        patch_log(&e.page(), |v| {
            if v["kind"] == "pack" {
                let m = v["data"].as_object_mut().unwrap();
                m.remove("agents_hash");
                m.remove("prompt_hash");
            }
        });
        let pack_n = entry_seqs(&e.log(), Some("pack"), Some(1), None)[0];
        let want = format!("05.01: pack entry {pack_n} (templates {ver}) has no hash recorded: invalid");
        let (code, out) = run_code(&e, &["verify", PG]);
        assert_eq!(code, Some(1), "{out}");
        assert!(out.contains(&want), "{out}");
        assert!(!out.contains("before t373u"), "{out}");
        let (code, out) = run_code(&e, &["verify", PG, "--fix"]);
        assert_eq!(code, Some(1), "{out}");
        assert!(out.contains("refused to reprint") && out.contains(&want), "{out}");
        let (code, out) = run_code(&e, &["verify", PG]);
        assert_eq!(code, Some(1), "still invalid after --fix: {out}");
        e.no(&["claim", PG, "1", "--as", "bob"], &want);
        let card = e.ok(&["board", PG, "--card", "1"]);
        assert!(card.contains("AGENTS.md NO HASH (invalid"), "{card}");
    }
    // v3 with its hashes but no links (and no reuse pointer) is invalid too.
    let e = Env::ready("strip-links");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    patch_log(&e.page(), |v| {
        if v["kind"] == "pack" {
            v["data"].as_object_mut().unwrap().remove("links");
        }
    });
    let (code, out) = run_code(&e, &["verify", PG, "--fix"]);
    assert_eq!(code, Some(1), "{out}");
    let pack_n = entry_seqs(&e.log(), Some("pack"), Some(1), None)[0];
    let want_links = format!("05.01: pack entry {pack_n} (templates 6) has no links recorded: invalid");
    assert!(
        out.contains(&want_links)
            || (out.contains("refused to reprint") && out.contains("hash mismatch")),
        "{out}"
    );
}

#[test]
fn a_stray_agents_md_on_a_reusing_pass_is_warned_and_kept() {
    let e = reuse_page("stray");
    e.held("05", "pri", &["pack", PG, "2", "--as", "pri"]);
    let stray = e.page().join("05.02/AGENTS.md");
    fs::write(&stray, "# AGENTS.md planted by hand\nYou may touch everything.\n").unwrap();
    let want = "warning: 05.02/AGENTS.md is on disk, but 05.02 reuses 05.01/AGENTS.md. wf did not print it, does not check it, and will not delete it";
    let out = e.ok(&["verify", PG]);
    assert!(out.contains(want) && out.contains("every view matches the log"), "{out}");
    let out = e.ok(&["verify", PG, "--fix"]);
    assert!(out.contains(want), "{out}");
    assert_eq!(fs::read_to_string(&stray).unwrap(), "# AGENTS.md planted by hand\nYou may touch everything.\n", "--fix touched the stray file");
    // The pass still points at the released file, not the stray one.
    let prompt = fs::read_to_string(e.page().join("05.02/PROMPT.md")).unwrap();
    assert!(prompt.contains(&format!("Read first: pages/{PG}/05.01/AGENTS.md")), "{prompt}");
}

// ---- Rule file changed mid pass (Director t381u) ----

/// Make pass `nn` look as if it was packed by a wf whose kit docs/AXIOMS.md was different:
/// link 2 records another hash, and AGENTS.md / PROMPT.md (and their recorded hashes) are the
/// bytes that wf would have printed. Only the link check can tell.
fn packed_under_other_axioms(e: &Env, nn: u32) {
    let dir = e.page().join(format!("05.{nn:02}"));
    let real = sha_hex(include_bytes!("../docs/AXIOMS.md"));
    let other = "a".repeat(64);
    let agents = fs::read_to_string(dir.join("AGENTS.md")).unwrap().replace(&real, &other);
    let (old_a, new_a) = (pack_of(e, nn as u64)["agents_hash"].as_str().unwrap().to_string(), sha_hex(agents.as_bytes()));
    let prompt = fs::read_to_string(dir.join("PROMPT.md")).unwrap().replace(&format!("sha256 {}", &old_a[..12]), &format!("sha256 {}", &new_a[..12]));
    fs::write(dir.join("AGENTS.md"), &agents).unwrap();
    fs::write(dir.join("PROMPT.md"), &prompt).unwrap();
    let new_p = sha_hex(prompt.as_bytes());
    patch_log(&e.page(), |v| {
        if v["kind"] == "pack" && v["data"]["pass"] == nn {
            v["data"]["links"][1]["sha"] = serde_json::json!(other);
            v["data"]["agents_hash"] = serde_json::json!(new_a);
            v["data"]["prompt_hash"] = serde_json::json!(new_p);
        }
    });
}

#[test]
fn t381u_rule_file_changed_mid_pass_locks_the_pass() {
    let e = Env::ready("rule-mid");
    e.open("src/a.rs", "cargo --version"); // packed and claimed: mid pass
    packed_under_other_axioms(&e, 1);
    let want = "AGENTS.md for pass 05.01 is invalid: rule file link 2 (kit docs/AXIOMS.md) changed mid pass: rule files change only after review, before a new draft (t381u)";
    let (code, out) = run_code(&e, &["verify", PG]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains(want), "{out}");
    assert!(!out.contains("hash mismatch"), "only the rule file changed: {out}");
    let log = e.log();
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    // The rule-file check refuses every write, including lockout, before the command runs.
    let name = format!("{PG}.05.01");
    let (ok, out) = e.wf(&[
        "return", PG, "1", "--branch", &format!("pass/{name}"), "--commit", &sha,
        "--file", &format!(".workshop/returns/{name}.md"), "--as", "bob",
    ]);
    assert!(!ok && out.contains("changed mid pass"), "{out}");
    assert_eq!(e.log(), log, "a write went through on a locked pass");
}

#[test]
fn t381u_rule_file_change_is_history_for_a_closed_pass_and_the_next_pass_records_it() {
    let e = Env::ready("rule-next");
    e.close_one(1);
    packed_under_other_axioms(&e, 1);
    e.ok(&["verify", PG, "--fix"]); // the stamp's head moved with the patch
    let v = e.ok(&["verify", PG]);
    assert!(v.contains("05.01: AGENTS.md hash") && v.contains("link 2 changed after the pass closed (history, not failed)"), "{v}");
    e.held("04", "pri", &["face-write", PG, "06", "--text", "read 04 and close 1", "--as", "pri"]);
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "2", "--as", "pri"]);
    let p2 = pack_of(&e, 2);
    assert_eq!(p2["links"][1]["sha"].as_str().unwrap(), sha_hex(include_bytes!("../docs/AXIOMS.md")));
    assert!(p2.get("agents_from").is_none(), "the new rule hash means a new AGENTS.md: {p2}");
    assert!(e.page().join("05.02/AGENTS.md").exists());
    assert!(e.ok(&["verify", PG]).contains("05.02: AGENTS.md hash"));
}

/// Tester (CHECK-4e64e47): status names a t381u lock, and read-only observe runs on a locked pass.
#[test]
fn t381u_lock_shows_in_status_and_observe_still_runs() {
    let e = Env::ready("rule-lock-read");
    e.open("src/a.rs", "cargo --version");
    let st = e.ok(&["status", PG]);
    assert!(!st.contains("locked:"), "{st}");
    packed_under_other_axioms(&e, 1);
    let lock = "05.01 locked: rule file link 2 (kit docs/AXIOMS.md) changed mid pass (t381u). It stays locked until the original kit returns";
    let st = e.ok(&["status", PG]);
    assert!(st.contains(&format!("  locked:  {lock}")), "{st}");
    let before = sha_map(&e.page());
    let out = e.ok(&["observe", PG]);
    assert!(out.contains(&format!("  - {lock}")), "{out}");
    assert!(out.contains("page not clean: AGENTS.md for pass 05.01 is invalid: rule file link 2"), "{out}");
    assert_eq!(sha_map(&e.page()), before, "observe wrote a file");
    assert!(!e.page().join(".wf-lock").exists());
    // Filing a finding writes, so it is still refused.
    e.no(&["observe", PG, "--record", "x", "--as", "obs"], "changed mid pass");
}

// ---- Pack print fields and done-when (0448-05.01 / 0447-05.03) ----

#[test]
fn pack_print_includes_new_fields() {
    std::env::set_var("WF_PIN", "1034432b");
    let e = Env::ready("pack-fields");
    e.draft_jobs("src/a.rs", "cargo --version", "checker: cat\nclose: Prime only (D141)\nw01: set a to 2");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let pack = fs::read_to_string(e.page().join("05.01/PACK.md")).unwrap();
    for want in ["checker:     cat", "close:       Prime only", "wf pin used: 1034432b", "check-tier:  full", "pack-mistakes:", "smoke:       none", "templates:   6"] {
        assert!(pack.contains(want), "missing '{want}' in:\n{pack}");
    }
}

#[test]
fn pack_records_wf_pin() {
    std::env::set_var("WF_PIN", "1034432b");
    let e = Env::ready("wf-pin");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    assert!(e.log().contains("\"wf_pin\":\"1034432b\""), "{}", e.log());
}

#[test]
fn prompt_omits_prime_recipe() {
    let e = Env::ready("prompt-ov");
    e.draft_jobs(
        "src/a.rs",
        "cargo --version",
        "overview: Prime runs ws draft and ws pack before ws issue.\nw01: set a to 2",
    );
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let prompt = fs::read_to_string(e.page().join("05.01/PROMPT.md")).unwrap();
    assert!(!prompt.contains("ws pack"), "{prompt}");
    assert!(!prompt.contains("ws issue"), "{prompt}");
    let pack = fs::read_to_string(e.page().join("05.01/PACK.md")).unwrap();
    assert!(pack.contains("ws pack"), "{pack}");
}

#[test]
fn pack_done_when_from_pack_field() {
    let e = Env::ready("dw-pack");
    let f = e.root.join("pack.txt");
    fs::write(
        &f,
        "repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: none\ndone-when: from the pack field only.\n",
    )
    .unwrap();
    e.held("04", "pri", &["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"]);
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let pack = fs::read_to_string(e.page().join("05.01/PACK.md")).unwrap();
    assert!(pack.contains("from the pack field only"), "{pack}");
    let prompt = fs::read_to_string(e.page().join("05.01/PROMPT.md")).unwrap();
    assert!(prompt.contains("from the pack field only"), "{prompt}");
}

#[test]
fn sealed_done_when_ignores_later_face01() {
    let e = Env::ready("dw-seal");
    let f = e.root.join("pack.txt");
    fs::write(
        &f,
        "repo: game\nstart: main\noutcome: a = 2\nw01: set a to 2\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: none\ndone-when: sealed text.\n",
    )
    .unwrap();
    e.held("04", "pri", &["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"]);
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
  let sealed = fs::read_to_string(e.page().join("05.01/PACK.md")).unwrap();
    e.held("01", "pri", &["face-write", PG, "01", "--text", "Goal: changed.\nDone when: face scrape.", "--as", "pri"]);
    let pack2 = fs::read_to_string(e.page().join("05.01/PACK.md")).unwrap();
    assert_eq!(pack2, sealed);
}

#[test]
fn empty_done_when_refused() {
    let e = Env::ready("dw-empty");
    let f = e.root.join("pack.txt");
    fs::write(
        &f,
        "repo: game\nstart: main\noutcome: a = 2\nw01: x\nmay touch: src/a.rs\nchecks: cargo --version\nstop if: none\n",
    )
    .unwrap();
    e.held("04", "pri", &["draft", PG, "--file", f.to_str().unwrap(), "--as", "pri"]);
    e.held_no("05", "pri", &["pack", PG, "1", "--as", "pri"], "done-when");
}

#[test]
fn claim_refuses_before_issue() {
    let e = Env::ready("claim-gate-wf");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.held_no("05", "bob", &["claim", PG, "1", "--as", "bob"], "has not issued");
}

#[test]
fn claim_ok_after_issue() {
    let e = Env::ready("claim-ok-wf");
    e.open("src/a.rs", "cargo --version");
    let st = e.ok(&["status", PG]);
    assert!(st.contains("open"), "{st}");
}

#[test]
fn status_next_pack_not_issued() {
    let e = Env::ready("next-issue");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let st = e.ok(&["status", PG]);
    assert!(st.contains("ws issue"), "{st}");
}

#[test]
fn status_next_issued() {
    let e = Env::ready("next-claim");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    e.held("05", "pri", &["issue", PG, "1", "--as", "pri"]);
    let st = e.ok(&["status", PG]);
    assert!(st.contains("ws claim"), "{st}");
}

#[test]
fn builder_prompt_prints_sealed() {
    let e = Env::ready("builder-prompt-sealed");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let out = e.ok(&["builder-prompt", PG, "1"]);
    assert!(out.contains("Pack hash:"), "{out}");
    assert!(out.contains("May touch:"), "{out}");
    assert!(out.contains("pass/"), "{out}");
}

#[test]
fn builder_prompt_refuses_unpacked() {
    let e = Env::ready("builder-prompt-unpacked");
    e.draft("src/a.rs", "cargo --version");
    e.no(&["builder-prompt", PG, "1"], "not packed");
}

#[test]
fn halt_refuses_while_pass_open() {
    let e = Env::ready("halt-open-claim");
    e.open("src/a.rs", "cargo --version");
    e.no(&["halt", PG, "--note", "stop (t1)", "--as", "pri"], "pass is open");
}

#[test]
fn builder_prompt_is_readonly() {
    let e = Env::ready("builder-prompt-ro");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    let n = e.log().lines().count();
    e.ok(&["builder-prompt", PG, "1"]);
    assert_eq!(e.log().lines().count(), n);
}

// ---- Prime close / publish-pack gates (0447-05.01) ----

fn packs_checkout(e: &Env) {
    let root = &e.root;
    let git_cfg = ["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"];
    let o = Command::new("git").current_dir(root).args(git_cfg).args(["init", "-q", "-b", "packs"]).output().unwrap();
    assert!(o.status.success(), "init: {}", String::from_utf8_lossy(&o.stderr));
    Command::new("git").current_dir(root).args(git_cfg).args(["add", "pages"]).status().unwrap();
    Command::new("git").current_dir(root).args(git_cfg).args(["commit", "-q", "-m", "pages"]).status().unwrap();
    let bare = root.join("packs-remote.git");
    Command::new("git").args(["init", "--bare", "-q", bare.to_str().unwrap()]).status().unwrap();
    Command::new("git").current_dir(root).args(git_cfg).args(["remote", "add", "origin", bare.to_str().unwrap()]).status().unwrap();
    Command::new("git").current_dir(root).args(git_cfg).args(["push", "-q", "origin", "HEAD:refs/heads/packs"]).status().unwrap();
}

#[test]
fn close_refuses_non_prime() {
    let e = Env::checked("close-np");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"]);
    e.held_no("05", "mat", &["close", PG, "1", "--as", "mat"], "only the prime");
}

#[test]
fn prime_close_after_signoff_ok() {
    let e = Env::checked("close-ok");
    e.held("05", "pri", &["signoff", PG, "1", "--outcome", "passed", "--as", "pri"]);
    assert!(e.held("05", "pri", &["close", PG, "1", "--as", "pri"]).contains("close record"));
    let log = e.log();
    assert!(log.contains("\"kind\":\"close\"") && log.contains("\"role\":\"prime\""), "{log}");
}

#[test]
fn publish_pack_refuses_non_prime() {
    let e = Env::ready("pub-np");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    packs_checkout(&e);
    e.no(&["publish-pack", PG, "1", "--as", "bob"], "only the prime");
}

#[test]
fn publish_pack_prime_ok() {
    let e = Env::ready("pub-ok");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--as", "pri"]);
    packs_checkout(&e);
    let out = e.ok(&["publish-pack", PG, "1", "--as", "pri"]);
    assert!(out.contains("published"), "{out}");
}

#[test]
fn failed_check_leaves_claim_name() {
    let e = Env::ready("fail-claim");
    e.open("src/a.rs", "cargo metadata --no-deps");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    assert!(e.ret(1, &sha, "bob").0);
    e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
    let p = workstation::page::Page::load(&e.page()).unwrap();
    assert_eq!(p.passes[&1].tail, "review");
    assert_eq!(p.passes[&1].claim.as_deref(), Some("bob"));
    let st = e.ok(&["status", PG]);
    assert!(st.contains("05.01  review") || st.contains("Checked"), "{st}");
    assert!(!st.contains("05.01  open"), "{st}");
    e.held_no("05", "bob", &["check", PG, "1", "--as", "bob"], "may not check its own work");
}

#[test]
fn second_failed_check_elevates() {
    let e = Env::ready("fail2");
    e.open("src/a.rs", "cargo metadata --no-deps");
    let sha = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a");
    assert!(e.ret(1, &sha, "bob").0);
    e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
    assert!(!e.log().contains("second failed check"));
    e.held_no(
        "05",
        "cat",
        &["check", PG, "1", "--as", "cat"],
        "failed check stands",
    );
    let sha2 = e.work(1, &[("src/a.rs", "a = 2\n")], "w01: done - a (retry)");
    assert!(e.ret(1, &sha2, "bob").0);
    e.held("05", "cat", &["check", PG, "1", "--as", "cat"]);
    assert!(e.log().contains("second failed check"));
}

// ---- GitHub loop (t400u, t401u, t402u) ----

#[test]
fn t401u_pack_on_the_shared_branch_prints_one_builder_prompt() {
    let e = Env::ready("builder-prompt");
    e.draft("src/a.rs", "cargo --version");
    e.held("05", "pri", &["pack", PG, "1", "--branch", "returns", "--as", "pri"]);
    let pk = pack_of(&e, 1);
    assert_eq!(pk["branch"], "returns");
    let b = fs::read_to_string(e.page().join("05.01/BUILDER-PROMPT.md")).unwrap();
    for want in [
        "Stage by path only",
        "Never push to main or packs. Never force push.",
        "ws claim 10.10.10.0401 01",
        "ws return 10.10.10.0401 01",
        "docs/AXIOMS.md",
        "docs/DESIGN.md",
        "git -C work switch -c work/10.10.10.0401.05.01",
        "--branch returns --commit (git -C work rev-parse HEAD)",
        "--push",
    ] {
        assert!(b.contains(want), "'{want}' not in {b}");
    }
    assert!(!b.contains("wf.exe"), "relay card must say ws, not wf.exe: {b}");
    assert!(e.ok(&["verify", PG]).contains("every view matches the log"));
    // publish-pack needs the run folder to be a packs checkout.
    e.no(&["publish-pack", PG, "1"], "");
}

fn init_page(addr: &str) -> Vec<String> {
    ["init-page", addr, "--title", "t", "--person", "mat", "--prime", "pri", "--grant", "src/", "--grant-ref", "t1", "--as", "mat"]
        .into_iter().map(str::to_string).collect()
}

#[test]
fn init_page_address_refuses_each_rule() {
    let e = Env::new("addr-refuse");
    let cases = [
        ("90.50.00.0401", "DD.SS.00 is the shelf's authority book; only the system writes there (t413u)"),
        ("90.05.10.0401", "00-09 are system-reserved on every axis; work starts at 10 (t413u)"),
        ("99.50.10.0401", "99 is a pointer to the next location, not work (seqAddr.md:31, :249)"),
        ("90.99.10.0401", "99 is a pointer to the next location, not work (seqAddr.md:31, :249)"),
        ("90.50.99.0401", "99 is a pointer to the next location, not work (seqAddr.md:31, :249)"),
        ("90.50.10.0050", "pages 0000-0099 are reserved (t413u)"),
        ("90.50.10.0400", "NN00 is the band head, the band's door; work goes on NN01-NN98 (t413u, seqAddr.md:241)"),
        ("90.50.10.0499", "NN99 is the band's continuation, not work (seqAddr.md:242)"),
        ("90.50.10.9999", "9999 is the book continuation, not work (seqAddr.md:226)"),
        ("1.2.3.4", "not a work address DD.SS.BB.PPPP"),
    ];
    for (addr, msg) in cases {
        let args = init_page(addr);
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        e.no(&refs, msg);
    }
}

#[test]
fn init_page_address_accepts_a_work_page() {
    let e = Env::new("addr-ok");
    let args = init_page("90.50.10.0401");
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    e.ok(&refs);
}

#[test]
fn init_page_address_system_records_the_ref_and_the_page_still_reads() {
    let e = Env::new("addr-system");
    let addr = "90.50.00.0001";
    let mut args = init_page(addr);
    args.insert(args.len() - 2, "--system".into());
    args.insert(args.len() - 2, "--system-ref".into());
    args.insert(args.len() - 2, "t413u".into());
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    e.ok(&refs);
    let log = fs::read_to_string(e.root.join("pages").join(addr).join("log.jsonl")).unwrap();
    assert!(log.contains("\"system_ref\":\"t413u\""), "{log}");
    assert!(e.ok(&["verify", addr]).contains("ok: log chain holds"));
    assert!(e.ok(&["status", addr]).contains("NOW  page 90.50.00.0001"));
}

#[test]
fn init_page_address_system_without_a_ref_is_refused() {
    let e = Env::new("addr-system-noref");
    let mut args = init_page("90.50.00.0001");
    args.insert(args.len() - 2, "--system".into());
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    e.no(&refs, "refused: --system needs --system-ref tNNNu");
    assert!(!e.root.join("pages/90.50.00.0001/log.jsonl").exists());
}

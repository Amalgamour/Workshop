=== WORKSHOP JOB 90.50.10.0423.05.05 ===
Pack hash: 1b025662d8be19fda5f15211929eaa2705d3271b13fe242d97dbd904ad652a92 (log entry 49, 2026-11-29T20:49:33Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0423 05 --as <your-name>
Repo: work   Branch: grok4/0423-old-tests-under-lock-2026-11-29   Start: 44ffb16396741b452577e014c3c6a0c67f92bcd6
Read first: pages/90.50.10.0423/05.05/AGENTS.md (sha256 23319cbf0f43), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Finish the P2 old-tests-under-lock candidate: the old tests/wf.rs and tests/page_0407.rs suites run green under the live lockout rule, the declined drift test is rewritten to prove the lockout (Prima ruling), and hard-coded entry numbers become lookups. The pack-only hook stays a need report (src/cmd.rs is Grok-3's this round). The close who-check is a question, not code. Band door: 90.50.10.0400.
Builder: Grok-4. Work branch: grok4/0423-old-tests-under-lock-2026-11-29, from start 44ffb16396741b452577e014c3c6a0c67f92bcd6 (P2 candidate tip). Checker: prima-check.
Done when: check_report_includes_drift_that_happens_during_the_check asserts the mid-check write is refused by the lockout and the check report stays truthful, and passes.
Done when: assertions that hard-coded log entry numbers read them from the log, with no change in meaning, and no test is deleted, skipped, ignored or weakened.
Done when: cargo test --lib, cargo test --test wf and cargo test --test page_0407 pass on Linux (OS-only failures named), and the full suite has no new failure against the start.
Done when: the pack() hook and the close question are in the return as need reports, and the wf return is filled in the why-first form and pushed on the work branch.

Jobs:
  w01: SETUP. Create grok4/0423-old-tests-under-lock-2026-11-29 from 44ffb16396741b452577e014c3c6a0c67f92bcd6 and push it. Confirm cargo build succeeds with your own CARGO_TARGET_DIR. The return records the local folder, the start SHA, the target dir, the OS, cargo --version and git --version.
  w02: Read, read-only: the P2 return at the start (tasks 4, 6, 7, 9, 11, 12); the 0423.05.03 return named there; tests/common/mod.rs helpers (lockout, held, add_held, try_unlock); src/cmd.rs check() and the lockout rule in src/page.rs (read only). Cite each spot with file:line and say in one line why the drift test cannot pass as written under one holder.
  w03: Baseline. At the start commit run cargo test --lib, cargo test --test wf, cargo test --test page_0407 and cargo test --no-fail-fast, each with your own target dir. Put the result lines and every failing test name in the return.
  w04: Rewrite check_report_includes_drift_that_happens_during_the_check (Prima ruling). It asserts: the mid-check face 01 write is refused with lockout first; the check files exactly one report; the report names no drift (because none happened) and names the commit it checked; the log after has no face 01 entry from the refused write. Keep the test name, or rename it and say why. Say in the return what the test proved before and what it proves now, and why that is not a weakening.
  w05: Entry-number lookups. List every assertion in tests/wf.rs and tests/page_0407.rs that hard-codes a log entry number (P2 retargeted many of them). Add one small helper in tests/common/mod.rs that finds an entry seq by kind and pass (and face, where it matters), and use it so each assertion reads its number from the log. Keep each assertion's meaning; the return lists old text and new text for each.
  w06: Race tests stay one-winner. Confirm eight_claim_runs_leave_one_claim and check_refuses_if_another_check_is_filed_first still prove exactly one winner through the lock after your w05 changes. If either changed, say why.
  w07: page_0407. Confirm tests/page_0407.rs still proves the band-door list for open, closed, halted and unreadable states with the lookups. cargo test --test page_0407 passes.
  w08: reprint_failure_after_append_says_logged_as (catch 16). Confirm it passes on Linux with try_unlock, or name why not. Do not weaken the lockout.
  w09: Weakening check. Search your diff against the start for #[ignore], removed #[test] functions, new cfg attributes, removed asserts and loosened strings. List what you found (expect none). Any assertion whose text changed is listed with old and new text.
  w10: Pack-only hook, need report. Do not edit src/cmd.rs. Write the hook anchored by content: inside pub fn pack, replace the line must_be(p, who, "prime")?; with crate::pack_delegate::must_may_pack(p, who)?; and give its line at three commits: b382c7c5 (365), grok3 tip 2d288532 (373), and this start 44ffb163 (look it up). Say what must land first (src/pack_delegate.rs from 05.04 at 14f8adbd, and Grok-3's cmd.rs pass), and who should seat it. End this job need.
  w11: Question, not code: close (src/cmd.rs close, about line 1071 at b382c7c5) and publish-pack have no who-check. Write the question for Matthew in plain words: who may close and publish-pack today, what could go wrong, the options, and which you would pick and why. End this job need.
  w12: Full suite. Run cargo test --no-fail-fast at your tip with your own target dir. Compare to the w03 list: fixed, still failing, new. No new failure. Name OS-only failures with the reason.
  w13: Look back over every why, then write and push the official wf return file this pack names, in the why-first form. Commit by path, trailer Builder: Grok-4, push only grok4/0423-old-tests-under-lock-2026-11-29.
May touch: tests/wf.rs, tests/common/mod.rs, tests/page_0407.rs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test --lib; cargo test --test wf; cargo test --test page_0407
Done when (face 01): Done when: check_report_includes_drift_that_happens_during_the_check asserts the mid-check write is refused by the lockout and the check report stays truthful, and passes.
Done when: assertions that hard-coded log entry numbers read them from the log, with no change in meaning, and no test is deleted, skipped, ignored or weakened.
Done when: cargo test --lib, cargo test --test wf and cargo test --test page_0407 pass on Linux (OS-only failures named), and the full suite has no new failure against the start.
Done when: the pack() hook and the close question are in the return as need reports, and the wf return is filled in the why-first form and pushed on the work branch.
Stop if: a fix needs src/ or any path outside may touch; the only way to pass weakens the lockout, deletes, skips, ignores or loosens a test, or changes what a test proves without saying so in the return; you would seat the pack() hook in src/cmd.rs or add a who-check to close; you would edit a file another pack owns this round; you would need to run wf on a real page, or touch .workshop/ or pages/ except the official return file this pack names (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0423/05.05/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0423.05.05.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0423 05 --branch grok4/0423-old-tests-under-lock-2026-11-29 --commit <sha> --file .workshop/returns/90.50.10.0423.05.05.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

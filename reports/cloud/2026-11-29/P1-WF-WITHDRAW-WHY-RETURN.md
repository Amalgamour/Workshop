# Pack P1 return: wf withdraw-with-why

Pack id: P1 / candidate for 90.50.10.0408.05.02  
Branch: `cloud/wf-withdraw-why-2026-11-29`  
Start SHA: `f1e2481a05a95cb506c3f22dec2e35326dbb437a`  
Commits pushed:
- `4b09ae1ff4df46a2cccbd222027e68ce210b846e` (src + tests)
- `70855df78763ec2b5fc6eeddf079c1544768708e` (draft + return)
- `0b4cdb51267b8c71c778e92f76213a6d5d19dc82` (return header stamp)
- `762ddfd4c54b93d782cb66023affbeeac19c3bb7` (list stamp SHA in header)

Finished: 2026-11-29 about 1:55 PM EST  
Model: Cursor-C (grok-4.5)

Files on this branch:
- https://github.com/Amalgamour/Workshop/blob/cloud/wf-withdraw-why-2026-11-29/src/cmd.rs
- https://github.com/Amalgamour/Workshop/blob/cloud/wf-withdraw-why-2026-11-29/src/lib.rs
- https://github.com/Amalgamour/Workshop/blob/cloud/wf-withdraw-why-2026-11-29/tests/page_0408.rs
- https://github.com/Amalgamour/Workshop/blob/cloud/wf-withdraw-why-2026-11-29/reports/cloud/2026-11-29/P1-0408-05.02-DRAFT.txt
- https://github.com/Amalgamour/Workshop/blob/cloud/wf-withdraw-why-2026-11-29/reports/cloud/2026-11-29/P1-WF-WITHDRAW-WHY-RETURN.md

Note: `src/page.rs` was not changed. Old withdraw replay already worked.

## 2. MVP result

**met**

- `cargo test --lib` and `cargo test --test page_0408` pass on the branch.  
  Proof: `test result: ok. 52 passed` (lib); `test result: ok. 9 passed` (page_0408).
- New page_0408 tests fail at the start commit without src changes.  
  Proof: fail-as-designed worktree: `test result: FAILED. 4 passed; 5 failed` (see task 10).
- `cargo test --no-fail-fast` run; failures compared to the 20 known start failures.  
  Proof: task 11 table.
- Draft and return pushed.  
  Proof: the two report paths above.

## 3. Tasks

### 1. Set up
**(1) Why:** Pin the exact start so every later change can be compared to one known state. Serves axiom 6 Lineage (name the start) and axiom 5 Frame (same box for all work).  
**(2) Did:** done. Branch `cloud/wf-withdraw-why-2026-11-29` at `f1e2481a05a95cb506c3f22dec2e35326dbb437a`. `git ls-remote` showed no prior branch. `cargo build` ok. `cargo 1.100.0 (3acc79c0c 2026-11-05)`. `CARGO_TARGET_DIR=/tmp/target-wf-withdraw-why-2026-11-29`. Done when met.  
**(3) Issues:** none.

### 2. Read the predecessor
**(1) Why:** So we know what withdraw and draft do now, before we change them. Serves axiom 6 Lineage (read the prior pass) and axiom 7 Missing (see the gap catch 19 names).  
**(2) Did:** done. Before note at start commit:
- withdraw: `src/cmd.rs:460-469` — prime; pack + no claim; log `{"pass": n}`; no --why; prints `withdrew 05.NN`.
- draft loop: `src/cmd.rs:293` — refuses while any other pass tail is not `"closed"` (so withdrawn blocks).
- withdraw replay: `src/page.rs:533-536` — sets tail `withdrawn`; does not read why.
- catch 19: `docs/quality/CATCH-LOG.md` (prima/build) — withdraw-then-repack cannot work because draft treats withdrawn as blocking.
- Also read 05.01 PACK.md (`c697e035…`) and help `src/lib.rs:30`. Done when met.  
**(3) Issues:** none.

### 3. Baseline
**(1) Why:** Prove the start state before we change code, so later pass/fail is real. Serves axiom 9 Trial (measure first) and axiom 6 Lineage (same start for all).  
**(2) Did:** done. At start commit:  
  `cargo test --lib` → `test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s`  
  `cargo test --test page_0408` → `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.89s`  
  Done when met.  
**(3) Issues:** none.

### 4. Make withdraw require --why
**(1) Why:** Axiom 4 Why: a withdraw must leave a reason in the log, not a silent take-back. Also axiom 1 Authority: only a named why lets later readers trust the act.  
**(2) Did:** done. `src/cmd.rs` withdraw now: `why_ref(a.req("why")?, "why")?` then `json!({"pass": n, "why": why})`. Print still starts with `withdrew 05.NN`. Missing/blank/ref-less refused, no write. Commit `4b09ae1f`. Task 9 tests for it pass. Done when met.  
**(3) Issues:** none.

### 5. Update help
**(1) Why:** Help must match the real command so a person does not guess. Serves axiom 5 Frame (same words as the tool) and axiom 8 Connection (help links to use).  
**(2) Did:** done. `src/lib.rs:30` now `withdraw <page> <NN> --why T`. `wf help` shows it; `withdraw_at_pack_with_no_claim_keeps_the_pass` asserts it. Done when met.  
**(3) Issues:** none.

### 6. Old logs must still read
**(1) Why:** Old withdraw rows must still load; a new field must not break lineage. Serves axiom 6 Lineage and axiom 7 Missing (why may be absent in old rows).  
**(2) Did:** done. No `src/page.rs` change. Replay at `src/page.rs:533-536` already ignores why. Test `old_withdraw_log_without_why_still_replays` seeds `{"pass":1}` only; tail is withdrawn. Done when met.  
**(3) Issues:** none.

### 7. Draft treats withdrawn as final
**(1) Why:** Catch 19: draft must treat withdrawn like closed so withdraw-then-repack works. Serves axiom 9 Trial (the catch) and axiom 3 Leads (next pass can start).  
**(2) Did:** done. `src/cmd.rs:294` filter skips `tail != "withdrawn"` as well as closed. draft/pack/open/return/review still block. Task 9 draft tests pass. Done when met.  
**(3) Issues:** none.

### 8. Audit other closed checks
**(1) Why:** Map every closed-only check so we do not leave a hidden withdrawn bug, and stay inside the grant. Serves axiom 5 Frame (scope) and axiom 8 Connection (where withdrawn meets other code).  
**(2) Did:** done. Table:

| file:line | today's behaviour with withdrawn | changed? | why |
|---|---|---|---|
| src/cmd.rs:293→294 | blocked next draft | YES | task 7 |
| src/page.rs:258 | last_closed ignores it | no | only closed; not needed |
| src/page.rs:441 | re-draft wording for closed | no | not withdraw path |
| src/status.rs:17 | picks withdrawn as active next | no | outside grant |
| src/status.rs:39 | lists under active | no | outside grant |
| src/status.rs:81 | pack filter non-closed | no | outside grant |
| src/status.rs:125 | stall if any non-closed | no | outside grant |
| src/status.rs:26-33 | pass_next falls to signoff hint | no | outside grant |
| src/render.rs:221 | rule_locks scans non-closed packs | no | outside grant |
| src/render.rs:444 | log_state returns "withdrawn" | no | outside grant |
| src/render.rs:447 | any closed → closed state | no | outside grant |
| src/render.rs:559 | mid-pass rule lock on non-closed | no | outside grant |
| src/board.rs:176 | stale skips only closed | no | outside grant |
| src/board.rs:265 | short_card open path | no | outside grant |
| src/board.rs:371 | next for non-closed | no | outside grant |
| src/board.rs:523 | test helper only | no | test helper |

Done when met.  
**(3) Issues:** none. Status/board wording for withdrawn is odd but out of grant (see section 5).

### 9. Tests in page_0408.rs
**(1) Why:** Prove the new rules on the page that owns them, Windows-safe. Serves axiom 9 Trial and axiom 2 Fractal (page tests mirror the page rule).  
**(2) Did:** done. `cargo test --test page_0408` → `ok. 9 passed`. New/updated test names:
- `withdraw_at_pack_with_no_claim_keeps_the_pass` (added --why; help asserts `--why T`)
- `withdraw_is_refused_at_open_or_later` (added --why)
- `a_later_claim_is_refused` (added --why)
- `withdraw_without_why_is_refused_and_log_unchanged`
- `withdraw_why_without_ref_is_refused`
- `withdraw_writes_why_in_the_log_entry`
- `after_withdraw_draft_and_pack_next_pass_works`
- `packed_pass_still_blocks_draft`
- `old_withdraw_log_without_why_still_replays`  
No unix-only APIs. Done when met.  
**(3) Issues:** none.

### 10. Fail as designed
**(1) Why:** Show the new tests fail on the old code, so the gain is real, not luck. Serves axiom 9 Trial and axiom 6 Lineage (start vs now).  
**(2) Did:** done. Worktree at start SHA; only new `tests/page_0408.rs` copied; `cargo test --test page_0408` → `FAILED. 4 passed; 5 failed`. Worktree removed. Failures and reasons:
- `withdraw_at_pack_with_no_claim_keeps_the_pass` — help lacks `--why T`
- `withdraw_without_why_is_refused_and_log_unchanged` — old withdraw accepts no --why
- `withdraw_why_without_ref_is_refused` — old withdraw accepts why without (ref)
- `withdraw_writes_why_in_the_log_entry` — log entry has no `"why"`
- `after_withdraw_draft_and_pack_next_pass_works` — draft refuses withdrawn as not closed  
Passed on start src: `packed_pass_still_blocks_draft`, `old_withdraw_log_without_why_still_replays`, `a_later_claim_is_refused`, `withdraw_is_refused_at_open_or_later`. Done when met.  
**(3) Issues:** none.

### 11. Full suite
**(1) Why:** See every failure next to the known start list, and name any new ones. Serves axiom 9 Trial and axiom 7 Missing (new fails must be named).  
**(2) Did:** done. First `cargo test --no-fail-fast` hit a stale `wf` binary (page_0408 looked like start). Cleaned target, re-ran once. That clean run is the compare.

Every test result line (clean run):
- unittests src/lib.rs: `ok. 52 passed; 0 failed; … finished in 0.06s`
- unittests src/main.rs: `ok. 0 passed; 0 failed; …`
- tests/lab_0404.rs: `ok. 2 passed; 0 failed; … finished in 0.40s`
- tests/lab_0415.rs: `ok. 1 passed; 0 failed; …`
- tests/lab_0419.rs: `ok. 1 passed; 0 failed; …`
- tests/lab_0423.rs: `FAILED. 3 passed; 1 failed; … finished in 30.11s`
- tests/page_0407.rs: `FAILED. 0 passed; 1 failed; …`
- tests/page_0408.rs: `ok. 9 passed; 0 failed; … finished in 30.27s`
- tests/page_0419.rs: `ok. 3 passed; 0 failed; …`
- tests/page_0423.rs: `FAILED. 16 passed; 1 failed; … finished in 30.18s`
- tests/wf.rs: `FAILED. 123 passed; 15 failed; … finished in 300.84s`
- Doc-tests wf: `ok. 0 passed; 0 failed; …`

Failures marked:
| failure | mark |
|---|---|
| wf: board_marks_a_waiting_pass_and_drift_as_stale | known-at-start |
| wf: book_board_lists_pages_and_shows_an_unreadable_one | known-at-start |
| wf: board_marks_a_check_on_another_commit_and_an_old_signoff | known-at-start |
| wf: check_after_a_signoff_says_signed_off_and_next_close | known-at-start |
| wf: check_refuses_if_another_check_is_filed_first | known-at-start |
| wf: check_commands_run_without_holding_the_page_lock | known-at-start |
| wf: check_report_includes_drift_that_happens_during_the_check | known-at-start |
| wf: entry_for_a_missing_pass_is_unreadable_not_a_panic | known-at-start |
| wf: eight_claim_runs_leave_one_claim | known-at-start |
| wf: last_line_tamper_shows_in_the_stamp | known-at-start |
| wf: pack_prints_prompt_and_pins_axioms_and_design | known-at-start |
| wf: reprint_failure_after_append_says_logged_as | known-at-start |
| wf: stripped_hashes_with_a_rechained_log_stay_invalid_after_fix | known-at-start |
| wf: t379u_edited_link_target_is_invalid | known-at-start |
| wf: wrong_order_entries_make_the_page_unreadable | known-at-start |
| page_0407: a_band_door_lists_each_page_with_its_log_state_and_a_non_door_has_no_list | known-at-start |
| page_0423: withdraw_still_runs_without_a_lockout | **new** (expected; `missing --why` at tests/page_0423.rs:235) |
| lab_0423: old_override_survives_succession_and_failed_build_does_not | known-at-start (env leftover `/tmp/lab0423-failed-1b0d2c1`) |

Notes vs the 20 known: page_0423 `push_*` (2 known) **passed** this run. lab_0423 known said 2; only 1 failed here. Done when met.  
**(3) Issues:** First suite run was stale-binary; documented. Second clean run used for compare.

### 12. Draft text
**(1) Why:** Feed Prima a ready draft file so the real 0408.05.02 pack can use wf draft --file. Serves axiom 3 Leads (next step ready) and axiom 6 Lineage (candidate named).  
**(2) Did:** done. `reports/cloud/2026-11-29/P1-0408-05.02-DRAFT.txt` has repo, start, outcome, overview, axioms, w01, w02, may touch, checks, stop if. Start names candidate `4b09ae1f…` and says Prima confirms at draft. may touch inside 0408 grant. Done when met.  
**(3) Issues:** none.

### 13. Write the return
**(1) Why:** The return is the proof the Director and Prima can read; without it the trial has no face. Serves axiom 4 Why, axiom 1 Authority (report to the page), axiom 9 Trial.  
**(2) Did:** done (this file). Committed by path with trailer. Pushed to `cloud/wf-withdraw-why-2026-11-29`. Done when met.  
**(3) Issues:** none.

## 4. Not done

None. All tasks done.

## 5. Issues found

1. `tests/page_0423.rs:235` — `withdraw_still_runs_without_a_lockout` calls withdraw with no `--why`. Outside grant. Fails as expected after this change (`missing --why`). Needs a later pass or Prima edit.
2. `src/status.rs:26-33` — `pass_next` for withdrawn falls through to a signoff hint. Misleading. Outside grant.
3. `src/status.rs:17,39` and board stale rules — withdrawn still counts as "not closed" / active. Outside grant. Draft is fixed; status/board are not.
4. Catch 19 still open on prima/build until the real 0408.05.02 packs and closes.
5. Full-suite first run can reuse a stale integration `wf` binary if target dir is polluted; clean target before a compare run.

## 6. Noticed beyond the tasks

- Candidate commit `4b09ae1f` is ready for Prima to confirm at real draft after 0423.05.04 closes.
- `src/page.rs` needed no edit; replay already ignored why. That is good for old logs.
- lab_0423 leftover `/tmp/lab0423-failed-*` dirs can make a known fail look flaky.

## 7. Authority needed next

1. **Prima:** confirm candidate SHA `4b09ae1ff4df46a2cccbd222027e68ce210b846e` (or a later tip) at real `wf draft --file` for 0408.05.02. Why: draft start field says Prima confirms.
2. **Prima:** pack real 0408.05.02 with a823 wf after 0423.05.04 closes, using the draft text. Why: this pack is a free-branch candidate only.
3. **Prima or Matthew:** decide who edits `tests/page_0423.rs:235` to add `--why` (outside 0408 grant). Why: suite will keep one new fail until then.
4. **Prima:** optional later pass for status/board withdrawn wording (`src/status.rs`, `src/board.rs`). Why: out of this grant; draft gap is closed.

## 8. Look-back on the whys

- Task 1 why (pin start): matched. Needed.
- Task 2 why (read before change): matched. Catch 19 and line cites were the map.
- Task 3 why (measure first): matched.
- Task 4 why (axiom 4 Why in the log): matched. That was the core change.
- Task 5 why (help matches tool): matched.
- Task 6 why (old logs / lineage): matched; and page.rs needed no edit — why was slightly wide (expected a possible page.rs change).
- Task 7 why (catch 19 / leads): matched. The pack's main fix.
- Task 8 why (map closed checks / stay in grant): matched. Found status/board leftovers; correctly left alone.
- Task 9 why (prove on page tests): matched.
- Task 10 why (fail as designed): matched.
- Task 11 why (name every fail): matched. Also surfaced the stale-binary hazard.
- Task 12 why (feed Prima draft): matched.
- Task 13 why (return as proof face): matched.
- Doubt: none on why tasks were in the pack. Task 6's "change page.rs if needed" was right to allow a no-op.

## 9. Checker line

Checker: compare each task's Why against the pack's own reason in section 6 of docs/plan/WORK-PAGE-2026-11-29.md. Mark match, partial or miss, with one line on what differs.

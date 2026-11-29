# Why-first impl return

## 1. Header

Pack id: wf-why-first-impl-2026-11-29
Branch: grok3/wf-why-first-impl-2026-11-29
Start SHA: b382c7c5debf274502d1d1f9371815f37915eb96
Commits pushed:
- 04043bf6db5d523b03ba8630e415d286df86e110 (src, templates/v5, tests)
- the return commit is recorded by the one header stamp after this file
Finished: 2026-11-29 2:36 PM EST

SETUP:
Local folder: C:\Users\misg\workshop\grok3
Clone remote: https://github.com/Amalgamour/Workshop.git
The remote matched that URL.
Branch grok3/wf-why-first-impl-2026-11-29 was free, then created from the start SHA, then pushed.
No force push.
cargo 1.99.1 (5f94df478 2026-08-27)
cargo build at the start SHA: Finished `dev` profile in 5.48s, exit 0.
CARGO_TARGET_DIR: C:\Users\misg\AppData\Local\Temp\target-grok3-2026-11-29

Files on this branch:
- https://github.com/Amalgamour/Workshop/blob/grok3/wf-why-first-impl-2026-11-29/src/why_first.rs
- https://github.com/Amalgamour/Workshop/blob/grok3/wf-why-first-impl-2026-11-29/src/cmd.rs
- https://github.com/Amalgamour/Workshop/blob/grok3/wf-why-first-impl-2026-11-29/src/render.rs
- https://github.com/Amalgamour/Workshop/blob/grok3/wf-why-first-impl-2026-11-29/templates/v5/return.txt
- https://github.com/Amalgamour/Workshop/blob/grok3/wf-why-first-impl-2026-11-29/templates/v5/prompt.txt
- https://github.com/Amalgamour/Workshop/blob/grok3/wf-why-first-impl-2026-11-29/templates/v5/agents.txt
- https://github.com/Amalgamour/Workshop/blob/grok3/wf-why-first-impl-2026-11-29/tests/page_why_first.rs
- https://github.com/Amalgamour/Workshop/blob/grok3/wf-why-first-impl-2026-11-29/docs/returns/wf-why-first-impl-RETURN.md
- https://github.com/Amalgamour/Workshop/blob/grok3/wf-why-first-impl-2026-11-29/docs/returns/wf-why-first-impl-DRAFT.txt
- https://github.com/Amalgamour/Workshop/blob/grok3/wf-why-first-impl-2026-11-29/docs/returns/wf-why-first-impl-PAGE-HOOK.md

## 2. MVP result

Partly met.

- Version 5 prints why, status, did, and issues, plus pack review before proof.
  Proof: cargo test --lib, render::tests::v5_return_template_prints_the_four_part_stub_and_v4_keeps_the_old_line, ok.
- A why-block with no why is refused and the log records return-refused.
  Proof: cargo test --test page_why_first, v5_return_missing_why_is_refused_and_logged, ok.
- A version 5 pack still accepts the old one-line job with no why.
  That is the gap. See Issues found.
  Proof: src/cmd.rs parse_return, the why_first flag, and cmd::tests::v5_why_block_is_parsed_and_a_legacy_line_still_parses.
- Q1 to Q8 are in the code.
  Tests cover the new parse, a decline, pack review, and the old v4 shape.
  v1 to v4 selection tests still pass.
- cargo test --lib: test result: ok. 62 passed; 0 failed; finished in 0.12s.
- cargo test --test page_why_first: test result: ok. 7 passed; 0 failed; finished in 2.79s.
- cargo test --test page_0408: test result: ok. 9 passed; 0 failed; finished in 6.38s.
- The return file is committed on this branch by the commit after the code commit.

## 3. Tasks

### 1. SETUP

(1) Why:
The setup exists so this candidate starts on P1's withdraw commit, on one new branch, before any code change.
It serves axiom 6 Lineage: the start SHA is the past, and the work is a new step on it.
It serves axiom 1 Authority: the grant is this branch only, so the push target is fixed first.
It serves axiom 5 Frame: the folder, the remote, and the start are known before the code work begins.
Axioms: 6 Lineage, 1 Authority, 5 Frame.

(2) Did: done.
Folder C:\Users\misg\workshop\grok3.
Remote https://github.com/Amalgamour/Workshop.git.
Start b382c7c5debf274502d1d1f9371815f37915eb96.
Branch grok3/wf-why-first-impl-2026-11-29 pushed.
cargo 1.99.1 (5f94df478 2026-08-27).
cargo build succeeded.
Done when: met.

(3) Issues: none.

### 2. Read

(1) Why:
The read exists so the new code follows the trial spec and the lines that already parse a return, instead of a guess.
It serves axiom 8 Connection: the spec and the start-commit lines are the source, and the code must point at them.
It serves axiom 4 Why: the Q1-Q8 defaults are the recorded reasons for the statuses and the pack review.
It serves axiom 2 Fractal: version 5 adds the new block, and versions 1 to 4 stay the old shape.
Axioms: 8 Connection, 4 Why, 2 Fractal.

(2) Did: done.
Read WF-WHY-FIRST.md sections 1 to 6 and 9, and the cite index, from origin/cloud/wf-why-first.
Cites below are at the start commit b382c7c5.
- src/cmd.rs:16 RETURN_KEYS: done, changed, noticed, proof, not done, unprompted, overflow.
- src/cmd.rs:17 REQUIRED: outcome, repo, start, may touch, checks, stop if.
- src/cmd.rs:50-52 job_word is the first word.
- src/cmd.rs:54-58 jobs_not_done keeps only need and blocked.
- src/cmd.rs:148-160 fields joins a line that starts with a space.
- src/cmd.rs:293-294 draft skips a pass whose tail is closed or withdrawn.
- src/cmd.rs:461 pub fn withdraw. Not changed.
- src/cmd.rs:651-669 parse_return. Version 4 requires design review at 658-660. Each job must start with done, need, or blocked at 665-666.
- src/cmd.rs:672 pub fn ret. return-refused is recorded at 703-705. Elevate when the value does not start with done, at 711-715.
- src/cmd.rs:896-913 refuse_passed.
- src/cmd.rs:1024 pub fn signoff. Card default at 1048. Card words at line 14 include carried.
- src/render.rs:32 TEMPLATE_VER is "4".
- src/render.rs:41-55 packed_templates. Missing or "1" is v1. "2" is the shared templates. "3" is v3 agents and prompt plus the v2 return. "4" is v3 agents and prompt plus templates/v4/return.txt.
- src/render.rs:297-304 return_template prints "{k}: <done | need | blocked> - {j}".
- src/render.rs:440-444 log_state. Line 444 treats a non-closed tail, including withdrawn, as the page state. Not changed.
- src/page.rs:199-200 KINDS has 20 kinds. override-decline is not one of them. PASS_KINDS is at 203.
- src/lib.rs:5-13 has no mod why_first.
- templates/return.txt lines 1-10. No design review. This is the version 2 return.
- templates/prompt.txt line 14. Stop if, then need or blocked. This file is also the version 2 prompt.
- templates/agents.txt lines 24-31. Rules. This file is also the version 2 agents text.
- templates/v4/return.txt line 8. design review sits between proof and not done.

Q1 to Q8:
- Q1 Keep all five: done, partly-done, declined, need, blocked. declined = bad or incomplete task. need = authority. blocked = missing prerequisite. partly-done = started, not finished. done = finished.
- Q2 A draft job string may carry a reason: clause until card types are seated.
- Q3 The override log event name is override-decline.
- Q4 pack review sits after all job blocks, before proof.
- Q5 wf check does not fail closed on a fake why. A missing why fails at return. A fake why is checker judgment.
- Q6 Rollup after 5 closed why-first packs. No code beyond a note.
- Q7 The live kit is the returns line. This candidate starts from the P1 tip, not from prima/build.
- Q8 A declined job may be accepted on a passed signoff only with --cards and --note why (ref). Default card word: carried.

Done when: met.

(3) Issues: none.

### 3. Baseline

(1) Why:
The baseline exists so later tests can be compared with the kit as P1 left it, before this candidate changes a line.
It serves axiom 6 Lineage: the 52 lib tests and the 9 page_0408 tests are the past that this step must still pass.
It serves axiom 9 Trial: a later green run is proof only if the start was green too.
It serves axiom 7 Missing: if the start is not the expected count, that gap is reported before new code hides it.
Axioms: 6 Lineage, 9 Trial, 7 Missing.

(2) Did: done.
At b382c7c5:
cargo test --lib: test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.28s.
cargo test --test page_0408: test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.28s.
Done when: met.

(3) Issues: none.

### 4. Helpers

(1) Why:
The helpers exist so the why, the status, the did, and the issues can be checked as their own small rules, before a whole page is involved.
It serves axiom 2 Fractal: the same four-part shape is one job, and the pack review is that shape for the whole pack.
It serves axiom 4 Why: a missing or empty why is refused here, so a later return cannot skip it.
It serves axiom 3 Leads: compute checks the shape, and a person still judges whether a why is fake.
Axioms: 2 Fractal, 4 Why, 3 Leads.

(2) Did: done.
src/why_first.rs is loaded from src/cmd.rs with a path attribute, because src/lib.rs is outside this grant.
Helper tests, all ok under cargo test --lib:
- why_block_requires_why_status_did_and_issues
- missing_or_placeholder_why_is_refused
- status_must_be_one_of_the_five
- pack_review_must_be_filled
- legacy_job_line_is_not_a_why_block
- draft_reason_is_optional
Done when: met. cargo test --lib later shows 62 passed.

(3) Issues: none.

### 5. Template 5

(1) Why:
The new template version exists so a why-first pack prints the new block, and a pack from version 1, 2, 3, or 4 still prints the old one.
It serves axiom 2 Fractal: version 5 is the new difference, and the older versions stay as they were.
It serves axiom 6 Lineage: the version number is a new step, not a rewrite of version 4.
It serves axiom 5 Frame: pack review has one place, after the jobs and before proof.
Axioms: 2 Fractal, 6 Lineage, 5 Frame.

(2) Did: done.
src/render.rs TEMPLATE_VER is "5".
packed_templates accepts "5" and still refuses an unknown version.
templates/v5/return.txt has pack review before proof, and keeps the v4 design review line.
Commit 04043bf6db5d523b03ba8630e415d286df86e110.
Proof: render::tests::v5_selects_the_why_first_return_and_template_ver_is_5, ok.
v4 still selects the v3 agents, the v3 prompt, and templates/v4/return.txt.
Done when: met.

(3) Issues: none in this task. The harness gap is under Issues found.

### 6. Return stub

(1) Why:
The stub exists so the builder sees why, status, did, and issues on a version 5 pack, and still sees the old job line on an older pack.
It serves axiom 4 Why: the first line the builder fills under a job is the why.
It serves axiom 2 Fractal: the printed block matches the helper's four parts.
It serves axiom 8 Connection: the stub points at the pack axioms in the why line.
Axioms: 4 Why, 2 Fractal, 8 Connection.

(2) Did: done.
return_template prints the four-part stub only when the pack templates field is "5".
Older versions keep "{k}: <done | need | blocked> - {j}".
Proof: render::tests::v5_return_template_prints_the_four_part_stub_and_v4_keeps_the_old_line, ok.
That test also checks a version 2 pack still gets the old line.
Done when: met.

(3) Issues: none.

### 7. Parse

(1) Why:
The parse exists so a version 5 return is accepted only when each job has a real why, and a version 4 return is still accepted in the old shape.
It serves axiom 1 Authority: compute refuses a missing why and records return-refused, which the builder cannot skip.
It serves axiom 6 Lineage: the refusal is a new log line, and the old parse for versions 1 to 4 is not rewritten.
It serves axiom 7 Missing: an empty why, an empty did, or an empty issues line stays visible as a refusal.
Axioms: 1 Authority, 6 Lineage, 7 Missing.

(2) Did: done for the Done when. The why was too strict. See the look-back.
parse_return uses the helpers when the pack version is 5 and any job is a why-block.
A missing why returns an error. ret records return-refused, same path as before.
Versions 1 to 4 still use the first-word rule.
Proof, cargo test --test page_why_first:
- v5_return_with_why_status_did_issues_and_pack_review_is_accepted ok
- v5_return_missing_why_is_refused_and_logged ok
- v4_return_in_the_old_shape_is_accepted ok
Done when: met.

(3) Issues: a version 5 pack still accepts an old one-line job that has no why. See Issues found.

### 8. Signoff

(1) Why:
The signoff rule exists so a declined or partly-done job is not silently passed, and so Prime can still carry it with a card and a note.
It serves axiom 1 Authority: a passed signoff of a declined job needs Prime's --cards and --note.
It serves axiom 5 Frame: declined means the task was bad or incomplete, so it stays not-done until someone names it.
It serves axiom 3 Leads: compute elevates the status, and the person chooses the card word, which defaults to carried.
Axioms: 1 Authority, 5 Frame, 3 Leads.

(2) Did: done.
jobs_not_done now includes declined and partly-done, as well as need and blocked.
ret elevates a job whose first word is not done.
A declined or partly-done job defaults to the card word carried, including on a passed outcome.
A passed signoff still refuses a not-done job that is not named in --cards, and it still requires a note.
Proof:
- declined_job_is_not_done_and_blocks_passed_signoff ok
- passed_signoff_of_a_declined_job_allows_cards_and_note ok
The log from the second test contains "w01":"carried" and the note "carry the bad ask (t638u)".
Done when: met.

(3) Issues: none.

### 9. Prompt and agents

(1) Why:
The prompt and agents text exist so a new pack tells the builder to write the why first, that decline is allowed, and that a fake why is not a done.
It serves axiom 4 Why: the instruction is in the pack the builder reads, not only in the parser.
It serves axiom 5 Frame: decline is an outlet with a report, and pack review comes after every job.
It serves axiom 2 Fractal: the new words go in the version 5 files, and the version 2 files stay as they are.
Axioms: 4 Why, 5 Frame, 2 Fractal.

(2) Did: done.
templates/v5/prompt.txt and templates/v5/agents.txt tell the builder to write the why first, that decline is allowed, that pack review is required, and not to write a fake why.
templates/prompt.txt and templates/agents.txt are unchanged. They still serve version 2.
templates/v1 and templates/v3 are unchanged.
Proof: render::tests::v2_selects_the_current_text ok, and v5_selects_the_why_first_return_and_template_ver_is_5 checks that version 4 still uses the v3 agents and prompt.
Done when: met.

(3) Issues: none.

### 10. Tests

(1) Why:
The tests exist so the new rules and the old version 4 path are both tried by the tool, not only described.
It serves axiom 9 Trial: page_why_first and page_0408 have to pass together.
It serves axiom 6 Lineage: the withdraw tests stay green because this work does not rewrite them.
It serves axiom 7 Missing: a missing pack review and a missing why are each their own failing case.
Axioms: 9 Trial, 6 Lineage, 7 Missing.

(2) Did: done.
tests/page_why_first.rs names:
- v5_return_with_why_status_did_issues_and_pack_review_is_accepted
- v5_return_missing_why_is_refused_and_logged
- v4_return_in_the_old_shape_is_accepted
- declined_job_is_not_done_and_blocks_passed_signoff
- passed_signoff_of_a_declined_job_allows_cards_and_note
- pack_review_missing_refuses_the_return
- after_a_declined_job_the_next_job_can_still_be_done
cargo test --test page_why_first: 7 passed; 0 failed.
cargo test --test page_0408: 9 passed; 0 failed.
cargo test --lib: 62 passed; 0 failed.
No std::os::unix. No check that is only true, grep, or test.
The check command in these tests is cargo --version.
Done when: met.

(3) Issues: none.

### 11. Fail as designed

(1) Why:
The fail-as-designed run exists so the new tests are shown to fail on the start commit, where the why-first code is not present yet.
It serves axiom 9 Trial: a test that already passed at the start would not be proof of this change.
It serves axiom 6 Lineage: the worktree is the start commit, and it is removed after the run.
It serves axiom 8 Connection: each failure is tied to a rule that the start commit does not have.
Axioms: 9 Trial, 6 Lineage, 8 Connection.

(2) Did: done.
Worktree of b382c7c5 at C:\Users\misg\AppData\Local\Temp\grok3-why-start, then removed.
Only tests/page_why_first.rs was added there. No src or template changes.
cargo test --test page_why_first: test result: FAILED. 1 passed; 6 failed.
- v5_return_with_why_status_did_issues_and_pack_review_is_accepted failed. The printed return is still "w01: <done | need | blocked> - set a to 2". There is no why line.
- v5_return_missing_why_is_refused_and_logged failed. The return is refused, but the message is "job w01 must start with done, need or blocked", not "has no 'why:'".
- v4_return_in_the_old_shape_is_accepted passed. Version 4 already accepts that shape. This guard does not fail at the start.
- declined_job_is_not_done_and_blocks_passed_signoff failed at the return assert. The start commit will not accept a declined block. The same first-word refusal is what the other block tests print.
- passed_signoff_of_a_declined_job_allows_cards_and_note failed at the same return assert, for the same reason.
- pack_review_missing_refuses_the_return failed. The message is "job w01 must start with done, need or blocked", not "pack review".
- after_a_declined_job_the_next_job_can_still_be_done failed. The message is "job w01 must start with done, need or blocked".
Done when: met for the six that fail. The v4 guard already passed. That is in the look-back.

(3) Issues: none.

### 12. Draft

(1) Why:
The draft exists so a later real pass can be packed from this candidate without inventing the fields at draft time.
It serves axiom 1 Authority: may touch stays inside the grant, plus src/page.rs only for the kind the hook names.
It serves axiom 5 Frame: outcome, repo, start, may touch, checks, and stop if are filled before that pass starts.
It serves axiom 9 Trial: the rollup note says Matthew sees the count after 5 closed why-first packs, and this file does not promote the trial.
Axioms: 1 Authority, 5 Frame, 9 Trial.

(2) Did: done.
docs/returns/wf-why-first-impl-DRAFT.txt
Every REQUIRED field is filled: outcome, repo, start, may touch, checks, stop if.
None are blank.
may touch is src/page.rs only.
start names 04043bf6db5d523b03ba8630e415d286df86e110 and says Prima confirms the tip at draft.
The rollup note is in the file. Q6. No counter in the code.
Done when: met.

(3) Issues: none.

### 13. Page hook

(1) Why:
The hook exists so override-decline can be added later as its own log kind, without this pass editing src/page.rs or inventing a fake kind.
It serves axiom 6 Lineage: the new kind is a new step, written down, not a rewrite of an old event.
It serves axiom 1 Authority: this grant does not include src/page.rs, so the lines are a request, not an edit.
It serves axiom 8 Connection: the hook names the exact KINDS and PASS_KINDS lines a later pass would change.
Axioms: 6 Lineage, 1 Authority, 8 Connection.

(2) Did: done.
docs/returns/wf-why-first-impl-PAGE-HOOK.md has the exact KINDS and PASS_KINDS lines.
src/page.rs was not edited.
cmd::tests::override_decline_is_refused_until_the_kind_is_seated shows the append is refused and the log is not written.
The kind was not stuffed into an existing event.
Done when: met.

(3) Issues: the CLI cannot call the command until src/lib.rs dispatches it. See Authority needed next.

### 14. Return

(1) Why:
The return exists so the work, the whys, and the gaps are on the branch for a checker, even if a task was only partly done.
It serves axiom 4 Why: each task's why is copied as it was written, and the look-back says where a why was wrong.
It serves axiom 7 Missing: issues and the authority needed next stay visible.
It serves axiom 9 Trial: the checker line asks for a comparison, and this builder does not grade its own why.
Axioms: 4 Why, 7 Missing, 9 Trial.

(2) Did: done when this file is on the branch.
The header stamp after this commit records that commit's SHA.
Done when: met once the push of this branch includes this file.

(3) Issues: none.

## 4. Not done

No task was declined.
No task was left partly done against its own Done when.
The legacy job hole is a gap in the trial, not a task left unfinished. It is under Issues found.
What Prima or Matthew must do to close that gap is under Authority needed next.

## 5. Issues found

- A version 5 pack still accepts the old one-line job (first word done, need, or blocked) with no why and no pack review.
  src/cmd.rs parse_return, the why_first flag, on 04043bf6.
  tests/common/mod.rs around the return body in work() writes that old shape.
  That file is outside this grant.
  A strict refusal would fail page_0408 and lab_0404.
  lab_0404 still passes: 2 passed. It was run. It is not in the required list. It passes because design review is still required and the old job line is still accepted.
- src/render.rs hashed_label still lists only versions 2, 3, and 4.
  A version 5 pack with a stripped hash is not caught there.
  src/board.rs tells a missing hash as a v2/v3 pack.
  board.rs is outside this grant. The line moved only if that file was edited. It was not.
- src/render.rs log_state still treats a non-closed tail, including withdrawn, as the page state.
  At the start it was line 444. After the inserts above it, the same filter is line 464.
  The code was not changed. Known leftover. Not this pack.
- override-decline cannot be written. KINDS is still the 20 kinds at src/page.rs:199-200.
  The command returns the page's refusal. Nothing is written.
- src/lib.rs has no match arm for the command. The function is dead to the CLI.
  lib.rs is outside this grant.
- The draft withdrawn-skip moved from src/cmd.rs:293-294 to :301-302 because the module line was inserted above it.
  The line is the same: tail closed or withdrawn is skipped.
  withdraw() moved from :461 to :469. The body was not changed.

## 6. Noticed beyond the tasks

- cargo test --test lab_0404: test result: ok. 2 passed.
  Not required. Run because the live template version changed.
- Q2 is a reader, draft_reason, plus a comment on jobs().
  A draft job may carry reason:.
  Pack does not refuse a job that has no reason.
  Requiring it would fail the existing drafts. The pack said "may carry".
- New packs still print BUILDER-PROMPT.md. Version 5 was added next to versions 3 and 4 for that view.
- This candidate was not promoted. No wf command was run on a real page.

## 7. Authority needed next

- What: edit tests/common/mod.rs so work() writes the version 5 job block and a pack review line. Then delete the legacy one-line acceptance in src/cmd.rs parse_return.
  Who: Prima, to grant that file. A later builder does the edit.
  Why: until then, a version 5 pack can return with no why.
- What: add override-decline to KINDS and PASS_KINDS using the hook file. Also add a match arm in src/lib.rs so the CLI can call cmd::override_decline.
  Who: Prima, to grant src/lib.rs. src/page.rs is already named in the draft's may touch.
  Why: the kind is refused today, and the command is not on the CLI.
- What: add "5" to hashed_label in src/render.rs, and change the board sentence in src/board.rs so it does not call a version 5 pack a v2/v3 pack.
  Who: Prima, to grant src/board.rs.
  Why: a stripped version 5 hash is not caught, and this pack cannot edit the board.
- What: confirm 04043bf6db5d523b03ba8630e415d286df86e110, and the tip after the header stamp, at draft. Do not seat this on returns from this branch.
  Who: Prima.
  Why: Q7. This is a candidate. The live kit is the returns line.

## 8. Look-back on the whys

- Task 7's why said a version 5 return is accepted only when each job has a real why.
  That was too strong.
  The frozen harness writes the old one-line job.
  Accepting that line was the way to keep page_0408 green without editing a file outside the grant.
  The why did not name the harness.
- Task 11's why said the new tests fail at the start.
  Six failed. The v4 test passed, because version 4 already accepts the old shape.
  The why was too broad for that one guard.
- Task 5's why held. Version 5 is the new print. Versions 1 to 4 still select the old texts.
  The why did not mention that bumping the live constant would change every new pack the harness builds.
  That showed up as the legacy hole, not as a wrong version number.
- The other whys held. I do not grade them against section 6. That is the checker's job.

## 9. Checker line

Checker: compare each task's Why against the pack's own reason in section 6 of docs/plan/WORK-PAGE-2026-11-29b.md. Mark match, partial or miss, with one line on what differs.

# Pack return: withdrawn status and lab why

## 1. Header

Pack id: grok5 / withdrawn-status-and-lab-why-2026-11-29
Branch: grok5/withdrawn-status-and-lab-why-2026-11-29
Start SHA: b382c7c5debf274502d1d1f9371815f37915eb96
Commits pushed:
- b769cd92d621f6b61c9c984320f2fea6804425f7 status and tests
- 131ad412720ca02aeea10d630b450bd0cb6d380c draft and this return
Tip: the stamp commit whose parent is 131ad412720ca02aeea10d630b450bd0cb6d380c. That stamp is the branch tip. Its own hash is not written again. No third stamp.

Finished: 2026-11-29 2:23 PM EST

SETUP:
- Local folder: C:\Users\misg\workshop\grok5
- Clone: https://github.com/Amalgamour/Workshop into that folder
- git remote -v: origin https://github.com/Amalgamour/Workshop (fetch and push)
- git cat-file -t on the start SHA printed commit
- git log -1 --format=%H printed b382c7c5debf274502d1d1f9371815f37915eb96
- git ls-remote origin refs/heads/grok5/withdrawn-status-and-lab-why-2026-11-29 was empty before the branch was created
- Push: new branch, tracking set, no force
- cargo --version: cargo 1.99.1 (5f94df478 2026-08-27)
- cargo build: Finished `dev` profile in 5.54s
- CARGO_TARGET_DIR: C:\Users\misg\AppData\Local\Temp\target-grok5-2026-11-29

Files on this branch:
- https://github.com/Amalgamour/Workshop/blob/grok5/withdrawn-status-and-lab-why-2026-11-29/src/status.rs
- https://github.com/Amalgamour/Workshop/blob/grok5/withdrawn-status-and-lab-why-2026-11-29/tests/page_0423.rs
- https://github.com/Amalgamour/Workshop/blob/grok5/withdrawn-status-and-lab-why-2026-11-29/tests/lab_0408.rs
- https://github.com/Amalgamour/Workshop/blob/grok5/withdrawn-status-and-lab-why-2026-11-29/tests/page_status_withdrawn.rs
- https://github.com/Amalgamour/Workshop/blob/grok5/withdrawn-status-and-lab-why-2026-11-29/docs/returns/withdrawn-status-and-lab-why-DRAFT.txt
- https://github.com/Amalgamour/Workshop/blob/grok5/withdrawn-status-and-lab-why-2026-11-29/docs/returns/withdrawn-status-and-lab-why-RETURN.md

## 2. MVP result

met

- wf status no longer picks a withdrawn pass as the open, active, or next pass, with tests.
  Proof: cargo test --test page_status_withdrawn
  test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.39s
  Active line is none. Next line asks for a 06 note, then draft. src/status.rs live() at lines 13-16.
- tests/page_0423.rs:235 and tests/lab_0408.rs:46 call withdraw with a valid --why, and those tests pass on this branch.
  Proof: page_0423.rs:235 uses --why "unclaimed pack (t629u)".
  lab_0408.rs:46 uses --why "lab trial of 0408.05.02 (t461u)".
  cargo test --test page_0423: test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.72s
  cargo test --test lab_0408: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.81s
- cargo test --lib, page_0408, page_0423, lab_0408, and page_status_withdrawn all pass.
  Proof: the five result lines in task 9.
- This return names the leftover at src/render.rs:444. render.rs was not edited.
  Proof: task 10 table. git hash-object src/render.rs matches HEAD:src/render.rs (eed7db2f84b9ae2e57c2008b38d8e769c8c54e58).

## 3. Tasks

### 1. SETUP

(1) Why: Why do you think this task exists?
Setup exists so this pack starts from P1's withdraw commit on a branch nobody else has pushed, with the folder, remote, and start SHA written down.
It serves axiom 1 Authority (only the granted branch and start commit), axiom 6 Lineage (the work grows from the named P1 tip), and axiom 5 Frame (one pack, one branch, one start).

(2) Did: done.
Folder C:\Users\misg\workshop\grok5. Remote is the Workshop URL. Branch grok5/withdrawn-status-and-lab-why-2026-11-29 at b382c7c5debf274502d1d1f9371815f37915eb96. The branch was pushed. cargo 1.99.1 (5f94df478 2026-08-27). cargo build finished in 5.54s. Done when met.

(3) Issues: none.

### 2. Read

(1) Why: Why do you think this task exists?
This read exists so the edits aim at the spots that still treat a withdrawn pass as open, and at the two tests that call withdraw with no why, before any line changes.
It serves axiom 4 Why (name the reason before the edit), axiom 7 Missing (record the open gap, including render.rs which this pack must not touch), and axiom 6 Lineage (read P1's return and the P1 tip rather than invent the gap).

(2) Did: done.
Before note at start commit b382c7c5debf274502d1d1f9371815f37915eb96:
- P1 return section 5 issue 2: src/status.rs:26-33 pass_next falls through to a signoff hint.
- P1 return section 5 issue 3: src/status.rs:17 and :39 still count withdrawn as active. Draft was already fixed at src/cmd.rs:294.
- P1 audit (that return, task 8) left these unchanged: status.rs:17, :39, :81, :125, :26-33; render.rs:221, :444, :447, :559. Board rows were outside the grant.
- src/status.rs:17 next_step picked the max pass with tail != "closed".
- src/status.rs:26-33 had no withdrawn arm.
- src/status.rs:39 listed that pass under active, as "05.01 withdrawn" with one space.
- src/status.rs:81 drift ran for a packed pass whose tail != "closed".
- src/status.rs:125 stall fired when any tail != "closed".
- src/render.rs:221 rule_locks, :444 log_state, and :559 hash_faults. Read only.
- tests/page_0423.rs:235 was e.ok(&["withdraw", PG, "1", "--as", "pri"]);
- Lab file on origin/codex/0701-lab-0408/grok-1 (b7ae881f29d567c1a3b250b4a84998c316dbcdc6), tests/lab_0408.rs:46, was e.wf(&["withdraw", PG, "1", "--as", "pri"]);
- P5 docs/plan/repack-2026-11-29/0701-05.05-DRAFT.txt says the later lab must pass --why and also draft after withdraw. This pack's task 7 is only the --why.
Done when met.

(3) Issues: none.

### 3. Baseline

(1) Why: Why do you think this task exists?
The baseline exists so the start commit's test results are measured before any edit, and so the missing --why failure is seen rather than assumed.
It serves axiom 9 Trial (measure the start before the change) and axiom 6 Lineage (the same start SHA is the before picture).

(2) Did: done.
At the start commit:
- cargo test --lib: test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
- cargo test --test page_0408: test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.37s
- cargo test --test page_0423 withdraw_still_runs_without_a_lockout: test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 16 filtered out; finished in 0.72s
  The panic was: wf: missing --why
Done when met.

(3) Issues: none.

### 4. Status treats withdrawn as final

(1) Why: Why do you think this task exists?
Status still treats a withdrawn pass as the live pass, so the next hint asks for signoff and the active line still names it. Draft already treats withdrawn as final. Status should match that, or the page looks open after the pack is taken back.
It serves axiom 5 Frame (status shows the real next act), axiom 3 Leads (the next lead is a new draft, not a signoff), and axiom 7 Missing (the gap P1 left because status was outside its grant).

(2) Did: done.
Commit b769cd92d621f6b61c9c984320f2fea6804425f7.
src/status.rs live() treats closed and withdrawn as final.
Used at next_step (line 22), the active list (line 45), drift (line 93), and the stall filter (line 137).
pass_next has a withdrawn arm at line 36: "the next act is a new 06 note, then wf draft {addr}".
A final line lists withdrawn passes with one space ("05.01 withdrawn") so tests/page_0408.rs:28 still sees the pass. That line is not the active line. This pack cannot edit page_0408.rs. The board row uses two spaces, so it does not satisfy that assertion.
Task 5 tests pass. Task 6's page_0423 tests pass. Done when met.

(3) Issues: none.

### 5. Status tests

(1) Why: Why do you think this task exists?
The new tests exist so a withdrawn pass is proved not active, and so the next line asks for a new draft rather than a signoff. A code change with no failing-then-passing test would not be a trial.
It serves axiom 9 Trial (a hostile check of the status words) and axiom 2 Fractal (the page test has the same shape as the status rule).

(2) Did: done.
tests/page_status_withdrawn.rs in commit b769cd92d621f6b61c9c984320f2fea6804425f7.
cargo test --test page_status_withdrawn: test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.39s
Names:
- withdrawn_pass_is_not_listed_as_active
- next_after_withdraw_asks_for_a_new_draft_not_signoff
- a_new_draft_is_active_while_the_withdrawn_pass_stays_final
- a_withdrawn_only_page_does_not_stall
- drift_ignores_a_withdrawn_pass
status is a private module, so the pass_next sentence is checked with wf board --card. Windows-safe. Done when met.

(3) Issues: none.

### 6. page_0423 --why

(1) Why: Why do you think this task exists?
The withdraw call at tests/page_0423.rs:235 still omits --why, so the lockout test fails for the wrong reason. The test is about withdraw without a lockout, not about why being optional. A valid why lets that proof run again.
It serves axiom 4 Why (the call matches the law) and axiom 9 Trial (the lockout check stays, and is not skipped).

(2) Did: done.
tests/page_0423.rs:235 now calls withdraw with --why "unclaimed pack (t629u)".
The lockout assertions stay. No other withdraw call in that file.
The help check at line 99 is a substring. It still matches. It was left as it was.
cargo test --test page_0423: test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.72s
Includes withdraw_still_runs_without_a_lockout. Commit b769cd92d621f6b61c9c984320f2fea6804425f7. Done when met.

(3) Issues: none.

### 7. Lab file

(1) Why: Why do you think this task exists?
The lab file is the outside trial of withdraw, and its withdraw call has no why, so it cannot pass on this tree. Copy it, add a why, and keep the later-claim refusal. Do not edit the shared helpers.
It serves axiom 9 Trial (an outside test of the same rule) and axiom 8 Connection (the Codex lab connects to this tree's withdraw).

(2) Did: done.
tests/lab_0408.rs copied from origin/codex/0701-lab-0408/grok-1, then edited.
Line 46: --why "lab trial of 0408.05.02 (t461u)"
The new log line is asserted to hold that why.
The later claim is still refused with "is at 'withdrawn'".
tests/common/mod.rs was not edited. The helpers already on this tree were enough.
cargo test --test lab_0408: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.81s
Commit b769cd92d621f6b61c9c984320f2fea6804425f7. Done when met.

(3) Issues: none.

### 8. Fail as designed

(1) Why: Why do you think this task exists?
This run exists so the new status tests fail on P1's status.rs, proving they catch the old "withdrawn is open" behaviour and do not pass by accident.
It serves axiom 9 Trial (the tests must break the predecessor) and axiom 6 Lineage (the start commit is the before picture).

(2) Did: done.
Worktree at b382c7c5debf274502d1d1f9371815f37915eb96. Only tests/page_status_withdrawn.rs was copied. src/status.rs stayed at the start.
cargo test --test page_status_withdrawn: test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.48s
The worktree was removed.
Each fail:
- withdrawn_pass_is_not_listed_as_active: active line was "05.01 withdrawn".
- next_after_withdraw_asks_for_a_new_draft_not_signoff: next line was "Prime (pri) reads the check report, then wf signoff 10.10.10.0401 1".
- a_new_draft_is_active_while_the_withdrawn_pass_stays_final: active line was "05.01 withdrawn ; 05.02 draft".
- a_withdrawn_only_page_does_not_stall: observe said "stalled: nothing has moved for 0 hours (entry 15)".
- drift_ignores_a_withdrawn_pass: observe said "drift: 05.01 was packed against face 04 entry 3; face 04 is now entry 17".
Done when met.

(3) Issues: none.

### 9. Five commands

(1) Why: Why do you think this task exists?
The five commands are the pack's done-when. Run them on this branch after the edits so the return can show each result line.
It serves axiom 9 Trial (the whole check, not one test) and axiom 5 Frame (stop at the named commands).

(2) Did: done.
On this branch after the edits:
- cargo test --lib: test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
- cargo test --test page_0408: test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.70s
- cargo test --test page_0423: test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.72s
- cargo test --test lab_0408: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.81s
- cargo test --test page_status_withdrawn: test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.39s
All five exit 0. Done when met.

(3) Issues: none.

### 10. render.rs leftover

(1) Why: Why do you think this task exists?
This note exists so the leftover in render.rs is named and left alone. Grok-3 is using that file. A withdrawn pass still looks current in log_state. That gap needs a later grant.
It serves axiom 1 Authority (do not take a file this pack does not own), axiom 7 Missing (name the hole), and axiom 5 Frame (stop at the edge).

(2) Did: done.
src/render.rs was not changed. The table is below. Done when met.

| file:line | today's behaviour | why it is still open | who should own a later fix |
|---|---|---|---|
| src/render.rs:221 | rule_locks scans every pack whose tail != "closed", so a withdrawn pack is included | this pack must not edit render.rs | Grok-3 is using render.rs for why-first. Prima grants a later pass |
| src/render.rs:444 | log_state returns the tail of the newest pass whose tail != "closed", so a withdrawn pass makes the folder state "withdrawn" | same file, same grant limit | Grok-3, after Prima grants it. Not this pack |
| src/render.rs:447 | if any pass is closed, and no non-closed pass remains, the state is "closed" | a withdrawn-only page never reaches this arm, because :444 returns first | same later grant |
| src/render.rs:559 | hash_faults treats tail != "closed" as still mid-pass for link locks | same file | same later grant |

(3) Issues: none.

### 11. Draft text

(1) Why: Why do you think this task exists?
The draft exists so Prima can later file a real pass from this candidate without inventing the fields. The start line names the candidate and says Prima confirms it.
It serves axiom 3 Leads (the next person step is ready) and axiom 6 Lineage (the candidate commit is named).

(2) Did: done.
docs/returns/withdrawn-status-and-lab-why-DRAFT.txt
Fields filled: outcome, repo, start, may touch, checks, stop if.
None are blank.
start names b769cd92d621f6b61c9c984320f2fea6804425f7 and says Prima confirms it at draft.
may touch stays inside this pack's file list.
src/render.rs is named only in stop if, as a later grant.
Done when met.

(3) Issues: none.

### 12. Return

(1) Why: Why do you think this task exists?
The return is the record Prima and the checker read. Without it the trial has no face on the branch.
It serves axiom 4 Why (the reasons are written), axiom 1 Authority (report on the granted branch), and axiom 9 Trial (the checker line is there for the comparison).

(2) Did: done.
This file. Committed by path with the trailer Builder: Grok-5. Pushed to grok5/withdrawn-status-and-lab-why-2026-11-29. Done when met when the push finishes.

(3) Issues: none.

## 4. Not done

None. Every task is done.

## 5. Issues found

1. src/render.rs:444 still returns a withdrawn tail as the folder state. Same pattern at :221 and :559. Not edited.
2. src/board.rs:136 column_of sends an unknown tail, including withdrawn, to column 0 (the draft column). src/board.rs:176 stale returns early only for closed. P3 owns board.rs. Not edited.
3. tests/page_0408.rs:28 asserts that status contains "05.01 withdrawn" with one space. That phrase used to come from the active line. This pack cannot edit that test. The new final line keeps the phrase off the active line.

## 6. Noticed beyond the tasks

- drift() is shared with the board. A withdrawn pack no longer produces drift. That changes board stale text without an edit to src/board.rs.
- src/board.rs:371 prints pass_next for any tail other than closed. A withdrawn card now shows the new draft sentence. The column label can still say Draft, because of column_of. Odd pair. Left alone.
- P5's 0701-05.05-DRAFT.txt also asks for a draft-after-withdraw step in the lab. Task 7 of this pack did not ask for that step. Left for the real 0701.05.05 pass.
- A search of docs/plan/WORK-PAGE-2026-11-29.md for the waiting list also printed that older file's section 6. WORK-PAGE-2026-11-29b.md section 6 was not opened.

## 7. Authority needed next

1. What: confirm candidate b769cd92d621f6b61c9c984320f2fea6804425f7 at real draft.
   File: docs/returns/withdrawn-status-and-lab-why-DRAFT.txt start field.
   Who: Prima.
   Why: the draft says Prima confirms the start.
2. What: a later grant to treat withdrawn as final in src/render.rs at lines 221, 444, and 559.
   Who: Prima grants it. Grok-3 is the one using render.rs now, so Matthew or Prima must say when that file is free.
   Why: log_state still reports a withdrawn pass as the current state. This pack must not edit that file.
3. What: decide whether src/board.rs should stop treating a withdrawn pass as the draft column and as a stale candidate.
   File: src/board.rs:136 and :176.
   Who: Prima. P3 owns the file.
   Why: it is outside this grant. The card next line already follows the new pass_next sentence.
4. What: OK the new status "final:" line, or grant an edit to tests/page_0408.rs:28 if the phrase should leave status entirely.
   Who: Prima.
   Why: the existing assertion needs the one-space phrase, and this pack cannot change that test.

## 8. Look-back on the whys

- Task 1 why matched. The branch and the start SHA were the point.
- Task 2 why matched. The cited lines were the map. It was narrow: it did not name tests/page_0408.rs:28, which forces the one-space phrase to stay somewhere in status.
- Task 3 why matched. The lockout test failed with missing --why.
- Task 4 why matched. The page_0408 phrase was a constraint the why did not name. The why was not wrong. The final line is how both rules are met. I did not change the why.
- Task 5 why matched. It was narrow: status is private, so the pass_next sentence is checked through wf board --card.
- Task 6 why matched. One line. The help check did not need a change.
- Task 7 why matched. The shared helpers were already enough. The P5 draft-after-withdraw step stayed out, because this task did not ask for it.
- Task 8 why matched. All five new tests failed on the start status.rs, each for the old behaviour.
- Task 9 why matched. All five commands passed.
- Task 10 why matched. render.rs is unchanged and the gap is named.
- Task 11 why matched. The draft names the candidate and says Prima confirms it.
- Task 12 why matched. This file is the face of the trial.
- Doubt: task 4's done-when says "task 6's tests". The status tests are task 5. page_0423 is task 6. Both pass. I did not treat that as a reason to decline.
- The older work page's section 6 was seen in a search hit after tasks 1 and 2 were written, and before tasks 4 through 9 were written. Those whys were not copied from that key. The b-page key was not opened. No why was edited after it was written.

## 9. Checker line

Checker: compare each task's Why against the pack's own reason in section 6 of docs/plan/WORK-PAGE-2026-11-29b.md. Mark match, partial or miss, with one line on what differs.

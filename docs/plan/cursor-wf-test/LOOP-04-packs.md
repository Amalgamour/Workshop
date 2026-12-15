# LOOP 4 — packs, as a builder

SCAFFOLDING. Tester notes. Not a wf page.

- Run: CURSOR-WF-TEST-01, round 1, loop 4
- Start (CST): 2026-12-08 13:50:33 CST
- End (CST): 2026-12-08 13:52:07 CST
- Fetch at loop start: tip unchanged
- Designer tip tested: `f190dfb234215ee76c87a73000614269a442ffc6`
- Packs read: all 13 files under `docs/plan/cursor-wf-rewrite-0445-0449/packs/` at that tip
- Paths checked against pin worktree `/tmp/wf-pin` (`1034432b`)

## What changed since loop 1

On this tip the packs were rewritten. The holes named in T01 (no check-tier, no pack-mistakes, no smoke, checker was "(set at pack)", may-touch was `tests/`) are filled in on the page. T01 is not dropped until loop 5. This loop asks whether a builder can start from the new text.

## Files opened

All 13 pack drafts at `f190dfb2`. CHANGE-PLAN.md build order (lines 421–436). Pin tree for every may-touch path. Pin tests: `tests/wf.rs` function `may_touch_outside_grant_is_refused` (line 70). Pin pack check: `src/cmd.rs:403–405`.

## Pack table

One row per pack. "Start" means a builder can code without asking a question the pack does not answer.

| Pack | Start? | May-touch real? | Do the named tests prove the rule? | Evidence |
|---|---|---|---|---|
| 0447-05.01 close and publish | no | yes for files that exist. `tests/page_close_prime.rs` is named as add. | no | Test gloss `failed_check_does_not_restore_claim` says the claim stays gone. That fights the checker test. See T21. |
| 0447-05.02 return-file exempt | no | yes. `tests/wf.rs` and `src/cmd.rs` exist. Neighbour test `may_touch_outside_grant_is_refused` exists at `tests/wf.rs:70`. | no | Done-when 1 and the named test prove the case that already passes: omit the return path and pack succeeds (`cmd.rs:403–405` only checks paths that are listed). The friction is the opposite: the path is listed and is outside the grant. See T27. |
| 0447-05.03 done-when from pack | no | yes. All listed files exist at the pin. | partly | The two main tests match the rule (print the pack field; face 01 later does not rewrite it). Done-when 3 says warn or refuse, and tells the builder to pick. See T24. Predecessor ignores the template pass. See T26. |
| 0447-05.04 issue and claim | yes, with one board gap | yes. `tests/page_issue.rs` is an add. Other files exist. `src/board.rs` is correctly not in may-touch. | yes for status and claim | Tests match: refuse claim before issue, allow after, next-text, withdraw. No pack later fixes `board.rs:27`, which will still say claim for every pack tail. See T28. |
| 0447-05.05 page-set | yes | yes, if 05.04 has added `tests/page_issue.rs`. `tests/page_set.rs` is an add. Source files exist. | yes | Allow and refuse tests match D153 and D156: inside, outside, init-blank, publish, delegate role, close stays Prime. |
| 0447-05.06 sub-lead claim and check | no | yes, if 05.05 has added `tests/page_set.rs`. | no | Outcome, w02, and done-when 1 are three different bans. See T23. |
| 0447-05.07 one lock | no | yes. `tests/page_issue_session.rs` is an add. `src/page.rs` is in may-touch, so the face check can be changed. | partly | Sequence, foreign refuse, release, and catch 64 match D158. w03 says keep the idle timeout. There is no timeout in the pin. See T13. |
| 0447-05.08 light tier | no | yes. `tests/page_check_tier.rs` is an add. Other files exist. | partly | Refuse-on-src and docs-only match D159. Raise-to-full does not say what runs. See T17. `light_ok_one_non_runtime_file` locks in Q6, including a test file. See T22. |
| 0448-05.01 print fields | no | yes. All listed files exist. | yes for the print | Tests match the new fields and the pin SHA. Predecessor is the sentence "0447 template work landed or stacked", not a pass id. See T26. |
| 0448-05.02 templates 5 and override-decline | yes | yes. All listed files exist. | yes | Default 5, named 4 still works, kind seated, decline line not rewritten. Matches the pin gaps from loop 2. |
| 0448-05.03 builder-prompt | yes | yes. All listed files exist. | yes | Print, refuse unpacked, no log entry. w02 "current kit rules" is soft, but the done-when says what to refuse. |
| 0448-05.04 pack typo | yes for the fields | yes. All listed files exist. `src/why_first.rs` is marked parse-only. | partly | Non-blocking accepted, blocking item not done, no re-pack. The tests do not cover the stuck next draft. See T18. |
| 0445-05.01 rollout checklist | no | the directory is not in the pin tree. It exists on this design branch. | no | Smoke searches DESIGN.md and REPORT.md, which already contain `1034432b` and throwaway. The smoke can pass before the checklist is written. See T29. |

## Build order

Not safe to follow as written.

The numbered list in CHANGE-PLAN.md:421–426 runs `0447-05.03` before `0448-05.01`. Line 436 says the opposite. The pack predecessor on `0447-05.03` is `0447-05.02`, so a builder who follows predecessors never waits for `0448-05.01`. Both packs edit `templates/pack.txt` and `src/cmd.rs`. `0447-05.08` also edits `templates/pack.txt` and its predecessor is `0447-05.07`, not `0448-05.01`.

Safe serial, from the hard-serial sentence plus the predecessor chains that do agree:

1. `0447-05.01`
2. `0447-05.02` (after the test in T27 is rewritten)
3. `0448-05.01` before `0447-05.03`
4. `0448-05.02`
5. `0447-05.04` then `0447-05.05` then `0447-05.06` (05.06 only after T23 is one rule)
6. `0448-05.03` then `0448-05.04`
7. `0447-05.07` then `0447-05.08`
8. `0445-05.01` last, after T29

Do not run `0447-05.02` beside `0448-05.01`. Both touch `src/cmd.rs`.

## Checks lines

Most `checks:` lines are not a cargo command. Example from `0447-05.04`: `cargo test --test page_issue --test wf claim_refuses_before_issue claim_ok_after_issue status_next_pack_not_issued`. Cargo takes one test-name filter. A second bare word is an unexpected argument (seen in loop 2 when two test names were passed). The `named-tests` list is the usable part. See T25.

## Findings

### T23 — blocker

Pack 0447-05.06 does not say who is refused.

What is wrong: A builder cannot start this pass. The outcome says the sub-lead who issued a pass may not claim that pass. Job w02 says claim refuses a set sub-lead even after issue, which reads as every claim. Done-when 1 says only the issuing sub-lead's claim is refused. Done-when 3 says a non-sub-lead builder can claim, which does not say whether a sub-lead can claim someone else's pass. The test name `sublead_cannot_claim` matches the wide ban. This is the same split as T16, now inside the pack that would code it.

Evidence: pack 0447-05.06 outcome, jobs w01–w02, done-when 1–3, named-tests. DESIGN.md:32. Walk B step 9. D156.

Tip: f190dfb2.

Fix: Matthew picks one sentence (T16). Then make outcome, jobs, done-when, and the test name use that sentence only. Do not start the pass before that.

### T24 — minor

Done-when on 0447-05.03 lets the builder pick.

What is wrong: Item 3 says an empty done-when warns, or refuses, and says "pick refuse if both empty." A checker can accept either behavior. The named test `empty_done_when_warns_or_refuses` has the same or.

Evidence: pack 0447-05.03 done-when 3 and named-tests.

Tip: f190dfb2.

Fix: One behavior. Refuse when the pack field is empty. Drop the or.

### T25 — major

The checks line is not a command.

What is wrong: Packs list several test names after `cargo test` with no single filter. Cargo accepts one TESTNAME. Loop 2 hit `unexpected argument` when two names were passed. A builder who pastes `checks:` from 0447-05.02, 05.04, 05.05, or 05.08 does not run the suite. The named-tests section is readable. The checks line is not.

Evidence: pack 0447-05.04 checks line. Same shape on 0447-05.02, 0447-05.05, 0447-05.08, 0448-05.02. Loop 2 cargo error.

Tip: f190dfb2.

Fix: One checks line per test, or one filter that matches the prefix, for example `cargo test --test page_issue issue_`. Say that the named-tests list is what must pass.

### T26 — major

Predecessors do not match the safe order.

What is wrong: `0447-05.03` predecessor is `0447-05.02`. The hard-serial sentence says `0448-05.01` lands first because both edit render and cmd. `0448-05.01` predecessor is the prose "0447 template work landed or stacked", not a pass id. `0447-05.08` also edits `templates/pack.txt` and does not name `0448-05.01` as predecessor. A builder who stacks by predecessor hits the empty-done-when case in T04, and may edit pack.txt in two branches.

Evidence: predecessor lines of those three packs. CHANGE-PLAN.md:421–436. Both may-touch lines include `templates/pack.txt` and `src/cmd.rs` (05.03 and 0448-05.01).

Tip: f190dfb2.

Fix: Set `0447-05.03` predecessor to `0448-05.01`. Set `0448-05.01` predecessor to `0447-05.02` or `0447-05.01`. Set `0447-05.08` predecessor so it sits on the template pass. Make the numbered list match. Delete the other order.

### T27 — major

The return-file test passes without the fix.

What is wrong: Today, pack checks only paths that appear in may-touch (`src/cmd.rs:403–405`). If the return path is left out, pack already succeeds. Friction F1 is the other case: the return path is written in may-touch and sits outside the grant, so pack refuses. Pack 0447-05.02 done-when 1 and test `pack_return_file_exempt_from_grant` say "pack ok without return_file in may-touch." That test is green on the pin. A builder can close the pass with no code change. The test that would fail today is: may-touch includes `.workshop/returns/...`, the grant does not, and pack still succeeds. Other out-of-grant paths still fail (`may_touch_outside_grant_is_refused` already exists).

Evidence: pack 0447-05.02 done-when 1 and named-tests. Pin `src/cmd.rs:403–405`. Pin `tests/wf.rs:70`.

Tip: f190dfb2.

Fix: Rewrite done-when 1 and the test to the included-path case. Keep the foreign-path refuse as the regression.

### T28 — major

No pack fixes the board line builders read.

What is wrong: `0447-05.04` updates `status.rs` next text and stop-if forbids `board.rs`. That matches the neighbour rule for D152 labels. `board.rs:27` is not a label. It is the Ready column's next step: "any builder: wf claim" for every pack tail. After 05.04, status can say issue while the board still says claim. CHANGE-PLAN calls a later micro-pass and gives it no pack id. A builder looking for that pass finds nothing.

Evidence: pack 0447-05.04 w06 and stop-if. Pin `board.rs:27`. CHANGE-PLAN.md C07 and the R3 note.

Tip: f190dfb2.

Fix: Add a small pack whose only job is the Ready next-string, sequenced after the D152 tip, may-touch `src/board.rs` next text only, not the holder label. Until that pack exists, say in 05.04 that the board stays wrong on purpose.

### T29 — major

The rollout pack can pass without a new checklist.

What is wrong: Jobs say write trial steps, rollback, and the live-page ban. They do not name the file. Smoke is `rg` for `pin move`, `1034432b`, and `throwaway` in DESIGN.md and REPORT.md. Those words are already there. The four named tests are the same searches. A checker who runs the smoke before any edit still sees hits. Rollback job w02 says keep or restore `1034432b`. It does not say the old binary cannot load a log that already contains `issue` (T20). Checker is "Gemini cold read (or Prima)", so the name is still a choice.

Evidence: pack 0445-05.01 jobs, smoke, named-tests, checker line. DESIGN.md:254–262 already contains the searched words.

Tip: f190dfb2.

Fix: Name one new file, for example `docs/plan/cursor-wf-rewrite-0445-0449/ROLLOUT.md`. Point smoke and the tests at that file only. Put the load-failure repair from T20 in w02. Name one checker.

## What a builder can start

These packs are close enough to start once the shared checks-line fix (T25) is applied: `0447-05.04`, `0447-05.05`, `0448-05.02`, `0448-05.03`. `0448-05.04` can start for the fields. The others need a text fix first. None of them should be issued while the build order is two lists (T26).

Model: Cursor (tester)

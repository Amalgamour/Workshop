# REPORT — CURSOR-WF-TEST-01 round 1

SCAFFOLDING. Tester notes. Not a wf page.

Plain words. Short lines.
Director: Matthew. Lead: Prima. Tester: Cursor.
Date: 2026-12-08.
Designer branch: `gbtest/wf-rewrite-2026-12-08`
Designer tip this verdict uses: `f190dfb234215ee76c87a73000614269a442ffc6`
Pin checked: `1034432b` (D151), worktree `/tmp/wf-pin`, not pushed.

## Verdict

**Ready after fixes.**

The new wf has a sound shape.
Issue is a log line. Publish is a separate git push.
Close is Prime. A set sub-lead may publish inside the set (D156).
A claim waits for issue. A typo is judged by whether it stops the item (D157).
Small work may take a light check, and a check is never skipped (D159).

Do not hand this to a builder yet.
Two texts still disagree on whether a sub-lead may claim.
The build order is two lists.
Two named tests would pass without the fix they claim to prove.
A blocking typo cannot start the new pass the rule asks for.
A pin rollback cannot load a page that already contains the new log kinds.

Those are text fixes. They are listed below. No wf code was written here.

## Goals table

Scored against tip `f190dfb2`. The designer's own ticks were not used as proof.
Loop 1 scored an older tip (`837b28c7`). This table is the rescore.

| Item | Result | Why |
|---|---|---|
| A1 Five pages, goals honest | met | Pages 0445–0449 exist and match their checklists. |
| A2 Design covers the parts, each with a lesson or decision | met | PAGE-0447 and DESIGN.md cover roles through the template. |
| A3 New pack template | met | PAGE-0448 has fields, why, a side-by-side, and an example. |
| A4 Every lesson answered or why not | partly met | Theme rows are answered. Catch rows 8, 20, and 34 are not in the ledger or in TRACE.md. T09. |
| A5 Conflicts flagged, not settled by the designer | met | FC1–FC12 point at Director rows. T16 is flagged here, not settled. |
| A6 REPORT.md Phase A sections | met | Sections 1–8 are there. Section 2 is stale. T05. |
| A7 Zero code, zero pin, zero edit outside the folder | met | Diff from the start commit stays inside the design folder. |
| B1 Every change has the required fields | met | C01–C34 are in CHANGE-PLAN.md. C19 is dropped on purpose. |
| B2 Draft packs, order, checker, Prime closes | partly met | 13 packs name a checker and say Prime closes. The order contradicts itself. T04, T26. |
| B3 In-flight work left alone | met | D152 relabel and 0427 are named and kept out. |
| B4 Rollout, rollback, pin needs Matthew's yes | partly met | The pin gate is written. Rollback does not say the old binary cannot load the new kinds. T20. |
| B5 Phase B report section | met | REPORT.md has the Phase B section. |
| B6 Same zero-code limits | met | Same diff as A7. |
| C1 DESIGN.md readable alone | partly met | One file covers the tool. It still disagrees with PAGE-0447 and Walk B on claim. T16. |
| C2 Every cite re-checked at the pin | partly met | 34 of 40 claims matched the pin. Five did not. T10, T11, T12, T13, T14. |
| C3 Packs issue-ready | partly met | The required fields are on the page now. Several packs still cannot be started. T23, T25, T27, T29. |
| C4 A test per rule | partly met | TEST-LIST.md exists. It repeats the bad claim test and does not test the build-order clash. T21, T26. |
| C5 Three walk-throughs | partly met | Walks A, B, and C exist. Walk B lets the sub-lead claim. C-alt cannot start the next draft. T16, T18. |
| C6 Lessons trace to a change or a reason | partly met | TRACE.md maps the theme rows and FC1–FC12. Catch 8, 20, and 34 do not. T09. |
| C7 Open questions only where no ruling exists, each with a safe default | partly met | Only Q3, Q6, and Q7 are open. Q7's default names a lock timeout the pin does not have. T13. |

Count: met 9, partly met 11, not met 0.
Partly met on the Phase C rows is why the verdict is not "ready".

## Findings by severity

Dropped on the recheck (the tip already fixed them): T01, T02, T03.
Detail: `LOOP-05-verdict.md`.

### Blocker

| Id | What is wrong | Fix |
|---|---|---|
| T16 | DESIGN.md says a sub-lead may not claim. Walk B has the sub-lead claim. D156 does not say which. | One sentence. Matthew decides. Do not code 0447-05.06 before that. |
| T23 | Pack 0447-05.06 says three different bans in outcome, w02, and done-when 1. | Same sentence as T16, copied into that pack only. |

### Major

| Id | What is wrong |
|---|---|
| T04 | Numbered build order and the hard-serial sentence run 0447-05.03 and 0448-05.01 in opposite orders. |
| T07 | PAGE-0447 §Roles does not ban sub-lead claim. DESIGN.md does. |
| T08 | "Review returns" can be read as check. |
| T10 | Withdrawn next is `status.rs:36`, not `:144`. |
| T12 | After return the claim name stays. The design says it is gone. |
| T13 | There is no lock idle timeout. Q7 says keep one. |
| T17 | Raise-to-full has no flag and no suite when the pack only named smoke. |
| T18 | A blocking typo asks for a new pass. Draft refuses while the old pass is in review. |
| T19 | A claim nobody returns has no rescue. A second claim on the page is refused. |
| T20 | Pointing the pin back at `1034432b` cannot load a log that contains `issue`. |
| T21 | Test `failed_check_does_not_restore_claim` fights the test that the builder cannot check. |
| T25 | Most `checks:` lines are not a cargo command. |
| T26 | Pack predecessors do not match the safe order. |
| T27 | The return-file test proves the case that already passes on the pin. |
| T28 | No pack fixes the board line `board.rs:27`, which still says claim. |
| T29 | The rollout smoke passes against DESIGN.md before any new checklist is written. |

### Minor

| Id | What is wrong |
|---|---|
| T05 | Phase A report summary still says a sub-lead never publishes. |
| T06 | Register still says C01–C30 and 11 packs. |
| T09 | Catch rows 8, 20, and 34 are missing from "all 70". |
| T11 | HELP cite `lib.rs:22–65` ends at line 53. |
| T14 | Intake is called Prime-only. The function does not check. |
| T15 | The double Done-when label is already stripped on the pin. |
| T22 | One file under `tests/` counts as small. Flag beside Q6. Do not settle. |
| T24 | Empty done-when may warn or refuse. The pack says pick. |

Evidence for each id is in `LOOP-01-goals.md` through `LOOP-04-packs.md`.

## Top 5 fixes in order

1. **One claim rule.** Write one sentence for whether a set sub-lead may claim. Flag it for Matthew (D156 does not choose). Put that sentence in DESIGN.md, PAGE-0447, Walk B, and pack 0447-05.06. Do not start that pack until he answers. (T16, T23, T07, T08)
2. **One build order.** Land `0448-05.01` before `0447-05.03`. Point predecessors at those pass ids. Delete the other list. (T04, T26)
3. **Fix the two tests that cannot fail.** Assert the tail stays `review` and the claim name remains (T21). Assert pack succeeds when may-touch includes the return path and the grant does not (T27).
4. **Write the stuck steps.** After a blocking typo: Prime signoff failed, Prime close, then the new draft (T18). In rollback: the old pin cannot load `issue` or `page-set`; do not publish those kinds until the pin move is accepted, or say how those pages are read (T20). Flag T19 (abandoned open claim). Do not invent an unclaim command.
5. **Make the checks runnable, and make the docs test able to fail.** One cargo filter per `checks:` line (T25). Point the rollout smoke at a new file that does not exist yet, and name the load failure in it (T29). In the same pass, say locks do not expire today (T13) and fix the cite lines (T10, T11).

## What I could not test, and why

- The new commands are not built. Issue, page-set, light check, and the session lock were walked on paper only.
- The full pin suite was not run. Three unit tests and `wf help` were run. They passed. Log: `/opt/cursor/artifacts/wf-pin-unit-tests.log`.
- I did not re-read every lesson file the designer listed. I did open the catch log far enough to test the "all 70 rows" claim, and I opened the pin source for 40 claims.
- No browser check. This work is markdown plus the wf binary.

## Self-assessment

- Loops used: 5 of 5. No extension.
- Folder: only `docs/plan/cursor-wf-test/`. The designer folder was not edited.
- Pin: read and built in `/tmp/wf-pin`. Not committed. Not pushed.
- Rulings: none settled. T16 and T22 are flags.
- Weak: loop 1 scored tip `837b28c7` while the designer was still pushing. Loops 2–5 used `f190dfb2`. Three early findings were dropped because that tip had already fixed them.
- Unsure: whether Matthew wants a sub-lead to claim a pass they did not issue. That is his sentence, not mine.
- Help needed: 0 during the run. The claim rule needs him after this report.

## Loop log

| Loop | Start CST | End CST | Tip | Commit subject |
|---|---|---|---|---|
| 1 goals | 13:40:50 | 13:43:39 | 837b28c7 | score Phase A, B and C goals |
| 2 truth | 13:43:57 | 13:47:08 | f190dfb2 | check 40 pin cites |
| 3 paper | 13:48:00 | 13:50:17 | f190dfb2 | nine situations |
| 4 packs | 13:50:33 | 13:52:07 | f190dfb2 | 13 pack drafts |
| 5 verdict | 13:52:40 | 13:53:45 | f190dfb2 | this report |

Loop-extension request: none.

Model: Cursor (tester)

---

# Round 2

Date: 2026-12-08.
Designer tip: `6360c823512a1fa5c0e2ad4392b54579b835d022` (Phase D).
Read with `git fetch`. Not merged into this branch.
Prime settle used: a sub-lead may not claim a pass in its own page set.

## Verdict

**Ready after fixes.**

Phase D fixed 24 of the 29 round 1 findings. None regressed.
The shape of wf is the one from round 1, and it still holds: issue, publish, Prime close, claim after issue, D157 typos, D159 light checks, and the pin-rollback load limit.

It is not complete, and it will not function well if a builder follows the leftovers.
Walk A still says the claim is gone after a failed check.
The generator would put that sentence back into the pack.
The claim ban and a "Prime grants them as a worker" escape are both in the same paragraph.
A `checks:` line can exit 0 when no test ran.
Halt and withdraw are named as the rescue for a stuck claim, and on the pin they are not.

## Round 1 findings

| Result | Ids |
|---|---|
| Fixed | T01, T02, T03, T04, T05, T06, T07, T08, T09, T10, T11, T14, T15, T16, T18, T20, T21, T22, T23, T24, T25, T26, T27, T29 |
| Not fixed | T12, T13, T17, T19, T28 |
| Regressed | none |

Their Phase D table marks T12, T13, T17, T19, and T28 fixed. The files do not. Detail: `ROUND-02-LOOP-01.md`.

## Situations

Eight of the old walks now hold (sub-lead issue, stranger publish, claim before issue, withdraw with no claim, light tier on `src/`, both typo cases, one build order, rollback).
Four break: the failed-check walk, a sub-lead claim inside the set, raise-to-full, and a builder who claims and stops.
Detail: `ROUND-02-LOOP-02.md`.

## Checks on the pin

31 commands. 5 missing test files fail (exit 101). The rollout file is absent (exit 1), which is what that check is for. 21 new names exit 0 with 0 tests. `close_` and `v4_return` pass by matching older tests.
Log: `/opt/cursor/artifacts/round2-checks-on-pin.log`.

## Remaining fixes, in order

1. **T12.** Delete "claim stays gone" from `WALKTHROUGH.md` line 61 and from `_gen_packs_loop3.py`. The design and pack `0447-05.01` already say the claim name stays. The generator must not be able to undo that.
2. **T30.** Delete the escape "Prime grants it as a worker on a pass it did not issue", or say that pass is outside the set and the person is not acting as sub-lead. Done-when on `0447-05.06` already refuses every set claim. The settled rule is the ban. Do not code both.
3. **T31.** A checks line fails unless the named test ran at least once. Do not use a prefix (`close_`, `v4_return`) that hits older tests. Exit 0 with 0 tests is a fail.
4. **T13 and T17.** In CHANGE-PLAN C16, delete "Idle timeout still applies." Locks do not expire. For `--raise-full`, require the light pack to name the full suite that raise runs. Do not fall back to smoke.
5. **T19 and T28.** Do not call halt or withdraw the rescue for an open claim. The pin refuses both (`cmd.rs:92–93`, `cmd.rs:494`). Keep the flag. Do not invent `unclaim` here. And either add a pack whose may-touch includes `src/board.rs` for the Ready next line after D152, or stop saying `0447-05.04` owns `board.rs:27`. That pack still forbids the edit.

## What needs Matthew

He does not need to speak again for the builder to start, if the designer follows the settle and the five fixes above.

He may still override, later:

- The claim ban (already settled; only if he wants the T30 escape).
- Q6 / T22: whether one file under `tests/` may be a light check. Flagged. Not settled.
- Q7: a lock timeout number. Default is none. That default matches the pin.
- Q3: seat templates 5 for new packs. Default is yes.
- T19: an unclaim command. Flagged. Not in this design.

## Will wf function well?

Yes, after those five fixes, for the passes that do not need a new Matthew sentence.
Not yet. A builder who follows Walk A, the generator, or a green checks line will ship the wrong close, the wrong claim rule, or no test at all.

## Round 2 loops

| Loop | Start CST | End CST | Tip | What |
|---|---|---|---|---|
| 1 re-test | 13:58:33 | 14:00:36 | 6360c823 | 24 fixed, 5 not, 0 regressed |
| 2 situations | 14:01:02 | 14:01:27 | 6360c823 | 8 hold, 4 break; T30 |
| 3 checks | 14:01:48 | 14:03:06 | 6360c823 | 31 commands on the pin |
| 4 verdict | 14:03:19 | 14:03:37 | 6360c823 | this section |

Loop-extension request: none.

Model: Cursor (tester)

---

# Round 3

Date: 2026-12-08.
Designer tip: `be842383ccffd3e6a2a92020b20bfb2005bf8ff7` (Phase E).
Read with `git fetch`. Not merged into this branch.
Prime settles used: a sub-lead never claims inside its own set, with no exception. Every check command fails when its named test is missing or runs 0 tests.

## Verdict

**Ready after fixes.**

Phase E fixed the five leftovers and the claim-ban clash.
Walk A keeps the claim name. Locks do not expire. Raise never falls back to smoke.
Halt and withdraw are not called the rescue. Pack `0447-05.10` owns the board Ready line.
The ban has no exception inside the set.

One fix is left. The `checks:` field joins commands with `;`.
On the pin, pack `0447-05.01` and pack `0448-05.02` exit 0 while earlier named tests ran 0 times.
A builder who pastes those lines would call the check done.
The pack generator still emits the old `cargo test` lines, which do not fail on zero tests.

After that fix, builders can start. wf will function well on the design as written.

## What was re-tested

| Id | Result |
|---|---|
| T12 claim stays gone | fixed. `WALKTHROUGH.md:61` and the generator outcome say the claim name remains. |
| T13 idle timeout | fixed. `CHANGE-PLAN.md:177` says locks do not expire. |
| T17 raise falls back to smoke | fixed. `DESIGN.md:190` says raise runs `full-checks:` and never smoke. |
| T19 halt called the rescue | fixed. `DESIGN.md:211` matches pin `cmd.rs:92–93` and `:494`. Rescue is Prime `unclaim` (Q8). |
| T28 board line has no owner | fixed. Pack `0447-05.04` does not edit `board.rs`. Pack `0447-05.10` does, after the D152 tip. |
| T30 claim escape | fixed. `DESIGN.md:40` says no exception inside the set. |
| T31 zero-test green | not fixed. One wrapper fails. The joined field does not, when the last test exists. |

Detail: `ROUND-03-LOOP-01.md` and `ROUND-03-LOOP-02.md`.
Log: `/opt/cursor/artifacts/round3-checks-on-pin.log`.

## Remaining fix

Join every `checks:` command with `&&`, not `;`.
Put that same wrapper in `_gen_packs_loop3.py`.
A run of 0 tests, or a missing test file, must make the whole field exit non-zero.

## Questions that need Matthew

No ruling and no Prime settle covers these. Builders can follow the safe default until he speaks.

| Question | Safe default |
|---|---|
| Q3. Seat templates 5 for every new pack now? | Yes. A draft that names 4 still packs as 4. |
| Q6. May one file outside `docs/` be a light check? Includes the T22 flag: one file under `tests/` is risky. | Yes if it is not under `src/` and not template-law, and the pack says why. He may later say `tests/` is always full. |
| Q7. How long may an issue lock sit idle? | None. Locks do not expire on the pin. Do not invent a number. |
| Q8. Add Prime-only `unclaim` for a stuck open claim? | Yes. Halt and withdraw cannot free that claim. He may reject it. Do not issue pack `0447-05.09` if he rejects. The other packs do not need this answer. |

The claim ban does not need him again. It is settled. No exception inside the set.

## Round 3 loops

| Loop | Start CST | End CST | Tip | What |
|---|---|---|---|---|
| 1 leftovers | 14:08:03 | 14:08:54 | be842383 | six fixed, T31 not |
| 2 checks | 14:09:14 | 14:10:04 | be842383 | 15 fields on the pin; two exit 0 |
| 3 verdict | 14:10:18 | 14:10:31 | be842383 | this section |

Loop-extension request: none.

Model: Cursor (tester)

---

# Round 4

Date: 2026-12-08.
Designer tip: `2a1e01145434f0348d71e6874f95132dab654b5b` (Phase F).
Read with `git fetch`. Not merged into this branch.
One confirmation loop. Start 14:13:45 CST. End 14:14:37 CST.

## Verdict

**Ready for builders.**

Phase F joined every pack `checks` field with `&&`.
The generator emits the same wrapper and refuses a `;` join and a bare `cargo test`.
DESIGN.md §8 and PAGE-0448 say the same words.
On the pin, all 15 fields exit non-zero. A zero-run or a missing test fails the whole field.
The two packs that exited 0 in round 3 (`0447-05.01` and `0448-05.02`) now exit 1, and they stop before the old test that used to make them green.

## What was confirmed

| Check | Result |
|---|---|
| 15 pack `checks` fields on pin `1034432b` | All exit 1. No field uses `; bash`. |
| `0447-05.01` | First name runs 0 tests. `&&` stops. Exit 1. |
| `0448-05.02` | Same. Exit 1. The old `v4_return` test is not reached. |
| `0445-05.01` | Missing `ROLLOUT-CHECKLIST.md`. `&&` stops. Exit 1. |
| Missing test files (`page_set`, `page_issue`, and the rest) | `no test target`. Exit 1. |
| Generator `_gen_packs_loop3.py` | `exact_check` plus `join_checks` with `&&`. It refuses bare cargo and `; bash`. |
| DESIGN.md §8 and PAGE-0448 | Same wrapper, same `&&` rule, raise never uses smoke. |
| Q3, Q6, Q7 | Settled at the safe defaults. Any `tests/` path is a full check. |
| Q8 / pack `0447-05.09` | Still with Matthew. The pack says do not issue until he rules. |

Log: `/opt/cursor/artifacts/round4-checks-on-pin.log`.

## For the builders

Start the serial list through `0447-05.08` and the `0448` packs.
Do not issue `0447-05.09` until Matthew rules on Q8. Safe default if he stays silent is yes, but the pack is held.
`0447-05.10` (board Ready next) is written to follow `0447-05.09` and also waits on the Codex-2 D152 tip. It does not share code with unclaim. It can wait.

No remaining design fix. No further loops.

Model: Cursor (tester)

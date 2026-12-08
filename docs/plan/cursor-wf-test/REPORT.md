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

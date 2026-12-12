# LOOP 5 — verdict and recheck

SCAFFOLDING. Tester notes. Not a wf page.

- Run: CURSOR-WF-TEST-01, round 1, loop 5
- Start (CST): 2026-12-08 13:52:40 CST
- End (CST): 2026-12-08 13:53:45 CST
- Fetch at loop start: tip unchanged since loop 2
- Designer tip tested: `f190dfb234215ee76c87a73000614269a442ffc6`
- Same tip as loops 2, 3, and 4
- Full verdict: `REPORT.md` in this folder

## Recheck table

Each earlier finding, opened again against this tip. Dropped means the tip already fixed that exact gap. Later findings still stand.

| Id | Still there? | What this tip shows | Action |
|---|---|---|---|
| T01 | no | All 13 packs now have check-tier, pack-mistakes, smoke, a named checker, and file may-touch. | Dropped. Later packs still fail for other reasons (T23, T25, T27, T29). |
| T02 | no | `TEST-LIST.md` exists and has a row for DESIGN §§1–17. | Dropped. The list still points at the bad tests in T21 and T27, and §16 does not notice the two build orders. |
| T03 | no | `WALKTHROUGH.md` has Walk A, Walk B, and Walk C. | Dropped. Walk B and C-alt still break. See T16 and T18. |
| T04 | yes | CHANGE-PLAN.md:421–436 still lists both orders. Not edited after 837b28c7. | Keep |
| T05 | yes | REPORT.md:99 and :105 still say publish is Prime-only and a sub-lead never publishes. | Keep |
| T06 | yes | PAGE-0445 Phase B artifacts still say C01–C30 and 11 packs. | Keep |
| T07 | yes | PAGE-0447 was not in the later commits. §Roles still omits the claim ban. | Keep. Same split as T16. |
| T08 | yes | PAGE-0447:38 still says the sub-lead may review returns. | Keep |
| T09 | yes | TRACE.md maps themes. Catch rows 8, 20, and 34 are still not named. | Keep |
| T10 | yes | PAGE-0447:62 and :134 still cite `status.rs:144`. | Keep |
| T11 | yes | DESIGN.md:307 still says HELP is `lib.rs:22–65`. | Keep |
| T12 | yes | DESIGN.md:63 still says the claim is gone. TEST-LIST §3 repeats it. | Keep |
| T13 | yes | Pack 0447-05.07 w03 still says keep the idle timeout. TEST-LIST Q7 row is closer: do not add a timeout constant. The pack sentence is still wrong. | Keep |
| T14 | yes | Intake still has no actor check on the pin, and the design still calls it prime fetch. | Keep |
| T15 | yes | The pin still strips the Done when label. The template note still talks as if that strip is new work. | Keep |
| T16 | yes | DESIGN.md:32, Walk B step 9, and D156 still disagree. | Keep |
| T17 | yes | No command table names `--raise-full`. | Keep |
| T18 | yes | C-alt still does not close the old pass before the new draft. | Keep |
| T19 | yes | No rescue for an open claim. | Keep |
| T20 | yes | Rollback still says point the pin back. It does not say load will fail. | Keep |
| T21 | yes | Pack 0447-05.01 still names `failed_check_does_not_restore_claim`. | Keep |
| T22 | yes | Q6 and `light_ok_one_non_runtime_file` still allow one non-src file. | Keep. Flag, do not settle. |
| T23 | yes | Pack 0447-05.06 outcome, w02, and done-when 1 still differ. | Keep |
| T24 | yes | Done-when 3 on 0447-05.03 still says warn or refuse. | Keep |
| T25 | yes | checks lines still pass several bare test names to cargo. | Keep |
| T26 | yes | Predecessor on 0447-05.03 is still 0447-05.02. | Keep |
| T27 | yes | The return-file test still proves the omit case. | Keep |
| T28 | yes | No pack owns `board.rs:27`. | Keep |
| T29 | yes | Smoke still searches DESIGN.md and REPORT.md. | Keep |

## Files opened this loop

- `f190dfb2` TEST-LIST.md §§3, 4, 14–17
- TRACE.md (row scan)
- REPORT.md section 2
- PAGE-0445 Phase B and Phase C artifact tables
- `git diff --stat f190dfb2..origin/gbtest/wf-rewrite-2026-12-08` (empty)

## Result

Nothing new landed after `f190dfb2`. Three early findings are dropped because that tip already fixed them. The verdict is in REPORT.md: ready after fixes. Do not start a builder yet.

Loop-extension request: none.

Model: Cursor (tester)

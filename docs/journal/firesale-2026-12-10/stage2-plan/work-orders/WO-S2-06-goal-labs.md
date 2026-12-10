# WO-S2-06 — Goal labs

Status: draft work order. Not a pack. wf issues packs. Nothing here opens, claims, or closes a pass.
Date: 10 Dec 2026. Author: Prima.
Plan: `docs/journal/firesale-2026-12-10/stage2-plan/PLAN.md` phase 2, set 6.
Door: `90.50.10.1700`. Passes: 3.

## Goals

Try to break the slice from set 2, set 3, set 4, and set 5.

The lab view is not the builder. Axiom 9: the maker is the easiest one to convince.

## MVP

- 1702 face 01: one board row equals `wf board` for a fixture page, or the note names the field that differs.
- 1703 face 01: the local name shows, the words "not secured" show, and the view did not append to the page log.
- 1704 face 01: another view follows the walk and files pass or fail for each goal.

These labs replace the cores' first lab themes (refuse a direct `books/` write, and a writer list). Those themes moved with lock the door. The swap is a proposal until Matthew says yes. If he says no, this order stops and the old themes stay unbuilt anyway, because t813u says we do not add that lock in this stage.

## What must be done, and how

Wait until sets 3, 4, and 5 are closed.

Prime:

1. Init 1700 and 1701 if they are not init'd. Init 1702, 1703, and 1704.
2. Proposed grant: `tests/stage2/` only. No grant on `apps/wm/`. The lab reads the view. It does not patch it.
3. Write faces 01, 04, and 06. Assign a page-set on door 1700 for the three lab pages. Omit `--blanks`. Still pass a non-empty `--blank-paths` (`tests/stage2/`). Note on face 06 that this set inits no blank. The sub-lead name is new. It is not the name used on door 1400.

Sub-lead:

1. `1702.05.01`. Build a fixture page with wf. Run `wf board` on it. Open the Workshop Manager on that same root. Record one row, field by field. Any difference is the result. Do not edit the view to hide it.
2. `1703.05.01`. Open the view. Record the local name and the "not secured" line. Record the open-pass block from a known claim. Copy the log file's hash before and after. They match, or the lab fails.
3. `1704.05.01`. Follow 1406's walk as written. File four lines. You may disagree with the walk's own pass 3. Your lines are the lab result.

Write face 08 both ways. Prime writes face 08 on the dev pages if the lab sub-lead has no grant there. The lab return lists the exact link text Prime should write.

Stage 1's lab band 0700 stays where t434 put it. These pages do not move 0701 and do not link by matching numbers (1702 is not "the lab for 1402" by number).

## Acceptance tests

1. The lab sub-lead is not the sub-lead who returned 1402, 1403, 1404, or 1405.
2. 1702's note quotes `wf board` and quotes the view. A difference is visible.
3. 1703's note includes two hashes of the fixture log, before and after, and they are equal.
4. 1704's note has four goal lines.
5. `git diff` for the lab returns does not touch `apps/wm/`.
6. 1700's face 01 lists 1702, 1703, and 1704, each with the dev page it serves.
7. Checker is not this sub-lead. Prime closes.

## Decisions this relies on

- t432u. Labs are their own band, reusable, joined by links.
- S2-D9, Note 5. Stage 2 labs are at 1700–1799.
- t434. Stage 1 labs stay at 0700. This order does not reopen that.
- S2-D12. Lock-the-door labs are not this set.
- Axiom 9 (D123). Another view.
- D55. Both-way links.
- D141, D153, D156, D159.
- S2-Q9. Recorded as a Prima assumption, not as the lab list this order builds.

## Links

| Lab | Serves |
|---|---|
| 1702 | 1403, and it reads 1405's match |
| 1703 | 1404 |
| 1704 | 1406 |

Each pair is linked both ways. 1700 lists the three labs. 1701's done-when points at them.

## Stop

Stop when the three notes are closed. A failed trial stays in the note. Do not open a fix pass on a dev page from this order.

# WO-S2-08 — Band-open lab

Status: draft work order. Not a pack. wf issues packs. Nothing here opens, claims, or closes a pass.
Date: 10 Dec 2026. Author: Prima.
Plan: `docs/journal/firesale-2026-12-10/stage2-plan/PLAN.md` phase 2, set 8.
Door: `90.50.10.1700`. Passes: 3, all on `90.50.10.1705`.
Gate: the same yes as WO-S2-07. Do not start before set 7 is closed.

## Goals

Try the band-open result from a view that did not build it.

Three checks: the word drafted, the two links, and no extra job page.

## MVP

Face 01 on 1705: a lab note shows the result line says drafted, both links exist, and no job page was created past the register list.

## What must be done, and how

Prime:

1. Revoke set 6's page-set if it is still live on door 1700.
2. Init 1705. Proposed grant: `tests/stage2/` only, same rule as set 6. No grant on `src/` and no grant on `apps/wm/`.
3. The sub-lead name is not the set 7 name.
4. Write faces 01, 04, and 06. Assign the page-set for 1705 only. Omit `--blanks`. Still pass a non-empty `--blank-paths` (`tests/stage2/`). Note on face 06 that this set inits no blank.

Sub-lead, on the practice root from set 7, not on a new invented root:

1. `1705.05.01`. Read the transcript and the new register. Record the success line. Fail if it says ready. Fail if it says drafted and ready in the same line without a clear "band" vs "pack" split. Quote the line.
2. `1705.05.02`. Read face 08 on the new register and the new master. Both must name the other. Record the two lines.
3. `1705.05.03`. List every page the tool created. Compare the list to 1005. Any extra page is a fail. Do not delete it. Do not add the missing link yourself.

If set 7's practice root was thrown away, the lab fails with "no root to try". It does not re-run band open.

## Acceptance tests

1. The sub-lead is not the set 7 builder.
2. The note quotes the success line.
3. The note quotes both face 08 lines, or says which side is missing.
4. The note lists created pages and the 1005 list side by side.
5. The lab return does not change `src/` or `apps/wm/`.
6. Checker is not this sub-lead. Prime closes.

## Decisions this relies on

- t432u and S2-D9. The trial lives in the lab band, linked, not numbered as a twin of 1407.
- S2-Q5 and t828u. Drafted is the band word. Ready is the pack word.
- S2-D6. NN99 is not required for these three checks.
- Axiom 9, D123. Another view.
- D141, D153, D156, D159.
- t813u. A fail is reported. The lab does not add a guard that blocks the extra page. That would be a new lock. The report is the work.

## Links

1705 needs 1407 and 1408. Those pages need 1705. Prime writes the dev side if this sub-lead cannot. 1700's register lists 1705 when the page exists. 1701's done-when includes this lab.

## Stop

Stop when the three passes are closed. Leave a fail in the note. Do not start a repair on 1407 from this order.

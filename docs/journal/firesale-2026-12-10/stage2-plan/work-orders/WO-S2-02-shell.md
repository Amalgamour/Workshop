# WO-S2-02 — Shell and wf read

Status: draft work order. Not a pack. wf issues packs. Nothing here opens, claims, or closes a pass.
Date: 10 Dec 2026. Author: Prima.
Plan: `docs/journal/firesale-2026-12-10/stage2-plan/PLAN.md` phase 2, set 2.
Door: `90.50.10.1400`. Passes: 4.

## Goals

Goal 1. Start the Workshop Manager, so Matthew can see work without running a command.

Goal 4, first slice. The view reads the same log that wf reads.

The board columns and the sign-in name come in later sets. This set only opens the view and proves one field.

## MVP

Face 01 on 1402: a local page opens on this machine and shows at least one page title from the wf log. No command is required for that look-up. The view does not write the log.

Face 01 on 1405: one field on that page matches `wf board` for the same page. A mismatch is shown.

Proposed code folder: `apps/wm/`. Matthew has not confirmed the folder. See the questions in the plan.

## What must be done, and how

Wait until set 1 is closed.

Prime:

1. Init 1400, 1401, 1402, and 1405. Person Matthew. Prime Prima.
2. Proposed grant: `apps/wm/shell/` for 1402, and `apps/wm/read/` for 1405. The two passes on 1402 share 1402's grant. 1405 does not edit the shell's layout files. It only adds the read.
3. Write faces 01, 04, and 06 from phase 1 before any draft.
4. Assign the page-set on door 1400 for 1402 and 1405 only. Omit `--blanks`. Still pass a non-empty `--blank-paths` (`apps/wm/shell/`), and note on face 06 that this set inits no blank. Sub-lead name is new. It is not the set 1 name, and it is not used on door 1700.

Sub-lead, in order:

1. `1402.05.01`. A local page binds to this machine only (D145's local rule, applied here as a proposal for the view). It opens in a browser. It shows a title line: Workshop Manager. It can render with no log yet, and it says the log is missing in plain words.
2. Close that pass before the next draft. wf refuses a second draft while this one is open.
3. `1402.05.02`. Point the page at a log root (the same folder wf uses as `WF_ROOT`). Show one page title from `pages/*/log.jsonl`. If the folder is empty, say so. Do not invent a sample title that looks real.
4. `1405.05.01`. Read the step, or the title, by the same rules `wf board` uses. Call those rules out in the return. Do not copy a stale hand-written board.
5. `1405.05.02`. A check file compares one field to the output of `wf board` for one fixture page. On a match, the view says it matches. On a miss, the view shows both values.

The view never writes `log.jsonl`, never writes under `books/`, and never runs `wf claim`, `wf return`, or `wf close`.

Practice data stays in a practice root. Do not point the view at the live packs branch until Prime says so.

## Acceptance tests

1. From a cold start, opening the local page shows the Workshop Manager title. No wf command was typed for that open.
2. With an empty log root, the page says the log is empty. It does not show a fake row.
3. With one fixture page in the root, the page shows that page's title.
4. For that fixture, one named field equals `wf board` for the same page. The test names the field.
5. After the test, the fixture `log.jsonl` byte count is unchanged.
6. The return for 1405 names the wf commit it was checked against.
7. Checker is not the builder. Prime closes.

## Decisions this relies on

- S2-D11, S2-D13. Goals 1 and 4.
- S2-D2. This work sits on N4, 1400–1499.
- S2-D12, t813u. The view is read-only by what it does. This order does not add a kernel refuse.
- D85. The direction is that only the compute writes. Enforcement is the later stage.
- D111. The view's code lives in the repo.
- D145. Local first. The page binds to this machine.
- D152. Do not invent column words in this set. One field is enough. The board set brings the rest.
- D141, D153, D156, D157, D159. Same close, grant, typo, and check rules as set 1.
- D161. The pin is `f8ae3863`. `wf board` is on that pin. `wf work` and `wf build` are not. This set uses `wf board`, `init-page`, and the pass loop. It does not need `wf build`.

## Links

| Page | Needs | Needed by |
|---|---|---|
| 1402 | 1401, the log root | 1401, 1405, later 1403 and 1406 |
| 1405 | 1402, `wf board` | 1402, later 1702 |
| 1400 | 1401 | the job pages on this door |
| 1401 | 1400, 1402, 1405 | those pages |

## Stop

Stop when both pages' passes are closed and test 4 has a recorded match or a recorded miss. A miss is a failed check, not a quiet edit after close.

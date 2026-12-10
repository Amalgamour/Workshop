# WO-S2-03 — Board

Status: draft work order. Not a pack. wf issues packs. Nothing here opens, claims, or closes a pass.
Date: 10 Dec 2026. Author: Prima.
Plan: `docs/journal/firesale-2026-12-10/stage2-plan/PLAN.md` phase 2, set 3.
Door: `90.50.10.1400`. Passes: 4, all on `90.50.10.1403`.

## Goals

Goal 2. Show the board in the Workshop Manager.

Who holds each page. What step it is on. What is next.

## MVP

Face 01 on 1403: each row shows the page, the step, who claimed it, who holds the lock, and what is next. An empty log and an unreadable log each show a plain line.

Words: "claimed by" and "lock held by" (D152). The book-board line on pin `f8ae3863` already prints those words. Some help and release lines still say "holder". The view follows the board line. It does not edit those help lines. The return names the commit it was checked against.

## What must be done, and how

Wait until set 2 is closed and Prime has revoked that page-set.

Prime:

1. Init 1403 if it is not already init'd.
2. Proposed grant: `apps/wm/board/`. This pass may also touch a thin hook in `apps/wm/shell/` that only mounts the board. Name that file in the pack. Do not rewrite the shell.
3. Write faces 01, 04, and 06. Assign a new page-set on door 1400 whose only job page is 1403. Omit `--blanks`. Still pass a non-empty `--blank-paths` (`apps/wm/board/`). Note on face 06 that this set inits no blank.

Sub-lead, one pass at a time, each closed before the next draft:

1. `1403.05.01`. Draw one row per page from the log. Columns: page, title, step. Use wf's step rules. Cite the rule in the return (`src/status.rs` or `src/board.rs` on the tree you build against).
2. `1403.05.02`. Add "claimed by" and "lock held by". A missing claim prints "nobody". A missing lock prints "none".
3. `1403.05.03`. Add "next". The line matches wf's next-step sentence for that tail. Quote one example in the return.
4. `1403.05.04`. Empty root: one plain line, no table. Unreadable log: one plain line that says unreadable, and the other pages still show. Do not drop the whole board because one log is bad. `wf board` already keeps going. Match that.

Read only. No write to the log. No new lock file. No "holder" label.

## Acceptance tests

1. A fixture with one packed pass, one claimed pass, and one closed pass shows three rows. Steps differ. Claimed-by is "nobody" on the unclaimed rows.
2. A row with a lock shows the lock name under "lock held by".
3. The next line for a packed, unissued pass matches wf's own next line for that fixture.
4. Empty root: the plain empty line, and no fake row.
5. One broken log beside one good page: the good page still shows, and the broken one says unreadable.
6. The view's column headers are the D152 words. A search of the board screen does not find the label "holder".
7. Log files are unchanged after the tests.
8. Checker is not the builder. Prime closes all four passes.

## Decisions this relies on

- S2-D13. Goal 2, Matthew's words: who holds each page, what step it is on, and what is next.
- D152. "claimed by" and "lock held by". The relabel of wf's own print is a separate small pass. This view does not wait for that pass, and it does not edit the closed board code to do it.
- D85, S2-D12, t813u. Read from the log. Do not build the door lock in this set.
- D141, D153, D156, D157, D159.
- D161. Check `wf board` on the tree you were given. Say the commit in the return.

## Links

1403 needs 1402 and 1405. 1402 and 1405 need 1403 once this set starts, so add the return links on those pages (Prime, face 08) when 1403 exists.

1403 needs 1702, and 1702 will need 1403. Write 1403's side now. 1702's side is set 6.

## Stop

Stop when the four passes are closed and tests 4 and 5 are in the return. If wf's next-step sentence and this view disagree, the check fails. Do not change wf's sentence in this set.

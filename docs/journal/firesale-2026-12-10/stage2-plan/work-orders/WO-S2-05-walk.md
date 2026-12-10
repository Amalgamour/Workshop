# WO-S2-05 — Walk

Status: draft work order. Not a pack. wf issues packs. Nothing here opens, claims, or closes a pass.
Date: 10 Dec 2026. Author: Prima.
Plan: `docs/journal/firesale-2026-12-10/stage2-plan/PLAN.md` phase 2, set 5.
Door: `90.50.10.1400`. Passes: 3, all on `90.50.10.1406`.

## Goals

Show the four goals in one walk Matthew can follow.

This set adds no new screen. It ties the shell, the board, the sign-in, and the wf match into one path, and it records pass or fail for each goal.

## MVP

Face 01 on 1406: a written walk lets Matthew open the view, see the board, see the name, and see the wf match. The walk records pass or fail for each of the four goals.

## What must be done, and how

Wait until sets 2, 3, and 4 are closed, and the door 1400 page-set is revoked.

Prime:

1. Init 1406. Proposed grant: `apps/wm/walk/` for the written steps, and read-only use of the view. The pack must not edit board or sign-in behavior. If a step is wrong, the return says which earlier page is wrong. It does not patch that page inside this pass.
2. Write faces 01, 04, and 06. Assign a page-set whose only job page is 1406. Omit `--blanks`. Still pass a non-empty `--blank-paths` (`apps/wm/walk/`). Note on face 06 that this set inits no blank.
3. On 1401, add a face 06 note that the walk is the band's check against the master done-when. Prime writes that note. The sub-lead does not edit 1401.

Sub-lead:

1. `1406.05.01`. Write the steps in order. Open the local page. See a real title from the log. See the board columns. See the local name and the separate claim list. See the one field that matches `wf board`. Each step says what "pass" looks like.
2. `1406.05.02`. Make the steps followable by a person who was not in the build. Include the practice-root setup in one short list. Say the commit of wf that the match uses.
3. `1406.05.03`. Run the walk on the practice root. Write four lines, one per goal. Each line is pass or fail, plus one sentence. A fail stays a fail.

Update 1003's map only by a Prime face 08 note if a link was missing. Do not reopen 1003's closed pass for a wording tweak. If the map is wrong in a way that blocks a later set, ask for a new pass on 1003 (D157).

## Acceptance tests

1. A person who did not build 1402–1405 can follow the walk without asking the builder what a step means.
2. The walk has four result lines. The lines are goal 1, goal 2, goal 3, and goal 4.
3. Goal 4's line cites the field that was compared, and the wf commit.
4. The walk's return does not change `apps/wm/board/` or `apps/wm/signin/`.
5. Checker is not the builder. Prime closes.

## Decisions this relies on

- S2-D13. All four goals. The walk is how we see that the slice meets them.
- S2-D11. The stage is the start of the Workshop Manager, not the whole of Stage 7.
- D102. A packed pass, an MVP, and a promotion are three different things. This walk checks the MVP. It does not promote the view.
- D141, D156. The sub-lead brings the proof back. Prime closes.
- D157, D159.
- t828u. "Ready" in a pack means ready for building. The band stays "drafted". The walk does not call the band ready.

## Links

1406 needs 1402, 1403, 1404, and 1405. Each of those needs 1406 once this page exists. Prime writes the return links.

1406 needs 1704. Write 1406's side now.

1401's face 06 points at 1406. 1406's face 08 points at 1401.

## Stop

Stop when pass 3 is closed and the four lines are in the return. If a goal fails, the set is still returned. The fail is the result. Do not open a fix on another page from this work order.

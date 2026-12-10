# WO-S2-01 — Plan band

Status: draft work order. Not a pack. wf issues packs. Nothing here opens, claims, or closes a pass.
Date: 10 Dec 2026. Author: Prima.
Plan: `docs/journal/firesale-2026-12-10/stage2-plan/PLAN.md` phase 2, set 1.
Door: `90.50.10.1000`. Passes: 5.

## Goals

Put Stage 2's words on the plan band before any dev page is built.

A builder who opens this band can read the four goals, the page map, the open questions, and the two template field lists.

## MVP

All five face 01 lines from the plan, phase 1, for pages 1002, 1003, 1004, 1005, and 1006.

Each line is still a proposal until Matthew keeps it or changes it.

Done when the five passes are closed by Prime after a check, and the links in this order exist on both pages.

## What must be done, and how

Prime does these steps first. The sub-lead does not write face 01, face 04, or face 06.

1. Confirm Matthew has said Stage 2 passes may open. If he has not, stop. Leave this order as a draft.
2. Init `90.50.10.1000` and `90.50.10.1001` with `wf init-page`. Person: Matthew. Prime: Prima. Proposed grant for the doc pages: `docs/stage2/plan-notes/`. That folder is a proposal.
3. Write face 01 and face 04 on 1000 and 1001 from the plan's phase 1 lines. Face 04 says why, in Matthew's words from t832u: the stage works toward the Workshop Manager, with the board, the sign-in, and wf starting to connect.
4. Init 1002, 1003, 1004, 1005, and 1006 the same way.
5. Write each page's face 01 from phase 1. Write face 04 with the why for that page. Write a face 06 note that names this work order.
6. On door 1000, assign one page-set. Sub-lead: the Cursor run named for this set. Pages: the five job pages. Prime already init'd them, so omit `--blanks`. wf still requires a non-empty `--blank-paths`. Pass `docs/stage2/plan-notes/` and write on face 06 that this set inits no blank. Use `wf assign-set` on the door. One sub-lead name. This name is not also on door 1400 or door 1700.
7. The sub-lead drafts one pass per page, in this order: 1002, 1003, 1004, 1005, 1006. Each plan file states the goal, the face 01 line, and the done-when. The pass may add a short note under `docs/stage2/plan-notes/`. It does not change wf code. It does not change cores.
8. Prime packs and issues. The sub-lead claims and returns. A different person checks. Prime signs off and closes (D141).
9. Write face 08 links both ways, as listed below. Prime writes face 08.

If a typo does not stop the pass, note it on the return and go on (D157). If it stops the pass, return that pass and ask for a new one.

## Acceptance tests

1. `wf status` on 1002 shows the four goals, and each goal names a page from 1402 to 1406.
2. `wf show` on 1003 lists every page in plan phase 1 that is in the first queue. Each need has a needed-by on the other page.
3. 1004 holds only questions. It does not mark any question as decided.
4. 1005's field list is band role, band title, lead letters, state drafted, and the link to NN01. No extra field.
5. 1006's field list is one-line goal, done-when, lead, and `role: master` marked as a proposal.
6. Face 08 on each pair below cites the other page.
7. A checker who did not write the pass has a check entry on each pass.
8. No file under `src/` changed in these five returns.

## Decisions this relies on

- S2-D11, S2-D13. Four Workshop Manager goals. Matthew, 9 Dec 2026.
- S2-D2, Note 6. N0 is plan, specs, design, and docs.
- S2-D5. The register is templated. These pages hold the text. They do not seat the template book (D140).
- S2-D7. NN01 is the master frame. 1001 and 1006 say so.
- S2-D10, t813u. Framing first.
- D24. Face 01 is the law face. The MVP lives there.
- D32. Face 04 carries the why.
- D55. Links both ways.
- D141. Prime closes.
- D153, D156. The sub-lead works inside the assigned pages and comes back once.
- D157, D159. A non-blocking typo is noted. A check still happens.
- D111. Any note file lives in the repo, not in a book file by hand.

## Links

| Page | Needs | Needed by |
|---|---|---|
| 1000 | 1001 | 1001, and the job pages through the register list |
| 1001 | 1000, 1002, 1003, 1004 | those four |
| 1002 | 1001 | 1001, 1003 |
| 1003 | 1001, 1002 | 1001 |
| 1004 | 1001 | 1001 |
| 1005 | 1006 | 1006, 1408 (when that page exists) |
| 1006 | 1005 | 1005, 1408 |

1000's face 01 also names 1400 and 1700. That is a name, not a claim that those doors exist yet.

## Stop

Stop when the five passes are closed, or when a step needs a new ruling. Write the need as a four-part question. Do not pick the ruling here.

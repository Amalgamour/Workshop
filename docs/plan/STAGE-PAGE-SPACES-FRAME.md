# Frame: Stage 2+ page spaces

Prima frame for one Grok 4.5 cloud design pass.
Director rulings: Sat Nov 28, 2026 (Stage 2 start; Claude Q2; M5 noted only).
Pin: read from `origin/prima/build` at the start of the pass (fetch first).
This is a plan frame. Not a wf page. The agent does not create pages and does not run wf.

## Job

Write one design doc, `docs/spec/STAGE-PAGE-SPACES.md`, that proposes the page-space layout for Stage 2 and Stage 3, using the band template below.
Also write a short return note (path in Minimum deliverable).
Touch no other files.

## Director rulings (quote verbatim)

Stage start (his words):

> setup for stage two start stage two at 1000. We'll do stage 3 at 2000 and so on, Giving lots of room for each stage

Q2, the live wf build and the band template (his words):

> It should be page 0401, that is where the master plan page should be. If it's not then use 0400, but we want that design templated so when a workflow band is setup. It should be NN00 should be the reg of the work, NN01 should be the master authority, lead, frame of the work

M5 (note only; not this job): the 05 board is `05.00`. That conflicts with R9 (counted faces have no sentinels; counters run 01-98). Do not try to fix it. Mention the tension in one short line if the doc touches face 05, then leave it.

## How Stage 1 is laid out today

Read these and cite them. Do not silently change them.

Stage 1 is roadmap stage 1, "WF for daily use", one hundred-page band: **0400-0499**, on book `90.50.10`. Cite: `docs/design/STAGE-PLAN-90.50.10.md` (goal and door at the top; v5 lab band in section 13). Done-when and the page list live in that plan and in `docs/plan/STAGE1-STATUS-AND-SUBLEAD-2026-11-28.md`.

`PAGES.csv` is not on `prima/build`. It is on branch `returns`, path `labs/stage1-route/PAGES.csv` (read with `git show origin/returns:labs/stage1-route/PAGES.csv`). It lists 24 rows, 0403-0425 and 0498. Page 0426 is a live Stage 1 page but that CSV omits it.

What those pages are, today:

| Address | Role today |
| --- | --- |
| 0400 | Band head and door. The stage plan belongs on the door (t422). Face 01 lists the band by hand. The door drafts no job passes. |
| 0401 | Dropped. It repeated a job already closed at `90.50.00.0001`. Packed, never published. Folder kept as history. The address is never reused (R31: once an address is given a title, that pairing is fixed). Cite: `docs/review/RELEASE-CHECK-90.50.10.md` (0401 section); `docs/journal/2026-11-19-release-check-fixes-90.50.10.md`. |
| 0402 | Dropped. The address-guard job moved to 0403. Same rule: packed, unpublished, address never reused. |
| 0403-0426 | Job pages (some unused or held: 0405 work moved to 0416; 0410 unused / security parked; 0409 retire-a-page still open). See the status table and PAGES.csv for titles and state. |
| 0498 | MVP walkthrough (integration). Not started. |
| 0499 | Band continuation. Not a work page (`seqAddr.md` section 10, rule 6). |

Labs are in a **separate** band, **0700-0799**, so they can be reused across stages (t432u, plan section 13). Door 0700 lists the labs. Labs join work pages by written links, not by matching numbers (0701 is not automatically the lab for 0401).

SeqAddr band grammar (`docs/spec/seqAddr.md` §6, §6.1, and section 10 rule 4), as written today:

- Every band is 100 pages, `PP00-PP99`.
- The page ending in 00 is the band head (definition and contents). Rule 4 also calls it the band's door.
- Job pages sit on `NN01-NN98`.
- `PP99` is the continuation, not work.
- `0100-0999` are standard bands the kernel models.
- `1000-9998` is user space. A band there takes its role by name in its band head. `1000` is the first user band head (`docs/spec/workflow-loop.003.md` §2).

Draft workflow map in `workflow-loop.003.md` §2 (draft, not fully seated): 0300-0399 build (N3); 0400-0499 dev (N4); 0500-0599 jobs (N5); 0700-0799 labs (N7). Other hundreds in 0100-0999 are unassigned by that map.

Roadmap stage names (plan, `docs/design/ROADMAP-2026-11-18.md`): Stage 2 "Lock the door"; Stage 3 "First proof"; then Safe storage, Talk through the compute, The tools, The apps, The whole Workshop, Celebration. Stage 2 work itself was parked until the build is done (t432: "Yes, stage 2 waits until the build is done too"). This frame is only about **page numbers and band roles**, not about starting that work.

An older default for later stage numbers (plan Q12) was one D=4 band per thousand: Stage 2 at 1400, Stage 3 at 2400. **His new words supersede that default.** Do not keep 1400/2400 as if they were still the plan.

## Goals

1. Propose a band layout for **1000-1999** (Stage 2) and **2000-2999** (Stage 3) that gives "lots of room for each stage".
2. Template every workflow band as he ruled: **NN00** is the register of the work; **NN01** is the master authority, lead, and frame of the work.
3. Say what kind of work each 100-page band in those thousands holds, or mark it UNKNOWN.
4. Say how "and so on" applies to Stage 4 and later (for example Stage 4 at 3000), or mark that UNKNOWN.
5. Leave Stage 1 history honest. Do not retitle or reuse 0401 or 0402.

## Minimum deliverable

- `docs/spec/STAGE-PAGE-SPACES.md` on branch `cloud/stage-page-spaces`, with all of the sections below.
- `docs/spec/STAGE-PAGE-SPACES-RETURN.md`: a short return to Prima (commit SHA, GitHub link to the design doc, what you proposed, what you marked UNKNOWN, files touched).
- Every fact has a cite (file and section or line). Every guess is labelled UNKNOWN, not written as law.
- No other files changed. No pages created. No `wf` commands.

The design doc must contain:

1. **Band template.** What NN00 (register) holds, and what NN01 (master authority, lead, frame) holds. Where job pages sit in a new band (today's rule starts jobs at NN01; the new template puts the master plan on NN01 — say what you propose, and name the tension). What happens to the old words "door" and "band head".
2. **Stage 2 map (1000-1999).** A table of each hundred-page band (1000-1099, 1100-1199, …, 1900-1999): role, what work it holds, or UNKNOWN. Call out 1000 as register and 1001 as master plan if that is your reading of the template, or explain another reading.
3. **Stage 3 map (2000-2999).** The same shape, so the two stages match unless you have a cited reason they should differ.
4. **Later stages.** What "and so on" means (Stage 4 at 3000, Stage 5 at 4000, …), and when the numbers would run out, or UNKNOWN.
5. **Labs.** Do Stage 2+ labs stay in the shared 0700 band (t432u: reusable, about 30 labs for all stages), or does each stage get a lab band inside its thousand? Propose one answer, list the other, and mark what needs Matthew if you are not sure.
6. **Stage 1 fit.** Q2 wanted the master plan at 0401, "If it's not then use 0400". 0401 is already used and must not be reused. State that fact. Propose where Stage 1's register and master plan live under the new template (likely 0400 as the fallback), as a proposal plus any question for Matthew. Do not treat a retrofit of 0400-0499 as already done.
7. **Open questions.** A short list for Prima and Matthew. No invented rulings.

## May touch

- `docs/spec/STAGE-PAGE-SPACES.md` (create)
- `docs/spec/STAGE-PAGE-SPACES-RETURN.md` (create)

## Must not

- Create or edit wf pages, packs, prompts, logs, or tests.
- Run `wf`, pack, claim, return, check, close, or publish-pack.
- Edit any file already on `prima/build`.
- Push to `prima/build`, `returns`, `packs`, `main`, or any branch but `cloud/stage-page-spaces`.
- Force push, or merge into main.
- Print, copy, or commit a token, password, or key. If you find one, report where, not its value.
- Reuse or retitle 0401 or 0402.
- Resolve the M5 / R9 `05.00` conflict.
- Start Stage 2 work, or treat the roadmap Stage 2 parking as lifted.
- Fill empty bands with guessed jobs just to look complete. Empty room is allowed. "Lots of room" means do not pack the thousand tight.

## Read first (in this order)

1. This frame: `docs/plan/STAGE-PAGE-SPACES-FRAME.md` on `origin/prima/build`.
2. `docs/MASTER-DIRECTORY.md` (where branches and docs live).
3. `docs/design/STAGE-PLAN-90.50.10.md` (start, then section 13 on the lab band and old Q12).
4. `docs/plan/STAGE1-STATUS-AND-SUBLEAD-2026-11-28.md` (Stage 1 page table).
5. `git show origin/returns:labs/stage1-route/PAGES.csv`
6. `docs/spec/seqAddr.md` §6, §6.1, and section 10.
7. `docs/spec/workflow-loop.003.md` §2 (band map).
8. `docs/design/ROADMAP-2026-11-18.md` §3 (stage names). Note the later parked-Stage-2 note in that file.
9. `docs/review/RELEASE-CHECK-90.50.10.md` and `docs/journal/2026-11-19-release-check-fixes-90.50.10.md` (why 0401 and 0402 cannot be reused).

## Git

1. `git fetch origin`. Confirm a clean tree. If not, stop and report to Prima.
2. Branch from `origin/prima/build`: `cloud/stage-page-spaces`. If that branch already exists on origin, stop and report to Prima (do not overwrite it).
3. Write only the two files above.
4. Secret-scan both files (token, password, and key patterns). If a real secret is present, stop; do not commit it.
5. Stage by path only (never `git add -A`, never `git add .`, never `git commit -a`).
6. Commit with trailer `Model: Cursor-C (grok-4.5)`.
7. Push only to `origin HEAD:cloud/stage-page-spaces`. Never force. Never merge into main.

Security (verbatim): stage files by path only (never add -A/./commit -a). push only to the granted branch, never merge into main, never force push. never print, copy or commit a token/password/key; report where without its value.

## Stop if

- A file outside the two granted paths is needed.
- `cloud/stage-page-spaces` already exists on origin.
- You would create a page, run wf, or push to `prima/build`.
- A Matthew question arrives mid-pass.
- You would reuse 0401 or 0402, or guess a band's role instead of writing UNKNOWN.

## Return to Prima

Push the branch, then write the return note with: both commit SHAs, the full GitHub link to `docs/spec/STAGE-PAGE-SPACES.md` on `cloud/stage-page-spaces`, a plain account of the layout you proposed, and the UNKNOWN list. Do not close or sign off anything.

End of frame.

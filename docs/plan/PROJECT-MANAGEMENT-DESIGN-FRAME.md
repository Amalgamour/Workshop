# Frame: project management design

Prima frame for one Claude design pass.
Director ruling: Sat Nov 28, 2026 (t631u).
Pin: read from `origin/prima/build` at the start of the pass (fetch first).
This is a plan frame. Not a wf page. Claude does not create pages and does not run wf.

## Job

Write one design doc, `docs/spec/PROJECT-MANAGEMENT-DESIGN.md`, that proposes how we split a stage into big pieces, how those pieces wait or run together, how they split and remerge, and how a jobs board shows that.
Also write a short return note (path in Minimum deliverable).
Touch no other files.

This is design only. It does not start a wf page. It does not replace wf, the page board, or the sub-lead pyramid. It must fit those, not sit beside them as a second system.

## Director words (quote verbatim)

t631u, Sat Nov 28, 2026 (his words):

> We need to establish a project management design to our work.  I think we can give this to claude.  How we separate and merge portions of the project so they can divide and remerge as dependent or co-dependent of each other.
>
> So when we are working on a stage of work, what is the big pieces of it.  So we can see what pieces should work by themselves or when they need to wait.  So you can see the jobs board, what can run co-currently what is waiting. So we are moving effectively with our work.

## What already exists (read and cite; do not silently change)

A project-management survey and a stage-plan template already live in `docs/research/PM-DESIGN-2026-11-19.md` (t420). The Stage 1 plan used that template (`docs/design/STAGE-PLAN-90.50.10.md`). Matthew already answered the first PM questions in t422 (stage plan §2):

- The stage plan lives on the band door.
- A page's needs are written as links on both pages.
- Two pages may run at once when neither needs the other and they change no shared files. Shared reads are checked later.
- There is no cap on how many pages may be open at once (this overrides the research default of 3).
- A stage ends with the roadmap review step, then Matthew says go, hold, or redo.

`wf board` already exists as a read-only view of the log (`docs/design/WF-BOARD.md`; `docs/spec/WF-BOARD-AND-LOG-ORDER.md`). The page board columns today are Draft, Ready, Working, Waiting check, Checked, and Closed. The book board is one line per page. The log is the truth. A board is only a view.

The sub-lead pyramid (`docs/spec/WF-SUBLEAD-PYRAMID.md`; `docs/plan/SUB-LEADS.md`) already says how a lead page splits into child pages and how work returns up. A parent creates only the listed children. A child returns to its parent. The parent closes its children, and never its own page. A lead return must name close proof, or a written reason why a child is still open. The parent-child link is written in the log and shown on face 08.

New workflow bands use this template (Director Q2, and the Stage 2+ design): **NN00** is the register of the work; **NN01** is the master authority, lead, and frame. Stage 2 starts at 1000. Stage 3 starts at 2000. Cite `docs/spec/STAGE-PAGE-SPACES.md` on branch `cloud/stage-page-spaces` (fetch that branch; it is a proposal, not live). Stage 1 stays as it is: 0401 and 0402 are already used and must not be reused, so Stage 1's register and master plan fall back to 0400.

Today's SeqAddr rule still starts job pages at NN01 (`docs/spec/seqAddr.md` §10 rule 4). The new template puts the master plan on NN01, so new bands would start jobs at NN02. That tension is named in the Stage 2+ design. It is not yet law. Do not rewrite SeqAddr.

## Later Stage 1 rulings (after the status doc)

`docs/plan/STAGE1-STATUS-AND-SUBLEAD-2026-11-28.md` is the Stage 1 table and leftover order. These later words update it. Use the later words when they differ.

- **0407 grant (t628u).** Matthew said, of granting `tests/page_0407.rs`: "Yes we should unblock it and get it worked on". That unblocks packing **0423.05.04**. N1 and N2 still have defaults in the status doc.
- **Pin move (t628u).** He said the pin move is "good". Catch 14 still stands: workers run the pinned a823 wf, so a closed lockout is not yet live. Where the live pin is recorded (status Q2; default A is face 08 of door 0400) may still be open. Mark that UNKNOWN if you cannot cite a later ruling.
- **Three held packs, M2.** The packs are 0426.05.01, 0424.05.01, and 0418.05.01. First he said (t629u): "Ok for your old packs, here is what you do. You mark them as closed with why, then do the next pass for those passes." Then he ruled M2: "hold until the wf fix, then repack". The wf gap is catch 19: `wf draft` refuses a pass whose tail is not "closed", and "withdrawn" is not "closed", so withdraw-then-repack cannot run yet. After the fix lands: withdraw each pack with its why, then pack 05.02.
- **M1.** Yes: move 0426's Prime to Prima.
- **0409 (Q1)** is still open. He has not decided whether to retire a page, or keep 0409 on the route. Do not invent that answer.
- **M5.** The 05 board as `05.00` conflicts with R9 (counted faces run 01-98). Not resolved. Do not try to fix it here.

## Goals

1. Show how a stage is split into big pieces (work streams), not only into pages and passes.
2. Show how a piece declares its relation to another: independent, depends-on (it waits), or co-dependent (they must merge or integrate together).
3. Show how pieces split and later remerge: where the merge or integration step lives, and who checks it.
4. Show a jobs board that makes concurrency visible: running now, ready to run, waiting (and on what), and done.
5. Fit all of that onto wf pages, the NN00 / NN01 band template, and the sub-lead pyramid. No new parallel system.
6. Prove the design on Stage 1's real leftover work and real blockers, including the later rulings above.

## Minimum deliverable

- `docs/spec/PROJECT-MANAGEMENT-DESIGN.md` on branch `claude/project-management-design`, with all of the sections below.
- `docs/spec/PROJECT-MANAGEMENT-DESIGN-RETURN.md`: a short return to Prima (commit SHA, GitHub link to the design doc, what you proposed, what you marked UNKNOWN, files touched).
- Every fact has a cite (file and section or line). Every guess is labelled UNKNOWN, not written as law.
- No other files changed. No pages created. No `wf` commands.

The design doc must contain:

1. **Work streams.** How a stage is split into big pieces. What a work stream is, relative to a band, a page, a pass, and a sub-lead track. Who names the streams (proposal). Where that list lives (proposal: likely the NN01 master page, with the NN00 register pointing at it).
2. **Dependencies.** How a piece declares: independent; depends-on (waits, and on what); co-dependent (must merge or integrate together). Build on the t422 need-links and the independence test. Add co-dependence, which the Nov 19 survey did not name. Say how a need is written (face 08, both ways, unless you cite a better existing place). An unwritten need stays UNKNOWN and is not treated as independent.
3. **Split and remerge.** How a piece divides into child work, and how it comes back together. Where the merge or integration step lives (examples already in the repo: a lead return with child proof or an open-child reason; an integration page such as 0498; a "golden then move" page such as 0426). Who checks the merge (never the same worker who built it; axiom 9). What happens if one side of a co-dependent pair is late.
4. **Jobs board.** A view with at least these states: running now; ready to run; waiting (and on what); done. Say how this relates to today's `wf board` columns, and to the book board. The board must show what can run at the same time and what is blocked. The log stays the truth. The board does not become a second source of record. Say whether this is a new view of existing logs, a section on NN00 or NN01, an extension of `wf board`, or some mix, and mark anything not yet in wf as a proposal.
5. **Fit.** How this sits on wf pages, on the NN00 register / NN01 master template, and on the sub-lead pyramid. Stage 1 keeps 0400 as the fallback register and master. New stages follow 1000 / 2000 and NN00 / NN01. Do not invent a side spreadsheet, a second address scheme, or a board that is not backed by the log or a written page.
6. **Worked Stage 1 board.** Apply the design to Stage 1's real leftover work, using the status doc plus the later rulings in this frame. Include at least: the 0407 grant now given, so 0423.05.04 can be packed; the wf withdraw fix, then repack of 0426 / 0424 / 0418; the 0408 lab (0701 trial and 0408.05.02); the pin move past 0423; later pages toward 0498; and 0498 as the last MVP integration. Mark each piece running, ready, waiting (name the blocker), or done, as the cites allow. Mark anything unsure UNKNOWN. Do not invent page state.

## May touch

- `docs/spec/PROJECT-MANAGEMENT-DESIGN.md` (create)
- `docs/spec/PROJECT-MANAGEMENT-DESIGN-RETURN.md` (create)

## Must not

- Create or edit wf pages, packs, prompts, logs, or tests.
- Run `wf`, pack, claim, return, check, close, or publish-pack.
- Edit any file already on `prima/build`.
- Push to `prima/build`, `returns`, `packs`, `main`, or any branch but `claude/project-management-design`.
- Force push, or merge into main.
- Print, copy, or commit a token, password, or key. If you find one, report where, not its value.
- Reuse or retitle 0401 or 0402.
- Resolve M5 / R9 (`05.00`).
- Decide 0409 (Q1).
- Treat the Stage 2+ page-spaces design as already seated law.
- Redo the Nov 19 survey from scratch. Build on it.
- Invent a second jobs system beside wf pages and `wf board`.

## Read first (in this order)

1. This frame: `docs/plan/PROJECT-MANAGEMENT-DESIGN-FRAME.md` on `origin/prima/build`.
2. `docs/MASTER-DIRECTORY.md`.
3. `docs/research/PM-DESIGN-2026-11-19.md` (survey and template; do not redo it).
4. `docs/design/STAGE-PLAN-90.50.10.md` (start, §2 t422 answers, and the page list with needs / waits).
5. `docs/plan/STAGE1-STATUS-AND-SUBLEAD-2026-11-28.md` (then apply the later rulings in this frame).
6. `docs/spec/WF-SUBLEAD-PYRAMID.md`, `docs/plan/WF-SUBLEAD-BUILD-FRAME.md`, and `docs/plan/SUB-LEADS.md`.
7. `docs/plan/WORKER-ROSTER.md`.
8. `docs/plan/CODEX-SUBLEAD-FRAME-0701-LAB-0408.md` (frame shape, and the 0701 / 0408 lab).
9. `docs/spec/seqAddr.md` §6, §6.1, and section 10.
10. `docs/design/WF-BOARD.md` and `docs/spec/WF-BOARD-AND-LOG-ORDER.md`.
11. `docs/quality/CATCH-LOG.md` rows 14 and 19 (pin, and withdraw-then-repack).
12. Stage 2+ design: `git fetch origin cloud/stage-page-spaces` then `git show FETCH_HEAD:docs/spec/STAGE-PAGE-SPACES.md` (proposal only).

## Git

Workspace: `D:\Git\claude` on Matthew's PC.

1. `git fetch origin`. Confirm a clean tree. If not, stop and report to Prima.
2. Branch from `origin/prima/build`: `claude/project-management-design`. If that branch already exists on origin, stop and report to Prima (do not overwrite it).
3. Write only the two files above.
4. Secret-scan both files (token, password, and key patterns). If a real secret is present, stop; do not commit it.
5. Stage by path only (never `git add -A`, never `git add .`, never `git commit -a`).
6. Commit with the existing Claude trailer, not `Model: Claude`:

```
Builder: Claude

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
```

If the running model is not Opus 5.5, keep `Builder: Claude` and put the current model name in the same `Co-Authored-By` form.
7. Push only to `origin HEAD:claude/project-management-design`. Never force. Never merge into main.

Security (verbatim):

- "stage files by path only (never add -A/./commit -a)"
- "push only to the granted branch, never merge into main, never force push"
- "never print, copy or commit a token/password/key; report where without its value"

## Stop if

- A file outside the two granted paths is needed.
- `claude/project-management-design` already exists on origin.
- You would create a page, run wf, or push to `prima/build`.
- A Matthew question arrives mid-pass.
- You would invent page state, decide 0409, fix M5, or treat an unwritten need as independent.

## Return to Prima

Push the branch, then write the return note with: the commit SHA, the full GitHub link to `docs/spec/PROJECT-MANAGEMENT-DESIGN.md` on `claude/project-management-design`, a plain account of the design you proposed, the Stage 1 board in short, and the UNKNOWN list. Do not close or sign off anything.

## Claude prompt (paste as one block)

```
Builder: Claude (Matthew's PC, D:\Git\claude)

You are Claude under Prima. Design only. Do not run wf, create pages, or edit any file already on prima/build.

Read this frame end to end, then follow it:
https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/PROJECT-MANAGEMENT-DESIGN-FRAME.md

Workspace: D:\Git\claude. Fetch origin. Confirm a clean tree. Branch from origin/prima/build as claude/project-management-design. If that branch already exists on origin, stop and report to Prima. Do not check out prima/build to write.

Job: write docs/spec/PROJECT-MANAGEMENT-DESIGN.md and docs/spec/PROJECT-MANAGEMENT-DESIGN-RETURN.md. Touch no other files.

Cover the six frame sections: work streams; independent, depends-on, and co-dependent; split and remerge, with where the merge lives and who checks it; a jobs board of running now, ready, waiting and on what, and done; fit to wf pages, NN00/NN01, and the sub-lead pyramid, with no new parallel system; and a worked Stage 1 board from the leftover work and blockers in the frame. Cite every fact. Mark every guess UNKNOWN.

Security (verbatim): stage files by path only (never add -A/./commit -a). push only to the granted branch, never merge into main, never force push. never print, copy or commit a token/password/key; report where without its value.

Commit with trailer Builder: Claude and Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com> (or your current model in that same Co-Authored-By form). Push only to origin HEAD:claude/project-management-design. Never force. Never merge into main.

Return to Prima: commit SHA, the GitHub link to the design doc on that branch, and a plain account of what you proposed and what you marked UNKNOWN.

End.
```

End of frame.

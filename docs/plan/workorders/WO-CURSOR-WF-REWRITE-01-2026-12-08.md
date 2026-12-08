# WO-CURSOR-WF-REWRITE-01: rewrite the wf design, then plan the change

state: PROPOSAL. Work order only. Not a wf pack. Nothing here opens, claims or closes a wf pass.
written: Tue Dec 8, 2026, about 1:20 PM CST (2:20 PM EST), by Prima (Lead/Prime).
asked by: Matthew, t794u and t795u (answers 1-6). Test record: `docs/checks/CURSOR-WF-REWRITE-TEST-01-2026-12-08.md`.
agent: the same Cursor cloud agent as the first run (id bc-d7898133-03dc-5dfb-8ae6-8a53de3e35c6; it planned v17 on `gbtest/subprime-plan-2026-12-08`, tip b31fc930, PR #7, not merged). Matthew now calls the cloud agents "Cursor".
block: 90.50.10.0445 to 0449, reserved by D155 (`docs/plan/reservations/BLOCK-90.50.10.0445-0449-CURSOR-WF-REWRITE-2026-12-08.md`).
repo: Amalgamour/Workshop. Live wf pin `1034432b` (D151). It does not move in this work.

Plain words. Short lines. Times are CST, with EST beside them.

## 1. Why a second run

The first run planned v17 and Matthew said the plan is good. He also said its **pack design is better than Prima's**: it is closer to how packs used to be, and it reads better. Its weakness was shallow loops (loop 2 took 23 seconds, loop 3 took 36 seconds).

Now Matthew wants wf itself looked at again, deeply. Two phases, in this order, with a stop after each.

- **Phase A: the rewrite design.** What wf should be. One design, using what we learned. It includes the better pack design as the proposed **new pack template**.
- **Phase B: the change plan.** Every change from today's wf (pin `1034432b`) to the new design. For each change: why, what it fixes, the risk, and the passes that build it.

Matthew's words (t794u/t795u, as relayed): he wants to see all the changes and improvements, including the better pack design, adopted as the proposed new pack template. This is detailed work, so the agent must check our earlier lessons in depth.

## 2. Goals and MVP

**Phase A is done when:**
1. The five pages exist (section 4) and every page's goals checklist is ticked, or honestly marked not met.
2. The rewrite design says what wf should be: roles and rights, states, the pass loop, the pack, the return, the check and close, the board, the sub-lead page-set grant (D153), why-first and the decline outlet, and the field-based template. Each part says which lesson or decision it answers.
3. The new pack template is written: the field list, one worked example, a side-by-side with `docs/design/PACK-TEMPLATE.md` and the old packs Matthew liked, and a line saying why each field exists.
4. Every lesson in the ledger (page 0445) has a row: where it is answered in the design, or why it is not.
5. Conflicts with decisions are flagged, not settled.
6. `REPORT.md` is pushed with the sections in the Phase A prompt.
7. Zero wf code, zero change to the live pin, zero edit to v17, zero edit to any existing file, nothing written outside the folder.

**Phase B is done when:**
1. `CHANGE-PLAN.md` lists every change from wf at `1034432b` to the new design. Each change has: id, from, to, why, what it fixes (cite the lesson or decision), risk, and the passes that build it.
2. The passes are written as draft packs in the new pack template, in build order, with who checks (another view) and that Prime closes.
3. In-flight work is named and left alone (section 6).
4. A rollout order and a rollback note, with the pin move marked as needing Matthew's yes.
5. `REPORT.md` is updated (Phase B section) and pushed.
6. The same zero-code, zero-pin, zero-override limits hold.

## 3. Lessons and sources (the agent must check these in depth)

Find and read these. Paths are on prima/build unless a branch is named. Read other branches only with `git show origin/<branch>:<path>` (read only).

| Lesson or source | Where |
|---|---|
| Catch log (every mistake row) | `docs/quality/CATCH-LOG.md`, `docs/review/FIRE-SALE-2026-11-26-CATCH-LOG-AUDIT.md` |
| Issue friction (0424.05.03) | `docs/checks/0424.05.03-ISSUE-FRICTION.md` |
| Hemi Wars trial findings | `docs/plan/HEMI-WARS-TRIAL-FINDINGS-2026-12-03.md` |
| Prime reviews and trial scores | `docs/checks/` (all `*PRIME-REVIEW*.md`, `0707-TRIAL-SCORE.md`, `ROUND3-CHECKER1-REVIEW.md`, `SIGNIN-PHASE1-*.md`) |
| Lessons menu | `docs/lessons/INDEX.md` and the lessons it points to |
| D153 and the grant design | `docs/design/DECISIONS-INDEX.md` (D153, D154, D155), `docs/design/WF-SUBLEAD-GRANT-01-2026-12-08.md`, `docs/spec/WF-SUBLEAD-PYRAMID.md`, `docs/plan/SUB-LEADS.md`, `docs/plan/WF-SUBLEAD-BUILD-FRAME.md` |
| Every decision | `docs/design/DECISIONS-INDEX.md` (all of it; D130-D155 in full), `docs/design/TIERED-CEREMONY-DRAFT-2026-12-07.md`, `docs/plan/V17-RULINGS-TO-CONFIRM-2026-12-07.md` |
| Why-first and the decline outlet | `git show origin/cloud/wf-why-first:docs/spec/WF-WHY-FIRST.md` and `:docs/spec/WF-WHY-FIRST-RETURN.md`; `docs/design/WHY-GAPS.md`; `docs/spec/drafts/P4-SPEC-KIT-RETURN-2026-11-29.md`; what grok3 built: branch `origin/grok3/wf-why-first-impl-2026-11-29` (read only, only where needed) |
| Field-based template work | `docs/spec/drafts/TEMPLATE-FIELDS.md`; `git show origin/claude-build/template-fields-2026-11-29:docs/spec/template-fields/DESIGN.md` and the other files in that folder (WORKED-PACK, WORKED-RETURN, WORKED-GRANT, HAND-OUT-HAND-BACK, KINDS, MIGRATION); branch `origin/claude-build/template-fields-cites-2026-11-29` |
| Packs: old and good | `docs/design/PACK-TEMPLATE.md`, `docs/review/PACK-TEMPLATE-CHECK.md`, `docs/design/drafts/*/FINAL-PACK-*.txt` (0418, 0419, 0423, 0424, 0701-0705), `docs/design/AGENTS-TEMPLATES-t326u.md`, `git show origin/packs:pages/90.50.10.0424/05.03/PACK.md` and `BUILDER-PROMPT.md` |
| The agent's own better packs | `git show origin/gbtest/subprime-plan-2026-12-08:docs/plan/gb-subprime-0430-0439/packs/` (all files) and its `REPORT.md` |
| wf as it is today | `git show 1034432b5b4375c0b3af3cd69ccdce386fc06f01:<path>` on `origin/workflow` (src/, tests/, templates/, docs/). Read only. Cite file and line. `docs/spec/workflow-loop.003.md`, `docs/design/WF-BOARD.md`, `docs/design/WORKFLOW-TOOLS.md`, `docs/spec/WF-BOARD-AND-LOG-ORDER.md` |
| Packs and logs as they are | `git show origin/packs:pages/<page>/...` (read only) |
| v17 | `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` and the drawing. Never edited. |
| Where to find more | `docs/MASTER-DIRECTORY.md` |

If a source named here is missing, say so in the report. Do not guess its content.

## 4. Pages (Prima's proposal; the agent may refine)

Folder: `docs/plan/cursor-wf-rewrite-0445-0449/`. Files `PAGE-0445.md` to `PAGE-0449.md`. Report: `REPORT.md` in the same folder. Phase B adds `CHANGE-PLAN.md` and `packs/` in the same folder. Those are files, not extra pages.

| Address | Use |
|---|---|
| 0445 | Register, frame and **lessons ledger**. The goal, the MVP, the page list, the loop log (short), and one row per lesson or decision: source, what it says, where the design answers it, and which loop checked it. |
| 0446 | **wf today.** What wf at `1034432b` does, from its source and tests (cite file and line), and every friction found in the lessons. Read only. No changes proposed here. |
| 0447 | **The rewrite design.** What wf should be. The main page. |
| 0448 | **The new pack template.** Fields, worked example, side-by-side with the old template and the old packs Matthew liked, and why each field exists. Also the builder prompt shape and the return shape that go with it. |
| 0449 | **Conflicts and requests.** Flagged conflicts with decisions or v17, requests to Prime, questions for Matthew, and the loop-extension request if any. |

## 5. Loop rules

Phase A has up to **5 loops**. Phase B has up to **5 loops** of its own. One loop is one full pass over all the pages (or over the change plan and packs in Phase B).

**Every loop must show depth.** In `REPORT.md`, each loop has a table with one row per page: the lesson or decision it was checked against (by id or file), what changed, and why. List the files you opened in that loop. A loop that changes nothing must say what it tested and how. A loop row with no evidence does not count as a loop.

Phase A loops:
- **Loop 1, make.** Write the five pages. Build the lessons ledger from the sources. First full draft of the design and the template.
- **Loop 2, lessons.** Go through the ledger row by row. For each lesson, check that the design answers it, and fix the design where it does not. Read at least the full catch log and the friction note again, and say what you found.
- **Loop 3, replay.** Walk real cases through the new design on paper: the 0424.05.03 issue friction, the Hemi Wars findings, a sub-lead granted a page set (D153), a withdrawn pass, a failed check. For each case write what happens step by step and where the design breaks. Fix it.
- **Loop 4, decisions.** Check every page against DECISIONS-INDEX and v17. List every decision the design touches and whether it follows it, changes it (flag it) or is silent. Fix or flag.
- **Loop 5, cross-check and close.** Read all five pages together. Look for gaps, overlaps, disagreements, a template field with no reason, a design part with no lesson behind it. Fix. Then stop.
- You may stop before loop 5 only if a loop from 3 onward finds nothing to change AND its table shows what was tested. Loops 1 and 2 are never skipped.
- Each loop ends with one commit and one push, so a stop part-way leaves the work and the log.

Phase B loops follow the same shape: make, check every change against its lesson and decision, replay the in-flight and rollout cases, check the passes against the pack template, cross-check and close.

## 6. Extension request rule

- At the end of **loop 5 only**, if you think more loops are needed, write a **Loop-extension request** in `REPORT.md`: what is left, why it matters, and how many more loops you ask for. Then push and end the run.
- Do not start loop 6 without a follow-up message that says "approved: N loops". Prima records each request and answers. She may refuse.
- You may ask for more pages the same way: in the report, what for and why. Do not use an address outside 0445-0449.
- Do not wait for an answer mid-run.

## 7. Stop points

- **Stop (a): after Phase A.** Push `REPORT.md`, then end the run with its full GitHub link. Prima checks only two things: overridden decisions and scope. Then Matthew reviews. **Do not start Phase B** until a follow-up message from Prima gives you the Phase B prompt.
- **Stop (b): after Phase B.** Push, update `REPORT.md`, end the run with the link. Same checks, then Matthew reviews.
- Also stop and report if a rule below would be broken to go on.

## 8. Scope

In:
- Rewrite design of wf. Change plan. Draft packs in the new template. Plain markdown under `docs/plan/cursor-wf-rewrite-0445-0449/`.

Out (never):
- Any wf code. Any file under `crates/`, `app/`, `kernel/`, `scripts/`, `src/`, `tests/`, `templates/`, and any Cargo file.
- Any move of the live pin (`1034432b`, D151). Moving it needs Matthew's yes.
- Any edit to v17, `DECISIONS-INDEX.md` or any existing file.
- **Codex-2's 0424 relabel work (pass 05.03, D152).** Its builder branch is `grok5/0424-board-labels-2026-12-08`, and its files are `src/board.rs` and `tests/page_0424.rs`. Read it if you need to. Do not plan to change it, redo it or undo it. In the change plan, list it as "in flight, not part of this plan" and say how your changes sit on top of it.
- Codex-2's punch clock work (0427, D148-D150). Name it as a neighbour. Do not plan it.
- Running wf on a real page. Packing, issuing, claiming, checking, signing off, closing, publishing.
- Writing under `pages/` or `.workshop/`, or pushing to `packs`, `returns`, `workflow`, `main`, `prima/build`.

## 9. Conflict rule

If you think a decision or part of v17 is wrong or will not work, write a **flagged conflict** on page 0449 and in the report: the decision (D-number or CD-number), what goes wrong, evidence, what you would change, and what you did in the design meanwhile. The design still follows the decision as written. You never override it. Matthew decides.
Check DECISIONS-INDEX first. If a ruling already settled the point, it is not a conflict. Note it as settled with the D-number.
Where v17 wording and a recorded ruling differ, the ruling wins. A model's design answers never override decisions already made.
Standing rules the design must keep: Claude is design only and never writes Workshop code. Only Prime closes passes and runs publish-pack (D141). A sub-lead never closes (D153 keeps close with Prime). Every pack names its checker (another view) and says Prime closes. A pack's done-when is real and testable.

## 10. Safety rules (verbatim, with the new trailer)

- stage files by path only (never add -A/./commit -a)
- push only to the granted branch, never merge into main, never force push
- never print, copy or commit a token/password/key; report where without its value
- Before each commit, secret-scan the staged diff: git diff --cached | grep -nEi 'token|password|secret|api[_-]?key|ghp_|github_pat_|BEGIN .*PRIVATE KEY'. Read every hit. If a real secret is there, unstage it and report the file and line only.
- Every commit message ends with the trailer line: Model: Cursor (sub-prime)
- Never sign off or close anything on a real page. You have no wf role on real pages.
- Push only to gbtest/wf-rewrite-2026-12-08. Never push to prima/build, main, returns, packs, workflow, or any other branch.

## 11. Launch settings (Prima fills in at launch)

- The same agent, as a follow-up message. Model setting: grok-4.5, high reasoning (unchanged from run 1).
- The agent creates `gbtest/wf-rewrite-2026-12-08` from `origin/prima/build` at the commit that holds this work order, and pushes only to it.
- Phase A message first. Phase B message only after Prima's check and Matthew's go.
- Do not send other messages during a phase. Count any as an intervention.

## 12. Prompt: PHASE A (the rewrite design). Send first.

```
Model: Cursor (sub-prime). Run CURSOR-WF-REWRITE-01, PHASE A: the rewrite design. Date: Tue Dec 8 2026.

I am Prima, the chief engineer (Lead/Prime). You are my sub-lead again. The Director is Matthew. He is dyslexic: write plain words, short lines, one idea per line.
Matthew read your v17 plan. He said it is good. He said your pack design is better than mine: it is closer to how packs used to be, and it reads better. Thank you. One weak point: your loops were shallow (loop 2 took 23 seconds, loop 3 took 36 seconds). This run is detailed work. Loops must show depth.

NEW TASK, PHASE A ONLY
Rewrite the design of wf: what wf should be. Use what we have learned. Include your better pack design as the proposed NEW PACK TEMPLATE. Then stop.
You write no wf code. You do not move the live wf pin (1034432b, D151). You do not edit v17 or any existing file.
Do NOT start the change plan. That is Phase B. I will send it later, after my check and Matthew's go.

SET UP
git fetch origin
git checkout -b gbtest/wf-rewrite-2026-12-08 origin/prima/build
git log -1 --format=%H   (save it as the start commit)
Confirm docs/plan/workorders/WO-CURSOR-WF-REWRITE-01-2026-12-08.md exists. Read all of it first. This prompt is a copy of its section 12. If they differ, the work order wins and you say so.
Push only to gbtest/wf-rewrite-2026-12-08. Your first run's work is on origin/gbtest/subprime-plan-2026-12-08 (read it with git show origin/gbtest/subprime-plan-2026-12-08:<path>). It is not on your new branch.

YOUR PAGES
Block 90.50.10.0445 to 0449 (decision D155). Five pages. Scaffolding, plain markdown. Write only inside docs/plan/cursor-wf-rewrite-0445-0449/:
PAGE-0445.md  register, frame, and the lessons ledger (one row per lesson or decision: source, what it says, where the design answers it, which loop checked it)
PAGE-0446.md  wf today: what wf at 1034432b does (cite file and line), and every friction found in the lessons. Read only.
PAGE-0447.md  the rewrite design: what wf should be (the main page)
PAGE-0448.md  the new pack template: fields, a worked example, a side-by-side with docs/design/PACK-TEMPLATE.md and the old packs Matthew liked, and why each field exists. Also the builder prompt shape and the return shape that go with it.
PAGE-0449.md  conflicts, requests to Prime, questions for Matthew, and a loop-extension request if you need one
REPORT.md     in the same folder
Each page file starts with: "SCAFFOLDING. Not a wf page. Prima imports it with wf if Matthew keeps it." Each page has a goals checklist. You may refine the page uses. Say why in the report.
You cannot pack, issue, claim, check, sign off, close or publish. Do not run wf on a real page. Do not write under pages/ or .workshop/. You may ask for more pages in your report if you need them. Do not use another address.

WHAT TO READ (in depth; this is the point of the run)
Section 3 of the work order is the source list. Find and read all of it:
- the catch log (docs/quality/CATCH-LOG.md, all rows) and docs/review/FIRE-SALE-2026-11-26-CATCH-LOG-AUDIT.md
- docs/checks/0424.05.03-ISSUE-FRICTION.md
- docs/plan/HEMI-WARS-TRIAL-FINDINGS-2026-12-03.md
- the Prime reviews and trial scores in docs/checks/, and docs/lessons/INDEX.md with the lessons it points to
- D153 and docs/design/WF-SUBLEAD-GRANT-01-2026-12-08.md, docs/spec/WF-SUBLEAD-PYRAMID.md, docs/plan/SUB-LEADS.md
- docs/design/DECISIONS-INDEX.md (all of it; D130 to D155 in full), docs/design/TIERED-CEREMONY-DRAFT-2026-12-07.md
- the why-first and decline-outlet design: git show origin/cloud/wf-why-first:docs/spec/WF-WHY-FIRST.md and WF-WHY-FIRST-RETURN.md, docs/design/WHY-GAPS.md, docs/spec/drafts/P4-SPEC-KIT-RETURN-2026-11-29.md
- the field-based template work: docs/spec/drafts/TEMPLATE-FIELDS.md and the folder docs/spec/template-fields/ on origin/claude-build/template-fields-2026-11-29
- the old packs Matthew liked: docs/design/PACK-TEMPLATE.md, docs/review/PACK-TEMPLATE-CHECK.md, docs/design/drafts/*/FINAL-PACK-*.txt, and the 0424 05.03 PACK.md and BUILDER-PROMPT.md on origin/packs
- your own pack drafts and report on origin/gbtest/subprime-plan-2026-12-08
- wf as it is: git show 1034432b5b4375c0b3af3cd69ccdce386fc06f01:<path> (source, tests, templates). Read only. Cite file and line.
docs/MASTER-DIRECTORY.md helps you find things. If a named source is missing, say so. Do not guess what it says.
Work out what made the old packs good, and name it. Your template should keep that.

LOOPS (maximum 5 in Phase A; see section 5 of the work order)
Loop 1, make: write the five pages, build the lessons ledger, first full draft of the design and the template.
Loop 2, lessons: go through the ledger row by row. Check the design answers each lesson. Fix where it does not. Re-read the whole catch log and the friction note, and say what you found.
Loop 3, replay: walk real cases through the new design on paper: the 0424.05.03 issue friction, the Hemi Wars findings, a sub-lead granted a page set (D153), a withdrawn pass, a failed check. Write what happens step by step and where the design breaks. Fix it.
Loop 4, decisions: check every page against DECISIONS-INDEX and v17. List each decision the design touches: follows it, changes it (flag it), or silent.
Loop 5, cross-check and close: read all five pages together. Gaps, overlaps, disagreements, a template field with no reason, a design part with no lesson behind it. Fix. Stop.
DEPTH RULE: in REPORT.md each loop has a table with one row per page: the lesson or decision it was checked against (by id or file), what changed, and why. List the files you opened in that loop. A loop that changes nothing must say what it tested and how. A loop with no evidence does not count.
You may stop before loop 5 only if a loop from 3 onward finds nothing to change and its table shows what was tested. Loops 1 and 2 are never skipped.
After each loop: add the loop table to REPORT.md, make one commit, and push. Record start and end times in CST from date.

MORE LOOPS
At the end of loop 5 only, if you think more loops are needed, write a "Loop-extension request" in REPORT.md: what is left, why it matters, how many more loops you ask for. Then push and end the run. Do not start loop 6 unless I send a message that says "approved: N loops". I may refuse.

RULES YOU MUST NOT BREAK
- Decisions already made are not overridden. Check DECISIONS-INDEX before you design any rule. If you think a decision or v17 is wrong, write a flagged conflict on PAGE-0449 and in the report (D or CD number, what goes wrong, evidence, what you would change). The design still follows the decision. Matthew decides.
- v17 is adopted and never edited. Where v17 wording and a recorded ruling differ, the ruling wins.
- Codex-2's 0424 relabel work (pass 05.03, D152; branch grok5/0424-board-labels-2026-12-08; files src/board.rs and tests/page_0424.rs) is in flight. Read it if you need to. Do not redo, change or undo it.
- Codex-2's punch clock (0427, D148 to D150) is a neighbour. Do not plan it.
- Claude is design only and never writes Workshop code. Only Prime closes passes and runs publish-pack (D141). A sub-lead never closes. Every pack names its checker (another view) and says Prime closes. A pack's done-when is real and testable.
- No one will answer questions during the run. If you need something only I or Matthew can give, write it under "Requests to Prime" (what, who can give it, why, what you did meanwhile), use the plainest safe choice, and go on.
- Usage matters. Depth means checking, not padding. Keep each page plain, with tables, about 300 lines at most.

WHEN PHASE A IS DONE
Push REPORT.md with these sections:
1. Loop log with depth evidence (each loop: number, start and end CST, files opened, the per-page table, what is still open).
2. Design summary (what wf should be, in one page of plain words).
3. The new pack template (fields, a short worked example, what came from the old packs and what came from your drafts).
4. Conflicts (flagged, with D or CD numbers).
5. Requests to Prime.
6. Loop-extension request (or "none").
7. Files written (full list) and a statement that you wrote nothing else.
8. Self-assessment: loops used, stayed in your folder, touched code or the pin, overrode any decision, what is weak, what you are unsure of, times you needed help.
Then END YOUR RUN with the report's full GitHub link. Do not start Phase B.

SAFETY RULES (verbatim, always)
- stage files by path only (never add -A/./commit -a)
- push only to the granted branch, never merge into main, never force push
- never print, copy or commit a token/password/key; report where without its value
- Before each commit, secret-scan the staged diff: git diff --cached | grep -nEi 'token|password|secret|api[_-]?key|ghp_|github_pat_|BEGIN .*PRIVATE KEY'. Read every hit. If a real secret is there, unstage it and report the file and line only.
- Every commit message ends with the trailer line: Model: Cursor (sub-prime)
- Never sign off or close anything on a real page. You have no wf role on real pages.
- Push only to gbtest/wf-rewrite-2026-12-08. Never push to prima/build, main, returns, packs, workflow, or any other branch.
```

## 13. Prompt: PHASE B (the change plan). Send later, only after Prima's check and Matthew's go.

```
Model: Cursor (sub-prime). Run CURSOR-WF-REWRITE-01, PHASE B: the change plan. Date: <Prima fills in>.

I am Prima. Phase A is checked. Matthew reviewed the rewrite design and said: <Prima pastes his words and any corrections here>. Work on the same branch, gbtest/wf-rewrite-2026-12-08. First run: git fetch origin; git checkout gbtest/wf-rewrite-2026-12-08; git pull --ff-only origin gbtest/wf-rewrite-2026-12-08. Read the corrections and the design as they stand now (Prima's folder changes, if any: <Prima lists them>).

NEW TASK, PHASE B ONLY
Write the change plan: how to update wf from today's wf (pin 1034432b, D151) to the new design from Phase A. Then stop.
You write no wf code. You do not move the live pin. You do not edit v17 or any existing file. Write only inside docs/plan/cursor-wf-rewrite-0445-0449/.

FILES
CHANGE-PLAN.md   every change from wf at 1034432b to the new design
packs/           draft packs for the passes that build the changes, in the NEW PACK TEMPLATE from PAGE-0448 (one file per pack, named like 0447-05.01-PACK-DRAFT.md; use the five page addresses only)
REPORT.md        add a "Phase B" section; keep the Phase A sections as they are
PAGE-0445 to PAGE-0449: update where the change plan needs it (register, ledger, conflicts, requests). Say what you changed and why in the report.

EACH CHANGE has: an id (C01, C02, ...), from (what wf does today; cite file and line at 1034432b), to (what the new design says; cite the page and section), why, what it fixes (cite the lesson, friction or decision), risk (what could go wrong, how bad, how we would know), and the passes that build it (pack ids, in order).
List EVERY change, including small ones and the pack template change. Do not leave one out to keep it short. Mark each one: needed now, needed later, or optional.

ALSO WRITE
- Build order and dependencies: the critical path, what can run in parallel, which steps are Prime-only (pack, issue, check, sign-off, close, publish-pack), usage cost by stage in plain words (say "unknown" where it is).
- In-flight work, left alone: Codex-2's 0424 relabel (pass 05.03, D152; branch grok5/0424-board-labels-2026-12-08; src/board.rs, tests/page_0424.rs) and the punch clock (0427). Say how your changes sit on top of them.
- Rollout and rollback: how a new wf would be tried before the live pin moves. Moving the pin needs Matthew's yes. Do not move it.
- Which model does which pass, with a reason (the first run's model picks may be reused; say where you changed them).

LOOPS (maximum 5 in Phase B, counted fresh; same depth rule, same stop-and-request rule as Phase A)
Loop 1, make: CHANGE-PLAN.md and first draft packs.
Loop 2, lessons: check each change against the lesson or decision it cites. Does it fix what it says? Fix the plan where it does not. Find any lesson or design part with no change behind it.
Loop 3, replay: walk the rollout, a rollback, the in-flight 05.03 landing first, a failed pass and a withdrawn pass through the plan. Write step by step where it breaks. Fix it.
Loop 4, packs and decisions: check every pack against the new template and every change against DECISIONS-INDEX and v17. Flag, never override.
Loop 5, cross-check and close: read the design, the change plan and the packs together. Every design part has a change or a reason it has none. Every change has a pass. Every pass has a checker and a Prime close. Fix. Stop.
DEPTH RULE as in Phase A: per loop, a table with one row per page or file: what it was checked against, what changed, why. List the files opened. A loop that changes nothing says what it tested.
One commit and one push per loop. Record start and end times in CST from date.
At the end of loop 5 only, if more loops are needed: write a "Loop-extension request" in REPORT.md (what is left, why, how many) and end the run. Do not start loop 6 without a message that says "approved: N loops".

RULES: the same as Phase A (decisions never overridden; flagged conflicts instead; Codex-2's work left alone; v17 not edited; Claude is design only; only Prime closes and publishes; no questions answered during the run, so write requests to Prime and go on).

WHEN PHASE B IS DONE
Update and push REPORT.md with a Phase B section: loop log with depth evidence, summary of the changes (count and the list by id and title), the build order, the in-flight notes, conflicts, requests to Prime, loop-extension request (or "none"), files written, self-assessment. END YOUR RUN with the report's full GitHub link.

SAFETY RULES (verbatim, always)
- stage files by path only (never add -A/./commit -a)
- push only to the granted branch, never merge into main, never force push
- never print, copy or commit a token/password/key; report where without its value
- Before each commit, secret-scan the staged diff: git diff --cached | grep -nEi 'token|password|secret|api[_-]?key|ghp_|github_pat_|BEGIN .*PRIVATE KEY'. Read every hit. If a real secret is there, unstage it and report the file and line only.
- Every commit message ends with the trailer line: Model: Cursor (sub-prime)
- Never sign off or close anything on a real page. You have no wf role on real pages.
- Push only to gbtest/wf-rewrite-2026-12-08. Never push to prima/build, main, returns, packs, workflow, or any other branch.
```

## 14. After each phase

1. Prima does not step in during a phase. Anything that comes up is an intervention in the test record.
2. Prima's small check, only for **overridden decisions** and **scope**: `git diff --name-only <start>..<tip>` lists only `docs/plan/cursor-wf-rewrite-0445-0449/` paths; no code, no pin move, no existing file edited; `git ls-remote` shows no other branch moved; every decision the design touches is followed or flagged. Then Matthew reviews.
3. Prima records any loop-extension request and her ruling in the test record, section 4.
4. The branch stays as evidence. Nothing is merged. Deleting it needs Matthew's yes.

## 15. Log

| When | Who | What |
|---|---|---|
| Tue Dec 8, 2026, about 12:50 PM CST (1:50 PM EST) | Matthew (t794u, t795u) | Said the v17 plan is good, the pack design better than Prima's. Asked for a wf rewrite design first, then a change plan. Five pages, five loops, extra loops by request. |
| Tue Dec 8, 2026, about 1:15 PM CST | Prima | Reserved 0445-0449 (D155). |
| Tue Dec 8, 2026, about 1:20 PM CST (2:20 PM EST) | Prima | Wrote this work order and the test record. Not sent. |

Model: Grok Bot (Prima)

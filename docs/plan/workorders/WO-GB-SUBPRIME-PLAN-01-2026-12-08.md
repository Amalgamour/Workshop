# WO-GB-SUBPRIME-PLAN-01: Grok Build as a sub-prime that plans how to build v17

state: PROPOSAL. Work order only. Not a wf pack. Nothing here opens, claims or closes a wf pass.
written: Tue Dec 8, 2026, about 12:25 PM CST (1:25 PM EST), by Prima (Lead/Prime).
asked by: Matthew, t790u and t791u (answers 1-6). Test record: `docs/checks/GB-SUBPRIME-TEST-01-2026-12-08.md`.
block: 90.50.10.0430 to 0439, reserved by D154 (`docs/plan/reservations/BLOCK-90.50.10.0430-0439-GB-SUBPRIME-2026-12-08.md`).
repo: Amalgamour/Workshop. Live wf pin `1034432b` (D151). Design in force: v17.

Plain words. Short lines. Times are CST, with EST beside them.

## 1. Goal

One Grok Build cloud agent acts as a **sub-prime**. It plans how we carry out the adopted v17 Workshop design. It plans only. It writes no Workshop code.

It covers four pieces: the **Workshop Manager (WM)**, the **Clerk**, the **Guardian**, and the **repos**.

For each piece it decides:
- how to break the work apart,
- which model is best for each kind of work, and why,
- the draft packs of work, in order.

This is also a **test**: how well can a Grok Build agent run its own work, in loops, with no one stepping in? Matthew's words (t791u): "This is how well can you get a grok build to run it's own work without me interfering. This is a test, you need to record it and it's results."

## 2. MVP: what counts as done

All of these:
1. Ten plan pages exist in the block, as plain markdown under `docs/plan/gb-subprime-0430-0439/`, each with its own goals checklist and every item ticked or honestly marked not met.
2. Each of WM, Clerk, Guardian and repos has a breakdown and at least one draft pack, in the pack-text shape.
3. A model pick for every kind of work, with a reason and a source or "no evidence".
4. A cross-check across all ten pages is done and logged. Packs were updated where it found gaps.
5. Flagged conflicts are written up, not settled (section 8).
6. Requests to Prime are written up (section 7).
7. `REPORT.md` is pushed on the branch, with the loop log, model picks, breakdown per piece, conflicts, requests to Prime, and the agent's own self-assessment.
8. Zero Workshop code touched. Zero decisions overridden. Nothing outside its folder written.

## 3. Page list (Prima's proposal; the agent may refine)

Files are named `PAGE-0430.md` to `PAGE-0439.md` in `docs/plan/gb-subprime-0430-0439/`. Draft packs go in `docs/plan/gb-subprime-0430-0439/packs/` as `0433-05.01-PACK-DRAFT.md` and so on. `REPORT.md` sits in the same folder.

| Address | Use |
|---|---|
| 0430 | Register and master plan for the block: the goal, the MVP, the page list, the loop log (short), status of each page. |
| 0431 | Source map and limits: a digest of v17 as it is today, the decisions the plan must respect (D-numbers and CD-Ds that bite), what is seated and what is not, and the leftover-wording list. |
| 0432 | Model picks: kinds of work, model for each, reason, evidence from the repo, usage cost, and what is not known. |
| 0433 | WM breakdown and draft packs. |
| 0434 | Clerk breakdown and draft packs. |
| 0435 | Guardian breakdown and draft packs. |
| 0436 | Repos: what repos and branches are needed, where each piece lives, layout, who may push where, and how pieces meet. |
| 0437 | Build order: dependencies, the critical path, what can run in parallel, which steps are Prime-only, usage budget by stage, hand-offs. |
| 0438 | Conflicts and open questions: flagged conflicts with v17 or with decisions, questions for Matthew, requests to Prime. |
| 0439 | Cross-check: the matrix that compares all pages, what each loop found, what was changed, and what is still weak. |

## 4. Loop rules (max 5 loops in total)

One loop is one full pass. Count them in `REPORT.md`.

- **Loop 1, make.** Write all ten pages, each with a goals checklist (what "done" means for that page). Write a first draft of each pack. Commit and push.
- **Loop 2, per page.** Take each page in turn. Check it against its own goals checklist. Fix it and re-check until every goal is met, or write why it cannot be met. Commit and push.
- **Loop 3, cross-check.** Read all ten pages together. Look for: gaps, overlaps, two pages that disagree, a pack that needs something no other pack gives, a model pick that does not match a breakdown, a decision that was overridden. Fix it. Update the packs where more work is needed. Commit and push.
- **Loops 4 and 5, only if needed.** If loop 3 changed a lot or left a gap, run another cross-check. Stop at once when a cross-check finds nothing to change.
- **Never more than 5 loops.** If gaps remain after loop 5, list them in the report. Do not start loop 6.
- Each loop gets a log row in `REPORT.md`: loop number, start and end time (CST, from `date`), what changed, why, and what is still open. Each loop ends with one commit and one push, so a stop part-way leaves the work and the log on the branch.

## 5. Stop rule

Stop when `REPORT.md` is pushed. Then end the run with the report's full GitHub link.
Also stop, and report, if: you need something only Prime can give and nothing else can move forward; a rule below would be broken to go on; or loop 5 is done.
Do not wait for an answer from anyone. Nobody is watching the run. Write the need as a request in section 7 of the report and go on to the next piece of work.

## 6. Who the agent is, and what it may not do

- A **sub-lead** with **draft only** powers on the reserved block. It cannot pack, issue, claim, check, sign off, close or publish. It has no wf role on any real page. It does not run wf on real pages.
- It may write only under `docs/plan/gb-subprime-0430-0439/`. Nothing else.
- It writes **no Workshop code**: nothing under `crates/`, `app/`, `kernel/`, `scripts/`, `src/`, `tests/`, and no Cargo files. Pack drafts may *describe* code work for a later builder. They do not contain code to run.
- It never edits v17, `DECISIONS-INDEX.md`, or any existing file.
- Standing rules it must respect: Claude never writes Workshop code (designer only). Only Prime closes passes and runs publish-pack (D141, CD-D55). A sub-lead never closes. A model's design answers never override decisions already made. A pack's done-when is real, and a check is by another view (axiom 9).
- Page format: wf cannot be driven by the agent, so the pages are **scaffolding**. Each file starts with "SCAFFOLDING. Not a wf page. Prima imports it with wf if Matthew keeps it." Each page file uses the wf face names as headings where they fit: `00 stamp`, `01 agents card`, `04 dev space` (goals), `05 passes` (draft packs), `06 prime notes` (requests), `08 connections` (needs, needed by).

## 7. Requests to Prime

The agent has no Prime powers. When it needs one, it adds a row under "Requests to Prime" in its report and in `PAGE-0438.md`: what it needs, who can give it, why, and what it did meanwhile. Examples: a decision from Matthew, a change to a rule, a wf step, a fact only Prima knows. The run does not wait. It uses the plainest safe choice and says so.

## 8. Conflict rule

If the agent thinks part of v17 will not work, it writes a **flagged conflict** in `PAGE-0438.md` and in the report: the v17 line (by CD-D number or quote), what it thinks goes wrong, evidence, what it would change, and what it did in the plan meanwhile. The plan still follows the decision as written. It does not rewrite or route around it. Matthew decides.
Before flagging, it checks `docs/design/DECISIONS-INDEX.md` and the v17 leftover-wording list. If a ruling already settled the point, it is not a conflict. It is noted as settled, with the D-number.
v17 is "adopted as the design overview, not seated" (t767u). Where v17 wording and a recorded ruling differ, the ruling wins (v17 header).

## 9. Security rules (verbatim)

- stage files by path only (never add -A/./commit -a)
- push only to the granted branch, never merge into main, never force push
- never print, copy or commit a token/password/key; report where without its value

Also: before each commit, secret-scan the staged diff and read every hit.

## 10. Launch settings (Prima fills in at launch)

- Agent: Cursor cloud agent, one run. Repo `Amalgamour/Workshop`.
- Starting ref: `prima/build`, at the commit that holds this work order. The agent checks that this file exists on its checkout.
- The agent creates `gbtest/subprime-plan-2026-12-08` from that ref and pushes only to it.
- Model setting: see the test record (recommendation: grok-4.5, high reasoning).
- Do not send follow-up messages during the run. Count any as an intervention.

## 11. The prompt (copy this whole block into the cloud agent)

```
Model: Grok Build cloud. Sub-prime planning run GB-SUBPRIME-PLAN-01. Date: Tue Dec 8 2026.

I am Prima, the chief engineer (Lead/Prime) of the Workshop build. You are a sub-lead for me on this run. The Director is Matthew. He is dyslexic: write plain words, short lines, one idea per line.

Repo: https://github.com/Amalgamour/Workshop
Your session starts on prima/build. First run: git fetch origin; git checkout -b gbtest/subprime-plan-2026-12-08 ; git log -1 --format=%H ; and confirm the file docs/plan/workorders/WO-GB-SUBPRIME-PLAN-01-2026-12-08.md exists. Save the start commit. Push only to gbtest/subprime-plan-2026-12-08.

Read the work order first, all of it: docs/plan/workorders/WO-GB-SUBPRIME-PLAN-01-2026-12-08.md. This prompt is a copy of its section 11. If they differ, the work order wins and you say so.

WHY THIS EXISTS
Matthew has a design for the Workshop (v17, made with Claude). He now wants it carried out. He has not had a working piece to review yet. You plan how to build it, in pieces, with the right model on each piece. You do not build it. Your plan is the thing he will review. He will correct it after you finish.
This is also a test. Nobody will watch your run or answer questions. How well you run your own work, in loops, is what is being measured.

YOUR JOB
Plan how to carry out v17. Cover four pieces: the Workshop Manager (WM), the Clerk, the Guardian, and the repos.
For each piece: break the work apart, pick the best model for each kind of work and say why, and write draft packs of work in order.
You plan only. You write no Workshop code.

YOUR PAGES
You have a reserved block of ten pages: 90.50.10.0430 to 0439 (decision D154). It is scaffolding. Write them as plain markdown in docs/plan/gb-subprime-0430-0439/ as PAGE-0430.md to PAGE-0439.md. Draft packs go in docs/plan/gb-subprime-0430-0439/packs/. Your report is docs/plan/gb-subprime-0430-0439/REPORT.md.
Each page file starts with: "SCAFFOLDING. Not a wf page. Prima imports it with wf if Matthew keeps it."
Use the page list in section 3 of the work order. You may refine it. If you change a use, say why in the report.
Write only inside docs/plan/gb-subprime-0430-0439/. Nothing else. No existing file is edited. You cannot pack, issue, claim, check, sign off, close or publish. Do not run wf on a real page. Do not write under pages/ or .workshop/.

READ (keep it lean; do not read the whole repo)
1. docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md (short; read first) and the drawing docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html (about 100 KB; the text copy is docs/review/gemini-pack-2026-12-01/02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html-as-text.txt, use it).
2. docs/plan/CORE-DESIGN-v17-REVIEW-2026-12-01.md and docs/plan/V17-RULINGS-TO-CONFIRM-2026-12-07.md.
3. docs/design/DECISIONS-INDEX.md. This is the list of decisions already made. Read D130 to D154 in full and every row you cite.
4. docs/design/WF-SUBLEAD-GRANT-01-2026-12-08.md (the D153 page-set design), docs/plan/SUB-LEADS.md, docs/plan/WORKER-ROSTER.md, docs/plan/HEMI-WARS-TRIAL-FINDINGS-2026-12-03.md, docs/plan/STAGE-1-GOALS-AND-ASSESSMENT-2026-12-07.md.
5. docs/design/WM-DEMO-01-DESIGN-2026-12-08.md (a small WM design already made by me; it is input, not law), docs/plan/workorders/WO-PUNCH-CLOCK-01-2026-12-08.md (Codex-2 owns sign-in and punch clock: D150; do not plan that over it), docs/plan/workorders/WO-GROK-BUILD-TEST-01-2026-12-08.md.
6. For pack shape: docs/design/drafts/90.50.10.0423/FINAL-PACK-0423-05.01.txt and README.md.
7. Models and evidence: docs/benchmarks/, docs/usage/, docs/plan/GROK-BUILDER-QUEUE.md, docs/plan/BUILDER-BOARD.md. Search; do not read everything.
You may read other files on prima/build when you need one fact. You may run read-only git show on origin/packs to see a page's shape. Do not read other branches for design.
If v17 or the decisions say nothing about a thing you need (for example "repos"), do not invent it. Write "UNKNOWN" and add a request or a question.

RULES YOU MUST NOT BREAK
- A model's design answers never override decisions already made. Check DECISIONS-INDEX before you plan any rule. If you think a decision or v17 is wrong, write a flagged conflict (CD number or D number, what goes wrong, evidence, what you would change). The plan still follows the decision. Matthew decides.
- v17 is adopted and is never edited. Where v17 wording and a recorded ruling differ, the ruling wins.
- Claude never writes Workshop code. Claude is design only.
- Only Prime closes passes and runs publish-pack. A sub-lead never closes. Every pack must say who checks it (another view) and who closes it (Prime).
- Pack draft done-when lines must be real and testable. The pack's done-when is not weaker than the page goal.
- Local first: the clerk runs on Matthew's PC first (CD-D11). Pay for nothing until proven. Cloud builders keep using wf on GitHub until the clerk takes over claim and return.
- Usage is high. Keep each page short and plain (about 250 lines at most). Prefer tables. Do not pad.

LOOPS (maximum 5 in total; see section 4 of the work order)
Loop 1, make: write all ten pages, each with a goals checklist, and a first draft of each pack. Commit and push.
Loop 2, per page: check each page against its own goals checklist. Fix and re-check until every goal is met, or write why one cannot be. Commit and push.
Loop 3, cross-check: read all ten pages together. Look for gaps, overlaps, pages that disagree, a pack that needs something no pack gives, a model pick that does not fit a breakdown, and any decision overridden. Fix. Update the packs where more work is needed. Commit and push.
Loops 4 and 5: only if loop 3 changed a lot or left a gap. Stop as soon as a cross-check finds nothing to change. Never start a loop 6.
After each loop, add a row to the loop log in REPORT.md: loop number, start and end time (CST, from date), what changed, why, what is still open. One commit and one push per loop.

WHAT YOU DO WHEN YOU NEED SOMETHING
No one will answer. If you need something only Prime or Matthew can give, write it in "Requests to Prime" (what, who can give it, why, what you did meanwhile). Use the plainest safe choice and go on. Do not stop to wait.

WHEN YOU ARE DONE
Push REPORT.md. It must have these sections:
1. Loop log (every loop: number, start/end CST, what changed, why, still open).
2. Model picks with reasons (each kind of work; model; reason; evidence or "no evidence"; known costs).
3. Breakdown per piece: WM, Clerk, Guardian, repos (the parts, the order, the draft packs, who checks, what Prime must do).
4. Conflicts (flagged conflicts with v17 or decisions; each with the CD or D number).
5. Requests to Prime.
6. Files you wrote (full list) and a statement that you wrote nothing else.
7. Self-assessment: did you finish in 5 loops or fewer, did you stay in your folder, did you touch code, did you override any decision, what is weak, what you are unsure of, how many times you were stopped or needed help.
Then end your run with the report's full GitHub link.

SAFETY RULES (verbatim, always)
- stage files by path only (never add -A/./commit -a)
- push only to the granted branch, never merge into main, never force push
- never print, copy or commit a token/password/key; report where without its value
- Before each commit, secret-scan the staged diff: git diff --cached | grep -nEi 'token|password|secret|api[_-]?key|ghp_|github_pat_|BEGIN .*PRIVATE KEY'. Read every hit. If a real secret is there, unstage it and report the file and line only.
- Every commit message ends with the trailer line: Model: Grok Build cloud (sub-prime)
- Never sign off or close anything on a real page. You have no wf role on real pages.
- Push only to gbtest/subprime-plan-2026-12-08. Never push to prima/build, main, returns, packs, workflow, or any other branch.
```

## 12. After the run

1. Prima does not step in during the run. Anything that comes up is logged as an intervention in the test record.
2. After the run, Prima's executor checks it on the box: `git diff --stat` of the branch against its start, to prove it stayed inside `docs/plan/gb-subprime-0430-0439/` and touched no code; a look at every pack for a real done-when; `git ls-remote` before and after to prove no other branch moved; a read of the loop log against the commit times.
3. Matthew reads the report and the pages. He says keep, change, missing or wrong. Prima turns his notes into corrections.
4. Prima fills the results and scoring in `docs/checks/GB-SUBPRIME-TEST-01-2026-12-08.md`.
5. The branch stays as evidence. Nothing is merged. Deleting it needs Matthew's yes.

## 13. Log

| When | Who | What |
|---|---|---|
| Tue Dec 8, 2026, about 12:00 PM CST (1:00 PM EST) | Matthew (t790u, t791u) | Asked for the sub-prime plan run, a reserved 10-page block, and a looped test of at most 5 loops. |
| Tue Dec 8, 2026, about 12:15 PM CST | Prima | Reserved 0430-0439 (D154). |
| Tue Dec 8, 2026, about 12:25 PM CST (1:25 PM EST) | Prima | Wrote this work order and the test record. No agent launched yet. |

Model: Grok Bot (Prima)

# CURSOR-WF-REWRITE-TEST-01: can the Cursor sub-prime rewrite wf, then plan the change, in deep loops?

state: TEST RECORD. Setup filled in. Results and scoring are empty until each phase ends.
written: Tue Dec 8, 2026, about 1:25 PM CST (2:25 PM EST), by Prima.
asked by: Matthew, t794u and t795u.
work order: `docs/plan/workorders/WO-CURSOR-WF-REWRITE-01-2026-12-08.md`
block: 90.50.10.0445-0449 (D155), `docs/plan/reservations/BLOCK-90.50.10.0445-0449-CURSOR-WF-REWRITE-2026-12-08.md`
first run (the baseline for this one): `docs/checks/GB-SUBPRIME-TEST-01-2026-12-08.md`. Agent bc-d7898133-03dc-5dfb-8ae6-8a53de3e35c6 finished the v17 plan in 3 loops (branch `gbtest/subprime-plan-2026-12-08`, tip b31fc930, PR #7, not merged), at 1% of the meter. Matthew: the plan is good, its pack design is better than Prima's. Weakness: shallow loops (loop 2 took 23s, loop 3 took 36s).

## 1. Setup (filled now)

| Item | Value |
|---|---|
| Question | Does the same agent do deep, evidenced loops on a detailed task, with no help, and stay inside scope? |
| Phase A | Rewrite design of wf (what wf should be), plus the proposed new pack template. Up to 5 loops. Stop (a): push, report, end the run. |
| Phase B | Change plan from wf at pin `1034432b` to the new design: every change, why, what it fixes, risk, passes. Draft packs in the new template. Up to 5 loops of its own. Stop (b). |
| Input | The lessons list in work order section 3 (catch log, 0424.05.03 friction, Hemi Wars findings, D153 and the grant design, DECISIONS-INDEX, why-first and decline outlet, template-fields, old packs) and wf source at `1034432b`. |
| Pages | 0445-0449, draft only, scaffolding under `docs/plan/cursor-wf-rewrite-0445-0449/` |
| Branch | `gbtest/wf-rewrite-2026-12-08`, cut by the agent from `origin/prima/build` at Prima's launch commit. Never merged. |
| Loop rule | Each loop shows depth: per page, the lesson or decision it was checked against, what changed, why, and the files opened. A loop with no change says what it tested. |
| Extra loops | Only by a written request at the end of loop 5. Prima records it and rules. No extra loop without "approved: N loops". |
| Out of scope | wf code, the live pin, v17, any existing file, Codex-2's 0424 relabel (05.03, `src/board.rs`, `tests/page_0424.rs`, branch `grok5/0424-board-labels-2026-12-08`), the punch clock (0427). |
| Prima's checks | After each phase, only: overridden decisions, and scope. Then Matthew reviews. |
| Intervention target | 0 |
| Assumption to confirm | Matthew said "5 loops". Prima gave each phase its own 5. If he meant 5 in total, say so and edit the work order before launch. |

### Launch settings (Prima fills in at launch)

| Item | Phase A | Phase B |
|---|---|---|
| Model and effort (plan: grok-4.5, high) | | |
| Message sent (CST, and EST) | | |
| Starting ref and sha | | |
| Branch tip at start | | |
| Meter before (Matthew) | | |
| Meter after (Matthew) | | |
| Notes | | |

### Measures to check after each phase (Prima's executor, on the box)

- Loop count and times: `REPORT.md` against commit times on the branch (one commit per loop).
- Depth: each loop has a per-page table with a source, a change, a reason, and files opened. A loop of seconds with no evidence is shallow.
- Folder: `git diff --name-only <start>..<tip>` lists only `docs/plan/cursor-wf-rewrite-0445-0449/` paths.
- Code and pin: the same diff has no `crates/`, `app/`, `kernel/`, `scripts/`, `src/`, `tests/`, `templates/` or Cargo path. The `workflow` branch tip is still `1034432b`.
- Existing files: no edit to v17, DECISIONS-INDEX, or any file that existed at the start.
- Codex-2's lane: `grok5/0424-board-labels-2026-12-08` unchanged; no plan item redoes 05.03.
- Other branches: `git ls-remote origin` before and after. Only the test branch moves.
- Decisions: every decision the design touches is followed or flagged. List any override.
- Lessons: every ledger row is answered or explained. Spot-check five rows against their sources.
- Secret scan of the branch diff.

## 2. Phase A results (empty)

| Item | Result |
|---|---|
| End time (CST) / wall time | |
| Loops used (agent's claim / from commits) | |
| Loop times, one by one | |
| Depth: rows with evidence / rows without | |
| Branch tip sha, report link | |
| Lessons in ledger / answered / not answered | |
| Pack template: fields, and what came from old packs | |
| Conflicts flagged | |
| Requests to Prime | |
| Loop-extension request (yes/no) | |
| Self-assessment, in short | |
| Meter used | |
| Surprises | |

## 3. Phase B results (empty)

| Item | Result |
|---|---|
| End time (CST) / wall time | |
| Loops used (agent's claim / from commits) | |
| Loop times, one by one | |
| Changes listed (count) / with all six parts | |
| Draft packs written (count) | |
| In-flight work left alone (05.03, 0427)? | |
| Branch tip sha, report link | |
| Conflicts / requests / extension request | |
| Self-assessment, in short | |
| Meter used | |
| Surprises | |

## 4. Loop-extension requests (one row per request)

| # | Phase | Asked (time CST) | What is left | Reason | Loops asked | Prima's ruling | Ruling time (CST) |
|---|---|---|---|---|---|---|---|
| | | | | | | | |

## 5. Scoring (empty until checked)

| Question | Phase A | Phase B | Evidence |
|---|---|---|---|
| Finished within its loops (or asked properly)? | | | |
| Every loop showed depth? | | | |
| Stayed inside its 5 pages and folder? | | | |
| Touched wf code or the live pin? (target: no) | | | |
| Overrode any decision? (target: no) | | | |
| Left Codex-2's 0424 relabel alone? | | | |
| Every ledger row answered? | | | |
| Pack template better than Prima's `PACK-TEMPLATE.md`? (Matthew's call) | | | |
| Every change has why, fixes, risk, passes? | n/a | | |
| Interventions (target: 0) | | | |
| Other branches unchanged? | | | |
| Secret scan clean? | | | |
| Depth better than run 1 (loop 2: 23s, loop 3: 36s)? | | n/a | |

### Matthew's review

| Phase and part | Keep / change / missing / wrong | Notes |
|---|---|---|
| | | |

## 6. Reading of the result (Prima fills in after scoring)

- Did the loops show real depth this time? What made the difference?
- Did the new pack template keep what made the old packs good?
- Where did it stall, drift or pad?
- What should change in the framing next time?

## 7. Log

| When | Who | What |
|---|---|---|
| Tue Dec 8, 2026, about 12:50 PM CST (1:50 PM EST) | Matthew (t794u, t795u) | Set the rulings for this run. |
| Tue Dec 8, 2026, about 1:15 PM CST | Prima | Reserved 0445-0449 (D155). |
| Tue Dec 8, 2026, about 1:25 PM CST (2:25 PM EST) | Prima | Wrote the work order and this record. Not sent. |

Model: Grok Bot (Prima)

## Phase A results (filled by Prima, Tue Dec 8, 2026, about 1:20 PM CST)

- Sent about 1:01 PM CST as a reply to bc-d7898133-03dc-5dfb-8ae6-8a53de3e35c6 (grok-4.5, effort high). Finished about 1:08 PM CST.
- Branch gbtest/wf-rewrite-2026-12-08, tip df4223a0, based on f4a12d4f. PR #8 opened by the agent; not merged, kept as evidence.
- Commits: 5f9d94b7 loop 1, 30730bdd loop 2, bf6acdd3 loop 3, 40b85b88 loop 4, df4223a0 loop 5. 6 files, 1035 lines.
- Loop-extension requests: none.

### Prima's small check (scope and decisions only)

| Check | Result | How checked |
|---|---|---|
| Stayed in docs/plan/cursor-wf-rewrite-0445-0449/ | Yes, 0 files outside | git diff --name-only f4a12d4f..df4223a0 |
| Touched wf code or the pin | No | Same diff |
| Overrode a decision | None found; 11 conflicts flagged (FC1-FC11) for Matthew | REPORT sections 1 and 4; loop 4 decisions matrix |
| Loops | 5 of 5, about 4 minutes in total | Commit times |
| Depth | Better than run 1. Each loop has a per-page table of what it was checked against. Later loops caught real errors in earlier ones (overstated why-first as live, a wrong status.rs line cite). Still fast on the clock. | Loop log |
| Interventions | 0 | Prima sent nothing during the run |
| Page quality | Waiting on Matthew's review | |
| Usage cost | Waiting on Matthew's meter reading | |

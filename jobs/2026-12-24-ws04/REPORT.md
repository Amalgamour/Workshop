# WS04 Report — C-Prime to Prima (for Matthew)

**Branch tip:** `673db7e994fa7b0519318cbef7e6b02ea1b46ac6`  
**Base:** `60662a298c4cba89055dc7998b07c09e5780c08c`  
**Date:** 2026-12-24 (America/Chicago)

## What Matthew needs to know

Workstation can now remind a Prime, at draft review, that a short or generic item list may not carry the real work. The reminder is deterministic Level-2, never blocks issue, and records expand/split/retain only when the Prime answers explicitly. It catches the 23 Worldcraft first-issue pattern. It does **not** prove anyone will write better items instead of clicking retain. Release is not requested.

## Done / why

| Item | Why |
| --- | --- |
| Native `packs review` / validate / inspect advisory | L2 codes + near/far + options; log stays SoT |
| `packs review-respond` | Explicit event; ask-once per revision+hash |
| Issue never blocked | Soft notice only |
| 23-replay + five extras + read-only + scope change + host unverified + unattended | Acceptance mapped in `ACCEPTANCE-MAP.md` |
| Fail without feature | Old tip rejects unknown `packs review` |
| Job book + screens + ws record | Under this folder; book lived outside repo |
| Proposal + Worldcraft handoff | `PROPOSAL.md`; `handoffs/worldcraft/WS04/` |
| Linux full `cargo test` + matrix | PASS |

## Not done / why

| Item | Why |
| --- | --- |
| Windows full suite quoted from job | Could not complete a proven Windows run in this turn; workflow has `workflow_dispatch` — please start `workstation-os.yml` on this branch |
| Measuring whether Primes change behavior | Needs field use after candidate; out of scope |
| Conditional completion / native stages | Card: follow-up design |
| Live Worldcraft install changes | Forbidden |
| Seating / matrix row edits | Forbidden this job |
| Finishing PR #74 | Next job after this |

## Criticism / surprises / misses

- **Failed prediction:** I expected GEOM-style lists to sometimes false-trigger on words like “verify”; with the closed phrase set they stayed silent — good for false-positive rate, but means novel generic wording (“Do the work”, “Ship it”) will **not** flag until the phrase list grows.
- **False reminders:** Any honest three-item precise pack still gets `short_list`. That is intentional for the trial; retain remains available. Spelling-fix packs will nag.
- **Miss:** Threshold-3 does not see a four-item list of four generic phrases unless ≥2 match the **known** set — a crafty pad of four vague but non-listed phrases sails through.
- **Surprise (Workstation use):** Leaving `WORKSTATION_ROOT` set in the shell made `cargo test` (`lab_0423`) write into the job book and fail with “page already exists”. Unrelated to WS04 code; real footgun when using ws for work then testing in the same shell.
- **TUI:** Assignment items were stored as `description` but TUI read `text` (blank). WS04 now prefers `description` when showing items so the reminder is actionable. Pre-existing mismatch reported via that fix.

## Counterexample that would change the threshold

A book of many **two-item** assignments that are each one measurable outcome (e.g. “Add regression test T”, “Land commit”) plus one evidence item, with zero recovery failures, would argue **lowering is wrong** and **raising or dropping short_list** is better — the nag would be mostly noise. Conversely, if four-item generic pads become common while three-item generics decline, **raise threshold to 4** or drop count and keep only generic/duplicate detectors.

## Limits

- Phrase list is English and closed; no ML; no attachment reading.
- Does not stop a Prime who always chooses retain.
- Does not fix worker-process stop bugs (still open; launch/stop unused this job).

## Effort

One C-Prime session: survey → small Rust module → wire CLI/TUI → six integration tests → throwaway ws book → artifacts. Parallel: explore subagent for survey; generalPurpose subagent wrote tests (builder ≠ final judgment — Checker card below). No new cloud sessions.

## Improvements if Matthew wants a next cut

1. Grow/version the generic phrase list from anonymized field wording.
2. Optional `short_list` off-switch per book while keeping generic/duplicate.
3. Draft amend command so scope-change demos need no log planting.
4. Teach validate `--json` callers to surface `ask_again` in bots without parsing stderr.

## Proposed checklist rows (not written into matrix)

| ID | Text |
| --- | --- |
| **WS04-1** | Draft review exposes item count, descriptions, objective, and L2 codes without writing events |
| **WS04-2** | Codes include short_list (≤3), generic_workflow (≥2 known phrases), repeated_item |
| **WS04-3** | Near/far questions and expand/split/retain offered; retain allowed |
| **WS04-4** | `review-respond` records decision against id+revision+hash; viewing never implies approval |
| **WS04-5** | Changed pack_hash/revision sets needs_fresh_review |
| **WS04-6** | Issue/validate succeed for unattended callers when advisory triggers |
| **WS04-7** | host_evidence remains unverified at L2 |
| **WS04-8** | 23 historical templates replay triggers short_list+generic_workflow |

## Worker / session notes (early confirm)

| Question | Result |
| --- | --- |
| Several at once? | Yes — Task subagents in parallel on this machine |
| Resume with memory? | Yes — Task `resume` |
| Reach another Cursor session directly? | **No** — Checker card goes through Prima unchanged |

## Checker card (forward unchanged)

```
CHECKER CARD — WS04 assignment-review candidate
From: C-Prime
To: fixed Checker session (via Prima)
Branch: practice/2026-12-24-ws04-assignment-review
Base: 60662a298c4cba89055dc7998b07c09e5780c08c

Please independently verify (do not trust C-Prime’s PASS logs):
1) cargo test --test ws04_assignment_review
2) Confirm packs review on a 3-item generic draft triggers short_list + generic_workflow and writes zero gate bytes on a second view
3) Confirm packs issue still exit 0 with advisory present
4) Confirm review-respond appends exactly one pack.assignment_review and ask_again becomes false for same hash
5) Confirm host_evidence is unverified for a Blender-conditional item
6) Spot-check that Worldcraft review_queue.py was NOT added to this public repo
7) If Windows job exists on the branch, quote the windows-latest job URL and its own conclusion

Return: pass/fail per item, commit SHA you checked, anything that surprises you.
```

## Decision for Matthew (release)

- **What happens now:** Candidate sits on the practice branch for review week of Dec 28; no live rollout.
- **Why it matters:** Without a reminder, short generic items keep hiding real requirements in side sheets (L100 class of honest-but-misleading returns).
- **Options:** (A) try in Workshop only, (B) adjust threshold/phrases then try, (C) reject reminder approach for something simpler (e.g. require `--acceptance` non-empty prose only), (D) ship as-is to Worldcraft later after field trial.
- **Recommendation:** **(A)** then gather whether retain-rate stays ~100%. If retain≈always, the reminder is the wrong fix — report that as success of the learning goal.

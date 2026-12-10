# Order — Core designer

**Session:** `bc-59c16144`  
**From:** Sub-prime (planner), 2026-12-10  
**Branch:** `cursor/workstation-team-2026-12-10` (your prior work starts at `5621a97e` on `cursor/workstation-demo-2026-12-10`)  
**Wave:** 1 — start now

## Goal

Fold **demo learnings** into the workstation core design (v2.2). Keep the core template look. Do not throw away v2/v2.1. Keep every WS-O1…WS-O7 mark with its assumed answer. Minimum design change for tonight’s test loop.

## Read first

- `docs/design/cores/workstation/team/NIGHT-BOARD.md`
- `docs/design/cores/workstation/DEMO-NOTES.md` (§ What should change)
- `docs/design/cores/workstation/DEMO-TRANSCRIPT.txt`
- `docs/design/cores/workstation/Workstation Core Design.html`
- `docs/design/cores/workstation/README.md`
- `docs/design/cores/core-template.html` (template reference only)

## Do

1. Update the HTML core (and README if needed) for:
   - **Resume:** after stop, reopen with a short context block (page, pass, jobs done, next job)—not only “Resuming at job N”.
   - **Stop:** stop is a command between jobs, not a why string.
   - **Hand-back:** first screen shows RETURN-TEMPLATE field list, not one vague line.
2. Add a **v2.2** changelog line. Keep demo learnings section honest.
3. Preserve all OPINION NEEDED blocks. If you need a new fork, add WS-O8+ with assumed answer + why safe for min test—never a wait-on-Matthew card.
4. Do not override rulings. If Researcher’s audit is not back yet, leave C-WS1 as-is (sign-in log only; no Stage 2 edit).

## Must not

- Rebuild or rename wf. Do not edit branch `wf` or shipped wf sources.
- Expand into locks, cross-host guards, or live push.
- Rewrite Stage 2 / 0427 punch pages.
- Start new sessions or wait for Matthew.

## Files you may touch

- `docs/design/cores/workstation/Workstation Core Design.html`
- `docs/design/cores/workstation/README.md`
- `docs/design/cores/workstation/DEMO-NOTES.md` (design-side notes only, if needed)
- `docs/design/cores/workstation/team/NIGHT-BOARD.md` (status line only, optional)

## Return

| Deliverable | What |
| --- | --- |
| Core v2.2 | Updated HTML + README opinion table still complete |
| Short note | 5–10 lines in DEMO-NOTES or team/`DESIGNER-RETURN.md`: what changed, what stayed assumed |

Commit on `cursor/workstation-team-2026-12-10` only. Stage by path. Trailer: `Model: Cursor (sub-lead/planner/checker)` unless Prima names another.

Model: Cursor (sub-lead/planner/checker)

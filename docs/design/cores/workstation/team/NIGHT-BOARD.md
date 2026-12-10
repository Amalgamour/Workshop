# Night board — workstation demo team

Date: 2026-12-10 (America/Chicago).
Sub-prime (planner): this session.
Director: Matthew (t855u / t856u). Prima: check + conflict answers only.

## Branch

**Push target:** `cursor/workstation-team-2026-12-10`  
Started from tip `5621a97e` on `cursor/workstation-demo-2026-12-10`.  
Wave 1 worker tips combined from `3dc4868c`: design `5358bdf3`, build-a `77844979`, research `3a408abb`.  
Do **not** push to `wf`, `prima/build`, `main`, `cursor/stage2-cores-2026-12-09`, or the three worker branches.  
No PR. No force push. Do not rename branch `wf`. Do not rebuild wf → ws tonight.

## Goal

Keep the min demo. Improve the core from what the demo proved. Budget: hope ~10%, max 30%.  
Build on WS-O1…WS-O8. Do **not** wait on Matthew. Keep OPINION NEEDED marks.

## Wave 1 — landed on team branch

| Worker | Source branch @ tip | Combined into team |
| --- | --- | --- |
| Core designer `bc-59c16144` | `cursor/workstation-design-2026-12-10` @ `5358bdf3` | HTML v2.2, README, DESIGNER-RETURN; DEMO-NOTES design half |
| Builder A `bc-2b6a68a2` | `cursor/workstation-build-a-2026-12-10` @ `77844979` | `ws.py`, demo README, transcript, BUILDER-A-RETURN; DEMO-NOTES fix half |
| Researcher `bc-a2ea489c` | `cursor/workstation-research-2026-12-10` @ `3a408abb` | RESEARCH-RULINGS-AUDIT; NIGHT-BOARD conflict rows C-WS1…C-WS4 |

**Same-file merges:** `DEMO-NOTES.md` (designer + Builder A), `NIGHT-BOARD.md` (researcher conflicts + this land status). Opinion marks kept (WS-O1…WS-O8).

## Fixed team

| Role | Session | Wave |
| --- | --- | --- |
| Researcher | `bc-a2ea489c` | 1 — done |
| Core designer | `bc-59c16144` | 1 — done (v2.2) |
| Builder A | `bc-2b6a68a2` | 1 — done (demo fixes) |
| Builder B | `bc-46294dc9` | **2 — not needed** (see below) |
| Checker | `bc-028c5c02` | **2 — start now** |

## Wave 2

1. **Checker** (`ORDER-CHECKER-bc-028c5c02.md`): design ↔ demo ↔ transcript ↔ opinion table. Pass/fail with paths. No redesign.
2. **Builder B:** **not needed.** Remaining gaps are Low / expected (`show return`; fixtures-only). No make-work order. Session stays idle unless Prima reopens it.
3. Sub-prime integrates checker return; Prima only if new conflict appears.

## Demo keep-minimum rules

- `demo/workstation/ws.py` only (WS-O6). PUSH-STUB only (WS-O7). `.ws/` (WS-O3). Job-by-job (WS-O1). Confirm every run (WS-O8).  
- Matthew is never a gear.

## Conflicts — Prima answered (do not reopen tonight)

| ID | Prima answer (build base) |
| --- | --- |
| C-WS1 | Keep **WS-O2**. Sign-in log only. Do not edit Stage 2 or 0427. Stage 2 wording for Matthew tomorrow. |
| C-WS2 | Keep confirm-every-run as **WS-O8** OPINION NEEDED. Do not ask Matthew tonight. |
| C-WS3 | Same as C-WS1: keep **WS-O2**; Stage 2 / 0427 untouched. |
| C-WS4 | Keep job-by-job for min demo (**WS-O1**). Filled-return paste stays **OPINION NEEDED**. Do not treat t849u as overridden. |

Audit detail: `team/RESEARCH-RULINGS-AUDIT.md`.

## OPINION NEEDED (until Matthew tomorrow)

WS-O1…WS-O8 in README + HTML. Do not convert to wait questions.

## Done for tonight when

- Wave 1 combined (done).  
- Checker report filed.  
- Conflicts answered; no ruling overridden.

Model: Cursor (sub-lead/planner/checker)

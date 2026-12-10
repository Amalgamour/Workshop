# Night board — workstation demo team

Date: 2026-12-10 (America/Chicago).
Sub-prime (planner): this session.
Director: Matthew (t855u / t856u). Prima: check + conflict answers only.

## Branch

**Push target:** `cursor/workstation-team-2026-12-10`  
Started from tip `5621a97e` on `cursor/workstation-demo-2026-12-10` (designer bc-59c16144 alone).  
Do **not** push to `wf`, `prima/build`, `main`, or `cursor/stage2-cores-2026-12-09`.  
No PR. No force push. No merge. Do not rename branch `wf`. Do not rebuild wf → ws tonight.

## Goal (rest of tonight)

Keep the min demo. Improve the **core design** from what the demo already proved. Budget: hope ~10%, max 30%.  
Build on WS-O1…WS-O7 assumptions. Do **not** wait on Matthew. Keep OPINION NEEDED marks; do not turn them into blocking questions.

## Starting point (keep)

| Path | Role |
| --- | --- |
| `docs/design/cores/workstation/Workstation Core Design.html` | Core v2 / v2.1 |
| `docs/design/cores/workstation/README.md` | Index + opinion table |
| `docs/design/cores/workstation/DEMO-NOTES.md` | Learnings |
| `docs/design/cores/workstation/DEMO-TRANSCRIPT.txt` | Practice loop |
| `demo/workstation/ws.py` | Min demo CLI |
| `demo/workstation/fixtures/` · `sample-worker/` | Practice pack |

## Fixed team

| Role | Session | Wave |
| --- | --- | --- |
| Researcher | `bc-a2ea489c` | **1 — start now** |
| Core designer | `bc-59c16144` | **1 — v2.2 landed on `cursor/workstation-design-2026-12-10`** |
| Builder A (knows wf) | `bc-2b6a68a2` | **1 — start now** |
| Builder B | `bc-46294dc9` | 2 — after Builder A lands demo fixes |
| Checker | `bc-028c5c02` | 2 — after designer + Builder A return |

No other sessions.

## Order of work

1. **Wave 1 (parallel)**  
   - Researcher: rulings / collab audit vs WS assumptions and demo. Flag conflicts for Prima; do not override.  
   - Core designer: fold DEMO-NOTES learnings into core (resume compact context; stop as command; hand-back field list). Keep WS-O*. Bump changelog (v2.2).  
   - Builder A: implement those three demo fixes in `demo/workstation/` only. Re-run one practice loop; update transcript + notes. Never touch branch `wf` or wf code.
2. **Wave 2**  
   - Builder B: one more min polish only if Wave 1 left a listed gap (e.g. `show return`); else help re-run transcript and tighten fixtures. Still no wf.  
   - Checker: design ↔ demo ↔ transcript ↔ WS-O table. Report pass/fail with file paths. No redesign.
3. **Sub-prime** integrates returns on this team branch; Prima only settles conflicts listed below.

## Demo keep-minimum rules

- Stay beside wf: `demo/workstation/ws.py` only (WS-O6).  
- PUSH-STUB only (WS-O7). No live push.  
- Metadata under `.ws/` (WS-O3).  
- Job-by-job walk (WS-O1).  
- Matthew is never a gear (no shell chores for him).

## Conflicts for Prima (do not override)

| ID | Tension | What stands until Prima answers |
| --- | --- | --- |
| C-WS1 | **WS-D8 / t849u** “punch clock is gone” vs **D145–D150** (local punch clock / page 0427 / Codex-2 owns design) | Demo keeps WS-O2: `.ws/sign-in.log` only; **do not edit** Stage 2 or 0427 pages. Researcher must cite both sides; Prima settles remap. |
| C-WS2 | DEMO-NOTES “ask Matthew for fast resume” sounds like a wait | Convert to OPINION NEEDED assumption (keep confirm-every-run for now). Do not block Wave 1. |

Researcher may add more conflict rows; append here, do not silently pick a side.

## OPINION NEEDED (unchanged until Matthew rules tomorrow)

WS-O1…WS-O7 stay as built assumptions in README + HTML. Wave 1 may add a new mark only if a new fork appears; must include assumed answer + why safe for min test.

## Return slots

Each Wave 1 order names what to return. Land returns as commits on `cursor/workstation-team-2026-12-10` (or a clearly named path-only commit message Prima can hand off). Trailer: `Model: Cursor (sub-lead/planner/checker)` for planner/checker; workers use the trailer named in their order if Prima sets one, else `Model: Cursor (sub-lead/planner/checker)`.

## Done for tonight when

- Core HTML/README reflect demo learnings (v2.2).  
- Demo implements resume context, stop-as-command, hand-back fields.  
- Fresh transcript + notes.  
- Checker report filed.  
- Conflicts listed for Prima; no ruling overridden.

Model: Cursor (sub-lead/planner/checker)

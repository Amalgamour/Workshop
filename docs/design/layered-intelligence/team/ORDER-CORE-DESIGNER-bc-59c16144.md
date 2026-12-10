# Order — Core designer (layered intelligence × ws)

**Session:** `bc-59c16144`  
**From:** Sub-prime (planner), 2026-12-10 (t858u–t861u)  
**Start from:** `39f620cda8e433b16918ea43aa20ff8a8cb228db` (`cursor/layered-intelligence-inputs-2026-12-10` / team tip)  
**Push only to:** `cursor/layered-intelligence-design-2026-12-10`  
**Wave:** 1 — start now (parallel with researcher)

## Goal

Design the **core for the layered intelligence component of the workstation**. Design only. Show the **five levels** and where each acts in `ws`. Keep workstation decisions and OPINION NEEDED marks **WS-O1…WS-O8**. Do not settle them.

## Read first

- `docs/design/layered-intelligence/team/BOARD.md`
- `docs/design/cores/core-template.html` (template look and structure)
- Workstation core v2.2: fetch `cursor/workstation-team-2026-12-10` @ `2e18dd4fa0c739427f52d325417098dc6e27880d` — read `docs/design/cores/workstation/Workstation Core Design.html` and `README.md` (**do not edit** that branch or those files on the workstation team tip; design the new core under `docs/design/cores/layered-intelligence/`)
- Sources under `docs/design/layered-intelligence/sources/` (Clay journal, Draft 01, Gemini supplemental as **advisory**, companion papers)
- If present when you start (or when you re-fetch): `docs/design/layered-intelligence/CLAY-OF-EXPERIENCE-IMPROVED.md` from the researcher’s branch — fold it in. If not back yet, design from the sources and leave a clear **fold-in** place for the improved clay.

## Do

1. Produce a core design HTML in the **core template** style (same family as workstation cores).
2. Show the **five levels** and where each acts in `ws`:
   - basic compute
   - small SeqAddr search
   - refined compute
   - larger AI model
   - person
3. Keep existing workstation decisions and **WS-O1 through WS-O8** intact (cite; do not re-settle or drop).
4. Mark new opinion places as **LI-O1, LI-O2, …** Each mark: assumed answer + why safe for tonight’s design. Do **not** wait on Matthew.
5. Treat Gemini supplemental as advisory. Do not let it override rulings. Record conflicts for Prima.
6. Design only — no demo, no code in `demo/`, no wf rename, no rebuild wf → ws.

## Must not

- Build or extend `demo/workstation/`.
- Edit branch `wf`, rename wf, or rebuild wf into ws.
- Edit `prima/build`, `cursor/stage2-cores-2026-12-09`, Stage 2, 0427, or `cursor/workstation-team-2026-12-10`.
- Settle or remove WS-O1…WS-O8.
- Push to any branch except `cursor/layered-intelligence-design-2026-12-10`.
- Open a PR. Force push. Merge into main.
- Start new sessions. Wake builders or checker.
- Print, copy, or commit a token, password, or key.
- `git add -A`, `git add .`, or `git commit -a` — stage by path only.

## Output

| Deliverable | Path |
| --- | --- |
| Core drawing | `docs/design/cores/layered-intelligence/Layered Intelligence Core Design.html` |
| README | `docs/design/cores/layered-intelligence/README.md` |
| Short return | `docs/design/cores/layered-intelligence/DESIGNER-RETURN.md` (or under `docs/design/layered-intelligence/team/DESIGNER-RETURN.md` if you prefer one team folder—name the path in the return) |

Commit trailer: `Model: Cursor (sub-lead/planner/checker)` unless Prima names another.

Model: Cursor (sub-lead/planner/checker)

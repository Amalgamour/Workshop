# Workstation core design

Proposal for the Workstation (`ws`). **v2** adds build assumptions (t855u) and a min demo at `demo/workstation/`.

Main drawing: [Workstation Core Design.html](./Workstation%20Core%20Design.html)

| File | Purpose |
| --- | --- |
| DEMO-NOTES.md | What the demo showed and design tweaks |
| DEMO-TRANSCRIPT.txt | One full practice loop recording |

## What v2 decides to build on

| Topic | Built assumption |
| --- | --- |
| Loop | Same seven steps as v1. Framing first. No locks. |
| OPINION marks | WS-O1 … WS-O7 in the HTML. Each has assumed answer + why safe for min test. |
| Demo | Python `demo/workstation/ws.py` beside branch `wf`. |

## OPINION NEEDED (summary)

| ID | Assumed for tonight | Safe because |
| --- | --- | --- |
| WS-O1 | No paste-return skip; job-by-job walk | t828u interactive |
| WS-O2 | `.ws/sign-in.log`; do not edit Stage 2 pages | Punch gone in ws only |
| WS-O3 | All ws metadata under `.ws/` | wf keeps `.workshop/` |
| WS-O4 | Hash mismatch withholds pack locally | No cross-host lock |
| WS-O5 | Full pack in demo; 40k split later | Practice pack is tiny |
| WS-O6 | Demo script only; no wf rename | t851u order |
| WS-O7 | PUSH-STUB.json, not live push | t400u; t816u |

Matthew: change any row by ruling; we update demo + v3.

## v1 collab reference

Returns and collab work order stay in `docs/design/workstation-collab/`.

## t851u steps

| Step | Status |
| --- | --- |
| 1 Core design | v2 + demo |
| 2 Update files | Not tonight |
| 3 Rebuild wf → ws | Not tonight |

No PR unless asked. Branch `wf` untouched.
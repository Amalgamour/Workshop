# Workstation core design

Proposal for the Workstation (`ws`). **v2.2** folds demo learnings into the core drawing (team wave 1).

Main drawing: [Workstation Core Design.html](./Workstation%20Core%20Design.html)

| File | Purpose |
| --- | --- |
| DEMO-NOTES.md | Demo vs design status |
| DEMO-TRANSCRIPT.txt | Practice loop (updated on team branch by Builder) |
| team/DESIGNER-RETURN.md | Designer return note |

## v2.2 changes (short)

| Topic | Design now says |
| --- | --- |
| Resume | Compact context block after stop |
| Stop | Command between jobs, not a why |
| Hand-back | RETURN-TEMPLATE field list on first screen |
| Sign-in | Confirm every run (WS-O8) |

## OPINION NEEDED (summary)

| ID | Assumed for tonight | Safe because |
| --- | --- | --- |
| WS-O1 | Job-by-job; no paste filled-return skip (C-WS4). Paste path stays OPINION NEEDED; t849u not overridden. | t828u interactive |
| WS-O2 | `.ws/sign-in.log`; **no** Stage 2 / 0427 edits (C-WS1) | Punch gone in ws only |
| WS-O3 | All ws metadata under `.ws/` | wf keeps `.workshop/` |
| WS-O4 | Hash mismatch withholds pack locally | No cross-host lock |
| WS-O5 | Full pack in demo; 40k split later | Practice pack is tiny |
| WS-O6 | Demo script only; no wf rename | t851u order |
| WS-O7 | PUSH-STUB.json, not live push | t400u; t816u |
| WS-O8 | Confirm yes/no every ws start (C-WS2) | Identity clear in logs |

Matthew: change any row by ruling later.

## t851u steps

| Step | Status |
| --- | --- |
| 1 Core design | v2.2 |
| 2 Update files | Not tonight |
| 3 Rebuild wf → ws | Not tonight |

No PR unless asked. Branch `wf` untouched.
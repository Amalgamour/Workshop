# Design-check table — workstation core-loop TUI (t944u / t947u redo)

**Branch:** `cursor/ws-tui-core-loop-2026-12-15`  
**Core design:** `docs/design/cores/workstation/Workstation Core Design.html` v2.3 @ `workstation` `28f7ec4a`  
**Also:** TEMPLATE-GRAMMAR.md, RETURN.md, DECISION-REVIEW D162–D169, INT-LEVEL @ `369ba336`, gap check (7 themes).  
**Authority:** D156. Trailer: `Model: Cursor (sub-prime)`.

**BEFORE** = plan against tip before redo coding. **AFTER** = filled with evidence after re-verify / fixes.

| # | Core design / gap rule | BEFORE (meet?) | AFTER (evidence) |
| --- | --- | --- | --- |
| 1 | t918u: default no-args = guided TUI session a model can use | Likely yes (`session` default in lib.rs) | |
| 2 | t939u: same commands for person + model; plain stdin/stdout; same log | Likely yes (plain REPL primary) | |
| 3 | t944u: address = page / 05.NN / wNN; no board-only t0001 | Likely yes (board.rs) | |
| 4 | WS-D6: pass state in log / pack / outbox; no second work list (no shop/) | Likely yes (no shop/) | |
| 5 | WS-D10: help, show pack, show links, show job, answers, stop; refusals name form + next | Likely yes (help.rs + cmds) | |
| 6 | Sign-in every start (WS-O8 / WS-D7); actor on actions (framing) | Likely yes | |
| 7 | Lead why / goal / done-when on items (D162–D169) | Likely yes (show job) | |
| 8 | Core loop: pack → claim → work → return/request/report → check → signoff → close | Partial: walk wires return; check/signoff/close spawn | |
| 9 | Return to `.ws/outbox/return.tg.json` + face 05 `FF.return` (D169) | Likely yes via grammar walk | |
| 10 | Request kinds need/blocked/gap/face; report attempted/verdict/body (§2c) | Via walk; session reminds | |
| 11 | Level card plain words; codes in file (ASSUME-WS-LEVELS-1) | Likely yes (levels.rs + .ws seed) | |
| 12 | Help full-scroll readable ~120×30 (gap: clipped help) | Likely yes (stdout HELP) | |
| 13 | Dual use: model can drive practice pack (gap: model drive) | Partial: scripted yes; **no real screen recording** | |
| 14 | PLAY.md exact PowerShell + sample screens each step (t916u) | Partial: PLAY exists; re-verify samples | |
| 15 | Windows + Linux (t897u); exe prerelease tag = real commit | 0.1.0 at 046510a6; need **0.2.0** at ship tip | |
| 16 | Framing only (t813u): no locks/guards; close shows actor, not block | Likely yes | |
| 17 | Gap: packs wiring (real pack/page/pass, not shop) | Likely yes (practice + face05) | |
| 18 | Gap: release tag points at shipped commit | Must re-verify on 0.2.0 | |

## Fixed sessions (t840u / t856u / t947u / t948u)

| Role | bcId | Reach attempt |
| --- | --- | --- |
| Builder A | `bc-2b6a68a2-7053-5f39-b4be-6f56351ddcc9` | IDLE (batch-fetch). Task `resume` with that bcId remaps to `bc-a727fcb5…` — **not** the fixed session |
| Builder B | `bc-46294dc9-2f4b-5dbe-9536-24552276749a` | same class of remap risk |
| Checker | `bc-028c5c02-16fc-5697-ac3a-a3444e0c9675` | same |

**REQUEST (t948u — do not create sessions):** Need a tool path that delivers follow-ups to those **exact** bcIds without remapping, so paid session memory is used. Until then Sub-Prime does builder + labelled self-check in this run (no new cloud builders spawned).

## Redo steps (careful)

1. Design-check BEFORE (this file).  
2. Attempt fixed Builder A only (one module); if remap, stop spawning and self-build.  
3. Re-verify tip file-by-file against rows 1–18; fix gaps.  
4. Real terminal **screen recording** (mp4) of model-style plain-text drive.  
5. Checker or labelled self-check with evidence.  
6. Tag `ws-tui-core-loop-0.2.0` → exact tip SHA; report once.

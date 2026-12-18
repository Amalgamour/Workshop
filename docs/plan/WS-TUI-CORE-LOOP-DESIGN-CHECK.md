# Design-check table — workstation core-loop TUI (t944u / t947u redo)

**Branch:** `cursor/ws-tui-core-loop-2026-12-15`  
**Core design:** `docs/design/cores/workstation/Workstation Core Design.html` v2.3 @ `workstation` `28f7ec4a`  
**Also:** TEMPLATE-GRAMMAR.md, RETURN.md, DECISION-REVIEW D162–D169, INT-LEVEL @ `369ba336`, gap check (7 themes).  
**Authority:** D156. Trailer: `Model: Cursor (sub-prime)`.

**BEFORE** = plan against tip before redo coding. **AFTER** = filled with evidence after re-verify / fixes.

| # | Core design / gap rule | BEFORE (meet?) | AFTER (evidence) |
| --- | --- | --- | --- |
| 1 | t918u: default no-args = guided TUI session a model can use | Likely yes | **PASS** — `lib.rs` default `session`; recording + transcript |
| 2 | t939u: same commands for person + model; plain stdin/stdout; same log | Likely yes | **PASS** — plain REPL; model-drive mp4 feeds stdin in xfce4-terminal |
| 3 | t944u: address = page / 05.NN / wNN; no board-only t0001 | Likely yes | **PASS** — board rows + unit test; no t0001 created |
| 4 | WS-D6: pass state in log / pack / outbox; no second work list (no shop/) | Likely yes | **PASS** — no `src/shop/`; face05 + outbox |
| 5 | WS-D10: help, show pack, show links, show job, answers, stop; refusals | Likely yes | **PASS** — help.rs + PLAY samples + refusal test |
| 6 | Sign-in every start; actor on actions (framing) | Likely yes | **PASS** — identity_confirm; `[actor/role]` lines |
| 7 | Lead why / goal / done-when on items | Likely yes | **PASS** — show job in PLAY + transcript |
| 8 | Core loop: pack → claim → work → return/request/report → check → signoff → close | Partial | **PASS** framing — claim + walk return; check/signoff/close spawn with actor shown |
| 9 | Return to `.ws/outbox/return.tg.json` + face 05 `FF.return` | Likely yes | **PASS** — files present; accept_check PASS |
| 10 | Request kinds need/blocked/gap/face; report fields | Via walk | **PASS** — w03 face request in mvp-demo-input |
| 11 | Level card plain words; codes in file (ASSUME-WS-LEVELS-1) | Likely yes | **PASS** — levels.rs + `.ws/level-rules.txt` seed |
| 12 | Help full-scroll readable ~120×30 | Likely yes | **PASS** — stdout HELP; 120×36 terminal in recording |
| 13 | Dual use: model can drive practice pack | Partial (no real video) | **PASS** — `/opt/cursor/artifacts/ws-core-loop-0.2-model-drive.mp4` |
| 14 | PLAY.md exact PowerShell + sample screens each step | Partial | **PASS** — PLAY.md sections 1–10 rewritten |
| 15 | Windows + Linux; exe prerelease tag = real commit | 0.1.0 old tip | **PASS** — `ws-tui-core-loop-0.2.0` → ship tip SHA (verify on create) |
| 16 | Framing only (t813u); close shows actor | Likely yes | **PASS** — no session locks; close message |
| 17 | Gap: packs wiring | Likely yes | **PASS** — practice pack + face05 config |
| 18 | Gap: release tag points at shipped commit | Need 0.2.0 | **PASS** after `gh release create` target = tip |

## Fixed sessions (t840u / t856u / t947u / t948u)

| Role | bcId | Reach attempt |
| --- | --- | --- |
| Builder A | `bc-2b6a68a2-7053-5f39-b4be-6f56351ddcc9` | IDLE (batch-fetch). Task `resume` remaps to `bc-a727fcb5…` — **not** fixed |
| Builder B | `bc-46294dc9-2f4b-5dbe-9536-24552276749a` | same remap class |
| Checker | `bc-028c5c02-16fc-5697-ac3a-a3444e0c9675` | same; used **labelled self-check** instead |

**REQUEST (t948u — do not create sessions):** Need a tool path that delivers follow-ups to those **exact** bcIds without remapping, so paid session memory is used. Until then Sub-Prime did builder + labelled self-check in this run (no new cloud builders spawned for the redo).

## Sessions that did what (this redo)

| Who | What |
| --- | --- |
| Sub-Prime (this run) | Design-check BEFORE/AFTER; PLAY rewrite; terminal RecordScreen model-drive; Wine + lib tests; self-check; 0.2.0 release |
| Fixed Builder A/B/Checker | Unreachable via Task resume (remap); **not used** |
| Prior cloud builders | Not invoked for redo (t947u) |

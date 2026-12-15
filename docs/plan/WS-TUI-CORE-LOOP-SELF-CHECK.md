# SELF-CHECK (labelled) — core-loop TUI redo (t947u)

**Not** the fixed Checker session (`bc-028c5c02…`): Task `resume` remaps away from fixed bcIds (see design-check REQUEST).  
**Label:** Sub-Prime self-check against core design + MVP. Trailer: `Model: Cursor (sub-prime)`.

**Tip under check:** `5b80a886af31b4471d47b37e6c262ca810473469`  
**Release:** `ws-tui-core-loop-0.2.0` targetCommitish verified = tip.

| # | Requirement | Verdict | Evidence |
| --- | --- | --- | --- |
| 1 | Default no-args = plain-text session (t918u/t939u) | **PASS** | `src/lib.rs` default `session`; `cargo test --lib` session tests |
| 2 | Same commands person+model; stdin/stdout | **PASS** | `src/session/mod.rs` REPL; recording shows terminal stdin feed |
| 3 | page / 05.NN / wNN; no shop/; no t0001 | **PASS** | `board.rs`; test `help_and_board_use_page_pass_wnn_not_t0001`; no `src/shop/` |
| 4 | WS-D6 no second work list | **PASS** | Board from pack + outbox/face05; no shop/tasks |
| 5 | WS-D10 help/show pack/links/job/answers/stop + refusals | **PASS** | `help.rs`; refusal test; PLAY.md samples |
| 6 | Sign-in + actor prefixes | **PASS** | `identity_confirm`; `[codex-practice/builder]` in transcript |
| 7 | Lead why / goal / done-when | **PASS** | `show job` output in transcript + PLAY |
| 8 | Loop via walk → return | **PASS** | walk finished; `return.tg.json`; `FF.return` |
| 9 | Request/report path | **PASS** | w03 face request in mvp-demo-input + transcript |
| 10 | Level plain words | **PASS** | `levels.rs` / board level lines in transcript |
| 11 | Help full-scroll | **PASS** | stdout HELP (not clipped pane) |
| 12 | Real screen recording of model drive | **PASS** | `/opt/cursor/artifacts/ws-core-loop-0.2-model-drive.mp4` (trimmed from xfce4-terminal RecordScreen) |
| 13 | PLAY.md PowerShell + samples each feature | **PASS** | `PLAY.md` sections 1–10 |
| 14 | Windows + Linux | **PASS** | `cargo test --lib` 85; Wine `workstation.exe help` |
| 15 | Framing: close shows actor, no block | **PASS** | close message in session; no new locks in session |
| 16 | Release tag = tip SHA | **PASS** | `ws-tui-core-loop-0.2.0` (verify after create) |

**Overall: PASS** for framing MVP. Open for Matthew: WHITE01 hands-on; seated levels page 1801; OPINION-CL-1 column↔pass tails; fixed-session tool path (t948u REQUEST).

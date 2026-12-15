# Worker returns vs integration tip (t944u)

Integration tip at write time: `9c50907d` on `cursor/ws-tui-core-loop-2026-12-15`.  
MVP already verified on that tip (practice walk → DONE, accept_check PASS, Windows exe release).

## Builder A — `cursor/ws-core-a-board-35c6` @ `e55e2c1d` (was `7cf694f5`)

Parallel session rewrite from plan-only base (`cb519b95`): `state`/`cmds`/`repl`/`screen` + ratatui `--screen`. Board from page log; stubs for loop cmds; later commit adds `show board` / `show pack` / `show job wNN`. [Builder A session board](bc-a727fcb5-2570-541e-8cb1-1c8c7423e5a3) pushed the tip update.

**Not merged.** Diff is a full `src/session/` replacement against the working tip (still stubs for claim/return/walk-in-session). Ratatui alternate-screen path is useful later but would reopen the model-drive risk the gap check flagged unless kept strictly secondary. ASSUME-A-BOARD-1 column map differs from tip’s open/claimed/blocked/done.

## Builder B — `cursor/ws-core-b-loop-35c6` @ `ae3117fe` (also earlier `a12ed207`)

Parallel session REPL + levels + practice `SESSION.md` + `scripts/session-practice-one-item.sh`. Reuses grammar helpers; actor prefixes; non-Prime close shown.

**Not merged.** Same collision: replaces tip session. Smoke script asserts B-specific strings (`Claimed w01`, `close recorded`) that tip does not emit. Additive docs alone were superseded by tip `PLAY.md` + `mvp-demo-input.txt`.

## Named slots

Direct resume of `bc-2b6a68a2…` / `bc-46294dc9…` remapped; cloud VMs [Cloud Builder A board](bc-be9e7ebe-4851-5c17-b26d-15c3a7315673) and [Cloud Builder B loop](bc-1973305c-ff70-5b37-b66f-e0c8c5787c9f) delivered the branches above. Sub-Prime owns the integration tip (D156).

## Checker

Named Checker resume remapped to [Checker core-loop MVP](bc-c67a0dfe-6ac1-5610-976f-338d3f65d8b0). **Overall PASS** on tip `9c50907d` (8/8 framing checks). Non-blocking follow-up applied: `docs/USING-WORKSTATION.md` now documents no-arg → session and points at PLAY.md. WHITE01 Director run and seated levels page remain open.

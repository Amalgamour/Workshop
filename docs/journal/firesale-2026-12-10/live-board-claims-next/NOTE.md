# Live board — claims table Next column (Stage 2)

- **Branch:** `firesale/live-board-claims-next-2026-12-10`
- **Parent:** `firesale/live-board-next-acts-2026-12-10` @ `f9f77d60ae89145414f0b4f09605571bb1f22e6a`

## What changed

- **Passes with a claim (from log):** added read-only **Next** column (Page, Pass, Step, Claimed by, Next).
- `board.js` `renderClaims` prints each `openClaim.next` already computed in `board-core.mjs`; empty claims row `colspan="5"`.
- Added `scratch/wm-live-board/check-claims-next.mjs` and wired it into `run-checks.mjs`.
- Book board columns, step tally, pages-by-next-act list, sign-in, and log column behavior unchanged.

## Fixture claims (16 pages)

| Page | Pass | Step | Claimed by | Next |
| --- | --- | --- | --- | --- |
| 90.50.00.0001 | 05.01 | return | Cursor-1 | a checker (not the builder) runs wf check 90.50.00.0001 1 |
| 90.50.10.0403 | 05.01 | return | Cursor-1 | a checker (not the builder) runs wf check 90.50.10.0403 1 |
| 90.50.10.0424 | 05.03 | return | Grok-5 | a checker (not the builder) runs wf check 90.50.10.0424 3 |

## Check counts (`node run-checks.mjs`)

| Step | Result |
| --- | --- |
| `gen-board-data.mjs` | 16 pages (fixture fallback) |
| `check-board.mjs` | 16 ok, 0 fail |
| `check-signin-log-names.mjs` | 9 ok, 0 fail |
| `check-last-event.mjs` | 24 ok, 0 fail |
| `check-step-tally.mjs` | 9 ok, 0 fail |
| `check-next-acts.mjs` | 10 ok, 0 fail |
| `check-claims-next.mjs` | 8 ok, 0 fail |
| **run-checks** | **7 passed, 0 failed** |

## Manual spot-check

- Live `node serve.mjs` @ `http://127.0.0.1:8765/`: claims table headers include **Next**; three rows show the checker next sentences above.
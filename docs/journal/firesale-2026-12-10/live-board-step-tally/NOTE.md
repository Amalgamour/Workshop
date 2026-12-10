# Live board — step tally above book board (trial)

Trial only. **Not seated, not merged, no PR.** Branch `firesale/live-board-step-tally-2026-12-10` starts from `firesale/live-board-last-event-2026-12-10` @ `daae2630484579fe8b1eb6c66f772fa93d727d41`.

## What the tally shows (read-only)

Above the book table, two rollups over **readable** page rows only:

1. **Pass counts** — sums each row’s existing `counts` object from `bookRowFromPage`: `draft`, `packed` / `ready` (display groups over stored tail `pack`), `open`, `return`, `review`, `closed`.
2. **Pages by current step** — counts readable pages by that row’s display `step` (current live pass, or `none` when there is no live pass).

A third line reports **unreadable** page logs (parse/fold errors): not included in either rollup.

## What changed

- **`scratch/wm-live-board/board-core.mjs`** — `PASS_COUNT_KEYS`, `stepTallyFromRows(rows)`.
- **`scratch/wm-live-board/load-board.mjs`** — adds `tally` to the board payload (live API and snapshot).
- **`scratch/wm-live-board/index.html`** — tally panel markup and plain labels.
- **`scratch/wm-live-board/board.js`** — `renderStepTally(data.tally)` before the book table.
- **`scratch/wm-live-board/styles.css`** — compact tally panel styles.
- **`scratch/wm-live-board/check-step-tally.mjs`** — asserts tally math and UI wiring; fails on 0 pages.
- **`scratch/wm-live-board/run-checks.mjs`** — fifth step.
- **`scratch/wm-live-board/board-data.js`** — regenerated (includes `tally`).

### Unchanged (per scope)

- Book columns: Page, Step, Claimed by, Lock held by, Next, Log.
- **Passes with a claim (from log)** section.
- Sign-in: unsecured banner, local name, wf log actors list.
- Stored tail semantics (`pack` until claim; packed/ready are display only).
- Shipped wf source — not edited.

## Checks

Command: `node scratch/wm-live-board/run-checks.mjs` (from `scratch/wm-live-board/`, fixture pages at `scratch/wm-board-spike/fixture/pages`).

| Step | Result |
|------|--------|
| `gen-board-data.mjs` | passed |
| `check-board.mjs` | 16 ok, 0 fail |
| `check-signin-log-names.mjs` | 9 ok, 0 fail |
| `check-last-event.mjs` | 24 ok, 0 fail |
| `check-step-tally.mjs` | 9 ok, 0 fail |
| **run-checks summary** | **5 passed, 0 failed** |

### Fixture tally values (at check time)

- Pass counts: draft=0, packed=1, ready=0, open=0, return=3, review=0, closed=23
- Pages by step: none=12, packed=1, return=3
- Unreadable: 0

## Open question (none blocking)

None recorded.

## Status

Trial branch pushed for review only.
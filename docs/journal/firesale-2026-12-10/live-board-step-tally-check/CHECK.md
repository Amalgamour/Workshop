# Live board step tally — checker report

## Scope

| Item | Value |
|------|-------|
| Trial branch | `firesale/live-board-step-tally-2026-12-10` |
| Trial commit | `0ae4cb31af395e121d7633e0c2118fb352e2cc4b` |
| Parent trial | `firesale/live-board-last-event-2026-12-10` @ `daae2630484579fe8b1eb6c66f772fa93d727d41` |
| Checker branch | `firesale/live-board-step-tally-check-2026-12-10` |
| Mode | Read-only verification; trial tree not modified |

## Fixture pages

- Path: `scratch/wm-board-spike/fixture/pages`
- Page logs found: **16** (`log.jsonl` under one directory per page address)
- `run-checks` source label: fixture fallback at the path above (not 0 pages — check is valid)

## `run-checks.mjs` (node `scratch/wm-live-board/run-checks.mjs`)

| Suite | Result |
|-------|--------|
| **run-checks** | **5 passed, 0 failed** |
| check-board | 16 ok, 0 fail (16 rows) |
| check-signin-log-names | 9 ok, 0 fail |
| check-last-event | 24 ok, 0 fail |
| check-step-tally | 9 ok, 0 fail |

### check-step-tally reported counts

- Readable / unreadable: **16** / **0**
- Pass counts (summed across readable rows): `draft=0` `packed=1` `ready=0` `open=0` `return=3` `review=0` `closed=23`
- Pages by current display step: `none=12` `packed=1` `return=3`

## Independent rollup

Recomputed with `stepTallyFromRows(payload.rows)` on the same fixture load (separate from the checker script’s duplicate loop in `check-step-tally.mjs`):

- Matches Prima expected values exactly (16 fixture pages).
- `check-step-tally` also asserts `stepTallyFromRows` agrees with its independent `tallyFromRowsIndependent` implementation.

## UI and behavior (static + checks)

| Requirement | Status |
|-------------|--------|
| Book columns: Page, Step, Claimed by, Lock held by, Next, Log | OK (`index.html`; `check-step-tally` / `check-last-event`) |
| Claimed by vs Lock held by separate | OK |
| Claims section: “Passes with a claim (from log)” | OK |
| Sign-in local, unsecured; names-from-logs list | OK (`check-signin-log-names`, `check-last-event`) |
| Log column: entry count, last time, last event kind, actor when present | OK (`board.js` `logCell`; `check-last-event`) |
| Read-only tally above board: pass counts + pages by step | OK |
| Unreadable pages reported separately, excluded from tallies | OK (0 unreadable on fixture) |
| Packed / ready documented as display groups; stored tail stays `pack` until claim | OK (`index.html`, `board-core.mjs`, tally labels `packed (display)` / `ready (display)` in `board.js`) |

## `wf` source

- Diff `parent..trial`: changes only under `docs/journal/...` and `scratch/wm-live-board/` (9 files).
- No `wf/` tree in this repository; no workflow engine source files in the trial diff.

## Expected vs observed (Prima rerun, 16 fixture pages)

| Metric | Expected | Observed |
|--------|----------|----------|
| Pass counts | draft=0 packed=1 ready=0 open=0 return=3 review=0 closed=23 | Match |
| Pages by step | none=12 packed=1 return=3 | Match |
| Unreadable | 0 | Match |
| run-checks | 5 passed, 0 failed | Match |

## Verdict

**PASS** — Fixture present (16 pages), automated checks and independent rollup match expected tallies, prior live-board invariants hold, labels treat packed/ready as display groups rather than stored tails, and the trial does not touch `wf` source.

## Checker commit

This document only; trial commit unchanged.

Model: Cursor (checker)
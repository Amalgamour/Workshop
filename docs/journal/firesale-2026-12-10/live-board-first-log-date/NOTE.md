# Live board — pages by first log date (trial)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-first-log-date-2026-12-10`
- **Parent:** `firesale/live-board-first-pass-holder-2026-12-10` @ `65ff09df95573a9a70a2f497c959890fa7f412d9`

## What changed

- Added `firstTime` on each readable book row from the init entry in the page log (`isoTime` of the first event).
- Added `firstLogDateFromRow`, `pagesByFirstLogDateFromRows` in `board-core.mjs` and `pagesByFirstLogDate` on the board payload (UTC calendar date `YYYY-MM-DD` from `firstTime`).
- Tally panel: new read-only **Pages by first log date** list (after **Pages by first pass holder**), still above the book table. Not last log date, page step, or log entry count.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-first-log-date.mjs` wired in `run-checks.mjs`.

## First log date groups (16-page fixture)

Grouping rule: UTC date of the init entry on each page log. Unreadable logs excluded.

| Date | Pages |
| --- | --- |
| 2026-11-19 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0404, 90.50.10.0415, 90.50.10.0701, 90.50.10.0702, 90.50.10.0703 (7) |
| 2026-11-23 | 90.50.10.0407, 90.50.10.0408, 90.50.10.0416, 90.50.10.0419, 90.50.10.0423, 90.50.10.0424, 90.50.10.0426, 90.50.10.0704, 90.50.10.0705 (9) |

Unreadable pages on fixture: **0**.

Sanity: `90.50.10.0404` first log date **2026-11-19**, last log date **2026-11-23**. `90.50.10.0701` first log date **2026-11-19**, last log date **2026-11-25**.

## Check counts (`node scratch/wm-live-board/run-checks.mjs`)

| Step | Result |
| --- | --- |
| `gen-board-data.mjs` | 16 pages (fixture fallback) |
| `check-board.mjs` | 16 ok, 0 fail |
| `check-signin-log-names.mjs` | 9 ok, 0 fail |
| `check-last-event.mjs` | 24 ok, 0 fail |
| `check-step-tally.mjs` | 9 ok, 0 fail |
| `check-next-acts.mjs` | 10 ok, 0 fail |
| `check-claims-next.mjs` | 8 ok, 0 fail |
| `check-claimed-by.mjs` | 10 ok, 0 fail |
| `check-lock-held-by.mjs` | 9 ok, 0 fail |
| `check-last-event-kind.mjs` | 13 ok, 0 fail |
| `check-last-event-actor.mjs` | 13 ok, 0 fail |
| `check-prime.mjs` | 10 ok, 0 fail |
| `check-pass-count.mjs` | 12 ok, 0 fail |
| `check-latest-pass-holder.mjs` | 16 ok, 0 fail |
| `check-closed-count.mjs` | 13 ok, 0 fail |
| `check-last-log-date.mjs` | 12 ok, 0 fail |
| `check-entry-count.mjs` | 19 ok, 0 fail |
| `check-first-pass-holder.mjs` | 17 ok, 0 fail |
| `check-first-log-date.mjs` | 14 ok, 0 fail |
| **run-checks** | **19 passed, 0 failed** |
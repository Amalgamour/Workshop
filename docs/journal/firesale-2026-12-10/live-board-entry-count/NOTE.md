# Live board — pages by log entry count (trial)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-entry-count-2026-12-10`
- **Parent:** `firesale/live-board-last-log-date-2026-12-10` @ `303aabd4584d94b62abc3cab156382ec80e53bfb`

## What changed

- Added `logEntryCountFromRow` and `pagesByLogEntryCountFromRows` in `board-core.mjs` and `pagesByLogEntryCount` on the board payload (groups readable rows by each row's existing `entries` value from the page log).
- Tally panel: new read-only **Pages by log entry count** list (after **Pages by last log date**), still above the book table. Not pass count, closed pass count, or page step.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-entry-count.mjs` wired in `run-checks.mjs`.

## Log entry count groups (16-page fixture)

Grouping rule: each readable row's existing `entries` field. Unreadable logs excluded; count reported in the list footer.

| Entries | Pages |
| --- | --- |
| 8 | 90.50.10.0426 |
| 9 | 90.50.00.0001, 90.50.10.0403 |
| 11 | 90.50.10.0408, 90.50.10.0415, 90.50.10.0704 |
| 12 | 90.50.10.0407, 90.50.10.0416 |
| 20 | 90.50.10.0703 |
| 21 | 90.50.10.0705 |
| 22 | 90.50.10.0404, 90.50.10.0419 |
| 23 | 90.50.10.0423 |
| 29 | 90.50.10.0702 |
| 42 | 90.50.10.0701 |
| 57 | 90.50.10.0424 |

Unreadable pages on fixture: **0**.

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
| **run-checks** | **17 passed, 0 failed** |
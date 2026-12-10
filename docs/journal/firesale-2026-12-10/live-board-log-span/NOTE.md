# Live board — pages by log span days (trial)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-log-span-2026-12-10`
- **Parent:** `firesale/live-board-grant-count-2026-12-10` @ `e0af6c661e2262f01e5e4f145a6c54acdba9121a`

## What changed

- Added `logSpanDaysFromRow`, `pagesByLogSpanDaysFromRows` in `board-core.mjs` and `pagesByLogSpanDays` on the board payload.
- Tally panel: new read-only **Pages by log span days** list (after **Pages by grant entry count**), still above the book table. UTC calendar days from first to last log entry; same date → 0. Not first log date, last log date, or log entry count.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-log-span.mjs` wired in `run-checks.mjs`.
- `pagesByGrantEntryCountFromRows` unchanged and still on the payload.

## Log span days groups (16-page fixture)

Grouping rule: for each readable page, `last` UTC calendar date minus `first` UTC calendar date (from init / last log timestamps on the row). Unreadable logs excluded.

| Log span days | Pages |
| --- | --- |
| 0 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0408, 90.50.10.0416, 90.50.10.0426, 90.50.10.0704, 90.50.10.0705 (7) |
| 2 | 90.50.10.0407, 90.50.10.0419, 90.50.10.0423 (3) |
| 4 | 90.50.10.0404, 90.50.10.0415, 90.50.10.0702, 90.50.10.0703 (4) |
| 6 | 90.50.10.0701 (1) |
| 15 | 90.50.10.0424 (1) |

Unreadable pages on fixture: **0**.

Sanity: `90.50.10.0424` spans **15** UTC days (2026-11-23 → 2026-12-08) and has **57** log entries. `90.50.10.0404` spans **4** days (2026-11-19 → 2026-11-23). `90.50.00.0001` spans **0** days.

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
| `check-face-count.mjs` | 19 ok, 0 fail |
| `check-claim-count.mjs` | 17 ok, 0 fail |
| `check-distinct-actors.mjs` | 17 ok, 0 fail |
| `check-distinct-kinds.mjs` | 18 ok, 0 fail |
| `check-elevate-count.mjs` | 14 ok, 0 fail |
| `check-grant-count.mjs` | 15 ok, 0 fail |
| `check-log-span.mjs` | 18 ok, 0 fail |
| **run-checks** | **26 passed, 0 failed** |
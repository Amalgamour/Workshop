# Live board — pages by prime entry count (trial)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-prime-count-2026-12-10`
- **Parent:** `firesale/live-board-tool-count-2026-12-10` @ `cab2255fa69dcb90e7a67ba3b5345f6fb3d4a3fd`

## What changed

- Added `primeEntryCountFromRow`, `pagesByPrimeEntryCountFromRows` in `board-core.mjs`; row field `primeEntries` counts log entries whose `role` is exactly `prime`.
- Tally panel: new read-only **Pages by prime entry count** list (after **Pages by tool entry count**), still above the book table. Not the page prime field, tool entry count, or log entry count.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-prime-count.mjs` wired in `run-checks.mjs`.
- `pagesByToolEntryCountFromRows` unchanged and still on the payload.

## Prime entry count groups (16-page fixture)

Grouping rule: for each readable page, count how many log entries have `role` exactly `prime`. Unreadable logs excluded.

| Prime entries | Pages |
| --- | --- |
| 5 | 90.50.00.0001, 90.50.10.0403 (2) |
| 6 | 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0704 (4) |
| 7 | 90.50.10.0416, 90.50.10.0426 (2) |
| 11 | 90.50.10.0404, 90.50.10.0703 (2) |
| 12 | 90.50.10.0419, 90.50.10.0705 (2) |
| 13 | 90.50.10.0423 (1) |
| 16 | 90.50.10.0702 (1) |
| 19 | 90.50.10.0424 (1) |
| 24 | 90.50.10.0701 (1) |

Unreadable pages on fixture: **0**.

Sanity: `90.50.10.0701` has **24** prime entries and **42** log entries. `90.50.10.0424` has **19** prime entries and **57** log entries. `90.50.10.0426` has **7** prime entries, **8** log entries, and page prime **Claude**.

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
| `check-distinct-dates.mjs` | 17 ok, 0 fail |
| `check-distinct-roles.mjs` | 17 ok, 0 fail |
| `check-person-count.mjs` | 16 ok, 0 fail |
| `check-tool-count.mjs` | 18 ok, 0 fail |
| `check-prime-count.mjs` | 22 ok, 0 fail |
| **run-checks** | **31 passed, 0 failed** |
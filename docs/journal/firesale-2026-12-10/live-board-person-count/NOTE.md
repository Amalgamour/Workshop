# Live board — pages by person entry count (trial)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-person-count-2026-12-10`
- **Parent:** `firesale/live-board-distinct-roles-2026-12-10` @ `b1a3aa2a3b09b5c647bb63945a3d6b80fd194962`

## What changed

- Added `personEntryCountFromRow`, `pagesByPersonEntryCountFromRows` in `board-core.mjs`; row field `personEntries` counts log entries whose `role` is exactly `person`.
- Tally panel: new read-only **Pages by person entry count** list (after **Pages by distinct log roles**), still above the book table. Not distinct log roles, grant entry count, or the page's person field (fixture pages all have person field `matthew`).
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-person-count.mjs` wired in `run-checks.mjs`.
- `pagesByDistinctLogRolesFromRows` unchanged and still on the payload.

## Person entry count groups (16-page fixture)

Grouping rule: for each readable page, count how many log entries have `role` exactly `person`. Unreadable logs excluded.

| Person entries | Pages |
| --- | --- |
| 1 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0426, 90.50.10.0701, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 (12) |
| 2 | 90.50.10.0404, 90.50.10.0419, 90.50.10.0423 (3) |
| 3 | 90.50.10.0424 (1) |

Unreadable pages on fixture: **0**.

Sanity: `90.50.10.0424` has **3** person entries and **1** grant entry. `90.50.10.0404` has **2** person entries and **1** grant entry. `90.50.10.0423` has **2** person entries, **1** grant entry, and last event kind `grant`.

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
| **run-checks** | **29 passed, 0 failed** |
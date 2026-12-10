# Live board — pages by elevate entry count (trial)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-elevate-count-2026-12-10`
- **Parent:** `firesale/live-board-distinct-kinds-2026-12-10` @ `97a6ce2d6e9199fa8e8ebf4504e5c61a588926e3`

## What changed

- Added `elevateEntries` on each readable book row (count of log events with `kind === "elevate"`).
- Added `elevateEntryCountFromRow`, `pagesByElevateEntryCountFromRows` in `board-core.mjs` and `pagesByElevateEntryCount` on the board payload.
- Tally panel: new read-only **Pages by elevate entry count** list (after **Pages by distinct log kinds**), still above the book table. Not page step, last event kind, or pass count.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-elevate-count.mjs` wired in `run-checks.mjs`.
- `pagesByDistinctLogKindsFromRows` unchanged and still on the payload.

## Elevate entry count groups (16-page fixture)

Grouping rule: number of log entries with kind `elevate` on each page. Unreadable logs excluded.

| Elevate entries | Pages |
| --- | --- |
| 0 | 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0419, 90.50.10.0423, 90.50.10.0426, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 (10) |
| 1 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0404, 90.50.10.0407, 90.50.10.0424, 90.50.10.0701 (6) |

Unreadable pages on fixture: **0**.

Sanity: `90.50.10.0424` has **1** elevate entry (page step is not decided by this count). `90.50.10.0426` has **0** elevate entries and **1** pass.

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
| **run-checks** | **24 passed, 0 failed** |
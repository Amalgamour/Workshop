# Live board — pages by grant entry count (trial)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-grant-count-2026-12-10`
- **Parent:** `firesale/live-board-elevate-count-2026-12-10` @ `bfb88bb7fd8286510c2d4db02a675135265963bb`

## What changed

- Added `grantEntries` on each readable book row (count of log events with `kind === "grant"`).
- Added `grantEntryCountFromRow`, `pagesByGrantEntryCountFromRows` in `board-core.mjs` and `pagesByGrantEntryCount` on the board payload.
- Tally panel: new read-only **Pages by grant entry count** list (after **Pages by elevate entry count**), still above the book table. Not page step, last event kind, or lock held by.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-grant-count.mjs` wired in `run-checks.mjs`.
- `pagesByElevateEntryCountFromRows` unchanged and still on the payload.

## Grant entry count groups (16-page fixture)

Grouping rule: number of log entries with kind `grant` on each page. Unreadable logs excluded.

| Grant entries | Pages |
| --- | --- |
| 0 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0426, 90.50.10.0701, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 (12) |
| 1 | 90.50.10.0404, 90.50.10.0419, 90.50.10.0423, 90.50.10.0424 (4) |

Unreadable pages on fixture: **0**.

Sanity: `90.50.10.0423` has **1** grant entry and last event kind **grant**. `90.50.10.0404` has **1** grant entry and last event kind **close**. `90.50.10.0424` has **1** grant entry.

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
| **run-checks** | **25 passed, 0 failed** |
# Live board — pages by claim entry count (trial)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-claim-count-2026-12-10`
- **Parent:** `firesale/live-board-face-count-2026-12-10` @ `5e15334790e3a1ac88b1ace9bdbce64b8cf868c2`

## What changed

- Added `claimEntries` on each readable book row (count of log entries with kind `claim` in the page log).
- Added `claimEntryCountFromRow`, `pagesByClaimEntryCountFromRows` in `board-core.mjs` and `pagesByClaimEntryCount` on the board payload.
- Tally panel: new read-only **Pages by claim entry count** list (after **Pages by face entry count**), still above the book table. Not pass count, claimed by, or page step.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-claim-count.mjs` wired in `run-checks.mjs`.
- `pagesByFaceEntryCountFromRows` unchanged and still on the payload.

## Claim entry count groups (16-page fixture)

Grouping rule: number of log entries with kind `claim` on each page log. Unreadable logs excluded.

| Claim entries | Pages |
| --- | --- |
| 0 | 90.50.10.0426 (1) |
| 1 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0704 (7) |
| 2 | 90.50.10.0404, 90.50.10.0419, 90.50.10.0423, 90.50.10.0424, 90.50.10.0703, 90.50.10.0705 (6) |
| 3 | 90.50.10.0702 (1) |
| 4 | 90.50.10.0701 (1) |

Unreadable pages on fixture: **0**.

Sanity: `90.50.10.0424` has **2** claim entries and **3** passes. `90.50.10.0426` has **0** claim entries and **1** pass.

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
| **run-checks** | **21 passed, 0 failed** |
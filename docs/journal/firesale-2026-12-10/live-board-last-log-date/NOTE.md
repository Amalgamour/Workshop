# Live board — pages by last log date (trial)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-last-log-date-2026-12-10`
- **Parent:** `firesale/live-board-closed-count-2026-12-10` @ `15d09588bc95b0fc8d0a0f83ef3340f1f90108ff`

## What changed

- Added `lastLogDateFromRow` and `pagesByLastLogDateFromRows` in `board-core.mjs` and `pagesByLastLogDate` on the board payload (groups readable rows by the UTC calendar date of each row's existing `lastTime`; `none` when missing or empty).
- Tally panel: new read-only **Pages by last log date** list (after **Pages by closed pass count**), still above the book table. Not page step, last event kind, or pass count.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-last-log-date.mjs` wired in `run-checks.mjs`.

## Last-log-date groups (16-page fixture)

Grouping rule: date portion before `T` in each readable row's `lastTime`. Unreadable logs excluded; count reported in the list footer.

| Last log date (UTC) | Pages |
| --- | --- |
| 2026-11-19 | 90.50.00.0001, 90.50.10.0403 |
| 2026-11-23 | 90.50.10.0404, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0426, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 |
| 2026-11-25 | 90.50.10.0407, 90.50.10.0419, 90.50.10.0423, 90.50.10.0701 |
| 2026-12-08 | 90.50.10.0424 |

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
| **run-checks** | **16 passed, 0 failed** |
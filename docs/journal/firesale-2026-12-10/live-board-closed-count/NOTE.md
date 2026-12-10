# Live board — pages by closed pass count (trial)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-closed-count-2026-12-10`
- **Parent:** `firesale/live-board-latest-pass-holder-2026-12-10` @ `a845bea019362324723b17f30c753c7dd619dc2e`

## What changed

- Added `closedPassCountFromRow` and `pagesByClosedPassCountFromRows` in `board-core.mjs` and `pagesByClosedPassCount` on the board payload (groups readable rows by each row's existing `counts.closed`; withdrawn passes are not closed passes).
- Tally panel: new read-only **Pages by closed pass count** list (after **Pages by latest pass holder**), still above the book table. Not page step, total pass count, claimed by, lock held by, prime, or last event actor.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-closed-count.mjs` wired in `run-checks.mjs`.

## Closed-pass-count groups (16-page fixture)

Grouping rule: `counts.closed` on each readable book row. Unreadable logs excluded; count reported in the list footer.

| Closed passes | Pages |
| --- | --- |
| 0 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0426 |
| 1 | 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0424, 90.50.10.0704 |
| 2 | 90.50.10.0404, 90.50.10.0419, 90.50.10.0423, 90.50.10.0703, 90.50.10.0705 |
| 3 | 90.50.10.0702 |
| 4 | 90.50.10.0701 |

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
| **run-checks** | **15 passed, 0 failed** |
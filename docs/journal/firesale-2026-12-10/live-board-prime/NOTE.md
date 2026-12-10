# Live board — pages by prime (Stage 2)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-prime-2026-12-10`
- **Parent:** `firesale/live-board-last-event-actor-2026-12-10` @ `80309fd6c00383fa88b55c9556763b7f4888832e`

## What changed

- Added `pagesByPrimeFromRows` in `board-core.mjs` and `pagesByPrime` on the board payload.
- Tally panel: new read-only **Pages by prime** list (after **Pages by last event actor**), grouped by each readable row’s existing `prime` from the page log (or `none` when missing). Not step, claimed by, lock held by, or last event actor.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-prime.mjs` wired in `run-checks.mjs`.

## Prime groups (16-page fixture)

Grouping rule: each readable book row’s `prime`; missing prime → `none`. Unreadable logs excluded; count reported in the list footer.

| Prime | Pages |
| --- | --- |
| `Claude` | 90.50.10.0426 |
| `prima` | 90.50.00.0001, 90.50.10.0403, 90.50.10.0404, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0419, 90.50.10.0423, 90.50.10.0424, 90.50.10.0701, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 |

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
| **run-checks** | **12 passed, 0 failed** |
# Live board — pages by lock held by (Stage 2)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-lock-held-by-2026-12-10`
- **Parent:** `firesale/live-board-claimed-by-2026-12-10` @ `df0c996286fcbe4fc5c457c92977621ce6accab2`

## What changed

- Added `pagesByLockHeldByFromRows` in `board-core.mjs` and `pagesByLockHeldBy` on the board payload.
- Tally panel: new read-only **Pages by lock held by** list (after **Pages by claimed by**), grouped by each readable row’s book `Lock held by` field. Claimed by is not merged into this list.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-lock-held-by.mjs` wired in `run-checks.mjs`.

## Lock-held-by groups (16-page fixture)

Grouping rule: each readable book row’s existing `lockHeldBy` (live pass hold from the log, or `none`). Unreadable logs excluded; count reported in the list footer.

| Lock held by | Pages |
| --- | --- |
| `Grok-5` | 90.50.10.0424 |
| `none` | 90.50.00.0001, 90.50.10.0403, 90.50.10.0404, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0419, 90.50.10.0423, 90.50.10.0426, 90.50.10.0701, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 |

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
| **run-checks** | **9 passed, 0 failed** |
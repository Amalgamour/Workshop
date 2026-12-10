# Live board — pages by claimed by (Stage 2)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-claimed-by-2026-12-10`
- **Parent:** `firesale/live-board-claims-next-2026-12-10` @ `e6574f58be043f86a8e04717aae5b739a0650624`

## What changed

- Added `pagesByClaimedByFromRows` in `board-core.mjs` and `pagesByClaimedBy` on the board payload.
- Tally panel: new read-only **Pages by claimed by** list (after **Pages by next act**), grouped by each readable row’s book `Claimed by` field. Lock held by is not merged into this list.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-claimed-by.mjs` wired in `run-checks.mjs`.

## Claimed-by groups (16-page fixture)

Grouping rule: each readable book row’s existing `claimedBy` (current live pass claim from the log, or `none`). Unreadable logs excluded; count reported in the list footer.

| Claimed by | Pages |
| --- | --- |
| `Cursor-1` | 90.50.00.0001, 90.50.10.0403 |
| `Grok-5` | 90.50.10.0424 |
| `none` | 90.50.10.0404, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0419, 90.50.10.0423, 90.50.10.0426, 90.50.10.0701, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 |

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
| **run-checks** | **8 passed, 0 failed** |
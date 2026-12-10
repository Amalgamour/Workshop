# Live board — pages by pass count (Stage 2 trial)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-pass-count-2026-12-10`
- **Parent:** `firesale/live-board-prime-2026-12-10` @ `a09cd626bac05292ecd20e7c6d37e46410c51aee`

## What changed

- Added `pagesByPassCountFromRows` in `board-core.mjs` and `pagesByPassCount` on the board payload (groups readable rows by `passes` array length; 0 when empty).
- Tally panel: new read-only **Pages by pass count** list (after **Pages by prime**), still above the book table. Not step, claimed by, lock held by, or prime.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-pass-count.mjs` wired in `run-checks.mjs`.

## Pass-count groups (16-page fixture)

Grouping rule: each readable row’s existing `passes` list length. Unreadable logs excluded; count reported in the list footer.

| Pass count | Pages |
| --- | --- |
| 1 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0426, 90.50.10.0704 |
| 2 | 90.50.10.0404, 90.50.10.0419, 90.50.10.0423, 90.50.10.0703, 90.50.10.0705 |
| 3 | 90.50.10.0424, 90.50.10.0702 |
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
| **run-checks** | **13 passed, 0 failed** |
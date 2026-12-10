# Live board — pages by latest pass holder (Stage 2 trial)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-latest-pass-holder-2026-12-10`
- **Parent:** `firesale/live-board-pass-count-2026-12-10` @ `1d2ff9a5af440efee4a87e7d3a0675783680dd3e`

## What changed

- Added `latestPassHolderLabelFromRow` and `pagesByLatestPassHolderFromRows` in `board-core.mjs` and `pagesByLatestPassHolder` on the board payload (groups readable rows by the `holder` on the last pass in each row's existing `passes` array; `none` when empty, missing, blank, or `—`).
- Tally panel: new read-only **Pages by latest pass holder** list (after **Pages by pass count**), still above the book table. Not step, claimed by, lock held by, prime, or last event actor.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-latest-pass-holder.mjs` wired in `run-checks.mjs`.

## Latest-pass-holder groups (16-page fixture)

Grouping rule: last entry in each readable row's `passes` array (highest pass number). Unreadable logs excluded; count reported in the list footer.

| Latest pass holder | Pages |
| --- | --- |
| Claude | 90.50.10.0702, 90.50.10.0705 |
| Codex | 90.50.10.0703, 90.50.10.0704 |
| Cursor-1 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0404, 90.50.10.0415 |
| Grok-1 | 90.50.10.0407, 90.50.10.0416, 90.50.10.0701 |
| Grok-2 | 90.50.10.0408, 90.50.10.0423 |
| Grok-3 | 90.50.10.0419 |
| Grok-5 | 90.50.10.0424 |
| none | 90.50.10.0426 |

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
| **run-checks** | **14 passed, 0 failed** |
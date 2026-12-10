# Live board — pages by last event kind (Stage 2)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-last-event-kind-2026-12-10`
- **Parent:** `firesale/live-board-lock-held-by-2026-12-10` @ `ebc75c5a6502958dce32ed4026b9acfcf0fed12c`

## What changed

- Added `pagesByLastEventKindFromRows` in `board-core.mjs` and `pagesByLastEventKind` on the board payload.
- Tally panel: new read-only **Pages by last event kind** list (after **Pages by lock held by**), grouped by each readable row’s existing `lastEventKind` from the final log entry. Not step, claimed by, or lock held by.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-last-event-kind.mjs` wired in `run-checks.mjs`.

## Last-event-kind groups (16-page fixture)

Grouping rule: each readable book row’s `lastEventKind`. Unreadable logs excluded; count reported in the list footer.

| Last event kind | Pages |
| --- | --- |
| `close` | 90.50.10.0404, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0419, 90.50.10.0701, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 |
| `elevate` | 90.50.00.0001, 90.50.10.0403 |
| `grant` | 90.50.10.0423 |
| `pack` | 90.50.10.0426 |
| `return` | 90.50.10.0424 |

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
| **run-checks** | **10 passed, 0 failed** |
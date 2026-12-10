# Live board — pages by distinct log kinds (trial)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-distinct-kinds-2026-12-10`
- **Parent:** `firesale/live-board-distinct-actors-2026-12-10` @ `f97f46d702935e83e1adf761e077929a524993be`

## What changed

- Added `distinctLogKindCount` on each readable book row (count of distinct non-empty `kind` strings in the page log via `logKindsFromEvents`).
- Added `distinctLogKindCountFromRow`, `pagesByDistinctLogKindsFromRows` in `board-core.mjs` and `pagesByDistinctLogKinds` on the board payload.
- Tally panel: new read-only **Pages by distinct log kinds** list (after **Pages by distinct log actors**), still above the book table. Not log entry count, last event kind, or page step.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-distinct-kinds.mjs` wired in `run-checks.mjs`.
- `pagesByDistinctLogActorsFromRows` unchanged and still on the payload.

## Distinct log kinds groups (16-page fixture)

Grouping rule: number of different kind values appearing in each page log. Unreadable logs excluded.

| Distinct log kinds | Pages |
| --- | --- |
| 4 | 90.50.10.0426 (1) |
| 7 | 90.50.00.0001, 90.50.10.0403 (2) |
| 9 | 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 (7) |
| 10 | 90.50.10.0407, 90.50.10.0419, 90.50.10.0423, 90.50.10.0701 (4) |
| 11 | 90.50.10.0404 (1) |
| 15 | 90.50.10.0424 (1) |

Unreadable pages on fixture: **0**.

Sanity: `90.50.10.0424` has **15** distinct log kinds and **57** log entries. `90.50.10.0426` has **4** distinct log kinds and **8** log entries.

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
| **run-checks** | **23 passed, 0 failed** |
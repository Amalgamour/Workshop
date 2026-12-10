# Live board — pages by distinct log actors (trial)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-distinct-actors-2026-12-10`
- **Parent:** `firesale/live-board-claim-count-2026-12-10` @ `4215da7d229ebad296d3194f2fc64c8b957eeb82`

## What changed

- Added `distinctLogActorCount` on each readable book row (count of distinct non-empty `actor` strings in the page log via `logActorsFromEvents`).
- Added `distinctLogActorCountFromRow`, `pagesByDistinctLogActorsFromRows` in `board-core.mjs` and `pagesByDistinctLogActors` on the board payload.
- Tally panel: new read-only **Pages by distinct log actors** list (after **Pages by claim entry count**), still above the book table. Not claimed by, lock held by, last event actor, or prime.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-distinct-actors.mjs` wired in `run-checks.mjs`.
- `pagesByClaimEntryCountFromRows` unchanged and still on the payload.

## Distinct log actors groups (16-page fixture)

Grouping rule: number of different actor names appearing in each page log. Unreadable logs excluded.

| Distinct log actors | Pages |
| --- | --- |
| 2 | 90.50.10.0426 (1) |
| 4 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0419, 90.50.10.0423, 90.50.10.0704, 90.50.10.0705 (9) |
| 5 | 90.50.10.0407, 90.50.10.0424, 90.50.10.0703 (3) |
| 6 | 90.50.10.0404, 90.50.10.0702 (2) |
| 7 | 90.50.10.0701 (1) |

Unreadable pages on fixture: **0**.

Sanity: `90.50.10.0701` has **7** distinct log actors and **claimed by** `none`. `90.50.10.0426` has **2** distinct log actors (Claude and matthew).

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
| **run-checks** | **22 passed, 0 failed** |
# Live board — pages by distinct log roles (trial)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-distinct-roles-2026-12-10`
- **Parent:** `firesale/live-board-distinct-dates-2026-12-10` @ `c93dd0d345242bb7e0fd8a615be529630e46ee77`

## What changed

- Added `logRolesFromEvents`, `distinctLogRoleCountFromRow`, `pagesByDistinctLogRolesFromRows` in `board-core.mjs`; row field `distinctLogRoleCount` from log entry `role` values (entries with no role skipped).
- Tally panel: new read-only **Pages by distinct log roles** list (after **Pages by distinct log dates**), still above the book table. Not distinct log actors, distinct log kinds, or distinct log dates.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-distinct-roles.mjs` wired in `run-checks.mjs`.
- `pagesByDistinctLogDatesFromRows` unchanged and still on the payload.

## Distinct log roles groups (16-page fixture)

Grouping rule: for each readable page, count how many different non-empty `role` values appear on that page's log entries. Unreadable logs excluded.

| Distinct log roles | Pages |
| --- | --- |
| 2 | 90.50.10.0426 (1) |
| 4 | 90.50.00.0001, 90.50.10.0403 (2) |
| 5 | 90.50.10.0404, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0419, 90.50.10.0423, 90.50.10.0701, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 (12) |
| 6 | 90.50.10.0424 (1) |

Unreadable pages on fixture: **0**.

Sanity: `90.50.10.0426` has **2** distinct log roles (`person`, `prime`) and **2** distinct log actors. `90.50.00.0001` has **4** distinct log roles (`builder`, `person`, `prime`, `tool`) and **7** distinct log kinds. `90.50.10.0424` has **6** distinct log roles including `worker`.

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
| `check-elevate-count.mjs` | 14 ok, 0 fail |
| `check-grant-count.mjs` | 15 ok, 0 fail |
| `check-log-span.mjs` | 18 ok, 0 fail |
| `check-distinct-dates.mjs` | 17 ok, 0 fail |
| `check-distinct-roles.mjs` | 17 ok, 0 fail |
| **run-checks** | **28 passed, 0 failed** |
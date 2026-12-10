# Live board — pages by distinct log dates (trial)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-distinct-dates-2026-12-10`
- **Parent:** `firesale/live-board-log-span-2026-12-10` @ `f20f87e6dd3bb419c6552b479ebbe8a246e18038`

## What changed

- Added `utcCalendarDateFromEvent`, `distinctLogDatesFromEvents`, `distinctLogDateCountFromRow`, `pagesByDistinctLogDatesFromRows` in `board-core.mjs`; row field `distinctLogDateCount` from all log entry times.
- Tally panel: new read-only **Pages by distinct log dates** list (after **Pages by log span days**), still above the book table. Counts distinct UTC calendar dates per page log; not log span days, first log date, or last log date.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-distinct-dates.mjs` wired in `run-checks.mjs`.
- `pagesByLogSpanDaysFromRows` unchanged and still on the payload.

## Distinct log dates groups (16-page fixture)

Grouping rule: for each readable page, count how many different UTC calendar dates appear among that page's log entry timestamps. Unreadable logs excluded.

| Distinct log dates | Pages |
| --- | --- |
| 1 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0408, 90.50.10.0416, 90.50.10.0426, 90.50.10.0704, 90.50.10.0705 (7) |
| 2 | 90.50.10.0404, 90.50.10.0407, 90.50.10.0415, 90.50.10.0419, 90.50.10.0702, 90.50.10.0703 (6) |
| 3 | 90.50.10.0423, 90.50.10.0424 (2) |
| 4 | 90.50.10.0701 (1) |

Unreadable pages on fixture: **0**.

Sanity: `90.50.10.0423` has **3** distinct UTC dates (2026-11-23, 2026-11-24, 2026-11-25) and log span **2** days. `90.50.10.0701` has **4** distinct UTC dates and log span **6** days. `90.50.10.0424` has **3** distinct UTC dates and log span **15** days.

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
| **run-checks** | **27 passed, 0 failed** |
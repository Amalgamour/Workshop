# Live board distinct log dates — checker report

Read-only check of trial branch `firesale/live-board-distinct-dates-2026-12-10`. The trial was not modified.

| Field | Value |
| --- | --- |
| **Trial branch** | `firesale/live-board-distinct-dates-2026-12-10` |
| **Trial tip** | `c93dd0d345242bb7e0fd8a615be529630e46ee77` |
| **Parent** | `firesale/live-board-log-span-2026-12-10` @ `f20f87e6dd3bb419c6552b479ebbe8a246e18038` |
| **Checker branch** | `firesale/live-board-distinct-dates-check-2026-12-10` |
| **Trial note** | `docs/journal/firesale-2026-12-10/live-board-distinct-dates/NOTE.md` |

## Verdict

**PASS**

## Fixture and run-checks

- Fixture: `scratch/wm-board-spike/fixture/pages` — **16** page logs (required; 0-page fallback is not a valid check).
- Command: `node scratch/wm-live-board/run-checks.mjs`
- Exit code: **0**
- Summary: **27 passed, 0 failed**
- `check-distinct-dates.mjs`: **17 ok, 0 fail**
- `check-log-span.mjs`: **18 ok, 0 fail**
- `gen-board-data.mjs` wrote **16 pages** from fixture fallback.

## Checklist

### 1. Semantics — distinct UTC calendar dates, not span / first / last

- `utcCalendarDateFromEvent` extracts `YYYY-MM-DD` from each event’s ISO time (`scratch/wm-live-board/board-core.mjs`).
- `distinctLogDatesFromEvents` collects unique dates across **all** log entry times and sorts them.
- Row field `distinctLogDateCount` is set in `bookRowFromPage` as `distinctLogDatesFromEvents(p.events).length` (not `logSpanDaysFromRow`, `firstLogDate`, or `lastLogDate`).
- Tally heading text states: “Not log span days, first log date, or last log date.”

### 2. Expected groups (16-page fixture, unreadable **0**)

`check-distinct-dates.mjs` `FIXTURE_GROUPS` matches trial NOTE; run output confirmed four groups:

| Distinct log dates | Count | Pages |
| --- | --- | --- |
| 1 | 7 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0408, 90.50.10.0416, 90.50.10.0426, 90.50.10.0704, 90.50.10.0705 |
| 2 | 6 | 90.50.10.0404, 90.50.10.0407, 90.50.10.0415, 90.50.10.0419, 90.50.10.0702, 90.50.10.0703 |
| 3 | 2 | 90.50.10.0423, 90.50.10.0424 |
| 4 | 1 | 90.50.10.0701 |

Checker log: `pagesByDistinctLogDates matches rows: 16 readable, 0 unreadable`; `every readable row appears in its distinct-log-dates group`.

### 3. Sanity cases

From `check-distinct-dates.mjs` output:

- **90.50.10.0423** — 3 distinct UTC log dates (2026-11-23 … 2026-11-25), log span **2** days.
- **90.50.10.0701** — 4 distinct UTC log dates, log span **6** days.
- **90.50.10.0424** — 3 distinct UTC log dates, log span **15** days.

### 4. UI placement and book columns

- In `scratch/wm-live-board/index.html`, **Pages by distinct log dates** (`distinct-log-dates-groups`) immediately follows **Pages by log span days** and sits inside the tally block **above** `#board-table`.
- Book thead unchanged: **Page, Step, Claimed by, Lock held by, Next, Log**.

### 5. `pagesByLogSpanDaysFromRows` still returns groups

Function body ends with `return { groups, readablePages, unreadablePages };` (`board-core.mjs` ~L1220–1247). `check-distinct-dates.mjs` asserted: `pagesByLogSpanDaysFromRows still matches payload`.

### 6. No wf source in trial diff

`git diff f20f87e6..c93dd0d3` — 9 files, all under `docs/journal/...` and `scratch/wm-live-board/`; no wf paths.

## Trial diff (summary)

Parent → tip: +429 / −1 lines across NOTE, board-core, board-data, board.js, check-distinct-dates, index.html, load-board, run-checks, styles.css.
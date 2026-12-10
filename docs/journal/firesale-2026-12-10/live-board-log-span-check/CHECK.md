# Live board log span days — checker report

Read-only checker run against trial `firesale/live-board-log-span-2026-12-10`.

| Field | Value |
| --- | --- |
| **Trial branch** | `firesale/live-board-log-span-2026-12-10` |
| **Trial tip** | `f20f87e6dd3bb419c6552b479ebbe8a246e18038` |
| **Trial parent** | `firesale/live-board-grant-count-2026-12-10` @ `e0af6c661e2262f01e5e4f145a6c54acdba9121a` |
| **Checker branch** | `firesale/live-board-log-span-check-2026-12-10` |
| **Fixture pages** | 16 (`scratch/wm-board-spike/fixture/pages`) |
| **Command** | `node scratch/wm-live-board/run-checks.mjs` |
| **Verdict** | **PASS** |

## Fixture gate

- `scratch/wm-board-spike/fixture/pages` contains **16** page directories/logs.
- `gen-board-data.mjs` wrote board data from fixture fallback (not 0 pages).

## Automated check counts

| Step | ok | fail |
| --- | ---: | ---: |
| `gen-board-data.mjs` | 16 pages (fixture) | — |
| `check-board.mjs` | 16 | 0 |
| `check-signin-log-names.mjs` | 9 | 0 |
| `check-last-event.mjs` | 24 | 0 |
| `check-step-tally.mjs` | 9 | 0 |
| `check-next-acts.mjs` | 10 | 0 |
| `check-claims-next.mjs` | 8 | 0 |
| `check-claimed-by.mjs` | 10 | 0 |
| `check-lock-held-by.mjs` | 9 | 0 |
| `check-last-event-kind.mjs` | 13 | 0 |
| `check-last-event-actor.mjs` | 13 | 0 |
| `check-prime.mjs` | 10 | 0 |
| `check-pass-count.mjs` | 12 | 0 |
| `check-latest-pass-holder.mjs` | 16 | 0 |
| `check-closed-count.mjs` | 13 | 0 |
| `check-last-log-date.mjs` | 12 | 0 |
| `check-entry-count.mjs` | 19 | 0 |
| `check-first-pass-holder.mjs` | 17 | 0 |
| `check-first-log-date.mjs` | 14 | 0 |
| `check-face-count.mjs` | 19 | 0 |
| `check-claim-count.mjs` | 17 | 0 |
| `check-distinct-actors.mjs` | 17 | 0 |
| `check-distinct-kinds.mjs` | 18 | 0 |
| `check-elevate-count.mjs` | 14 | 0 |
| `check-grant-count.mjs` | 15 | 0 |
| `check-log-span.mjs` | 18 | 0 |
| **run-checks** | **26 passed** | **0 failed** |

## Manual criteria (8)

1. **Tally panel order** — PASS. `index.html` places `#log-span-days-groups` immediately after `#grant-entry-count-groups` and before `#board-table` (book table).
2. **Grouping rule** — PASS. `board-core.mjs` defines `utcCalendarDaySpan` and `logSpanDaysFromRow` using first/last log UTC calendar dates; same date → 0. `pagesByLogSpanDaysFromRows` skips unreadable rows and reports `unreadablePages` separately.
3. **Not first date / last date / entry count** — PASS. UI copy and `pagesByLogSpanDaysFromRows` docstring state span is neither first log date, last log date, nor entry count; distinct lists remain (`pagesByFirstLogDate`, `pagesByLastLogDate`, `pagesByLogEntryCount`).
4. **Expected fixture groups (unreadable 0)** — PASS (`check-log-span.mjs`):
   - **0** (7): 90.50.00.0001, 90.50.10.0403, 90.50.10.0408, 90.50.10.0416, 90.50.10.0426, 90.50.10.0704, 90.50.10.0705
   - **2** (3): 90.50.10.0407, 90.50.10.0419, 90.50.10.0423
   - **4** (4): 90.50.10.0404, 90.50.10.0415, 90.50.10.0702, 90.50.10.0703
   - **6** (1): 90.50.10.0701
   - **15** (1): 90.50.10.0424
5. **Sanity pages** — PASS:
   - 90.50.10.0424: span **15** (2026-11-23 → 2026-12-08), **57** log entries
   - 90.50.10.0404: span **4** (2026-11-19 → 2026-11-23)
   - 90.50.00.0001: span **0**
6. **Book columns** — PASS. Table headers remain Page, Step, Claimed by, Lock held by, Next, Log; multiple checks assert Claimed by and Lock held by stay separate.
7. **Earlier lists / grant entry count** — PASS. `pagesByGrantEntryCountFromRows` in `board-core.mjs` still returns `{ groups, readablePages, unreadablePages }`. `check-grant-count.mjs` (15 ok) and `check-log-span.mjs` regression line confirm payload parity.
8. **wf source unchanged** — PASS. `git diff e0af6c661..f20f87e6` touches only `docs/journal/.../NOTE.md` and `scratch/wm-live-board/*`; no wf source tree changes.

## Evidence excerpt (`check-log-span.mjs`)

```
ok: pagesByLogSpanDays matches rows: 16 readable, 0 unreadable
ok: fixture unreadable pages: 0
ok: fixture has 5 log-span-days groups
ok: 0 log span day(s) group: 7 pages
ok: 2 log span day(s) group: 3 pages
ok: 4 log span day(s) group: 4 pages
ok: 6 log span day(s) group: 1 pages
ok: 15 log span day(s) group: 1 pages
ok: pagesByGrantEntryCountFromRows still matches payload
run-checks: 26 passed, 0 failed
```

Checker did not modify trial code.
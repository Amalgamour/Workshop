# Live board first log date — checker report

Read-only check of trial `firesale/live-board-first-log-date-2026-12-10`. Trial code unchanged.

| Field | Value |
| --- | --- |
| **Trial branch** | `firesale/live-board-first-log-date-2026-12-10` |
| **Trial tip** | `db6b549c6287ee61a82921b3df81ee7c62f40023` |
| **Parent** | `firesale/live-board-first-pass-holder-2026-12-10` @ `65ff09df95573a9a70a2f497c959890fa7f412d9` |
| **Check branch** | `firesale/live-board-first-log-date-check-2026-12-10` |
| **Checker** | Cursor |
| **Date** | 2026-12-10 |

## Verdict

**PASS**

## Fixture

Confirmed **16** page logs under `scratch/wm-board-spike/fixture/pages` (not fixture fallback with 0 pages). `gen-board-data.mjs` wrote `board-data.js` with `16 pages from …/fixture/pages (fixture fallback — no repo pages/)`.

## `run-checks.mjs`

```
run-checks: 19 passed, 0 failed
```

Per-step ok/fail (from checker run):

| Step | ok | fail |
| --- | ---: | ---: |
| `gen-board-data.mjs` | 16 pages | — |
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

## Criteria (8 checks)

| # | Criterion | Result | Evidence |
| ---: | --- | --- | --- |
| 1 | Tally adds read-only **Pages by first log date** after **Pages by first pass holder** | PASS | `index.html`: `first-pass-holder-groups` then `first-log-date-groups` with heading “Pages by first log date”. `board.js` calls `renderPagesByFirstPassHolder` then `renderPagesByFirstLogDate`. |
| 2 | Groups readable rows by UTC date of init entry (`firstTime`); unreadable excluded and counted separately | PASS | `board-core.mjs`: `firstLogDateFromRow` slices `firstTime` before `T`; `pagesByFirstLogDateFromRows` skips `row.unreadable`. Automated: `pagesByFirstLogDate matches rows: 16 readable, 0 unreadable`. |
| 3 | First log date is not last log date, step, or log entry count | PASS | Distinct group counts on fixture: first-log-date **2** groups vs last-log-date **4**, step tally **3** step buckets, log-entry-count **11** groups. UI copy in `index.html` states exclusions. |
| 4 | Expected fixture groups; unreadable **0** | PASS | `check-first-log-date.mjs`: `2026-11-19` (7), `2026-11-23` (9); `fixture unreadable pages: 0`. |
| 5 | `90.50.10.0404` first **2026-11-19**, last **2026-11-23**; `90.50.10.0701` first **2026-11-19**, last **2026-11-25** | PASS | Automated sanity lines in `check-first-log-date` output. |
| 6 | Book columns: Page, Step, Claimed by, Lock held by, Next, Log; Claimed by ≠ Lock held by | PASS | `index.html` book `<thead>`; `check-signin-log-names` / tally checks: “book table still has separate Claimed by and Lock held by columns”. |
| 7 | Earlier lists remain; `pagesByFirstPassHolderFromRows` still returns groups | PASS | `pagesByFirstPassHolderFromRows` at `board-core.mjs` L821–849 returns `{ groups, readablePages, unreadablePages }`. `check-first-log-date`: `pagesByFirstPassHolderFromRows still matches payload`. `check-first-pass-holder`: 17 ok, 0 fail. |
| 8 | wf source unchanged vs parent | PASS | `git diff 65ff09df..db6b549c`: no `.wf` / wf paths in changed files. |

## Manual code review notes

- `firstTime` on rows comes from the init log entry (`board-core.mjs` ~L260).
- Payload wires `pagesByFirstLogDate` via `load-board.mjs` using `pagesByFirstLogDateFromRows(rows)`.
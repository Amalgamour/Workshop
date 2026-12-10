# Live board prime entry count — checker report

**Verdict: PASS**

Read-only check of trial `firesale/live-board-prime-count-2026-12-10` @ `54fe105117f6c752eafa32f0c1a861c232c1efc0`. Parent: `firesale/live-board-tool-count-2026-12-10` @ `cab2255fa69dcb90e7a67ba3b5345f6fb3d4a3fd` (confirmed `54fe105^`).

Trial note: `docs/journal/firesale-2026-12-10/live-board-prime-count/NOTE.md`.

## Fixture

- Path: `scratch/wm-board-spike/fixture/pages`
- Page log directories: **16** (`ls …/fixture/pages | wc -l`)

## Automated checks

Command (on trial tip, unchanged):

```text
node scratch/wm-live-board/run-checks.mjs
```

Exit code: **0**

| Aggregate | Result |
| --- | --- |
| `run-checks` | **31 passed, 0 failed** |
| `check-prime-count.mjs` | **22 ok, 0 fail** |
| `check-tool-count.mjs` | **18 ok, 0 fail** |

`gen-board-data.mjs` wrote **16 pages** from fixture fallback (not 0-page fallback).

## Criterion review

### 1. Prime entry count semantics

- `board-core.mjs` increments `primeEntries` only when `e.role === "prime"` while scanning log entries (not page `prime` field, not tool count, not total `entries`).
- `primeEntryCountFromRow` / `pagesByPrimeEntryCountFromRows` group by that field; docstrings state exclusions explicitly.

### 2. Expected groups (fixture, unreadable **0**)

Matcher output from `check-prime-count.mjs` on fixture:

| Prime entries | Pages (count) |
| --- | --- |
| 5 | 90.50.00.0001, 90.50.10.0403 (2) |
| 6 | 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0704 (4) |
| 7 | 90.50.10.0416, 90.50.10.0426 (2) |
| 11 | 90.50.10.0404, 90.50.10.0703 (2) |
| 12 | 90.50.10.0419, 90.50.10.0705 (2) |
| 13 | 90.50.10.0423 (1) |
| 16 | 90.50.10.0702 (1) |
| 19 | 90.50.10.0424 (1) |
| 24 | 90.50.10.0701 (1) |

### 3. Sanity rows

Checks reported:

- `90.50.10.0701`: 24 prime entries, 42 log entries
- `90.50.10.0424`: 19 prime entries, 57 log entries
- `90.50.10.0426`: 7 prime entries, 8 log entries, page prime **Claude**

### 4. UI placement and book table

- `index.html`: **Pages by tool entry count** block (`#tool-entry-count-groups`) immediately followed by **Pages by prime entry count** (`#prime-entry-count-groups`), then `#board-table`.
- Book `<thead>` columns unchanged: **Page, Step, Claimed by, Lock held by, Next, Log**.

### 5. `pagesByToolEntryCountFromRows` still returns groups

Read `scratch/wm-live-board/board-core.mjs`: `pagesByToolEntryCountFromRows` ends with `return { groups, readablePages, unreadablePages };` (lines 1428–1430). `check-prime-count.mjs` asserts payload still matches `pagesByToolEntryCountFromRows(rows)` — **ok**.

### 6. No wf source in trial diff

`git diff cab2255..54fe105 --name-only`: only journal NOTE, `scratch/wm-live-board/*` (no `src/` or other wf Rust tree).

## Files touched by this check branch

This branch adds only this `CHECK.md`; the trial tree was not modified.
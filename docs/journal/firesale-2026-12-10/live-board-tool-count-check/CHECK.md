# Live board — pages by tool entry count (checker)

Read-only verification of trial `firesale/live-board-tool-count-2026-12-10`. Trial source was not modified.

## References

| Item | Value |
| --- | --- |
| Trial branch | `firesale/live-board-tool-count-2026-12-10` |
| Trial tip | `cab2255fa69dcb90e7a67ba3b5345f6fb3d4a3fd` |
| Parent branch | `firesale/live-board-person-count-2026-12-10` |
| Parent commit | `11f9f2f1e34dde2d70394ba38b9c6d5255b9049c` |
| Trial note | `docs/journal/firesale-2026-12-10/live-board-tool-count/NOTE.md` |
| Checker branch | `firesale/live-board-tool-count-check-2026-12-10` |

`git log -1 --format=%P` at trial tip yields parent `11f9f2f1e34dde2d70394ba38b9c6d5255b9049c`.

## Verdict: PASS

## Fixture

- Path: `scratch/wm-board-spike/fixture/pages`
- Page count: **16** (`ls … \| wc -l` → 16)
- `run-checks` used fixture fallback: `16 pages from …/fixture/pages (fixture fallback — no repo pages/)`

## `run-checks.mjs`

Command: `node scratch/wm-live-board/run-checks.mjs`

| Aggregate | Result |
| --- | --- |
| **run-checks** | **30 passed, 0 failed** |
| `check-tool-count.mjs` | **18 ok, 0 fail** |
| `check-person-count.mjs` | **16 ok, 0 fail** |

Exit code: 0.

## Criterion notes

### 1. Metric definition

In `scratch/wm-live-board/board-core.mjs`, row building increments `toolEntries` only when `e.role === "tool"` (same loop that counts `personEntries` for `e.role === "person"`). `toolEntryCountFromRow` reads `row.toolEntries`. `pagesByToolEntryCountFromRows` groups by that count. Docstrings state this is not person entry count, distinct log roles, or log entry count.

### 2. Expected tool-entry-count groups (16-page fixture, unreadable 0)

Confirmed by `check-tool-count.mjs` output (`fixture has 5 tool-entry-count groups`):

| Tool entries | Pages (count) |
| --- | --- |
| 0 | 90.50.10.0426 (1) |
| 1 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0704 (6) |
| 2 | 90.50.10.0407, 90.50.10.0419, 90.50.10.0423, 90.50.10.0424, 90.50.10.0703, 90.50.10.0705 (6) |
| 3 | 90.50.10.0404, 90.50.10.0702 (2) |
| 5 | 90.50.10.0701 (1) |

Unreadable pages excluded: **0**.

### 3. Sanity rows

From `check-tool-count.mjs` ok lines:

- `90.50.10.0426` — 0 tool entries, 8 log entries
- `90.50.10.0701` — 5 tool entries
- `90.50.10.0424` — 2 tool entries, 3 person entries

### 4. UI placement and book table

`scratch/wm-live-board/index.html`: **Pages by person entry count** block (`#person-entry-count-groups`) is immediately above **Pages by tool entry count** (`#tool-entry-count-groups`); both sit inside the tally section before `<table id="board-table">`. Book `<thead>` columns unchanged: Page, Step, Claimed by, Lock held by, Next, Log.

### 5. `pagesByPersonEntryCountFromRows` regression

Function at `board-core.mjs` lines 1361–1387 ends with `return { groups, readablePages, unreadablePages };`. `check-tool-count.mjs` passed: `pagesByPersonEntryCountFromRows still matches payload`.

### 6. No wf source changes

`git diff 11f9f2f1…cab2255f… --name-only` lists only: trial `NOTE.md`, `scratch/wm-live-board/*` (board core, UI, checks, generated `board-data.js`). No wf paths in diff.

## Checker

- Model: Cursor (checker)
- Date: 2026-12-10
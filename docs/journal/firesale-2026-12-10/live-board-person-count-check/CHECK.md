# Live board person entry count — checker run

Checker only · read-only on trial · not merged.

## Trial under review

| Field | Value |
| --- | --- |
| Branch | `firesale/live-board-person-count-2026-12-10` |
| Tip | `11f9f2f1e34dde2d70394ba38b9c6d5255b9049c` |
| Parent | `firesale/live-board-distinct-roles-2026-12-10` @ `b1a3aa2a3b09b5c647bb63945a3d6b80fd194962` |
| Note | `docs/journal/firesale-2026-12-10/live-board-person-count/NOTE.md` |

## Verdict

**PASS**

## Environment

- Checker branch: `firesale/live-board-person-count-check-2026-12-10` (same commit as trial tip at check time).
- Fixture: `scratch/wm-board-spike/fixture/pages` — **16** page logs (`listPageLogPaths` / `ls …/fixture/pages | wc -l`).
- Command: `node scratch/wm-live-board/run-checks.mjs` (cwd: repo root).

## Automated run

```
run-checks: 29 passed, 0 failed
check-distinct-roles.mjs: 17 ok, 0 fail
check-person-count.mjs: 16 ok, 0 fail
gen-board-data.mjs: 16 pages from …/scratch/wm-board-spike/fixture/pages (fixture fallback)
```

`check-person-count.mjs` reported:

- `pagesByPersonEntryCount matches rows: 16 readable, 0 unreadable`
- Groups: **1** (12 pages), **2** (3 pages), **3** (1 page)
- Sanity lines for `90.50.10.0424`, `90.50.10.0404`, `90.50.10.0423`
- `pagesByDistinctLogRolesFromRows still matches payload`
- `person-entry-count section present in index.html`; `board.js renders pagesByPersonEntryCount`; `book table columns unchanged`

## Checklist

### 1. Semantics — person entry count

**PASS.** In `board-core.mjs`, row build loops page log events and increments `personEntries` only when `e.role === "person"` (alongside separate counters for face/claim/elevate/grant kinds). `pagesByPersonEntryCountFromRows` groups by that field via `personEntryCountFromRow(row)`; comments state it is not distinct log roles, grant entry count, or the page's `person` field.

### 2. Expected groups (unreadable 0)

**PASS.** `check-person-count.mjs` `FIXTURE_GROUPS` matches the trial note:

| Person entries | Count | Pages |
| --- | ---: | --- |
| 1 | 12 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0426, 90.50.10.0701, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 |
| 2 | 3 | 90.50.10.0404, 90.50.10.0419, 90.50.10.0423 |
| 3 | 1 | 90.50.10.0424 |

Unreadable: **0**.

### 3. Sanity rows

**PASS.** Automated checks confirmed:

- `90.50.10.0424`: 3 person entries, 1 grant entry
- `90.50.10.0404`: 2 person entries, 1 grant entry
- `90.50.10.0423`: 2 person entries, 1 grant entry, last event kind `grant`

### 4. UI layout

**PASS.** `index.html`: `#distinct-log-roles-groups` immediately followed by `#person-entry-count-groups`, then `<table id="book-table">` with headers **Page, Step, Claimed by, Lock held by, Next, Log** (unchanged). `board.js` defines `renderPagesByPersonEntryCount` and calls it from the main render path.

### 5. `pagesByDistinctLogRolesFromRows` return

**PASS.** Function at end of `board-core.mjs` still `return { groups, readablePages, unreadablePages };` after `pagesByPersonEntryCountFromRows`. `check-person-count.mjs` asserts payload distinct-log-roles groups still match `pagesByDistinctLogRolesFromRows(payload.rows)`.

### 6. No wf source in trial diff

**PASS.** `git diff b1a3aa2a…b1a3aa2..11f9f2f1` touches only:

- `docs/journal/…/live-board-person-count/NOTE.md`
- `scratch/wm-live-board/*` (board-core, board-data, board.js, checks, index.html, load-board, run-checks, styles)

No paths under wf / wf source.

## Checker scope

No changes to trial branch `firesale/live-board-person-count-2026-12-10`; this branch adds only this file.
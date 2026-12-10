# Live board distinct log roles — checker report

Read-only check of trial `firesale/live-board-distinct-roles-2026-12-10` @ `b1a3aa2a3b09b5c647bb63945a3d6b80fd194962`.

- **Parent:** `firesale/live-board-distinct-dates-2026-12-10` @ `c93dd0d345242bb7e0fd8a615be529630e46ee77`
- **Checker branch:** `firesale/live-board-distinct-roles-check-2026-12-10`
- **Trial note:** `docs/journal/firesale-2026-12-10/live-board-distinct-roles/NOTE.md`

## Verdict

**PASS**

## Fixture

- Path: `scratch/wm-board-spike/fixture/pages`
- Page count: **16** (16 `log.jsonl` paths under fixture)
- `gen-board-data.mjs` / `run-checks.mjs` used fixture fallback: `16 pages from …/fixture/pages (fixture fallback — no repo pages/)` — not the 0-page fallback.

## `run-checks.mjs`

Command: `node scratch/wm-live-board/run-checks.mjs`

| Expectation | Observed |
| --- | --- |
| 28 passed, 0 failed | `run-checks: 28 passed, 0 failed` |
| `check-distinct-roles` 17 ok | `check-distinct-roles: 17 ok, 0 fail` |
| `check-distinct-dates` 17 ok | `check-distinct-dates: 17 ok, 0 fail` |

## Manual criteria

### 1. Semantics: distinct log **roles**, not actors/kinds/dates

- `logRolesFromEvents` collects unique non-empty `e.role` strings from page log events (`board-core.mjs`).
- `distinctLogRoleCount` on each row is `logRolesFromEvents(p.events).length`.
- `pagesByDistinctLogRolesFromRows` docstring states it is not distinct log actors, kinds, or dates.
- `check-distinct-roles.mjs` asserts sanity separates roles from actors/kinds on `90.50.10.0426`, `90.50.00.0001`, `90.50.10.0424`.

### 2. Expected groups (16 readable, 0 unreadable)

From check output:

| Distinct log roles | Count | Pages |
| --- | ---: | --- |
| 2 | 1 | `90.50.10.0426` (roles person, prime) |
| 4 | 2 | `90.50.00.0001`, `90.50.10.0403` (builder, person, prime, tool) |
| 5 | 12 | `90.50.10.0404`, `90.50.10.0407`, `90.50.10.0408`, `90.50.10.0415`, `90.50.10.0416`, `90.50.10.0419`, `90.50.10.0423`, `90.50.10.0701`–`90.50.10.0705` |
| 6 | 1 | `90.50.10.0424` (includes role worker) |

`check-distinct-roles`: `fixture unreadable pages: 0`; every readable row in a group.

### 3. UI placement and book columns

- In `index.html`, **Pages by distinct log roles** block (`distinct-log-roles-groups`) immediately follows **Pages by distinct log dates** and precedes `<table id="board-table">`.
- Book table headers unchanged: Page, Step, Claimed by, Lock held by, Next, Log.

### 4. `pagesByDistinctLogDatesFromRows` still returns groups

Function ends with `return { groups, readablePages, unreadablePages };` at lines 1299–1300 of `board-core.mjs` (unchanged contract). `check-distinct-roles.mjs` includes: `pagesByDistinctLogDatesFromRows still matches payload`.

### 5. No wf source in trial diff

`git diff c93dd0d…b1a3aa2a…` touches only journal NOTE, `scratch/wm-live-board/*` — no wf paths.

## Trial diff scope (parent → tip)

9 files, +421 / −1 lines; live-board spike only plus trial NOTE.
# Live board distinct log kinds — checker report

Read-only checker run. Trial code not edited.

## Trial coordinates

| Field | Value |
| --- | --- |
| Trial branch | `firesale/live-board-distinct-kinds-2026-12-10` |
| Trial tip | `97a6ce2d6e9199fa8e8ebf4504e5c61a588926e3` |
| Parent | `firesale/live-board-distinct-actors-2026-12-10` @ `f97f46d702935e83e1adf761e077929a524993be` |
| Trial note | `docs/journal/firesale-2026-12-10/live-board-distinct-kinds/NOTE.md` |
| Check branch | `firesale/live-board-distinct-kinds-check-2026-12-10` |

## Fixture

- Path: `scratch/wm-board-spike/fixture/pages`
- Page log count: **16** (confirmed via `listPageLogPaths` and directory listing)
- `gen-board-data.mjs` source label: fixture fallback — **16 pages** (not 0)

## Automated run

Command: `node scratch/wm-live-board/run-checks.mjs`  
Exit code: **0**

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
| `check-face-count.mjs` | 19 | 0 |
| `check-claim-count.mjs` | 17 | 0 |
| `check-distinct-actors.mjs` | 17 | 0 |
| `check-distinct-kinds.mjs` | **18** | 0 |
| **run-checks total** | **23 passed** | **0 failed** |

## Manual checklist

### 1. Tally panel placement and list

`scratch/wm-live-board/index.html` orders tally sections so **Pages by distinct log kinds** (`distinct-log-kinds-groups`) immediately follows **Pages by distinct log actors** (`distinct-log-actors-groups`) and both sit above `#board-table`. `board.js` calls `renderPagesByDistinctLogActors` then `renderPagesByDistinctLogKinds` before the book table render.

**Result:** pass (1/1)

### 2. Grouping rule and unreadable handling

`pagesByDistinctLogKindsFromRows` in `board-core.mjs` groups readable rows by `distinctLogKindCount`; unreadable rows increment `unreadablePages` and are excluded from groups. UI copy states unreadable logs are excluded.

Fixture: **0** unreadable pages; **16** readable.

**Result:** pass (1/1)

### 3. Not entry count, last event kind, or step

Row field `distinctLogKindCount` comes from `logKindsFromEvents(p.events).length` (distinct non-empty `kind` strings), separate from `entries`, last-event kind tally, and step tally. Section muted text and function docstring explicitly disclaim those confusions.

**Result:** pass (1/1)

### 4. Expected fixture groups (unreadable 0)

Matches `check-distinct-kinds.mjs` `FIXTURE_GROUPS` and payload `pagesByDistinctLogKinds.groups`:

| Distinct log kinds | Pages (count) |
| ---: | --- |
| 4 | 90.50.10.0426 (1) |
| 7 | 90.50.00.0001, 90.50.10.0403 (2) |
| 9 | 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 (7) |
| 10 | 90.50.10.0407, 90.50.10.0419, 90.50.10.0423, 90.50.10.0701 (4) |
| 11 | 90.50.10.0404 (1) |
| 15 | 90.50.10.0424 (1) |

Six groups, 16 pages total.

**Result:** pass (1/1)

### 5. Sanity rows

- `90.50.10.0424`: `distinctLogKindCount` **15**, `entries` **57**
- `90.50.10.0426`: `distinctLogKindCount` **4**, `entries` **8**

Asserted in `check-distinct-kinds.mjs` and confirmed on payload rows.

**Result:** pass (1/1)

### 6. Book table columns

`#board-table` thead: **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. Separate **Claimed by** and **Lock held by** headers unchanged; multiple check scripts echo this.

**Result:** pass (1/1)

### 7. Earlier lists and `pagesByDistinctLogActorsFromRows`

`pagesByDistinctLogActorsFromRows` remains exported at `board-core.mjs` lines 1013–1041 with full `return { groups, readablePages, unreadablePages }`. Payload still includes `pagesByDistinctLogActors`. `check-distinct-kinds.mjs` verifies `pagesByDistinctLogActorsFromRows(payload.rows)` matches payload. `check-distinct-actors.mjs`: **17 ok, 0 fail**.

**Result:** pass (1/1)

### 8. wf source unchanged

`git diff f97f46d..97a6ce2 -- src/` is empty (0 bytes). Trial diff touches only `scratch/wm-live-board/*` and trial journal NOTE — no `src/` wf edits.

**Result:** pass (1/1)

## Check counts summary

| Category | Passed | Failed |
| --- | ---: | ---: |
| Manual checklist items | 8 | 0 |
| `run-checks.mjs` scripts | 23 | 0 |
| `check-distinct-kinds.mjs` assertions | 18 | 0 |

## Verdict

**PASS**

Trial meets all stated criteria on the 16-page fixture with full automated suite green.
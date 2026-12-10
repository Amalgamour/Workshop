# Live board — pages by grant entry count (checker)

Read-only checker run · trial code not modified.

## Trial under review

| Field | Value |
| --- | --- |
| **Branch** | `firesale/live-board-grant-count-2026-12-10` |
| **Tip** | `e0af6c661e2262f01e5e4f145a6c54acdba9121a` |
| **Parent** | `firesale/live-board-elevate-count-2026-12-10` @ `bfb88bb7fd8286510c2d4db02a675135265963bb` |
| **Checker branch** | `firesale/live-board-grant-count-check-2026-12-10` |

## Fixture

- Path: `scratch/wm-board-spike/fixture/pages`
- Page directories present: **16** (required; without them gen falls back to 0 pages)
- `gen-board-data.mjs` output: **16 pages** from fixture fallback

## Automated checks

Command: `node scratch/wm-live-board/run-checks.mjs`

Exit code: **0**

| Step | ok | fail |
| --- | ---: | ---: |
| `gen-board-data.mjs` | (16 pages) | — |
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
| **run-checks total** | **25 passed** | **0 failed** |

## Manual checklist

| # | Criterion | Result | Evidence |
| --- | --- | --- | --- |
| 1 | Tally adds read-only **Pages by grant entry count** after **Pages by elevate entry count**, above book table | **PASS** | `index.html`: elevate block lines ~120–124, grant block ~125–129, `#board-table` ~131+ |
| 2 | Groups readable rows by log entries with `kind === "grant"`; unreadable excluded separately | **PASS** | `board-core.mjs` `pagesByGrantEntryCountFromRows`; `check-grant-count.mjs`: 16 readable, 0 unreadable |
| 3 | Grant entry count is not last event kind, page step, or lock held by | **PASS** | Tally copy in `index.html`; grouping uses `grantEntries` / `grantEntryCountFromRow` only |
| 4 | Fixture groups (unreadable **0**): 0→12 pages, 1→4 pages per spec | **PASS** | `check-grant-count.mjs` + payload `pagesByGrantEntryCount` in `board-data.js` |
| 5 | Sanity: 0423 grant+last grant; 0404 grant+last close; 0424 grant+last return+lock Grok-5 | **PASS** | `check-grant-count.mjs` assertions; row `90.50.10.0424`: `grantEntries` 1, `lastEventKind` return, `lockHeldBy` Grok-5 |
| 6 | Book columns: Page, Step, Claimed by, Lock held by, Next, Log; Claimed by ≠ Lock held by | **PASS** | `index.html` thead; multiple check scripts confirm separate columns |
| 7 | Earlier lists retained; `pagesByElevateEntryCountFromRows` still returns groups | **PASS** | Function at `board-core.mjs` ~1103–1129 with `return { groups, readablePages, unreadablePages }`; `check-grant-count.mjs`: elevate payload regression ok |
| 8 | `wf` source unchanged vs parent | **PASS** | `git diff bfb88bb7..e0af6c66` touches only live-board scratch + journal NOTE; no wf paths |

### Expected grant-entry-count groups (verified)

- **0 grant entries (12):** 90.50.00.0001, 90.50.10.0403, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0426, 90.50.10.0701, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705
- **1 grant entry (4):** 90.50.10.0404, 90.50.10.0419, 90.50.10.0423, 90.50.10.0424

Unreadable pages on fixture: **0**.

## Verdict

**PASS** — All 8 manual criteria satisfied; `run-checks` 25/25 passed; fixture 16/16 pages.
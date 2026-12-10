# Live board entry count — checker report

Read-only check of trial `firesale/live-board-entry-count-2026-12-10` @ `36766fe48f3f3f7eb43f4a1a79d543d31793ff46`.

- **Check branch:** `firesale/live-board-entry-count-check-2026-12-10`
- **Trial parent:** `firesale/live-board-last-log-date-2026-12-10` @ `303aabd4584d94b62abc3cab156382ec80e53bfb`
- **Checker:** Cursor (read-only; trial code not modified)

## Verdict: **PASS**

## Fixture

- `scratch/wm-board-spike/fixture/pages`: **16** `log.jsonl` files (required; run used fixture fallback, not 0 pages).
- `gen-board-data.mjs` output: **16 pages** from fixture.

## Automated checks

Command: `node scratch/wm-live-board/run-checks.mjs`

| Step | Result |
| --- | --- |
| `gen-board-data.mjs` | 16 pages (fixture) |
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
| **run-checks** | **17 passed, 0 failed** |

## Manual criteria (7 checks)

| # | Criterion | Result | Evidence |
| --- | --- | --- | --- |
| 1 | Tally panel adds **Pages by log entry count** after **Pages by last log date** | PASS | `index.html`: `last-log-date-groups` (lines 80–83) immediately before `log-entry-count-groups` (85–88). |
| 2 | Groups readable rows by each row's `entries`; unreadable excluded and counted separately | PASS | `pagesByLogEntryCountFromRows` in `board-core.mjs` skips `row.unreadable`, keys on `logEntryCountFromRow(row)` → `row.entries`. Payload/run: 16 readable, 0 unreadable. |
| 3 | Log entry count is not pass count, closed pass count, or page step | PASS | `entries` set from `p.events.length` in `loadPageFromLogText`; grouping uses `entries` only. UI copy and `check-entry-count.mjs` assert distinction from pass/closed/step tallies (pass-count: 4 groups; closed: 5; step: 3; entry-count: 11). |
| 4 | Expected fixture groups (unreadable **0**) | PASS | `check-entry-count.mjs`: 11 groups match NOTE — 8→0426; 9→0001,0403; 11→0408,0415,0704; 12→0407,0416; 20→0703; 21→0705; 22→0404,0419; 23→0423; 29→0702; 42→0701; 57→0424. |
| 5 | Book columns: Page, Step, Claimed by, Lock held by, Next, Log; Claimed by ≠ Lock held by | PASS | `index.html` thead lines 94–99; multiple checks report “book table still has separate Claimed by and Lock held by columns”. |
| 6 | Earlier lists intact; `pagesByLastLogDateFromRows` still returns `{ groups, readablePages, unreadablePages }` | PASS | Function unchanged at `board-core.mjs:719–749` with `return { groups, readablePages, unreadablePages }`. `check-last-log-date.mjs`: 12 ok; 4 date groups on fixture. `load-board.mjs` still wires `pagesByLastLogDate` and `pagesByLogEntryCount`. |
| 7 | wf source unchanged vs parent | PASS | `git diff 303aabd..36766fe` touches only `docs/journal/.../NOTE.md` and `scratch/wm-live-board/*`; no wf paths in diff. |

## Check counts summary

- Criteria table: **7 / 7 PASS**
- `run-checks`: **17 passed, 0 failed**
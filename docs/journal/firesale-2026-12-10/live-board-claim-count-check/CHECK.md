# Live board claim entry count — checker report

Read-only check of trial `firesale/live-board-claim-count-2026-12-10`. Trial code not modified.

| Field | Value |
| --- | --- |
| **Trial branch** | `firesale/live-board-claim-count-2026-12-10` |
| **Trial tip** | `4215da7d229ebad296d3194f2fc64c8b957eeb82` |
| **Parent** | `firesale/live-board-face-count-2026-12-10` @ `5e15334790e3a1ac88b1ace9bdbce64b8cf868c2` |
| **Check branch** | `firesale/live-board-claim-count-check-2026-12-10` |
| **Fixture pages** | 16 under `scratch/wm-board-spike/fixture/pages` (gen-board-data used fixture fallback) |

## Verdict: **PASS**

## Automated run

Command: `node scratch/wm-live-board/run-checks.mjs`

**run-checks: 21 passed, 0 failed**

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

## Manual criteria (8)

| # | Criterion | Result | Evidence |
| ---: | --- | --- | --- |
| 1 | Tally adds **Pages by claim entry count** after **Pages by face entry count** | PASS | `scratch/wm-live-board/index.html`: face section line ~101, claim section line ~106, immediately after face and before book table |
| 2 | Groups readable rows by log entries with kind `claim`; unreadable excluded | PASS | `pagesByClaimEntryCountFromRows` in `board-core.mjs` skips `row.unreadable`, groups by `claimEntryCountFromRow`; payload `unreadablePages: 0` |
| 3 | Not pass count, claimed by, or page step | PASS | Tally copy and `pagesByClaimEntryCountFromRows` docstring; field is `claimEntries` / kind `claim` |
| 4 | Expected fixture groups; unreadable 0 | PASS | `check-claim-count.mjs` FIXTURE_GROUPS; all five groups reported ok; 0:1, 1:7, 2:6, 3:1, 4:1 pages |
| 5 | `90.50.10.0424` → 2 claim entries, 3 passes; `90.50.10.0426` → 0 claim, 1 pass | PASS | `check-claim-count.mjs` ok lines; `pagesByClaimEntryCount` in `board-data.js` |
| 6 | Book columns: Page, Step, Claimed by, Lock held by, Next, Log; Claimed by ≠ Lock held by | PASS | `index.html` book `<th>` order; `check-claim-count.mjs` / prior checks assert columns unchanged |
| 7 | Earlier lists preserved; `pagesByFaceEntryCountFromRows` still returns groups | PASS | Face tally still in `index.html`; function still `return { groups, readablePages, unreadablePages }` at end of `pagesByFaceEntryCountFromRows`; `check-claim-count.mjs`: `pagesByFaceEntryCountFromRows still matches payload` |
| 8 | wf source unchanged | PASS | `git diff 5e153347..4215da7d -- src/` empty (0 bytes) |

## Trial diff scope (parent → tip)

Only live-board scratch + journal NOTE (no `src/`):

- `scratch/wm-live-board/board-core.mjs`, `load-board.mjs`, `board.js`, `index.html`, `styles.css`, `board-data.js`, `check-claim-count.mjs`, `run-checks.mjs`
- `docs/journal/firesale-2026-12-10/live-board-claim-count/NOTE.md`
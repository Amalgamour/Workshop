# Live board — pages by last log date (checker)

Read-only verification of trial `firesale/live-board-last-log-date-2026-12-10`.

| Field | Value |
| --- | --- |
| **Trial branch** | `firesale/live-board-last-log-date-2026-12-10` |
| **Trial tip** | `303aabd4584d94b62abc3cab156382ec80e53bfb` |
| **Parent** | `firesale/live-board-closed-count-2026-12-10` @ `15d09588bc95b0fc8d0a0f83ef3340f1f90108ff` |
| **Check branch** | `firesale/live-board-last-log-date-check-2026-12-10` |
| **Checker** | Cursor (checker) |
| **Fixture** | `scratch/wm-board-spike/fixture/pages` — **16** page directories (required; 0 pages invalidates the run) |

## Verdict: **PASS**

All seven criteria met. Automated suite: **16 passed, 0 failed**.

## Evidence

### Fixture pages

```text
find scratch/wm-board-spike/fixture/pages -mindepth 1 -maxdepth 1 -type d | wc -l
→ 16
```

`run-checks` used fixture fallback: `16 pages from .../fixture/pages (fixture fallback — no repo pages/)`.

### `node scratch/wm-live-board/run-checks.mjs`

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
| **run-checks** | **16 passed, 0 failed** |

### Criterion checklist

1. **Tally panel — Pages by last log date after closed pass count** — PASS. In `index.html`, `#closed-pass-count-groups` (lines 75–79) precedes `#last-log-date-groups` (80–83). `board.js` calls `renderPagesByClosedPassCount` then `renderPagesByLastLogDate` before the book table.

2. **Grouping rule** — PASS. `lastLogDateFromRow` uses the substring before `T` in `row.lastTime`; missing/empty → `none`. `pagesByLastLogDateFromRows` skips `row.unreadable` and reports `unreadablePages`. Fixture: 16 readable, **0** unreadable.

3. **Not step / last event kind / pass count** — PASS. Docstrings in `board-core.mjs` state last-log-date grouping does not use step, last event kind, or pass count. UI muted text matches.

4. **Expected fixture groups** — PASS (`check-last-log-date.mjs` + payload snapshot):

   | Last log date (UTC) | Count | Pages |
   | --- | ---: | --- |
   | 2026-11-19 | 2 | 90.50.00.0001, 90.50.10.0403 |
   | 2026-11-23 | 9 | 90.50.10.0404, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0426, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 |
   | 2026-11-25 | 4 | 90.50.10.0407, 90.50.10.0419, 90.50.10.0423, 90.50.10.0701 |
   | 2026-12-08 | 1 | 90.50.10.0424 |

   Unreadable: **0**.

5. **Book columns** — PASS. Book `<thead>`: Page, Step, Claimed by, Lock held by, Next, Log. Claims table keeps separate Claimed by (not merged with lock). `check-last-log-date`, `check-closed-count`, and others assert unchanged columns.

6. **Earlier lists preserved; closed pass count still works** — PASS. All prior tally sections remain in `index.html`. `pagesByClosedPassCountFromRows` still returns `{ groups, readablePages, unreadablePages }` with groups sorted by `closedPassCount` (function unchanged at trial tip; new `pagesByLastLogDateFromRows` appended after it). `check-closed-count.mjs`: 13 ok, 0 fail. `load-board.mjs` still sets both `pagesByClosedPassCount` and `pagesByLastLogDate`.

7. **wf source unchanged** — PASS. `git diff 15d09588..303aabd -- '**/wf/**'` empty. Trial diff is limited to `docs/journal/.../NOTE.md` and `scratch/wm-live-board/*` only.

## Trial note

Cross-check: `docs/journal/firesale-2026-12-10/live-board-last-log-date/NOTE.md` matches observed groups and check counts.
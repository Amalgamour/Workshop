# Live board — pages by face entry count (checker)

Checker: independent (did not build the trial). **Model: Cursor (checker).**

| | |
| --- | --- |
| **Trial branch** | `firesale/live-board-face-count-2026-12-10` |
| **Trial tip** | `5e15334790e3a1ac88b1ace9bdbce64b8cf868c2` |
| **Parent** | `firesale/live-board-first-log-date-2026-12-10` @ `db6b549c6287ee61a82921b3df81ee7c62f40023` |
| **Check branch** | `firesale/live-board-face-count-check-2026-12-10` |
| **Trial note** | `docs/journal/firesale-2026-12-10/live-board-face-count/NOTE.md` |
| **Date** | 2026-12-10 |

Fixture root: `scratch/wm-board-spike/fixture/pages` (16 page directories with `log.jsonl`; run used fixture fallback, not 0 pages).

Command: `node scratch/wm-live-board/run-checks.mjs` from repo root on trial tip.

---

## Verdict

**PASS**

All eight checklist items confirmed. Automated suite: **20 passed, 0 failed**. New step `check-face-count.mjs`: **19 ok, 0 fail**.

---

## Checklist

### 1. Tally panel: Pages by face entry count after Pages by first log date

**PASS.** `scratch/wm-live-board/index.html` places `#face-entry-count-groups` immediately after `#first-log-date-groups` (first log date ~L95–98, face entry count ~L100–103). `board.js` calls `renderPagesByFirstLogDate` then `renderPagesByFaceEntryCount` in `applyData` (~L562–563).

### 2. Grouping rule: face-kind log entries; unreadable excluded

**PASS.** `board-core.mjs`: `pagesByFaceEntryCountFromRows` skips `row.unreadable`, buckets readable rows by `faceEntryCountFromRow` (from `row.faceEntries`). Face count is computed when parsing logs (~L254–264: increment when `e.kind === "face"`). Payload check: **16 readable, 0 unreadable**.

### 3. Not log entry count, pass count, or page step

**PASS.** Tally copy in `index.html` explicitly distinguishes face entry count from `entries`, pass count, and step. Fixture separation: `90.50.10.0426` is in the **5** face-entry group but the **8** log-entry-count group; `90.50.00.0001` is in **3** face vs **9** log-entry groups. Step tally groups are unrelated (e.g. `none` / `packed` / `return`).

### 4. Expected fixture groups (unreadable 0)

**PASS.** `check-face-count.mjs` `FIXTURE_GROUPS` and run output:

| Face entries | Pages (count) |
| --- | --- |
| 3 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0704 (6) |
| 4 | 90.50.10.0416 (1) |
| 5 | 90.50.10.0404, 90.50.10.0426, 90.50.10.0703 (3) |
| 6 | 90.50.10.0419, 90.50.10.0705 (2) |
| 7 | 90.50.10.0423, 90.50.10.0702 (2) |
| 10 | 90.50.10.0424 (1) |
| 12 | 90.50.10.0701 (1) |

Seven groups; every readable row in exactly one group.

### 5. Sanity pages

**PASS.** Automated asserts:

- `90.50.10.0426`: **5** face entries, **8** log entries.
- `90.50.00.0001`: **3** face entries, **9** log entries.

### 6. Book columns unchanged; Claimed by vs Lock held by separate

**PASS.** Book `<thead>`: Page, Step, Claimed by, Lock held by, Next, Log (`index.html` ~L109–114). Multiple check scripts report “book table columns unchanged” and separate Claimed by / Lock held by.

### 7. Earlier lists preserved; `pagesByFirstLogDateFromRows` still returns groups

**PASS.** `pagesByFirstLogDateFromRows` remains exported and returns `{ groups, readablePages, unreadablePages }` (`board-core.mjs` ~L873–903). `check-face-count.mjs` asserts `JSON.stringify(pagesByFirstLogDateFromRows(payload.rows)) === JSON.stringify(payload.pagesByFirstLogDate)`. `check-first-log-date.mjs` still **14 ok, 0 fail**. All prior tally sections still present in `index.html` and wired in `board.js`.

### 8. wf source unchanged

**PASS.** `git diff db6b549c..5e153347 --name-only`: only `docs/journal/.../NOTE.md` and `scratch/wm-live-board/*`. No `src/` paths; no `wf` tree changes.

---

## `run-checks.mjs` counts (this run)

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
| **`check-face-count.mjs`** | **19** | **0** |
| **run-checks total** | **20 scripts passed** | **0 failed** |

---

## Check branch scope

This branch adds only this `CHECK.md`. Trial code on the trial branch was not modified by the checker.
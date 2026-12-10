# Live board latest pass holder — checker verdict

**Trial branch:** `firesale/live-board-latest-pass-holder-2026-12-10`  
**Trial tip:** `a845bea019362324723b17f30c753c7dd619dc2e`  
**Parent:** `firesale/live-board-pass-count-2026-12-10` @ `1d2ff9a5af440efee4a87e7d3a0675783680dd3e`  
**Check branch:** `firesale/live-board-latest-pass-holder-check-2026-12-10`

## Verdict: **PASS**

All seven pass criteria satisfied on the trial tip.

---

## 1. Diff scope (no wf source)

`git diff --name-only 1d2ff9a..a845bea`:

```
docs/journal/firesale-2026-12-10/live-board-latest-pass-holder/NOTE.md
scratch/wm-live-board/board-core.mjs
scratch/wm-live-board/board-data.js
scratch/wm-live-board/board.js
scratch/wm-live-board/check-latest-pass-holder.mjs
scratch/wm-live-board/index.html
scratch/wm-live-board/load-board.mjs
scratch/wm-live-board/run-checks.mjs
scratch/wm-live-board/styles.css
```

Nine paths, all under `scratch/wm-live-board/` (live-board spike + generated `board-data.js`) or the journal NOTE. No `wf/` or other workflow source changes.

---

## 2. Fixture pages (16 directories)

`find scratch/wm-board-spike/fixture/pages -mindepth 1 -maxdepth 1 -type d | wc -l` → **16**.

Page ids: `90.50.00.0001`, `90.50.10.0403`–`0426` (fixture set), `90.50.10.0701`–`0705` as listed in trial checks. Not a 0-page fallback.

---

## 3. `node scratch/wm-live-board/run-checks.mjs`

Exit code **0**. Summary:

```
run-checks: 14 passed, 0 failed
```

All prior suites passed; **`check-latest-pass-holder: 16 ok, 0 fail`** including fixture group counts (Claude 2, Codex 2, Cursor-1 4, Grok-1 3, Grok-2 2, Grok-3 1, Grok-5 1, none 1).

---

## 4. Independent latest-pass-holder grouping

Checker re-grouped readable rows without calling `pagesByLatestPassHolderFromRows`: last element of each row's `passes` array → `holder` string; empty, missing, or em dash (`—`) → `none`.

| Holder | Pages (count) |
|--------|----------------|
| Claude | 90.50.10.0702, 90.50.10.0705 (2) |
| Codex | 90.50.10.0703, 90.50.10.0704 (2) |
| Cursor-1 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0404, 90.50.10.0415 (4) |
| Grok-1 | 90.50.10.0407, 90.50.10.0416, 90.50.10.0701 (3) |
| Grok-2 | 90.50.10.0408, 90.50.10.0423 (2) |
| Grok-3 | 90.50.10.0419 (1) |
| Grok-5 | 90.50.10.0424 (1) |
| none | 90.50.10.0426 (1) |

Unreadable pages: **0**. Mismatches vs expected: **none**.

---

## 5. UI order and book columns

In `scratch/wm-live-board/index.html`:

- **Pages by pass count** (`pass-count-groups` / `pass-count-list`) appears immediately before **Pages by latest pass holder** (`latest-pass-holder-groups` / `latest-pass-holder-list`).
- Earlier grouping sections (next act, claimed by, lock held by, last event kind/actor, prime, pass count) remain present.
- Book table `<thead>` columns: **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log** (unchanged).

`board.js` calls `renderPagesByPassCount` before `renderPagesByLatestPassHolder` in the render path.

---

## 6. `pagesByPassCountFromRows`

`check-pass-count` passed (`12 ok, 0 fail`). `load-board.mjs` still sets `pagesByPassCount = pagesByPassCountFromRows(rows)`. Payload on tip includes pass-count groups (1→8 pages, 2→5, 3→2, 4→1).

---

## 7. Latest pass holder ≠ claimed by

- **Claimed by** on each book row comes from the **current live pass** (`cur.claim`) in `bookRowFromPage` (`board-core.mjs`).
- **Latest pass holder** uses the **holder on the last entry** in the row's `passes` array (mapped from each pass's claim at fold time), via `latestPassHolderLabelFromRow` — not the live-row `claimedBy` field.

On the fixture, **12 of 16** readable rows have `latestPassHolder !== claimedBy` (e.g. closed passes with holder Cursor-1 / Grok-1 while `claimedBy` is `none`). Confirms the feature is distinct from current claim.

---

## Checker actions

- Read-only review of trial tip; trial branch not edited.
- This file only added on `firesale/live-board-latest-pass-holder-check-2026-12-10`.
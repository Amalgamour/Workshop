# Live board pass count trial check

**Trial branch:** `firesale/live-board-pass-count-2026-12-10`  
**Trial tip:** `1d2ff9a5af440efee4a87e7d3a0675783680dd3e`  
**Parent:** `firesale/live-board-prime-2026-12-10` @ `a09cd626bac05292ecd20e7c6d37e46410c51aee`  
**Checker branch:** `firesale/live-board-pass-count-check-2026-12-10`  
**Checked at:** 2026-12-10 (UTC)

## Verdict

**PASS**

## Criteria

### 1. Diff scope (parent → trial tip)

Compared `a09cd626bac05292ecd20e7c6d37e46410c51aee..1d2ff9a5af440efee4a87e7d3a0675783680dd3e`.

| Path | Role |
|------|------|
| `docs/journal/firesale-2026-12-10/live-board-pass-count/NOTE.md` | journal note |
| `scratch/wm-live-board/board-core.mjs` | live-board scratch |
| `scratch/wm-live-board/board-data.js` | generated snapshot |
| `scratch/wm-live-board/board.js` | live-board scratch |
| `scratch/wm-live-board/check-pass-count.mjs` | live-board scratch |
| `scratch/wm-live-board/index.html` | live-board scratch |
| `scratch/wm-live-board/load-board.mjs` | live-board scratch |
| `scratch/wm-live-board/run-checks.mjs` | live-board scratch |
| `scratch/wm-live-board/styles.css` | live-board scratch |

- No paths outside `scratch/` and `docs/journal/`.
- No `wf` source changes (`git diff … -- wf/**` empty).

### 2. Fixture pages (16 directories)

`scratch/wm-board-spike/fixture/pages` exists with **16** page directories (not 0-page fallback).

```
90.50.00.0001, 90.50.10.0403, 90.50.10.0404, 90.50.10.0407, 90.50.10.0408,
90.50.10.0415, 90.50.10.0416, 90.50.10.0419, 90.50.10.0423, 90.50.10.0424,
90.50.10.0426, 90.50.10.0701, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704,
90.50.10.0705
```

`run-checks` regenerated `board-data.js` from this fixture (`16 pages from …/fixture/pages`).

### 3. `node scratch/wm-live-board/run-checks.mjs`

```
run-checks: 13 passed, 0 failed
```

All prior suites passed; `check-pass-count.mjs` exited 0 (`12 ok, 0 fail`).

### 4. Independent grouping by `passes.length` (readable rows)

Grouped readable payload rows by `Array.isArray(row.passes) ? row.passes.length : 0`:

| Pass count | Pages (n) |
|------------|-----------|
| 1 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0426, 90.50.10.0704 **(8)** |
| 2 | 90.50.10.0404, 90.50.10.0419, 90.50.10.0423, 90.50.10.0703, 90.50.10.0705 **(5)** |
| 3 | 90.50.10.0424, 90.50.10.0702 **(2)** |
| 4 | 90.50.10.0701 **(1)** |

Unreadable pages: **0**. No 0-pass group on this fixture (empty `passes` would label 0 per trial rules).

### 5. UI order and book columns

`scratch/wm-live-board/index.html`:

- **Pages by prime** block (`id="prime-groups"`) appears immediately before **Pages by pass count** (`id="pass-count-groups"`).
- Earlier group sections (tally, next acts, claimed by, lock held by, last event kind/actor) remain.
- Book table headers unchanged: **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**.

### 6. `pagesByPrimeFromRows`

`pagesByPrimeFromRows(loadBoardPayload().rows)` returns **2** groups: `Claude` (1 page), `prima` (15 pages). Function unchanged and still exported from `board-core.mjs`; payload includes `pagesByPrime` via `load-board.mjs`.

### 7. Pass count is not step, claimed by, lock held by, or prime

Per-row grouping signatures differ: pass-count grouping does not match step, claimed by, lock held by, or prime (`pass===step|claim|lock|prime` all **false**). `pagesByPassCountFromRows` documents use of `passes` array length only; UI muted copy states it is not step, claimed by, lock held by, or prime.
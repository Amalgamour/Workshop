# Checker report — live board lock held by tally

**Verdict: PASS**

| Field | Value |
| --- | --- |
| Trial branch | `firesale/live-board-lock-held-by-2026-12-10` |
| Trial tip | `ebc75c5a6502958dce32ed4026b9acfcf0fed12c` |
| Parent | `firesale/live-board-claimed-by-2026-12-10` @ `df0c996286fcbe4fc5c457c92977621ce6accab2` |
| Checker branch | `firesale/live-board-lock-held-by-check-2026-12-10` |
| Reviewed at | 2026-12-10 (UTC) |
| Model | Cursor (checker) |

Trial only · not seated · not merged (per trial NOTE; trial tip is not an ancestor of `origin/main`).

## 1. Diff scope (parent → trial tip)

Nine paths changed; **274 insertions, 2 deletions**. No `wf` source paths in the diff (0-byte diff under `wf/**`).

| Path |
| --- |
| `docs/journal/firesale-2026-12-10/live-board-lock-held-by/NOTE.md` |
| `scratch/wm-live-board/board-core.mjs` |
| `scratch/wm-live-board/board-data.js` |
| `scratch/wm-live-board/board.js` |
| `scratch/wm-live-board/check-lock-held-by.mjs` |
| `scratch/wm-live-board/index.html` |
| `scratch/wm-live-board/load-board.mjs` |
| `scratch/wm-live-board/run-checks.mjs` |
| `scratch/wm-live-board/styles.css` |

All changes are live-board scratch work plus the trial journal note. **wf source unchanged.**

## 2. Fixture

`scratch/wm-board-spike/fixture/pages/` exists with **16** page directories (each has `log.jsonl`). Checks load this tree via fixture fallback (not a 0-page path).

## 3. `node scratch/wm-live-board/run-checks.mjs`

Executed from repo root on trial tip. Exit code **0**.

| Step | Result |
| --- | --- |
| `gen-board-data.mjs` | 16 pages (fixture fallback) |
| `check-board.mjs` | 16 ok, 0 fail |
| `check-signin-log-names.mjs` | 9 ok, 0 fail |
| `check-last-event.mjs` | 24 ok, 0 fail |
| `check-step-tally.mjs` | 9 ok, 0 fail |
| `check-next-acts.mjs` | 10 ok, 0 fail |
| `check-claims-next.mjs` | 8 ok, 0 fail |
| `check-claimed-by.mjs` | 10 ok, 0 fail |
| `check-lock-held-by.mjs` | 9 ok, 0 fail |
| **run-checks** | **9 passed, 0 failed** |

Matches expected checker counts.

## 4. Independent grouping (readable rows)

Loaded payload via `loadBoardPayload()` and grouped readable rows by `lockHeldBy` (null/empty → `none`). **Unreadable: 0.**

### Pages by lock held by

| Lock held by | Count | Pages |
| --- | ---: | --- |
| `Grok-5` | 1 | 90.50.10.0424 |
| `none` | 15 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0404, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0419, 90.50.10.0423, 90.50.10.0426, 90.50.10.0701, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 |

**Spot check:** 90.50.00.0001 and 90.50.10.0403 are **claimed by `Cursor-1`** but **lock held by `none`** (no live hold). 90.50.10.0424 is claimed by and lock-held by `Grok-5`.

`pagesByLockHeldByFromRows` matches the independent grouping. `pagesByClaimedByFromRows` is unchanged from expectations:

| Claimed by | Count |
| --- | ---: |
| `Cursor-1` | 2 |
| `Grok-5` | 1 |
| `none` | 13 |

Claimed-by and lock-held-by lists use separate fields (`board-core.mjs` documents that neither helper uses the other field).

## 5. UI and preserved behavior

From `scratch/wm-live-board/index.html` and check assertions:

- Book table columns: **Page, Step, Claimed by, Lock held by, Next, Log** (unchanged).
- Tally panel still has pass counts, pages by step, **Pages by next act**, **Pages by claimed by**, then **Pages by lock held by** (new, after claimed-by).
- Sign-in banner, wf log actors list, claims table (**Claimed by** + **Next** columns), and Log column rendering paths still covered by existing checks.

## Summary

| Check | Evidence |
| --- | --- |
| Diff scope | PASS — scratch live board + note only; no wf source |
| Fixture 16 pages | PASS |
| run-checks | PASS — 9 passed, 0 failed; per-step counts as expected |
| lockHeldBy groups | PASS — Grok-5 ×1, none ×15; unreadable 0 |
| claimed-by unchanged | PASS — Cursor-1 ×2, Grok-5 ×1, none ×13 |
| Columns / separation | PASS |
| Trial governance | PASS — trial only, not merged |
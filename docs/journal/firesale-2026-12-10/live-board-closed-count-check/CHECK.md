# Live board closed-pass-count trial check

**Checker:** Cursor  
**Date:** 2026-12-10

## References

| Field | Value |
| --- | --- |
| Trial branch | `firesale/live-board-closed-count-2026-12-10` |
| Trial tip | `15d09588bc95b0fc8d0a0f83ef3340f1f90108ff` |
| Parent branch | `firesale/live-board-latest-pass-holder-2026-12-10` |
| Parent tip | `a845bea019362324723b17f30c753c7dd619dc2e` |
| Trial note | `docs/journal/firesale-2026-12-10/live-board-closed-count/NOTE.md` |

## Verdict

**PASS**

## Fixture

- **16** page logs under `scratch/wm-board-spike/fixture/pages/` (required; run uses fixture fallback, not 0 pages).
- `gen-board-data.mjs` reported: `16 pages from …/fixture/pages (fixture fallback — no repo pages/)`.

## Automated checks

Command: `node scratch/wm-live-board/run-checks.mjs` (exit 0)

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
| **run-checks** | **15 passed** | **0 failed** |

## Manual checklist

### 1. Tally panel: Pages by closed pass count after Pages by latest pass holder

- `index.html`: `latest-pass-holder-groups` (lines ~70–74) then `closed-pass-count-groups` with `<strong>Pages by closed pass count</strong>` and `id="closed-pass-count-list"`.
- `board.js`: `renderPagesByLatestPassHolder` then `renderPagesByClosedPassCount` in `renderBoard`.

### 2. Grouping by `counts.closed`; zero and unreadable handling

- `closedPassCountFromRow` reads `row.counts?.closed` (defaults 0).
- `pagesByClosedPassCountFromRows` skips `row.unreadable`, tracks `unreadablePages`, groups readable rows by closed count (including 0).
- Fixture: 16 readable, **0** unreadable (`check-closed-count`).

### 3. Not page step or total pass count; withdrawn ≠ closed

- UI copy in `index.html` states not step, total pass count, claimed by, etc.; withdrawn not closed.
- `closedPassCountFromRow` uses only `counts.closed`, not `step` or `passes.length`.
- **`90.50.10.0424`:** 3 passes (`withdrawn`, `closed`, `return`); `counts.closed === 1`, step `return` → grouped under **1 closed** (not pass-count group 3).
- **`90.50.00.0001`**, **`90.50.10.0403`:** 1 pass each, `counts.closed === 0` → **0 closed** group.

### 4. Expected fixture groups (unreadable 0)

| Closed | Count | Pages |
| ---: | ---: | --- |
| 0 | 3 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0426 |
| 1 | 6 | 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0424, 90.50.10.0704 |
| 2 | 5 | 90.50.10.0404, 90.50.10.0419, 90.50.10.0423, 90.50.10.0703, 90.50.10.0705 |
| 3 | 1 | 90.50.10.0702 |
| 4 | 1 | 90.50.10.0701 |

Confirmed by `check-closed-count.mjs` (5 groups, all page lists match).

### 5. Spot checks (pass vs closed)

- **90.50.10.0424:** `passes.length` 3, `counts.closed` 1 (withdrawn + return not counted as closed).
- **90.50.00.0001**, **90.50.10.0403:** one pass, `counts.closed` 0.

### 6. Book table columns

- `index.html` thead: Page, Step, Claimed by, Lock held by, Next, Log (unchanged).
- `check-closed-count` / `check-step-tally`: book table columns unchanged; Claimed by and Lock held by separate.

### 7. Earlier lists retained; `pagesByLatestPassHolderFromRows` intact

- `pagesByLatestPassHolderFromRows` in `board-core.mjs` still returns `{ groups, readablePages, unreadablePages }` (sort by holder label).
- `check-latest-pass-holder.mjs`: **16 ok, 0 fail**; payload and UI wiring present.

### 8. `wf` source unchanged

- `git diff a845bea..15d09588 -- '**/wf/**' '**/wf.*'`: **empty** (no `wf` tree changes in trial delta).

## Trial scope (for context)

Trial diff vs parent touches only `scratch/wm-live-board/*` and `docs/journal/.../live-board-closed-count/NOTE.md` (9 files, +327 / −1 lines). Checker branch adds this file only.
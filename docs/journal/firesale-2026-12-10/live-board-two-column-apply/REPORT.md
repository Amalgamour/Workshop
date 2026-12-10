# Live board — two-column book header (trial apply)

Trial implementation only. **Not seated, not merged.** Branch `firesale/live-board-two-column-apply-2026-12-10` starts from `firesale/wm-live-board-2026-12-10` @ `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3`. Layout follows `docs/journal/firesale-2026-12-10/live-board-two-column-header/NOTE.md` on `firesale/live-board-two-column-header-2026-12-10` @ `670f157846e6ad6cf488063a8bd0a119fca7c524` (proposed copy only on that branch; this branch applies it to scratch HTML/JS).

## What changed

### Book table headers (`#board-table`)

**File:** `scratch/wm-live-board/index.html` lines 32–33

- **Before:** one `<th>Held / lock</th>` (was line 32).
- **After:** `<th>Claimed by</th>` and `<th>Lock held by</th>` (six columns: Page, Step, Claimed by, Lock held by, Next, Log).

### Book row rendering

**File:** `scratch/wm-live-board/board.js`

| Lines | Change |
|-------|--------|
| 51 | Empty-book row `colspan` **5 → 6**. |
| 57 | Unreadable-book row trailing `colspan` **4 → 5** (address cell + 5 = 6 columns). |
| 61–67 | Dropped stacked held/lock cell; **Claimed by** cell uses `esc(row.claimedBy)`; **Lock held by** cell uses `esc(row.lockHeldBy \|\| "")`. Removed muted `lock:` subline wrapper. |

### Unchanged (per scope)

- `scratch/wm-live-board/board-core.mjs` — fold logic and field names `claimedBy` / `lockHeldBy` untouched.
- `#claims-table` — still **Passes with a claim (from log)**, `colspan="4"` on empty claims row (`board.js` line 36).
- Sign-in banner — local unsecured **Who is looking** name only; no secured login.
- Shipped wf source — not edited.

## Checks

Command: `node scratch/wm-live-board/run-checks.mjs` (from `scratch/wm-live-board/`).

| Step | Result |
|------|--------|
| `gen-board-data.mjs` | passed |
| `check-board.mjs` | passed (16 ok, 0 fail, 16 rows) |
| **run-checks summary** | **2 passed, 0 failed** |

No trial check in this tree asserted the old **Held / lock** header or book-table `colspan` values; **no check expectations were updated.**

## Open question (none blocking)

None — NOTE.md mapping (plain `claimedBy` / `lockHeldBy` in separate columns, empty lock when falsy) was applied as written.

## Status

Trial branch pushed for review. Do not merge into main or seated paths without a separate decision.
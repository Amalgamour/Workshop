# Board spike — two-column book header (trial apply)

Trial implementation only. **Not seated, not merged, no pull request.** Parent spike branch `firesale/wm-board-spike-2026-12-10` at `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` is unchanged on the remote.

## Run metadata

| Item | Value |
|------|--------|
| Branch | `firesale/board-spike-two-column-apply-2026-12-10` |
| Started from | `firesale/wm-board-spike-2026-12-10` @ `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` |
| Layout source | `docs/journal/firesale-2026-12-10/board-spike-two-column-header/NOTE.md` on `firesale/board-spike-two-column-header-2026-12-10` @ `f279008b84e2bc3867195c6e0d12fc48b44d91a6` (fetched for read; not merged) |

## What changed

Split the book board (`#board-table`) **Held / lock** column into **Claimed by** and **Lock held by**, matching the settled WM board column model. Data still uses existing `claimedBy` and `lockHeldBy` fields; fold logic (`board-core.mjs`, fixture, wf source) was not touched.

### `scratch/wm-board-spike/index.html`

- Lines 32–33: replaced single `<th>Held / lock</th>` with `<th>Claimed by</th>` and `<th>Lock held by</th>`.

### `scratch/wm-board-spike/board.js`

- Line 47: empty-state row `colspan` **5 → 6** (six book columns).
- Line 53: unreadable row trailing `colspan` **4 → 5** (address cell + five spanning columns = six).
- Lines 57–64: normal rows render `esc(row.claimedBy)` and `esc(row.lockHeldBy)` in separate `<td>` cells (no stacked `lock:` muted subline).

### Unchanged (by instruction)

- Shipped wf source — not modified.
- `scratch/wm-live-board` — not modified.
- `scratch/wm-board-spike/board-core.mjs`, `gen-board-data.mjs`, `board-data.js`, fixture logs — not modified (fold logic unchanged).
- `#claims-table` markup and `renderClaims` — not modified.
- Sign-in banner — still local, unsecured display name only (Stage 2 WM; secured sign-in is later work).

### Claims section wording

Left as-is on this pass. The claims section title is still **Open passes in wf (from log)** (`index.html` line 42). The six claims-label replacements from `board-spike-claims-label-fix/NOTE.md` were not applied here.

## Checks

| Command | Result |
|---------|--------|
| `node scratch/wm-board-spike/check-board.mjs` | **16 ok, 0 fail**, 16 rows |

`check-board.mjs` asserts row data against `fixture/wf-board-reference.txt` only; it does not inspect HTML headers or `colspan`. No check expectations were updated.

## Scope reminder

Trial only — not seated, not merged into main or the parent spike branch, no pull request opened from this run.
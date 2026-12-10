# Live board — empty-state and unreadable-row colspan (proposed)

Writer trial supplement for Prima. **Proposed colspan adjustments only** — companion to the two-column book-header note. The earlier note at `docs/journal/firesale-2026-12-10/live-board-two-column-header/NOTE.md` on `firesale/live-board-two-column-header-2026-12-10` @ `670f157846e6ad6cf488063a8bd0a119fca7c524` is **unchanged**. The live board at `firesale/wm-live-board-2026-12-10` is **unchanged**. Nothing is merged, seated, or applied to live HTML, JS, CSS, or journal inventory.

## Run metadata

| Item | Value |
|------|--------|
| Branch | `firesale/live-board-empty-colspan-2026-12-10` |
| Parent branch | `firesale/live-board-two-column-header-check-2026-12-10` |
| Parent tip (observed) | `51b142e640100e23afd73cb246a1fbdef8453794` |
| Two-column header note | `docs/journal/firesale-2026-12-10/live-board-two-column-header/NOTE.md` @ `670f157846e6ad6cf488063a8bd0a119fca7c524` |
| Checker gap source | `docs/journal/firesale-2026-12-10/live-board-two-column-header-check/CHECK.md` (colspan empty-state coverage) |
| Live board ref | `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3` (`firesale/wm-live-board-2026-12-10`) |

## Two-column book header (unchanged proposal)

The two-column book layout from the earlier note stays: replace the single **Held / lock** header with **Claimed by** and **Lock held by**; split the stacked `<td>` into two cells using `row.claimedBy` and `row.lockHeldBy`. Claims-table labels and column count are not reopened.

Live book header today (quoted for context only), `scratch/wm-live-board/index.html` line 32 at `d588d3ac`:

```html
            <th>Held / lock</th>
```

## Colspan after one extra book column

When **Held / lock** becomes two headers, `#board-table` gains **one** column. Placeholder rows that span the book table must widen by **+1** in `colspan`. The claims table does **not** gain a column; its empty-state `colspan` is unchanged.

### Book table — proposed `colspan` values

| Case | File | Line | Live (quoted) | Proposed |
|------|------|------|---------------|----------|
| Book empty state | `scratch/wm-live-board/board.js` | 51 | `colspan="5"` | **6** |
| Unreadable book row | `scratch/wm-live-board/board.js` | 57 | `colspan="4"` | **5** |

### Claims table — `colspan` unchanged

| Case | File | Line | Live (quoted) | Proposed |
|------|------|------|---------------|----------|
| Claims empty state | `scratch/wm-live-board/board.js` | 36 | `colspan="4"` | **4** (no change; claims table does not gain a column) |

## Quoted live lines (scan ref `d588d3ac`)

Claims empty state, `scratch/wm-live-board/board.js` line 36:

```javascript
        '<tr><td colspan="4" class="muted">No live passes with a claim in the logs.</td></tr>';
```

Book empty state, `scratch/wm-live-board/board.js` line 51:

```javascript
        '<tr><td colspan="5" class="muted">No pages under pages/*/log.jsonl. Set PAGES_DIR or seat logs at repo pages/.</td></tr>';
```

Unreadable book row, `scratch/wm-live-board/board.js` line 57:

```javascript
        tr.innerHTML = `<td>${esc(row.address)}</td><td colspan="4" class="unreadable">${esc(row.unreadable)}</td>`;
```

## What this note does not do

- Does not edit the two-column header NOTE, the checker CHECK, live board files, or any other existing journal artifact.
- Does not merge, seat, or open a pull request.
- Does not change claims-table copy beyond documenting that its empty-state `colspan` stays **4**.
# Live board — two-column book header (proposed layout)

Writer trial note for Prima. **Proposed copy and layout description only** — the live board at `firesale/wm-live-board-2026-12-10` is **unchanged** on this pass. Nothing is merged, seated, or applied to live HTML, JS, CSS, or journal inventory on the book-header check branch.

## Run metadata

| Item | Value |
|------|--------|
| Branch | `firesale/live-board-two-column-header-2026-12-10` |
| Parent branch | `firesale/live-board-book-header-check-2026-12-10` |
| Parent tip (observed) | `3e462e0d496006cfc99f248eaf39f04f0d6618dc` |
| Book-header inventory | `docs/journal/firesale-2026-12-10/live-board-book-header/LIST.md` on `firesale/live-board-book-header-check-2026-12-10` @ `590df04660edb237b8c61c412455ad4fd70684ce` |
| Live board scan ref | `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3` (`firesale/wm-live-board-2026-12-10`) |
| Fixture spike two-column note | `docs/journal/firesale-2026-12-10/board-spike-two-column-header/NOTE.md` on `firesale/board-spike-two-column-header-2026-12-10` @ `f279008b84e2bc3867195c6e0d12fc48b44d91a6` |

## Settled data model (unchanged)

**Claimed by** and **lock held by** are separate fields in board row data. The settled Workshop Manager board shows them as **separate columns**. The live book table (`#board-table`) today uses **one** header (**Held / lock**) and **one** body cell that stacks both values — same pattern as the fixture spike before a two-column split.

Source context: `LIST.md` (settled model section); settled board vs. live stack documented in `live-board-book-header/LIST.md`.

## Current book header (quoted)

Live board at `d588d3ac`, file `scratch/wm-live-board/index.html` line 32:

```html
            <th>Held / lock</th>
```

## Current cell rendering (quoted)

Live board at `d588d3ac`, file `scratch/wm-live-board/board.js` lines 61–67 (one `<td>` for the held/lock column):

```javascript
      const lock = row.lockHeldBy
        ? `<div class="muted">lock: ${esc(row.lockHeldBy)}</div>`
        : "";
      tr.innerHTML = `
        <td><strong>${esc(row.address)}</strong><div class="muted">${esc(row.title || "")}</div></td>
        <td class="step">${esc(row.step)}</td>
        <td>${esc(row.claimedBy)}${lock}</td>
        <td>${esc(row.next)}</td>
        <td class="muted">${row.entries} entries<br>${esc(row.lastTime)}</td>`;
```

Data field names on each board row (fold): **`claimedBy`**, **`lockHeldBy`** — `scratch/wm-live-board/board-core.mjs` lines 258–259 (per `LIST.md`).

## Proposed column headers (book table only)

Replace the single **Held / lock** header with **two** adjacent headers in `#board-table` `<thead>`:

| Position (after Step) | Proposed `<th>` text |
|-----------------------|----------------------|
| Column 3 | **Claimed by** |
| Column 4 | **Lock held by** |

(**Next** and **Log** shift right by one column index; unreadable-row `colspan` values would need +1 in a future implementation pass — described here only.)

## How existing cell content maps to two columns (no code change on this branch)

Using the same row object fields already read in `renderBoard`:

| Proposed column | Source field | Current content to place there |
|-----------------|--------------|--------------------------------|
| **Claimed by** | `row.claimedBy` | The plain text currently emitted first inside the single `<td>`: `esc(row.claimedBy)` (empty when unset). |
| **Lock held by** | `row.lockHeldBy` | The lock subline currently appended in that same `<td>`: when `row.lockHeldBy` is truthy, show the holder name (today prefixed `lock:` in a muted `<div>`; micro-copy for that prefix is out of scope for this layout note). When falsy, the column is empty — same as today when the lock `<div>` is omitted. |

No new data fields are required. The split is presentation only: one stacked cell becomes two cells, aligned with the settled board’s separate **claimed by** / **lock held by** columns.

Mechanical approach mirrors `board-spike-two-column-header/NOTE.md` on the fixture spike; live `renderBoard` already uses the same row shape and stacking pattern (`LIST.md` comparison table).

## Claims-table labels (not reopened)

The live board **claims** section (`#claims-table`) already matches the settled semantics for live passes with a claim: heading **Passes with a claim (from log)**, muted helper, column header **Claimed by**, and empty state copy (see `LIST.md`, claims sections). Those labels are **not** modified, superseded, or re-audited on this branch.

This note addresses **only** the book board `#board-table` header and column layout. Any prior single-header relabel (**Held / lock** → one merged slash header) is **superseded for book layout** by this two-header proposal.

## What this note does not do

- Does not edit live board HTML, JS, CSS, or data.
- Does not merge, seat, or open a pull request.
- Does not change claims-table copy, data path, or the claims inventory in `LIST.md`.
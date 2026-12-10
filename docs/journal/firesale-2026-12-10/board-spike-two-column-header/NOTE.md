# Board spike — two-column book header (proposed layout)

Writer trial note for Prima. **Proposed copy and layout description only** — the spike at `firesale/wm-board-spike-2026-12-10` is **unchanged** on this pass. Nothing is merged, seated, or applied to spike HTML, JS, CSS, `REPORT.md`, or design docs.

## Run metadata

| Item | Value |
|------|--------|
| Branch | `firesale/board-spike-two-column-header-2026-12-10` |
| Parent branch | `firesale/board-spike-claims-label-fix-check-2026-12-10` |
| Parent tip (observed) | `7fde0639bf557441475e3c049c13814badc4c9ce` |
| Spike scan ref | `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` (`firesale/wm-board-spike-2026-12-10`) |
| Prior notes | `board-spike-claims-label-fix/NOTE.md` (`7c286af546805e45b3ab54362e4aad75ef732474`), `board-spike-claims-label-fix-check/CHECK.md` |

## Settled data model (unchanged)

**Claimed by** and **lock held by** are separate fields in fixture/board data. The settled Workshop Manager board (D152 / WM-DEMO board screen) shows them as **separate columns**. The spike book table (`#board-table`) today uses **one** header and **one** body cell that stacks both values.

The earlier `board-spike-claims-label-fix` book-header proposal (**Held / lock** → **Claimed by / lock held by**) only **relabeled** that single `<th>`. It did **not** split the table into two columns. This note proposes the **two-column** header layout instead of that merged label.

## Current book header (quoted)

Spike at `f1a70ad`, file `scratch/wm-board-spike/index.html` line 32:

```html
            <th>Held / lock</th>
```

## Current cell rendering (quoted)

Spike at `f1a70ad`, file `scratch/wm-board-spike/board.js` lines 57–63 (one `<td>` for the held/lock column):

```javascript
      const lock = row.lockHeldBy
        ? `<div class="muted">lock: ${esc(row.lockHeldBy)}</div>`
        : "";
      tr.innerHTML = `
        <td><strong>${esc(row.address)}</strong><div class="muted">${esc(row.title || "")}</div></td>
        <td class="step">${esc(row.step)}</td>
        <td>${esc(row.claimedBy)}${lock}</td>
```

Data field names on each board row (same spike): **`claimedBy`**, **`lockHeldBy`**.

## Proposed column headers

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
| **Claimed by** | `row.claimedBy` | The plain text currently emitted first inside the single `<td>`: `esc(row.claimedBy)` (empty string when unset). |
| **Lock held by** | `row.lockHeldBy` | The lock subline currently appended in that same `<td>`: when `row.lockHeldBy` is truthy, show the holder name (today prefixed `lock:` in a muted `<div>`; micro-copy for that prefix is out of scope for this layout note). When `row.lockHeldBy` is falsy, the column is empty — same as today when the lock `<div>` is omitted. |

No new data fields are required. The split is presentation only: one stacked cell becomes two cells, aligned with the settled board’s separate **claimed by** / **lock held by** columns.

## Claims-table label replacements (not reopened)

The **six** user-facing replacement proposals in `board-spike-claims-label-fix/NOTE.md` (claims section title, muted paragraph, empty state, two `REPORT.md` lines, WM-DEMO design doc line 117) remain as written there. They are **not** modified, superseded, or re-audited on this branch.

The prior note’s **seventh** proposal (single `<th>` **Claimed by / lock held by**) is **superseded for book layout** by this note’s two-header proposal. Implementers should not apply the merged slash header if they adopt two columns.

## What this note does not do

- Does not edit spike HTML, JS, CSS, spike `REPORT.md`, or design docs.
- Does not merge, seat, or open a pull request.
- Does not change claims-table data path or the six claims-label replacements above.
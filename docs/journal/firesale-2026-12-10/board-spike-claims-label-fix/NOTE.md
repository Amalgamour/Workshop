# Board spike — claims table label fix (proposed copy)

Designer trial note for Prima. **Proposed copy only** — nothing in this note is applied to the spike, spike `REPORT.md`, or `WM-DEMO-01-DESIGN-2026-12-08.md` on this pass.

## Parent and refs

| Item | Value |
|------|--------|
| Branch | `firesale/board-spike-claims-label-fix-2026-12-10` |
| Parent branch | `firesale/board-spike-claims-wording-check-2026-12-10` |
| Parent tip (observed) | `e6f013628ed69753acf24b95c9159e845ca5d91f` |
| Inputs | `docs/journal/firesale-2026-12-10/board-spike-claims-wording/LIST.md`, `docs/journal/firesale-2026-12-10/board-spike-claims-wording-check/CHECK.md` |
| Spike scan ref | `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` (`firesale/wm-board-spike-2026-12-10`) |
| Design doc line 117 ref | `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3` (`firesale/wm-live-board-2026-12-10`) |

## Settled scope (unchanged)

The **who-is-working** table (`#claims-table`) lists every **live** pass that still has a **claim** in the log (includes **return** and **review**, not only stored tail `open`). **Claimed by** and **lock held by** are separate fields in data and on the settled board. The spike fixture already includes live passes with a claim at return; the mismatch with product language is **mostly visible labels and report sentences**.

Stage 2 is the **Workshop Manager**. **Lock the door** is a later unnamed stage. **Secured sign-in** is later work, not Stage 2.

## Proposed replacements (user-facing and report copy)

Each row is one replacement proposal. Line numbers match the spike at `f1a70ad` unless noted.

| # | Location | Current | Proposed |
|---|----------|---------|----------|
| 1 | `scratch/wm-board-spike/index.html` line 42 | Open passes in wf (from log) | **Live passes with a claim in wf (from log)** |
| 2 | `scratch/wm-board-spike/index.html` line 43 | Who is working on an open pass according to claim entries — separate from the local name above. | **Who wf recorded on each live pass that still has a claim — separate from the local viewing name above.** |
| 3 | `scratch/wm-board-spike/board.js` line 33 (empty state) | No open passes with a claim in the fixture. | **No live passes with a claim in the fixture.** |
| 4 | `docs/journal/firesale-2026-12-10/wm-board-spike/REPORT.md` line 35 | separate table lists **open claims from the log** (who wf recorded on `claim`). | separate table lists **live passes with a claim in the log** (who wf recorded on `claim`). |
| 5 | `docs/journal/firesale-2026-12-10/wm-board-spike/REPORT.md` line 61 | 3 open claims | **3 live passes with claims** |
| 6 | `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md` line 117 (`firesale/wm-live-board-2026-12-10`) | Real: who holds an open pass in wf, from the log. | **Real: who holds a claim on each live pass in wf, from the log.** |

**Count:** 6 replacements in the scoped locations above.

### Book board header — claimed by vs lock held by

The spike book table (`#board-table`) uses one column titled **Held / lock** while the cell renders **claimed by** text and an optional **lock:** line from **lock held by** (`board.js`). The settled board (D152 / WM-DEMO board screen) shows **claimed by** and **lock held by** as separate columns.

| Location | Current | Proposed (label only) |
|----------|---------|------------------------|
| `scratch/wm-board-spike/index.html` line 32 | Held / lock | **Claimed by / lock held by** |

Optional in-cell prefix on the lock subline (`lock:` → **Lock held by:**) would align micro-copy with the header pair; that is still visible copy, not an identifier rename. Not required for the claims-table scope.

**Count:** 1 additional book-header replacement (7 total proposed wording changes in this note).

The claims table column **Claimed by** (line 50) already matches settled scope; no change proposed.

## Internal identifiers (optional, not user-facing)

Renaming `open-claims`, `.open-claims`, or serialized field `openClaims` would align code with `live(x) && x.claim` but is **optional** and **not user-facing**. No proposal unless a later refactor pass wants consistency between DOM/class names and the new section title. Not required for Stage 2 demo copy.

## What this note does not do

- Does not edit spike HTML, JS, CSS, spike `REPORT.md`, or the design doc.
- Does not open questions for Matthew; wording follows settled scope from LIST and CHECK.
- Does not change claims-table data path (`live` + `claim` filter is already correct).

Model: Cursor (designer)
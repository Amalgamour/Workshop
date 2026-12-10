# Live board — book header and claims copy (inventory)

Report only. Reads `firesale/wm-live-board-2026-12-10` @ `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3`. No edits to the live board on this pass.

## Settled model (context)

**Claimed by** and **lock held by** are separate fields in board row data. The settled Workshop Manager board shows them as **separate columns**. The claims adjunct lists **every live pass** (not `closed` / `withdrawn`) that still has a `claim` in the log, including **return** and **review**, not only tail **open**.

Source: `docs/journal/firesale-2026-12-10/wm-live-board/REPORT.md` (claims table bullet, lines 43–44).

## Book board header (visible text)

| File | Line | Text |
|------|------|------|
| `scratch/wm-live-board/index.html` | 32 | `Held / lock` (`<th>Held / lock</th>`) |

Adjacent book section title: line 25, `Book board`.

## Book cell — `claimedBy` and `lockHeldBy`

Data fields on each row (from fold): **`claimedBy`**, **`lockHeldBy`** — `scratch/wm-live-board/board-core.mjs` lines 258–259.

Rendering (single column, stacked):

| File | Lines | Behavior |
|------|-------|----------|
| `scratch/wm-live-board/board.js` | 61–63 | If `row.lockHeldBy` is truthy, append muted subline `lock: ${esc(row.lockHeldBy)}` inside a `<div class="muted">`. |
| `scratch/wm-live-board/board.js` | 64–67 | Third `<td>` body: `${esc(row.claimedBy)}${lock}` — claim text first, lock subline second in the **same** cell. |

## Claims table — heading, helper, data path

| File | Line | Visible copy |
|------|------|----------------|
| `scratch/wm-live-board/index.html` | 42 | `Passes with a claim (from log)` (`<h2>`) |
| `scratch/wm-live-board/index.html` | 43 | `Every live pass (not closed or withdrawn) that still has a claim in the log — including return and review, not only tail open.` (muted paragraph; `live`, `claim`, `return`, `review`, `open` use `<em>` / `<code>` in HTML) |

Claims table column header: line 50, `Claimed by`.

| File | Lines | Logic |
|------|-------|--------|
| `scratch/wm-live-board/board.js` | 23–24 | Comment: every live pass (not closed/withdrawn) that still has a claim. |
| `scratch/wm-live-board/board.js` | 27–28 | Iterates `row.openClaims` per board row. |
| `scratch/wm-live-board/board-core.mjs` | 244–248 | Builds `openClaims` as `passes.filter((x) => live(x) && x.claim)` — i.e. **live passes with a claim**, all steps included. |

**Do heading and helper already describe live passes with a claim?** Yes. UI copy matches the fold and `renderClaims`; same semantics as `REPORT.md` line 43.

Empty state (visible): `scratch/wm-live-board/board.js` line 36 — `No live passes with a claim in the logs.` (uses “live passes,” not “open passes/claims”).

## Internal names (not visible labels)

| Kind | File | Line(s) | Name |
|------|------|---------|------|
| CSS class | `scratch/wm-live-board/index.html` | 41 | `open-claims` (`<section class="open-claims">`) |
| CSS class | `scratch/wm-live-board/styles.css` | 114, 117 | `.open-claims`, `.open-claims h2` |
| Row data field | `scratch/wm-live-board/board-core.mjs` | 244, 272 | `openClaims` (identifier) |
| Row data field | `scratch/wm-live-board/board-data.js` | throughout | `"openClaims"` (JSON key in snapshot) |
| JS reference | `scratch/wm-live-board/board.js` | 27–28 | `row.openClaims` |
| Element id | `scratch/wm-live-board/index.html` | 44 | `claims-table` |
| Element id | `scratch/wm-live-board/index.html` | 27 | `board-table` |

## Visible “open passes” / “open claims” for the claims table

Searched `scratch/wm-live-board/` (HTML, JS user-facing strings). **No** visible line uses the phrases “open passes” or “open claims” for the claims table on this tip.

The book board muted intro (`index.html` line 26) uses **open** only as the display **step** word (“claimed”), not as claims-table labeling.

## Comparison — fixture spike `firesale/wm-board-spike-2026-12-10` @ `f1a70ad969c9a7c1f9a684422a7401d1dc723a28`

| Item | Fixture spike | Live board (`d588d3ac`) |
|------|---------------|-------------------------|
| Book `<th>` line 32 | `Held / lock` | `Held / lock` (same) |
| Cell stack | `board.js` — `claimedBy` + optional `lock:` subline in one `<td>` | Identical pattern (`board.js` 61–67) |

Live board book header **matches** the fixture spike on this comparison; neither uses separate **Claimed by** / **Lock held by** headers yet.

Claims section on fixture spike at `f1a70ad` still uses older copy (`Open passes in wf (from log)`, etc.); live board claims copy was updated per live spike `REPORT.md` — out of scope for book-header inventory except as contrast.

## Later proposal — `firesale/board-spike-two-column-header-2026-12-10` @ `f279008b84e2bc3867195c6e0d12fc48b44d91a6`

Journal note `docs/journal/firesale-2026-12-10/board-spike-two-column-header/NOTE.md` proposes replacing the single **Held / lock** header with two headers: **Claimed by** and **Lock held by**, splitting one stacked `<td>` into two cells using existing **`claimedBy`** and **`lockHeldBy`** fields (presentation only).

**Would the same two headers fit the live board book table?** Yes, without new data fields. Live `renderBoard` already reads the same row shape from `board-core.mjs` (`claimedBy`, `lockHeldBy`) and uses the same single-cell stacking as the fixture spike; adopting the two-column proposal would be the same mechanical split (plus unreadable-row `colspan` +1 per that note). Not applied on this branch.

Model: Cursor (sub-lead/planner/checker)
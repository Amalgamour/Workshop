# Board spike — two-column book header (trial apply check)

Checker pass on trial branch `firesale/board-spike-two-column-apply-2026-12-10` at `6b40eecc39901e1616ff2ddab99475e9d573fffd`. Compared to parent `firesale/wm-board-spike-2026-12-10` at `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` and layout proposal `docs/journal/firesale-2026-12-10/board-spike-two-column-header/NOTE.md` on `firesale/board-spike-two-column-header-2026-12-10` at `f279008b84e2bc3867195c6e0d12fc48b44d91a6`.

## Verdict

**pass**

## Automated check

| Command | Result |
|---------|--------|
| `node scratch/wm-board-spike/check-board.mjs` | **16 ok, 0 fail**, 16 rows |

## Criteria

### Book table headers (`scratch/wm-board-spike/index.html`)

- `32`: `<th>Claimed by</th>`
- `33`: `<th>Lock held by</th>`
- No `Held / lock` in `#board-table` `<thead>` (grep over `scratch/wm-board-spike/` at trial tip: no matches).

Matches proposal NOTE “Proposed column headers” (Claimed by / Lock held by after Step).

### Book row rendering (`scratch/wm-board-spike/board.js`)

- `57`–`59`: `lockCell` from `row.lockHeldBy` when truthy.
- `63`: `<td>${esc(row.claimedBy)}</td>`
- `64`: `<td>${lockCell}</td>`
- Separate cells; no stacked `lock:` muted subline in the book row (parent had one `<td>` with both at `f1a70ad` `board.js` `57`–`63`).

### Colspan values (`scratch/wm-board-spike/board.js`)

- `47`: empty book row `colspan="6"` (six columns: Page, Step, Claimed by, Lock held by, Next, Log).
- `53`: unreadable book row `colspan="5"` on the spanning cell after the address cell (six columns total).

Proposal NOTE described +1 colspan for a future implementation; trial matches six book headers.

### Claims table unchanged

`git diff f1a70ad..6b40eecc` touches only `index.html`, `board.js`, and trial `REPORT.md`. Claims section at trial `index.html` `42`–`54` matches parent (`Open passes in wf (from log)`, same `#claims-table` headers). `renderClaims` in `board.js` `22`–`41` is byte-identical to parent.

### Fold logic, fixture, wf source, live board

Trial diff vs `f1a70ad` is exactly three paths: `docs/journal/.../board-spike-two-column-apply/REPORT.md`, `scratch/wm-board-spike/board.js`, `scratch/wm-board-spike/index.html`. No diff on `scratch/wm-board-spike/board-core.mjs`, `check-board.mjs`, `board-data.js`, `fixture/`, or `scratch/wm-live-board`.

### Sign-in (Stage 2 WM trial)

Trial `index.html` `17`–`21`: banner states sign-in is not secured; local display name via `localStorage` only. Unchanged vs parent (not in trial diff). Secured sign-in is out of scope for this trial.

### Scope of trial edits

Only book board presentation per apply `REPORT.md`; claims-label fixes from `board-spike-claims-label-fix/NOTE.md` not applied.

## Leftover stale wording (not a fail)

- `scratch/wm-board-spike/index.html` `43`: claims section title remains **Open passes in wf (from log)**. Trial did not change the claims section; recorded per checker instruction, not counted against the column split.

## Questions

None.

Model: Cursor (checker)
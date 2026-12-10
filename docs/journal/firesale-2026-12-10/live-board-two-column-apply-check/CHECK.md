# Live board — two-column apply check

Checker pass only. Trial on apply branch was not edited.

## Run metadata

| Item | Value |
|------|--------|
| Check branch | `firesale/live-board-two-column-apply-check-2026-12-10` |
| Apply under review | `firesale/live-board-two-column-apply-2026-12-10` @ `58d754883881a63550959ce9fa6a16823afde29a` |
| Parent (WM live board) | `firesale/wm-live-board-2026-12-10` @ `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3` |
| Proposal | `docs/journal/firesale-2026-12-10/live-board-two-column-header/NOTE.md` on `firesale/live-board-two-column-header-2026-12-10` @ `670f157846e6ad6cf488063a8bd0a119fca7c524` |

## Verdict

**pass**

## Criteria

### Book table headers (`#board-table`)

Separate **Claimed by** and **Lock held by** headers; **Held / lock** removed from book header.

- `scratch/wm-live-board/index.html` lines 32–33: `<th>Claimed by</th>`, `<th>Lock held by</th>`
- Parent at `d588d3ac` had single `Held / lock` at line 32 (see proposal NOTE.md “Current book header” cite)

### `board.js` — separate body cells

`claimedBy` and `lockHeldBy` render in distinct `<td>` elements; stacked `lock:` muted subline in the claim column is gone.

- `scratch/wm-live-board/board.js` lines 64–65: `<td>${esc(row.claimedBy)}</td>` and `<td>${esc(row.lockHeldBy || "")}</td>`
- Matches proposal NOTE.md “Proposed column headers” / cell mapping (fields unchanged in fold)

### Colspan values

Six columns in book thead (Page, Step, Claimed by, Lock held by, Next, Log).

- Empty book state: `scratch/wm-live-board/board.js` line 51 — `colspan="6"`
- Unreadable row: `scratch/wm-live-board/board.js` line 57 — `colspan="5"` (address cell + five spanning columns)

### Claims table unchanged

`git diff d588d3ac..58d75488` touches only `index.html` book `<thead>`, `board.js` `renderBoard`, and journal `REPORT.md`. No diff hunk in `renderClaims` or claims markup.

- Heading: `scratch/wm-live-board/index.html` line 43 — `Passes with a claim (from log)`
- Helper copy: lines 44 (`Every live pass… including return and review…`)
- Claims thead: lines 48–51 (Page, Pass, Step, Claimed by)
- Logic: `scratch/wm-live-board/board.js` lines 23–43 (`renderClaims` — iterates `row.openClaims`, columns pass/step/holder)

### Fold, fixtures, workflow source

No changes vs parent in `board-core.mjs`, fixture trees, `pages/**`, or `wf/**` (`git diff d588d3ac..58d75488` empty for those paths).

- Row fields remain `claimedBy` / `lockHeldBy` in `scratch/wm-live-board/board-core.mjs` lines 258–259

### Sign-in (Stage 2 scope)

Local unsecured “Who is looking” only; not secured sign-in / lock-the-door.

- `scratch/wm-live-board/index.html` lines 17–21: banner “Sign-in is not secured”, label `Who is looking (local name)`
- `scratch/wm-live-board/board.js` lines 91–101: `localStorage` viewer name only; no log writes

### Automated checks

Executed on apply tip (checker did not commit regenerated `board-data.js` timestamp from `gen-board-data.mjs`).

```
wrote …/board-data.js (16 pages from …fixture/pages…)
check-board: 16 ok, 0 fail, 16 rows (…)
run-checks: 2 passed, 0 failed
```

| Check | Count |
|-------|------:|
| `run-checks` steps passed | 2 |
| `run-checks` steps failed | 0 |
| `check-board` rows ok | 16 |
| `check-board` rows fail | 0 |
| `check-board` rows total | 16 |

## Scope notes

- Stage 2 is Workshop Manager trial; secured sign-in and “lock the door” are out of scope (per checker brief).
- Narrow header wrapping for long column titles is visual only, not a fail criterion.

## Open questions

None recorded.
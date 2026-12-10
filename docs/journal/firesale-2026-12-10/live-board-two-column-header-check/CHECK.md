# Live board two-column header — checker pass

## Run metadata

| Item | Value |
|------|--------|
| Checker branch | `firesale/live-board-two-column-header-check-2026-12-10` |
| Note branch | `firesale/live-board-two-column-header-2026-12-10` |
| Note branch tip (observed) | `670f157846e6ad6cf488063a8bd0a119fca7c524` |
| Note artifact | `docs/journal/firesale-2026-12-10/live-board-two-column-header/NOTE.md` |
| Live board ref | `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3` (`firesale/wm-live-board-2026-12-10`) |
| Checker | Cursor (checker); no merge, seat, or PR |

## Verdict

**fail**

One gap recorded (colspan empty-state coverage in NOTE). All other checks pass.

## Checks

| # | Criterion | Result | Evidence |
|---|-----------|--------|----------|
| 1 | `index.html` line 32 is still `<th>Held / lock</th>` on live board | pass | Live @ `d588d3ac`, `scratch/wm-live-board/index.html` line 32 matches NOTE quote. |
| 2 | `board.js` lines 61–67 stack `claimedBy` and optional `lockHeldBy` in one cell | pass | Live `renderBoard` uses one `<td>` with `esc(row.claimedBy)` and optional muted `lock:` div from `row.lockHeldBy`; NOTE quote matches. |
| 3 | Proposed headers are two columns: **Claimed by** from `claimedBy`, **Lock held by** from `lockHeldBy` | pass | NOTE “Proposed column headers” and mapping table align with settled field names. |
| 4 | Unreadable row `colspan` 4 → +1 is 5; empty state `colspan` 5 → +1 is 6; NOTE mentions **both** | **fail (gap)** | Live: unreadable `board.js` line 57 `colspan="4"`; empty state line 51 `colspan="5"`. NOTE line 57 mentions unreadable-row `colspan` +1 only; **does not** mention empty-state `colspan="5"` → 6. |
| 5 | Claims-table labels are not reopened | pass | NOTE section “Claims-table labels (not reopened)” states claims copy unchanged; no claims edits on note branch. |
| 6 | Live board files unchanged on note branch vs live tip | pass | `git diff 670f157846e6ad6cf488063a8bd0a119fca7c524 d588d3ac7ca5bc97e1ccd19249a36b2f673607e3 -- scratch/wm-live-board/` is empty. |
| 7 | Proposed only; nothing merged or seated | pass | NOTE and branch contain journal note only; checker did not merge or seat. |

## Gap detail

- **colspan:** NOTE should call out both placeholder rows that span the book table width after a two-column split: unreadable (`colspan="4"` → 5) and empty state (`colspan="5"` → 6). Only the unreadable case is documented today.
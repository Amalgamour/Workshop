# Live board book header inventory — independent checker

Checker only. No live board edits. No PR.

## Run metadata

| Item | Value |
|------|--------|
| Checker branch | `firesale/live-board-book-header-check-2026-12-10` |
| Parent branch | `firesale/live-board-book-header-2026-12-10` |
| Parent tip (observed) | `590df04660edb237b8c61c412455ad4fd70684ce` |
| LIST.md audited | `docs/journal/firesale-2026-12-10/live-board-book-header/LIST.md` on parent tip |
| Live board scan ref (LIST) | `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3` (`origin/firesale/wm-live-board-2026-12-10`, observed tip matches) |
| Fixture spike ref (LIST) | `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` (`origin/firesale/wm-board-spike-2026-12-10`, observed tip matches) |
| Two-column proposal ref (LIST) | `f279008b84e2bc3867195c6e0d12fc48b44d91a6` (`origin/firesale/board-spike-two-column-header-2026-12-10`, observed tip matches) |

Verification method: `git show <commit>:path` with `nl -ba` for line numbers; `git diff d588d3ac..590df046 -- scratch/wm-live-board/` for live-board change scope on parent.

---

## Criteria vs live board (`d588d3ac`)

| Criterion | Match? | Notes |
|-----------|--------|--------|
| Book header `index.html` line 32 is **Held / lock** | **Yes** | `scratch/wm-live-board/index.html:32` — `<th>Held / lock</th>` |
| `board.js` lines 61–67 stack `claimedBy` and optional `lockHeldBy` in one cell | **Yes** | Lock muted subline 61–63; third `<td>` body `${esc(row.claimedBy)}${lock}` at 67 |
| Claims heading and helper describe live passes with a claim (return, review, not only tail open) | **Yes** | `index.html:42–43`; `board.js:23–24` comment; `board-core.mjs:244–248` `live(x) && x.claim`; empty state line 36 uses “live passes” |
| No visible claims-table line says “open passes” or “open claims” | **Yes** | `git grep` on `scratch/wm-live-board/` at `d588d3ac`: no matches |
| Internal names in LIST marked as names (not visible labels) | **Yes** | LIST section “Internal names (not visible labels)” lists `open-claims`, `openClaims`, `claims-table`, `board-table`; live tip confirms those are class/id/field identifiers, not `<th>` or user strings |
| Fixture spike book header matches live (`f1a70ad`) | **Yes** | `scratch/wm-board-spike/index.html:32` **Held / lock**; same `board.js` stack pattern for `claimedBy` / `lockHeldBy` |
| Two **Claimed by** / **Lock held by** headers would fit live board; consistent with two-column NOTE at `f279008b` | **Yes** | Live `renderBoard` uses same row fields; NOTE proposes columns 3–4 with `claimedBy` and `lockHeldBy` — aligns with LIST “Would the same two headers fit… Yes” |
| Live board files unchanged on parent branch | **Yes** | `git diff d588d3ac..590df046 -- scratch/wm-live-board/` empty; parent commit adds only `LIST.md` |
| No question for Matthew | **Yes** | No Matthew or open question in `live-board-book-header/`; LIST is report-only |

---

## Matthew / open questions

LIST and inventory pass contain no directed question for Matthew. **Pass.**

---

## Verdict

| Area | Result |
|------|--------|
| Book header and cell rendering (LIST vs `d588d3ac`) | **pass** |
| Claims copy and data path (LIST vs `d588d3ac`) | **pass** |
| No “open passes” / “open claims” visible labeling | **pass** |
| Internal vs visible naming in LIST | **pass** |
| Fixture spike and two-column proposal cross-refs | **pass** |
| Live board untouched on parent | **pass** |
| No Matthew question | **pass** |

**Overall: pass**

Model: Cursor (checker)
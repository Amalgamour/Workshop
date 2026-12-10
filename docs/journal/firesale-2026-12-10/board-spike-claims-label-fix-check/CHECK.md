# Board spike claims label fix — independent checker

Checker only. No spike edits. No PR.

## Run metadata

| Item | Value |
|------|--------|
| Checker branch | `firesale/board-spike-claims-label-fix-check-2026-12-10` |
| Parent branch | `firesale/board-spike-claims-label-fix-2026-12-10` |
| Parent tip (observed) | `7c286af546805e45b3ab54362e4aad75ef732474` |
| NOTE.md audited | `docs/journal/firesale-2026-12-10/board-spike-claims-label-fix/NOTE.md` on parent tip |
| Spike scan ref (NOTE) | `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` (`origin/firesale/wm-board-spike-2026-12-10`, observed tip matches) |
| Design doc line 117 ref (NOTE) | `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3` (`origin/firesale/wm-live-board-2026-12-10`, observed tip matches) |

Settled scope (same as NOTE): claims table (`#claims-table`) lists every **live** pass that still has a **claim** in the log (includes **return** and **review**, not only stored tail `open`). **Claimed by** and **lock held by** are separate in data; the settled board shows them as **separate columns**.

Verification method: `git show <commit>:path` with `nl -ba` for line numbers.

---

## Six “Current” quotes — file / line / quote match

| NOTE # | Match? | Notes |
|--------|--------|--------|
| 1 | **Yes** | `f1a70ad` `scratch/wm-board-spike/index.html:42` — `Open passes in wf (from log)` |
| 2 | **Yes** | `f1a70ad` `index.html:43` — full muted paragraph matches NOTE |
| 3 | **Yes** | `f1a70ad` `board.js:33` — `No open passes with a claim in the fixture.` |
| 4 | **Yes** | `f1a70ad` `wm-board-spike/REPORT.md:35` — `separate table lists **open claims from the log** (who wf recorded on `claim`).` |
| 5 | **Yes** | `f1a70ad` `REPORT.md:61` — substring `3 open claims` exact |
| 6 | **Yes** | `d588d3a` `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md:117` — `Real: who holds an open pass in wf, from the log.` |

No wrong file, line number, or quote in the six scoped rows.

---

## Proposed replacements — settled claims scope and meaning

| NOTE # | Scoped to live + claim? | Other meaning preserved? |
|--------|-------------------------|---------------------------|
| 1 | **Yes** — replaces open-pass section title with live passes **with a claim** | Still “from log”; same table |
| 2 | **Yes** — removes “open pass”; describes each live pass **that still has a claim** | Still separate from local viewing name; still wf-sourced |
| 3 | **Yes** — empty state uses **live** not open | Same fixture-empty case |
| 4 | **Yes** — **live passes with a claim** replaces **open claims** | Still who wf recorded on `claim` |
| 5 | **Yes** — **3 live passes with claims** replaces open-claim count wording | Same manual check row context (count unchanged) |
| 6 | **Yes** — **claim on each live pass** replaces **open pass** | Still “from the log”; still Real block |

**Six claims-table / report / design-doc proposals:** aligned with settled scope; no proposal widens to closed passes or narrows to tail `open` only.

---

## Book board header — `Claimed by / lock held by`

NOTE book-header row (`index.html:32`):

| | Text |
|---|------|
| Current (at `f1a70ad`) | `Held / lock` |
| Proposed | `Claimed by / lock held by` |

**Does the proposal split claimed by and lock held by into separate columns?** **No.** It is still **one** `<th>` title with a slash pair, same as today’s single **Held / lock** column. `board.js` would still render one cell with `claimedBy` plus an optional lock subline unless a later change adds columns.

NOTE correctly states the settled board (D152 / WM-DEMO board screen) uses **separate columns**; this proposal is **label-only** for the spike’s merged column and does not implement the two-column layout.

---

## Spike source tips (NOTE refs)

| Ref in NOTE | Observed at fetch |
|-------------|-------------------|
| `f1a70ad…` wm-board-spike | `origin/firesale/wm-board-spike-2026-12-10` → `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` |
| `d588d3a…` wm-live-board (WM-DEMO :117) | `origin/firesale/wm-live-board-2026-12-10` → `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3` |
| Parent tip (wording-check) | `e6f013628ed69753acf24b95c9159e845ca5d91f` matches `origin/firesale/board-spike-claims-wording-check-2026-12-10` |

Spike scan and design-doc line refs in NOTE are unchanged and still valid.

---

## Matthew / open questions

NOTE explicitly states it does not open questions for Matthew. Full text scan: no `?` characters; no interrogative directed at Matthew. **Pass.**

---

## Verdict

| Area | Result |
|------|--------|
| Six current quotes at recorded tips | **pass** |
| Six proposed replacements (claims scope + meaning) | **pass** |
| Book header proposal | **pass** as scoped label-only; **does not** split into two columns (see above) |
| Spike source tips in NOTE | **pass** |
| No Matthew question | **pass** |

**Overall: pass**

Model: Cursor (checker)
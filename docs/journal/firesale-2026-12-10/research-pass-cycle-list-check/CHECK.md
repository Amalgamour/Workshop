# Research pass-cycle list — checker pass

**Checker:** Cursor (checker)  
**List under review:** `docs/journal/firesale-2026-12-10/research-pass-cycle-list/LIST.md`  
**List branch:** `firesale/research-pass-cycle-list-2026-12-10`  
**Checker branch:** `firesale/research-pass-cycle-list-check-2026-12-10`  
**List branch tip at review:** `2053502994adc55546989e6dbce3653d7458ab9b` (matches expected tip)  
**Checker created from:** same commit as list tip  
**Research sources (read-only, at pin):** `cursor/wm-research-2026-12-09` @ `8827b915befd1e2031049654bb3082734df2d974`

- `docs/design/wm-research/RESEARCH.html`
- `docs/design/wm-research/RESEARCH-TEMPLATES.html`

## Verdict: **pass**

Spot-checks against the pinned research HTML match `LIST.md`. Research files at the pin were not edited on the list branch. Nothing merged or seated.

---

## Pinned HTML spot-checks

| Check | Result | Source line |
|-------|--------|-------------|
| Full settled cycle: draft, packed, ready, open, return, review, closed | OK | `RESEARCH.html` 153 |
| Take-for-us states: draft, ready, return, review, or closed (no packed, no open) | OK | `RESEARCH-TEMPLATES.html` 36 |
| Kept pass cycle: draft, ready, return, review, closed (no packed, no open) | OK | `RESEARCH-TEMPLATES.html` 164 (`Pass cycle:` cell) |
| Same line: WF-BOARD tails `draft/pack/open/return/review/closed` | OK | `RESEARCH-TEMPLATES.html` 164 (`WF-BOARD` differs cell) |
| Return drops claim and lock in one step; does not merge display fields | OK | `RESEARCH-TEMPLATES.html` 40 |
| **Claimed by** and **lock held by** kept separate | OK | `RESEARCH-TEMPLATES.html` 42 |

---

## List counts (`LIST.md`)

| Metric | Listed | Verified |
|--------|-------:|----------|
| Lines catalogued | 17 | OK |
| **Match** (full seven-state cycle) | 1 | OK — `RESEARCH.html` 153 only |
| **Omit** (subset / packed or open missing / single state) | 16 | OK — all rows except line 153 |

---

## Overcount: does **16** overcount cycle mismatches?

**Yes.** The summary count **16** is all **Omit** rows (anything that is not the full settled cycle on line 153). That mixes:

1. **Actual pass-cycle lists** (multi-state pass enumerations that leave out packed and/or open).
2. **Non-cycle lines** (single-state mentions, board columns, move labels, return-only behavior, pass-cycle references without a state list).

### Lines that are actual pass-cycle lists omitting packed and open

| File | Line | What |
|------|------|------|
| `RESEARCH-TEMPLATES.html` | 36 | Take-for-us: `draft, ready, return, review, or closed` |
| `RESEARCH-TEMPLATES.html` | 164 | Kept **Pass cycle:** `draft, ready, return, review, closed` |

**Count of actual pass-cycle list mismatches:** **2** (not 16).

Line 164 also quotes WF-BOARD **tails** `draft/pack/open/return/review/closed` (includes open; uses **pack** not **packed**; omits **ready**). That is a tail/state list for WF-BOARD, not the kept pass-cycle line above; `LIST.md` assesses it separately on the same table row.

### Omit rows that are not pass-cycle lists (single state or other)

`RESEARCH.html`: 82, 132, 146, 222.  
`RESEARCH-TEMPLATES.html`: 32 (pass-cycle reference only), 38 (D152 board columns), 40 (return + release; cycle omit N/A), 42 (Ready + separate fields), 44, 66, 88, 121, 132 (`Draft to Closed` endpoints).

---

## Research unchanged / merge / seat / Matthew

| Check | Result |
|-------|--------|
| Research HTML at `8827b915…` matches quoted text in `LIST.md` | OK |
| List branch commit touches only `LIST.md` (no research file edits) | OK |
| `LIST.md` states nothing merged or seated; no PR | OK |
| No question for Matthew in `LIST.md` | OK |

---

*Model: Cursor (checker)*
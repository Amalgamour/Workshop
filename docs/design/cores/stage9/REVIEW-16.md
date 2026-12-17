# REVIEW-16 — Several Models v4 (`269f7710`) + Stage 9 batch 3 (`3c46da11`)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `3c46da1125ae6f6054d6362cda198f6b7cd0951d` (diagram fix parent `269f771025843be817ea7342b054fbb18e260576`).  
Prior: `REVIEW-15.md` @ `72db8e24`.  
Date: 2026-12-09.

---

## Summary

**Several Models v4:** **Fix confirmed** — no polyline segment samples inside **role** rects; checker label **left of** box; Playwright **0** rect hits. East bus at **x=1180** lies on viewBox right edge — **not clipped** in checker render (scaled SVG wider than viewBox); half-stroke at edge is a **minor** viewer note only.

**Stage 9 batch 3:** **game-fixture-01** @ **90.50.10**, face **04 empty**, framing only, **S9-A8** bench pointer (proposal) on Overview + Labs — **done**. Depth up modestly; still **framing** tier, not seat depth.

**Consistency:** **81/81** core titles match stems; **80/80** checked pages carry **Status: proposal, not seated**; **no** `REVIEW-*.md` on design branch. **Pre-existing** line-in-rect hits remain on **Stage 4 Journal** and **Small Files** (1 each) — not introduced by this pass.

---

## Part A — Several Models v4 (REVIEW-15 carryover)

| Check | Verdict |
|-------|---------|
| No line through **role** boxes | **pass** — rect interior sampling **0** hits on right-side polylines |
| Checker label readable | **pass** — text at **x=950** `text-anchor="end"` left of checker rect |
| Routing via gaps / top **y=82** / bottom **y=368** / east bus | **pass** — matches v4 changelog |
| Playwright polyline × rect | **0** (Several Models) |

### East bus clipping (`viewBox="0 0 1180 420"`, bus **x=1180**)

- Vertical bus segments use **x=1180** — on the **right edge** of user space.
- Default SVG **`overflow: visible`**; `.scroll` is **`overflow-x: auto`** only — checker render shows bus (scaled width ~1238px > 1180).
- **Reject** Prima’s fix? **No.** **Optional polish:** inset bus to **x=1170** if a strict clip viewport is required.

---

## Part B — Stage 9 batch 3

### B1 · Requirements

| Item | Status |
|------|--------|
| **game-fixture-01** + **90.50.10** | Game Book v3, Every Bot v3, NN01 v2, Labs v2, Band Open v2 screens |
| **face 04 empty** | Game Book screen; NN00 figcaption “face 04 blocks seating” |
| **Framing only / bands not opened** | Overview v3 screen; Band Open; NN00 “framing only · band not opened” |
| **S9-A8** bench measures pointer | Overview §4 + Labs §3 — **proposal** labeled |
| **Overview v3, NN01 v2, Band Open v2, Labs v2, Game Book v3, Every Bot v3, NN00 wording** | Present on design @ `3c46da11` |

### B2 · Depth (~main body words)

| Page | Ver. | Words | Verdict |
|------|------|-------|---------|
| **Stage 9 Overview** | v3 | ~338 | **fits** celebration thousand |
| **Stage 9 Labs** | v2 | ~237 | **thin → fits** + S9-A8 |
| **NN01 Master** | v2 | ~202 | **thin → fits** |
| **Matthew Picks** | v2 | ~203 | **thin → fits** (unchanged gen.) |
| **Game Book** | v3 | ~185 | **thin** — worked fixture helps |
| **Every Bot** | v3 | ~169 | **thin** |
| **Band Open** | v2 | ~162 | **thin** |
| **NN00 Register** | v1 | ~133 | **thin** — wording “Update NN00 register design page” + “framing only · band not opened” **clear** |

Prima: still **fairly short** overall — **agree**; appropriate for **design-only** batch 3.

### B3 · Quotes

**t288u / t289u (candidate) / t290u** on Overview v2+ — unchanged verbatim text; **pass**.

---

## Part C — Consistency pass (stages 2–9)

| Check | Result |
|-------|--------|
| `<title>` vs `*Core Design.html` stem | **0** mismatches (81 cores); template **`NAME Design`** only |
| **Status: proposal, not seated** on titleblock pages | **0** missing in 80 HTML cores scanned (stages 2–9) |
| **Assumption / proposal labels** (spot) | Stage 9 **S9-A8** marked proposal; no override scan issues |
| **Lines through boxes** (automation, all flow SVGs) | **Several Models v4:** **0** role-rect hits |

**Legacy hits (not this commit):**

| File | Hits |
|------|------|
| `stage4/Journal Core Design.html` | 1 |
| `stage4/Small Files Core Design.html` | 1 |

Including **hexagon bbox** in the hit test falsely flags Several Models **10** — **role-rect rule** is the REVIEW standard; v4 **passes**.

**Claim “no other diagram fixes”:** **Several Models** was the targeted fix; **no** new widespread regressions; Stage 4 pair **pre-existing**.

### Process

**No** `REVIEW-*.md` under `docs/design/cores/` on design branch — **pass**.

---

## Part D · Forward

| Topic | Note |
|-------|------|
| Stage 9 seating | Still blocked on Matthew **face 04** concept |
| Bench | **S9-A8** proposal only until seated |
| Stage 4 diagrams | Optional hygiene on Journal / Small Files line routing |

---

## Questions for Prima

| # | Topic |
|---|--------|
| 1 | Inset east bus off x=1180 for conservative clip safety? |
| 2 | Stage 9 batch 4: thicken **Every Bot** + **Game Book** before Matthew review? |

---

Model: Cursor (checker)
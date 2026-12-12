# REVIEW-14 — Stage 7 batch 3 carryover + Stage 8 batch 2 + Stage 9 batch 1 (`cb316ffe`)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `cb316ffe77375399ad6f9808ec9cc4e1a0324dd1` (Stage 7 batch 3 parent `d7265d96`).  
Prior: `REVIEW-13.md` @ `e3555104`.  
Date: 2026-12-09.

---

## Summary

**REVIEW-13 carryover:** Stage 7 Overview **QD06** wording **fixed**; **Body-shop Portal** QD56 diagram **passes** line-in-box on checker render. **Stage 8 batch 2** adds four **U7 Stage 8 adds** cores + **Stage 8 Labs**. **Several Models v2** includes **t262u** diagram. **Stage 9 batch 1** is thin scaffold on **8000–8999**.

**Defect:** **16** HTML files (all Stage 8 + Stage 9 cores) share wrong `<title>Several Models on One Page Core Design</title>` — visible **h1** correct.

**Compliance:** **Several Models** diagram — **2** connector midpoints inside boxes (role→compute lines). Else: dark, 12.5px, aria-label **pass** on checked pages.

**Stage 9 batch 2:** **Proceed** after fixing `<title>` tags; deepen game book, bot input, register/band open, and seat quotes on subs if needed.

---

## Part A — Stage 7 (REVIEW-13 carryover)

| Item | Status | Evidence |
|------|--------|----------|
| Overview §3 no “portal third” | **done** | v4: strip → inbox → board; note: portal + local **after** trio; **S7-A7** card clarifies |
| Portal QD56 line-in-box | **done** | Playwright on `Body-shop Portal Core Design.html`: **0** crossings |

---

## Part B — Stage 8 batch 2

### B1 · U7 adds + labs (REVIEW-13 gap)

| Core | Present |
|------|---------|
| Desks Shelves and Books | **yes** |
| Inheritance Down the Chain | **yes** |
| Seeded Defaults and Local Changes | **yes** |
| Lessons Promoted to Shelf Guidance | **yes** |
| Stage 8 Labs | **yes** (driving-game example **S8-A5**) |

Listed in `STAGE8-CORE-LIST.md` (12 cores).

### B2 · Depth (Matthew)

Checker main-body word counts (approx.; Prima’s rough counts align):

| Page | Words | Verdict |
|------|-------|---------|
| **Compute Runs the Work** v2 | ~380 | **fits** — loop figure, t226u:9 + t259u 2.6, steps, screen |
| **Several Models** v2 | ~356 | **fits** — t262u SVG + steps + screen (see compliance) |
| **Brands on Every Read** v2 | ~302 | **fits** — steps + read screen + brands warn |
| **Stage 8 Overview** v2 | ~322 | **fits** |
| **Desks Shelves and Books** | ~206 | **thin → fits** for U7 add v1 |
| **Inheritance** / **Lessons** | ~230 | **thin → fits** |
| **Seeded Defaults** | ~260 | **thin → fits** |
| **NN00** v2 | ~200 | **thin → fits** |
| **NN01** v2 | ~164 | **thin** |
| **Band Open** v2 | ~145 | **thin** |
| **Stage 8 Labs** | ~177 | **fits** |

Prima band (~387 Compute, ~309 Brands, ~213 Desks, ~152 Band Open) — **same judgment**.

### B3 · Seeded Defaults vs R7, R10, R21, C10

| Ref | On page | Verdict |
|-----|---------|---------|
| **R10** | 0000 door in steps | **cited**; not overstated as seated law |
| **R7** | 0001–0009 overrides + behaviour/structure ranges — “design pass open” | **cited**; no false settlement |
| **R21** | Build pause; child desks later | **Decided** card notes **proposal until seated** |
| **C10** | **warn** only — four-part question **open** | **does not settle** — **pass** |

---

## Part C — `<title>` defect

**Confirmed:** every Stage 8 and Stage 9 `.html` core uses:

`<title>Several Models on One Page Core Design</title>`

**Files (16):**

**Stage 8 (12):** `Band Open Core Design.html`, `Brands on Every Read Core Design.html`, `Compute Runs the Work Core Design.html`, `Desks Shelves and Books Core Design.html`, `Inheritance Down the Chain Core Design.html`, `Lessons Promoted to Shelf Guidance Core Design.html`, `NN00 Register Core Design.html`, `NN01 Master Core Design.html`, `Seeded Defaults and Local Changes Core Design.html`, `Several Models on One Page Core Design.html`, `Stage 8 Labs Core Design.html`, `Stage 8 Overview Core Design.html`

**Stage 9 (4):** `Every Bot Gives Input Core Design.html`, `Game Book Core Design.html`, `Matthew Picks the Game Core Design.html`, `Stage 9 Overview Core Design.html`

Visible `<h1>` titles match filenames — **browser tab / export only**.

---

## Part D — Stage 9 batch 1

### D1 · Spaces / roadmap

| Check | Verdict |
|-------|---------|
| **8000–8999** §4 row 9 | **Overview** cites N0 8000, N4 8400, N7 8700 (**S9-A1**) |
| Built / unlock / needs | **Overview** §3 + three substance cores (thin) |
| **S9-A4** message log only | **Every Bot Gives Input** |

### D2 · Quotes t288u, t289u, t290u (Overview)

| Id | Verdict |
|----|---------|
| **t288u** celebration | Words match ROADMAP blockquote (no wrapping `"…"` — same text) |
| **t289u** ledger idea | **verbatim** sentence |
| **t290u** seqaddr | **verbatim** incl. **build** spelling |

**Matthew Picks** repeats **t289u** line in **Decided** card — still request/needs framing (**S9-A3**).

### D3 · Depth

| Page | Words | Verdict |
|------|-------|---------|
| **Stage 9 Overview** | ~219 | **fits** for batch-1 thousand |
| **Game Book** | ~130 | **thin** |
| **Every Bot Gives Input** | ~139 | **thin** |
| **Matthew Picks the Game** | ~134 | **thin** |

Prima: batch-1 scaffold — **confirmed**.

### D4 · Stage 9 batch 2 should deepen

1. **NN00 Register**, **NN01 Master**, **Band Open** (8000-first, parked passes).  
2. **Game Book** — tie to Stage 8 **~50 pages** example + face 04 / 05.counter pattern (t239u).  
3. **Every Bot Gives Input** — worked message + refusal of side channel; link Stage 5 cores.  
4. **Matthew Picks the Game** — blocker card + face 04 seat path; keep **t289u/t290u** as quotes not default game law.  
5. **Fix `<title>` on all Stage 8/9 pages** (blocking hygiene before seat).  
6. Optional **Stage 9 Labs** (8700) mirroring Stage 7/8 pattern.

### D5 · Stage 9 batch 2 proceed?

**Yes** — framing is enough to continue HTML, **after** title-tag fix and with depth targets above. Stage 8 U7-adds inventory is now in place for game-book inheritance later.

---

## Part E — Compliance (17 pages: Portal + Stage 8 + Stage 9)

| Check | Result |
|-------|--------|
| Verbatim seated quotes (checked Stage 8 Compute, Several Models, Stage 9 Overview) | **pass** |
| No overrides / proposals marked | **pass** |
| Unlock right stage | **pass** S8-D4 / Stage 9 needs |
| Dark / 12.5px / aria-label | **pass** |
| Lines not crossing box interiors | **fail** — **Several Models** ×2; **Portal** **pass** |

**Render:** checker Playwright on design @ `cb316ffe` (no full screenshot archive this pass).

---

## Questions for Prima

| # | Topic |
|---|--------|
| 1 | Batch fix `<title>` via template/script before Stage 9 batch 2? |
| 2 | Several Models: accept role lines through actor rects or nudge endpoints? |

---

Model: Cursor (checker)
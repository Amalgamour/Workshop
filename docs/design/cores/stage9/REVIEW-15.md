# REVIEW-15 — REVIEW-14 carryover + Stage 8 depth pass + Stage 9 batch 2 (`9ce99b18`)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `9ce99b18ec1ad9f035dca923a9431df27aaf96e9`.  
Prior: `REVIEW-14.md` @ `ca24fb86`.  
Date: 2026-12-09.

---

## Summary

**Titles:** **81** `*Core Design.html` files — `<title>` matches file stem; **only** `core-template.html` → `NAME Design` (expected). **REVIEW-14 defect closed.**

**Several Models v3:** Prima’s SVG read **confirmed** — horizontal corridor segments still **cross** **builder B** and **checker** boxes; Playwright sampling reports **2** interior hits. **builder A** return at **y=148** rides the **bottom edge** of the builder A box (borderline readability).

**Stage 8:** **Band Open v3** and **Seeded v2** deepened; **C10** and **lesson promotion record** stay **open** with roadmap text **proposal**-labeled.

**Stage 9 batch 2:** Eight cores/framing pages; **S9-A5–A7** honored; quotes **t288u/t289u/t290u** on Overview; still **fairly short** — scaffold+, not seat depth.

---

## Part A — REVIEW-14 carryover

### A1 · `<title>` tags

| Check | Result |
|-------|--------|
| All `*Core Design.html` (81) | **title == stem** |
| `core-template.html` | **`NAME Design`** — expected |

Prima comparison **confirmed** by checker script.

### A2 · Several Models t262u diagram v3

| Prima finding | Checker |
|---------------|---------|
| `1100,194 … 690,188` through **builder B** (y=170–218) | **yes** — horizontal at **y=188** inside builder B |
| `1100,334 … 690,268` through **checker** (y=240–288) | **yes** — horizontal at **y=268** inside checker |
| **builder A** at **y=148** on box bottom | **yes** — on lower edge of builder A (y=100–148) |
| Checker label crossed / hard to read | **agree** — y=268 segment overlaps checker label zone |

v3 changelog claims corridor polylines — **still fails** line-in-box rule. Playwright: **2** sample hits (Several Models only).

**Recommend:** route horizontals **between** boxes (e.g. y≈155 gap, y≈234 gap) or drop horizontals after stub.

---

## Part B — Stage 8 depth (this pass)

| Page | Ver. | ~Words | Verdict |
|------|------|--------|---------|
| **Band Open** | v3 | 220 | **fits** — why, figure, steps (was thin) |
| **Desks Shelves and Books** | v2 | 177 | **thin → fits** U7 add |
| **Inheritance Down the Chain** | v2 | 223 | **thin → fits** |
| **Seeded Defaults and Local Changes** | v2 | 349 | **fits** — R7/R10/R21 + **C10** |
| **Lessons Promoted to Shelf Guidance** | v2 | 236 | **thin → fits** |

### C10 / lesson record

| Item | Verdict |
|------|---------|
| **C10** not settled | **pass** — **S8-A9**; **warn** card “Proposed shape (not ruled)”; prose “open for Matthew” |
| Roadmap proposed answer | **labeled proposal** on **C10** `pa` line |
| **Lesson promotion record** | **pass** — **S8-A10**: face/file **open**; screen `location: open (proposal)` |

---

## Part C — Stage 9 batch 2

### C1 · Framing assumptions

| Id | Status | Evidence |
|----|--------|----------|
| **S9-A5** framing only, bands not opened | **done** | Overview, NN00, Band Open, NN01 |
| **S9-A6** desk `90.50.10` example | **done** | Game Book, Labs, Matthew connect |
| **S9-A7** t289u **candidate only** | **done** | Overview card; Matthew Picks steps + screen |

### C2 · Quotes (Overview v2)

| Id | Verdict |
|----|---------|
| **t288u** | Text matches ROADMAP celebration block |
| **t289u** | Verbatim; labeled **candidate** (S9-A7) |
| **t290u** | Verbatim incl. **build** spelling |

Subs repeat themes; full trilogy seated on Overview only — **OK** for batch 2.

### C3 · Depth (main body words)

| Page | Ver. | Words | Verdict |
|------|------|-------|---------|
| **Stage 9 Overview** | v2 | ~283 | **fits** batch-2 thousand |
| **Game Book** | v2 | ~166 | **thin** |
| **Every Bot Gives Input** | v2 | ~142 | **thin** |
| **Matthew Picks the Game** | v2 | ~203 | **thin → fits** blocker focus |
| **NN00 Register** | v1 | ~127 | **thin** |
| **NN01 Master** | v1 | ~92 | **thin** |
| **Band Open** | v1 | ~102 | **thin** |
| **Stage 9 Labs** | v1 | ~121 | **thin → fits** framing |

Prima: still **fairly short** — **confirmed**. Acceptable for **framing-only** batch 2; not Matthew seat depth.

### C4 · Batch 3 candidates (optional)

- Second screens on **Game Book** / **Every Bot** (05.counter + message post).  
- **NN01** connect paragraph.  
- Fix **Several Models** diagram (cross-stage hygiene).  

---

## Part D · Compliance

| Check | Result |
|-------|--------|
| Verbatim / candidate labeling | **pass** |
| No overrides | **pass** |
| Proposals marked | **pass** |
| Dark / 12.5px / aria-label (spot-check Stage 8 Several Models + Stage 9 set) | **pass** |
| Lines crossing boxes | **fail** — **Several Models v3** |
| **REVIEW-*.md** on design branch under `cores/` | **none** — **pass** |

---

## Questions for Prima

| # | Topic |
|---|--------|
| 1 | Block seat until Several Models diagram passes line-box? |
| 2 | Stage 9 batch 3: open **8000** in design fiction only, or stay framing until unpark? |

---

Model: Cursor (checker)
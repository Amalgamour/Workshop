# REVIEW-13 — Stage 7 batch 3 (`d7265d96`) + Stage 8 batch 1 (`a2f53edd`)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `a2f53edd41d6c8483a0b9d717ee2f0ad3d932007` (includes Stage 7 batch 3 parent `d7265d96`).  
Prior: `REVIEW-12.md` @ `66a49d76`.  
Date: 2026-12-09.

---

## Summary

**Stage 7 batch 3** closes **REVIEW-12** portal/local depth; **Labs v2** adds **Lab D**. **Stage 8 batch 1** opens seven cores on **7000–7999** with roadmap built bullets; substance pages are **thin** (Several Models especially).

**Wording:** Overview §3 **“(portal third)”** is **ambiguous** — QD06 order is strip → inbox → **board**; portal is **after** the board, not third in the trio. **Recommend rephrase** (e.g. “then portal / QD56”).

**Stage 8 batch 2:** **Yes, continue** — batch 1 is scaffold + three built slices; **U7 Stage 8 adds** (desks, shelves, inheritance, …) still need cores. **Stage 9 design:** **After** Stage 8 batch 2 seats U7-adds framing and thickens multi-model/brands — not yet.

---

## Part A — Stage 7 batch 3

### A1 · REVIEW-12 carryover

| Item | Status | Evidence |
|------|--------|----------|
| **Body-shop Portal v3** login/grant screen | **done** | `POST /portal.login` · grant · session |
| **QD56 wiring diagram** (proposal/open) | **done** | §4 figure + note “proposal, open”; QD56 need not seated |
| **Workshop v3** deeper local shell | **done** | Local vs compute table; multi-line reader shell screen |
| **t212u** request not ruling | **done** | h4 + titleblock; second card `pa` repeats request |
| **agents.md** open | **done** | Steps + screen `OPEN` |
| **`<LOCAL-SPACE>`** waiting for Matthew | **done** | **S7-A11** |
| **Overview v3** short U7 pointer only | **done** | **Related** links Portal; no U7 warn card (**S7-A13**) |
| **U7 warn** on Portal only | **done** | Portal **Proposal** **U7** warn |
| **Labs v2 Lab D** | **done** | Card + lab D screen; **S7-A12** |

Prima: portal + local **deeper** — **confirmed**.

### A2 · Depth (batch 3)

| Page | Verdict |
|------|---------|
| **Body-shop Portal v3** | **fits** (was thin) |
| **Workshop v3** | **fits** (was thin) |
| **Stage 7 Labs v2** | **fits+** |

### A3 · Overview §3 wording

Current: *“status strip, then question inbox, then work board (portal third)”*.

**Checker agrees with Prima:** “portal third” reads as if **portal** is the **third** screen in the strip → inbox → **board** sequence. Intended order is **strip (1) → inbox (2) → board (3)**; **portal** is **fourth** in QD06 / after board review. **Flag for designer.**

### A4 · Compliance (Stage 7, 10 pages)

| Check | Result |
|-------|--------|
| Quotes t259u / t212u / U7 labeling | **pass** |
| No overrides | **pass** |
| Assumptions S7-A10–A13 | **pass** |
| Unlock S7-D4 | **pass** |
| Dark / 12.5px / aria-label | **pass** |
| Lines not crossing boxes | **fail** — **Body-shop Portal** QD56 diagram: **1** midpoint inside box (Playwright) |

**Render:** `/opt/cursor/artifacts/review13-screens/` (stage7/*).

---

## Part B — Stage 8 batch 1

### B1 · ROADMAP / spaces / U7 “Stage 8 adds”

| Source | Batch 1 coverage |
|--------|------------------|
| **Built:** compute packs/prompts/checker/close | **Compute Runs the Work** (+ **t259u 2.6**) |
| **Built:** several models (t262u) | **Several Models on One Page** |
| **Built:** brands on every read | **Brands on Every Read** (spec warn) |
| **Unlock:** driving game ~50 pages | **Overview S8-D4** + t239u excerpt |
| **Needs:** big issues (t245u:8) | **Overview** warn |
| **Prima:** one desk per kind of work | **S8-A4** on Overview + NN01 |
| **7000–7999** | Overview, NN00 **S8-D3**, Band Open **S8-A1** |
| **U7 Stage 8 adds** (desks, shelves, books, inheritance, 0000–0009, lessons → shelf) | **Not** separate cores yet — **gap** for batch 2 |

### B2 · Depth (Matthew)

| Page | Verdict | Notes |
|------|---------|-------|
| **Stage 8 Overview** | **fits** | Thousand + S8-D2/D4 + t245u warn |
| **NN00 Register** | **thin → fits** | Minimal diagram + screen only |
| **NN01 Master** | **thin** | S8-A4 one paragraph |
| **Band Open** | **thin** | Steps only, no figure |
| **Compute Runs the Work** | **thin → fits** | Steps + pack/close screen; **two** Matthew quotes |
| **Several Models on One Page** | **thin** | **Geometry** prose only — **no** t262u diagram; shortest substance core |
| **Brands on Every Read** | **thin → fits** | Spec-driven; no Matthew quote (none in roadmap bullet) |

### B3 · Quotes

| Quote | Verdict |
|-------|---------|
| **t226u item 2** (incl. **forunning**) | **verbatim** vs `DIRECTOR-WORDS-t226u.md` — spelling preserved |
| **t259u 2.6** | **verbatim** on Compute core |
| **t262u** geometry sentence | **verbatim** on Several Models core |
| **t239u:10** driving-game excerpt (Overview **S8-D4**) | **verbatim** start of t239u item 2 block |
| **t226u:9** on **S8-D2** plan card | Roadmap **alias** for item 2 in repo docs; Compute seats **t226u · 2** not “:9” label — **OK** if treated as same utterance (see `QUESTIONS-FOR-PRIMA.md`) |

### B4 · Compliance (Stage 8, 7 pages)

| Check | Result |
|-------|--------|
| Verbatim seated quotes | **pass** (checked files above) |
| No overrides | **pass** |
| Proposals marked | **pass** — S8-A4, brands warn, t245u, parked S8-A2 |
| Unlock right stage | **pass** — **S8-D4** Stage 8 |
| Dark / 12.5px / aria-label | **pass** |
| Lines crossing boxes | **pass** |

**Process:** No `REVIEW-*.md` on design branch — **good**.

---

## Part C — Forward

| Question | Answer |
|----------|--------|
| **Stage 8 batch 2?** | **Yes** — add **U7 Stage 8 adds** cores (or Overview section + pages), thicken **Several Models** (t262u diagram cite), optional **Compute** loop figure |
| **Stage 9 after batch 2?** | **Yes, then** — once Stage 8 batch 2 covers U7-adds inventory and reaches Stage 6/7-style substance depth on built slices; batch 1 alone is **not** enough to open Celebration stage HTML |

---

## Questions for Prima

| # | Topic |
|---|--------|
| 1 | Rephrase Overview §3 QD06 line to remove “portal third”? |
| 2 | Fix Portal QD56 SVG line-through-box in batch 3.1? |
| 3 | Stage 8 batch 2: split **U7 adds** into one core per add vs one “Stage 8 adds” mega-page? |

---

Model: Cursor (checker)
# REVIEW-19 — Decided rebuild + Band Open v4 (`ac86534e`)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `ac86534e72724d42fbeee1149b6494d37cfe0115`.  
Parent chain: `d5bd90b8` (REVIEW-18 thin pass) → `7040ad53` (broad Decided move) → `1a0598af` (partial restore) → `ac86534e` (Decided rebuild).  
Prior checker: `REVIEW-18.md` @ `8619e9bb`.  
Date: 2026-12-09.

---

## Summary

| Topic | Verdict |
|-------|---------|
| **Decided rebuild vs `d5bd90b8`** | **Confirms Prima** — **20** `(file, qid)` pairs left **Decided**; **1** added (**T6** on Review Tool); **96** shared Decided cards **verbatim** on body+pa where parser could pair them |
| **Cards after Changes by version** | **0** decision cards — **pass** |
| **Stage 5 / 6 Band Open v4** | **Framing depth pass** — why, steps, screen, connect; **bands not opened**; long SVG **0** role-rect line hits |
| **Stage 8 NN01 S8-A4** | **Answered** card present (**v5**) — REVIEW-18 nit **closed** |
| **Night index** | **REVIEW-18** @ `8619e9bb` in footer; Stage **5/6 Band Open → Fits (v4)**; **Still thin** table empty (spot-check note) |
| **Morning report (stages 2–9)** | **Ready** — index + cross-stage Matthew table current |
| **Follow-ups** | Second **t212u** Decided quote dropped (duplicate `qn`); **Stage 5/6 Band Open** changelog `<section>` HTML **truncated** (cosmetic) |

---

## Part A — Decided card audit (`d5bd90b8` → `ac86534e`)

### A1 · Counts (independent)

| Metric | `d5bd90b8` | `ac86534e` |
|--------|------------|------------|
| Decided `(file, qid)` pairs | **116** | **97** |
| Removed from Decided | — | **20** |
| Added to Decided | — | **1** (`T6`) |

### A2 · Removed from Decided (20) — all match Prima allow-list

Every removal is **`S*-Q*`**, **`S*-A*`**, **`S3-D3` / `S3-D4` / `S3-D6`**, or **`T5`** — relocated to **Answered** (or **Answered**+`warn` for guardian draft cards) with **same card body and `pa`** on spot-checked migrations (**0** text drifts on allow-list moves).

| Stage | File | qids removed from Decided |
|-------|------|---------------------------|
| 2 | Sign-in and Writer | `S2-Q8 · YES` |
| 3 | Band Open | `S3-Q1` |
| 3 | First Proof | `S3-Q3 · YES` |
| 3 | Guardianship Rule List | `S3-D3`, `S3-D4`, `S3-Q2 · YES`, `S3-Q6 · YES`, `S3-Q7 · YES` |
| 3 | Review Tool | `T5` |
| 3 | Stage 3 Labs | `S3-D6` |
| 3 | Stage 3 Overview | `S3-Q1–Q5` |
| 4 | Band Open | `S4-A1` |
| 4 | Stage 4 Labs | `S4-A8` |
| 5 | Band Open | `S5-A1` |
| 5 | Stage 5 Labs | `S5-A5` |
| 6 | Band Open | `S6-A1` |
| 6 | Book Export | `S6-A11` |
| 6 | Stage 6 Labs | `S6-A9` |
| 9 | Band Open | `S9-A5` |
| 9 | Every Bot Gives Input | `S9-A4` |

**Matthew / roadmap cards** on **Decided** at `d5bd90b8` (e.g. **S2-D1**, **t212u** request line, **t226u:9**, **R35**, **t288u** on Overview) **remain on Decided** at `ac86534e` unless listed above.

### A3 · Added to Decided

| File | qid | Verdict |
|------|-----|---------|
| `stage3/Review Tool Core Design.html` | **T6** | **Belongs on Decided** — WORKFLOW-TOOLS.md **answered** Matthew ruling (checker ≠ observer); **pa** cites `DIRECTOR-WORDS-t263-T6` |

### A4 · Duplicate **t212u** (Workshop on Matthew's machine)

At `d5bd90b8`, **two** Decided cards used **`qn` t212u** (localized-space request + workflow-book quote). At `ac86534e`, **one** t212u Decided card remains (localized-space quote). The **workflow-book** Matthew sentence is **not** on any card; it **survives in body bullets** (“Workflow book (t212u)…”). **Not a quote rewrite** — **card dropped** because of shared `qn`. Optional: restore as second card with distinct id (e.g. `t212u-b`).

### A5 · **t226u:9** (Compute Runs the Work)

Still on **Decided**; Matthew quote body **unchanged**. **`pa`** tightened to `DIRECTOR-WORDS-t226u.md:9 (Matthew, item 2)` — **label fix only**, not prose rewrite.

### A6 · Section order

**No** **Decided** / **Answered** / **Open questions** sections appear **after** **Changes by version** on any core HTML (automated section scan).

### A7 · Intermediate commits (context only)

| Commit | Checker note |
|--------|----------------|
| `7040ad53` | Moved **~97** cards off Decided — too broad (Matthew cards + ordering issues) |
| `1a0598af` | Partial restore |
| `ac86534e` | Rebuild from `d5bd90b8` baseline per Prima allow-list — **end state matches intent** |

---

## Part B — Stage 5 / Stage 6 Band Open v4

| Check | `stage5/Band Open Core Design.html` | `stage6/Band Open Core Design.html` |
|-------|-------------------------------------|-------------------------------------|
| Version | **v4** | **v4** |
| Why | Band open when **seated** — design branch does not open bands | Same for **5000–5999** |
| Plain steps | N0→N4→N7 order; **S5-A1**; no live open | **5000/5400/5700**; **S6-A1** |
| On screen | `framing only · band not opened` · **90.50.10** | Same pattern |
| Decided | **C1** wf templates (Matthew/wf cite) | **C1** |
| Answered | **S5-A1/A2**, S2-Q7 | **S6-A1/A2**, S2-Q7 |
| Long diagram | `viewBox` **1180×780** | Same style |
| Polyline × role rect | **0** interior hits | **0** |

**Cosmetic defect:** **Changes by version** on both pages has **unclosed** `v4`/`v3` changelog rows (truncated HTML). Does not affect framing content or card order.

---

## Part C — Stage 8 NN01 **S8-A4**

| Check | Result |
|-------|--------|
| **Answered** card | **Present** — `S8-A4` “One desk per kind of work” · **pa** Prima assumption (proposal) |
| Version | **v5** changelog cites REVIEW-18 |
| Bands / desk | Screen still **bands not opened** · **90.50.10** |

---

## Part D — Night index (`NIGHT-INDEX-2026-12-09.md`)

| Check | Result |
|-------|--------|
| Footer | **REVIEW-18** @ `8619e9bb`; Decided = Matthew-only note |
| Stage **5 / 6 Band Open** | **Fits (v4 · REVIEW-18)** — no longer in **Still thin** |
| **NN00** stages 5–7 | Promoted to **Fits** (post–thin pass) |
| **Still thin** | “No standing Band Open gap” — **accurate** after v4 deepen |

---

## Part E — Hygiene (@ `ac86534e`)

| Check | Result |
|-------|--------|
| `<title>` vs stem | **81/81** — **0** mismatches |
| **Status: proposal, not seated** | **0** missing |
| `docs/design/cores/**/REVIEW-*.md` on design branch | **0** |
| Flow `aria-label` | **0** missing (spot automation) |
| Role-rect line hits (all flows) | **0** |
| Dark template | unchanged |
| SVG **11px** `.t-edge` / `.t-zone` | **Carryover** — left alone |

---

## Part F — Morning report

**Ready:** Stages **2–9** framing, Decided discipline, night index, and cross-stage “waits for Matthew” table support a morning report without implying seating.

### Remaining thin / spot-check (index + checker)

| Item | Note |
|------|------|
| Misc cores | Index: “spot-check misc cores on later passes” — no standing **Band Open** gap |
| Seat depth | Some NN/register pages are **Fits** for framing, not full seat depth |

### Open **Matthew** questions (from night index cross-stage summary)

| Topic | Stage |
|-------|-------|
| Unpark builder passes | 2+ |
| Guardianship Q1 relay confirm | 3 |
| **K5, K1, K2, C28** | 4 |
| Grant storage shape | 5 |
| **K10** case table | 6 |
| QD06 review order | 7 |
| **C10 / Q30** `0000-0009`; shelf guidance location | 8 |
| **Face 04** game concept; unpark celebration passes; t289u candidate | 9 |

---

## Questions for Prima

| # | Topic |
|---|--------|
| 1 | Restore second **t212u** Matthew quote as its own Decided/Answered card (distinct `qn`)? |
| 2 | Repair **Stage 5/6 Band Open** changelog HTML (`Changes by version`)? |

---

Model: Cursor (checker)
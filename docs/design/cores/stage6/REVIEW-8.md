# REVIEW-8 — Stage 6 batch 1 + Stage 5 fixes (`840cd59d`)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `840cd59db9482a36c5275bb4c24d9fe1b84b12ad`.  
Prior: `docs/design/cores/stage5/REVIEW-7.md` @ `12a60216`.  
Date: 2026-12-09.

---

## Summary

**Stage 6 batch 1** (seven cores) matches Stage 4/5 band pattern and **Stage 4 batch 2 depth** on the three tools: plain steps, connect sections, worked screens on **5108** pages. **T7/T6/K10** split is mostly **good** (copy-check partial → elevate; K10 **warn**). **Menus** labels **K3/K12** as proposals — **good** for “menu on every read via link”. **Gaps:** **no verbatim Matthew R35** (or R35 note) Decided cards on **Menus** or **Copy Check**; **R35** sits in a **warn** card on Copy Check though item 1 is seated law; **Elevation** worked example is **title_mismatch (B9)**, not copy-check overlap — easy to read as R35 stretching.

**Stage 5 fixes** in the same commit: **REVIEW-6** removed from design tree; **S5-D2/D4**, **Ax.1**, **S5-A8/A9** — **done**. **S5-A5** power-cut text on Labs — still **open**.

**Process:** `STAGE6-CORE-LIST.md` correctly says reviews live on the review branch only. **`REVIEW-6.md` is absent** from `stage5/` on design @ `840cd59d` (removed).

---

## 1 · Stage 5 fixes (REVIEW-7 carryover)

| Item | Status | Evidence |
|------|--------|----------|
| **REVIEW-6.md** off design branch | **done** | `docs/design/cores/stage5/` has no `REVIEW-6.md` at `840cd59d` (only list/assumptions/questions). |
| **S5-D2** full built text + *nothing can be edited or lost* | **done** | `Stage 5 Overview` S5-D2 quotes full roadmap built paragraph (lowercase *every* — plan text, not Matthew). |
| **S5-D4** full unlock paragraph | **done** | Overview + `NN01` S5-D4: both roadmap sentences verbatim. |
| **Ax.1** whole | **done** | `Who May Message Whom` Decided — full Axioms.md axiom 1. |
| **S5-A8** same face 09 log | **done** | Assumptions + Message §2 + Answered card; prose on Pass aligns via S5-A6 authority. |
| **S5-A9** GET /inbox only | **done** | Bots Read §1 + Answered; Message screen cites S5-A9. |
| **S5-A5** Labs Decided | **not done** | `Stage 5 Labs` S5-A5 still: *message chain check; grant refuse write; **power-cut trial plan***. |

---

## 2 · Stage 6 vs sources

| Source | Coverage | Notes |
|--------|----------|-------|
| `ROADMAP` §3 Stage 6 | Overview S6-D1/D2/D4; batch 1 tools | T9/T8/T12/T11/B12 named on Overview; batch 2 in list — **good**. |
| **t268u:5** | S6-D1 | *"Build it in rust because it's going to become part of the core."* — matches roadmap parenthetical and `DIRECTOR-WORDS-t268u.md` sentence — **verbatim for :5**. |
| `STAGE-PAGE-SPACES` 5000–5999 | Overview, NN00 S6-D3 | **good**. |
| **T7, T3, T6** | Dedicated cores + stack | Steps + screens — **fits** Matthew follow level for batch 1. |
| **K10, K6, K3, K12, K7** | Elevation / Menus | **warn** cards — **good**; not seated as Matthew law. |
| **R35** | Menus, Copy Check, Elevation | **See §3** — quotes and stretch. |
| Stage 2–5 pattern | NN00, NN01, Band Open | **fits**. |

**Unlock:** S6-D4 on Overview + NN01 — full roadmap Stage 6 unlock — **right stage**, **verbatim** (Overview + NN01). Menus Decided cites **first clause only** — OK as partial on that page.

---

## 3 · R35 / K10 / K3 (Prima checks)

| Check | Verdict | Evidence |
|-------|---------|----------|
| **R35 elevation order** applies to **copy check**, not all cases as Matthew law | **mostly good** | Copy Check §3: partial overlap → T7 when **K10** delegates; T6 screen is overlap_partial → model cite. **K10 warn** limits model settle types. |
| **R35 stretched** to non-copy cases | **partly** | Elevation **On screen** uses **title_mismatch** (B9) with K10-listed model — valid **T7** path but **not** the R35 item 1 copy-check quote; prose does not separate “R35 path” vs “other gate cases”. |
| **Menus:** Matthew — general query + long page | **gap** | No Decided card with R35 item 2 (*"instead of the model eating everything…"*) or R35 note (*"Jim"* keyword / menus not data). Lead paraphrases R35 only. |
| **Menus on every read (deep link)** = **K3** proposal | **good** | **K3 warn** on Menus; not in Decided as Matthew. |
| **Copy Check R35** labeling | **partly** | **warn** card “R35 Copy check ruling” — item 1 elevation text is **Decided** law, not proposal; only Q8/`7` facets are open. No verbatim Matthew quote on page. |

---

## 4 · Depth for Matthew (batch 1 cores)

| Page | Fit | Notes |
|------|-----|-------|
| **Stage 6 Overview** | **fits** | Thousand, tool stack, t268u, needs ids, batch 2 deferral + S5-A6 cite. |
| **Elevation Desk (T7)** | **fits** | 4-step diagram, rulegrid, K10/K6/K7 warns, face 09 link, worked screen. |
| **Menus (T3)** | **thin → fits** | Menu → sections → coverage + screen; **missing Matthew R35 quote cards** (§3). |
| **Copy Check (T6)** | **fits** | Compare branches, refuse rules, elevate path, worked partial-overlap screen. |
| **NN00 / NN01 / Band Open** | **fits** | 5000 first; masters; S6-D3/D4. |

Prima’s “Stage 4 batch 2 depth” bar: **met** on T7/T6; **Menus** meets mechanics but not **quote** parity with other stages.

---

## 5 · Compliance

| Check | Result |
|-------|--------|
| Matthew quotes verbatim | **S6-D1 t268u:5 yes**. **R35** not quoted on Menus/Copy Check/T6 child pages. **S2-D7** NN01 verbatim. |
| No overrides | **pass** — K3/K10/K12/K6/K7/R35-warn appropriately tentative where used. |
| Proposals / assumptions | **pass** — S6-A1–A5; S5 carry-forward on Elevation. |
| Unlock right stage | **pass** |
| Dark / 12.5px / aria-label | **pass** (7 pages; Playwright). |
| Lines crossing boxes | **pass** on spot checks (tool chain y=80 connectors). |
| Markup | **pass** |

**Render:** `/opt/cursor/artifacts/stage6-b1-screens/`.

---

## 6 · Recommended next pass (design)

1. **Menus:** Decided cards — R35 item 2 + R35 note (verbatim); keep **K3** warn for link/size threshold.  
2. **Copy Check:** Move R35 item 1 Matthew quote to **Decided**; keep Q8/`7` as Open/warn.  
3. **Elevation:** Optional second worked example **copy-check partial** beside title_mismatch, or label screen “B9 example (K10-listed)”.  
4. **Stage 5 Labs:** Align S5-A5 Decided text with message/grant labs (drop power-cut).  
5. **Pass Messages:** Optional **Answered** S5-A8 card (assumptions index names Pass).

---

## 7 · Questions for Prima

| # | Topic |
|---|--------|
| 1 | Add **verbatim R35** blocks to Menus + Copy Check in batch 2, or centralize on Overview only? |
| 2 | Confirm **title_mismatch** elevation screen is the right single example for T7 core, vs dual R35/B9 screens. |

*(See `QUESTIONS-FOR-PRIMA.md` — K10 case table, Stage 6 batch 2 T9.)*

---

Model: Cursor (checker)
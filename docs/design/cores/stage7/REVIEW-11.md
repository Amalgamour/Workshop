# REVIEW-11 — Stage 7 batch 1 + Stage 6 follow-ups (`08b9e733`)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `08b9e73364d163772d7395310e50239ba804fe84`.  
Prior: `REVIEW-10.md` @ `65db3423`.  
Date: 2026-12-09.

---

## Summary

**Stage 7 batch 1** (seven pages) matches **ROADMAP Stage 7** framing, **STAGE-PAGE-SPACES** `6000–6999`, and the Stage 2–6 register/overview pattern. **Overview** carries **U7** body-shop portal as **proposal** (assign/move on log, no fake drag). **S7-A4/A5** correctly **pointer** day view and message log; **R2** / **WF-T3** stay on Overview prose.

**Depth:** **Overview**, **NN00**, **NN01**, **Band Open** ≈ prior-stage batch-1 scaffold (**fits**). **Status Strip**, **Question Inbox**, **Work Board** ≈ **thin** (Stage 5 batch 1 bar): one diagram, short steps, one screen — OK for first framing, light for Matthew screen review.

**Quotes:** **t259u 2.5** — HTML source **byte-matches** `DIRECTOR-WORDS-t259u.md` including **double spaces**; browser render may **collapse** spaces (Prima’s render) — still **verbatim** on words/punctuation. **t212u** — **partial** localize sentence only; **`request, not ruling`** on attribution line — **good**.

**Same-commit Stage 6:** **C19** open on Retire/Promote; **S6-A14** journal line shape **proposal**; **S6-A15** passes parked — **done**.

---

## 1 · Stage 7 vs ROADMAP / spaces / pattern

| Source | Check | Verdict |
|--------|-------|---------|
| **ROADMAP §3 Stage 7 built** | Status strip, question inbox, day view, bots' log, work board, R2, t212u, WF-T3 | **Overview S7-D2** lists full built line; batch 1 HTML for strip/inbox/board; **S7-A4** pointers for day view + message log |
| **ROADMAP U7 / body-shop portal** (later note) | Log in, both boards, assign/move = compute command; no screen-only drag | **Overview** **U7 warn** + **Work Board** **U7 warn** + steps |
| **STAGE-PAGE-SPACES §4 row 7** | `6000–6999`, N0/N4/N7 `6000/6400/6700` | **NN00 S7-D3**, **Overview** figcaption, **Band Open S7-A1** |
| **DIRECTOR-WORDS-t259u 2.5** | Status strip required for lead + person | **Status Strip** **Decided** card |
| **DIRECTOR-WORDS-t212u** | Localized Workshop request | **Work Board** excerpt + request label |
| **Stage 2–6 pattern** | Overview → NN00 → NN01 → Band Open → substance cores | **yes** — seven-page read order in `STAGE7-CORE-LIST.md` |

---

## 2 · Per-page depth (Matthew)

Scale: **fits** = overview-grade + connect + roadmap tie; **thin** = one figure + one screen + brief steps.

| Page | Verdict | Notes |
|------|---------|-------|
| **Stage 7 Overview** | **fits** | Thousand diagram, built vs batch 1 split, U7 portal, S7-D2/D4, pointers to T9 / Stage 5 |
| **NN00 Register** | **fits** | Three-band diagram, steps, S7-D3, S7-A1 |
| **NN01 Master** | **thin → fits** | Shorter than Stage 6 NN01 but unlock **S7-D4** on-page |
| **Band Open** | **fits** | N0-first flow, S7-A1/A2, screen |
| **Status Strip** | **thin** | t259u seated; missing second screen (per-page drill-down, strip field list), trial-board tie optional |
| **Question Inbox** | **thin** | No Matthew quote (none required); missing line-type table (observer vs K4 vs T7), answer booking screen |
| **Work Board** | **thin** | U7 + assign/move screen **good**; missing book vs pass card mock (U4), portal login framing from body-shop note |

Prima’s thin read on strip/inbox/board **confirmed**.

---

## 3 · Quotes and verbatim policy

### t259u · 2.5 (Status Strip)

- **Decided** inner quote matches `DIRECTOR-WORDS-t259u.md` item **2.5** text (from “Yes we need…” through “…what we are doing.”) including **two spaces** after `it.` and after `part.` in **HTML source**.
- **Rendered HTML** often shows **single** spaces between sentences — CSS/HTML whitespace collapse, **not** a wording edit.
- **Checker ruling:** **Counts as verbatim** for Matthew quotes (same words and punctuation; spacing normalization in render only). If Matthew wants **visible** double spaces in the UI, use `<pre>` or `white-space: pre-wrap` — optional polish, not a substance error.

### t212u (Work Board)

- Card quotes: `"I want cursor to build a localized version of this in my local  space."` — **excerpt** of t212u (omits opening “So here is what I am thinking.”) — **OK** for a single built bullet cite.
- **`pa` line:** `(Matthew, t212u — request, not ruling)` — **correct**; matches `DIRECTOR-WORDS-t212u.md` header.
- **Not** seated as **Decided** law — card is under **Decided** for **indexing** the roadmap built line only; prose elsewhere stays proposal — **acceptable** given explicit request label.

---

## 4 · Prima assumptions (Stage 7 batch 1)

| Id | Status | Evidence |
|----|--------|----------|
| **S7-A1** N0 @ 6000 first | **done** | Band Open, NN00, assumptions |
| **S7-A2** passes parked | **done** | Band Open, Overview open note |
| **S7-A3** desk `90.50.10` | **done** | Screens across app cores |
| **S7-A4** day view / message log pointers | **done** | Overview, STAGE7-CORE-LIST |
| **S7-A5** WF-T3 / R2 not separate batch 1 cores | **done** | Overview §2, assumptions |

**Open needs (expected):** **QD56**, **QD06** warn on inbox/board; **U7** warn — **good**.

---

## 5 · Stage 6 follow-ups (same commit)

| Item | Status | Evidence |
|------|--------|----------|
| **C19** developer role **open** | **done** | Retire/Promote **v3** — **Open (spec)** **C19 warn**; prose “C19, open for Matthew”; **S6-A13** |
| **Journal line shape = proposal** | **done** | Journal **v3** — §2 heading proposal; **S6-A14**; K7/B14 warn strengthened |
| **S6-A15** passes parked, no unpark order | **done** | `STAGE6-ASSUMPTIONS.md`; Journal + Stage 6 Overview open notes |

---

## 6 · Compliance (7 Stage 7 HTML cores)

| Check | Result |
|-------|--------|
| Matthew / plan quotes labeled | **pass** |
| No overrides | **pass** |
| Proposals / assumptions | **pass** — S7-A*, U7/QD* warn, parked passes |
| Unlock right stage | **pass** — **S7-D4** Stage 7 only |
| Dark / 12.5px / aria-label | **pass** |
| Lines crossing boxes | **pass** |

**Render:** `/opt/cursor/artifacts/stage7-b1-screens/`.

**Process:** No `REVIEW-*.md` under design `stage7/` — **good**.

---

## 7 · Recommended next (design)

1. **Depth batch 2** for Status Strip, Question Inbox, Work Board (second screen + connect tables) before **QD06** screen review.  
2. Decide **day view / bots' log** — full Stage 7 pages vs keep **S7-A4** pointers (`QUESTIONS-FOR-PRIMA.md`).  
3. Optional: t259u quote in `<pre>` if Matthew wants visible double spaces in rendered view.

---

## 8 · Questions for Prima

| # | Topic |
|---|--------|
| 1 | Prioritize **app core depth** vs **R2/WF-T3** pass pages for batch 2? |
| 2 | For **t212u**, keep excerpt only or add second card with full request block? |

---

Model: Cursor (checker)
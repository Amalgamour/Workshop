# REVIEW-4 — Stage 4 “Safe storage” cores v1 (+ Lock v3.1 polish)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `6bf26f38533838a15c696bf60f7e2dc66e62fd0f`.  
Prior: `docs/design/cores/stage2/REVIEW-3.md` @ `40d232ff`.  
Date: 2026-12-09.

---

## Summary

**Stage 4 batch 1** adds eleven framing cores plus `STAGE4-CORE-LIST.md`, `STAGE4-ASSUMPTIONS.md`, and `QUESTIONS-FOR-PRIMA.md`. Roadmap **built** items (R26/R27, B5, B6, R36, K5, recovery + power-cut) are named on the right pages; roadmap **needs** (K1, K2, C28) are honestly **left out** in the list file.

**Verdict:** Band scaffolding (Overview, NN00, NN01, Band Open, Labs) is **close to Stage 2/3 parity** and readable for Matthew. The **storage substance** pages (Five-Step Write, Recovery, Start-up Check, and to a lesser degree B5 / Small Files / Locked Face 00) are **thin**: diagrams are shorthand labels without the plain-word teaching text Stage 3 used on First Proof / Guardianship. **Not yet enough** for Matthew to follow B6 commit/recovery or K5 boot behavior from the cores alone without opening `CORE-AND-TOOLS-SPEC.md`.

**Same-commit polish (REVIEW-3 carryover):** Lock the Door **v3.1** refuse callout placement — **done**. `STAGE2-ASSUMPTIONS.md` rewind-index header — **done** (no longer blocks on REVIEW-2).

**Questions for Prima:** None in this review (gaps are depth/content for a later design pass, not unanswered rulings).

---

## 1 · Same commit — Lock v3.1 and STAGE2-ASSUMPTIONS

| Item | Status | Evidence |
|------|--------|----------|
| Lock refuse callout above AFTER zone (REVIEW-3 cosmetic) | **done** | `Lock the Door Core Design.html`: dashed `host` at y=52 (“direct write” / “refused”) sits **above** “AFTER STAGE 2 LOCK” (y=148); vertical refused path unchanged; **Changes v3.1** card documents REVIEW-3 polish. Render: `/opt/cursor/artifacts/stage4-v1-screens/Lock the Door Core Design-diagram.png`. |
| `STAGE2-ASSUMPTIONS.md` wording | **done** | Header is “rewind index”; body says HTML follows batches/review, not file alone — matches review-branch expectation. |

---

## 2 · Stage 4 vs sources

| Source | Coverage | Notes |
|--------|----------|-------|
| `ROADMAP-2026-11-18.md` §3 Stage 4 | Built strip on Overview; per-topic pages | Needs K1/K2/C28 not drawn — OK per `STAGE4-CORE-LIST.md` “Left out”. |
| `STAGE-PAGE-SPACES.md` §4 (table: 3000–3999, N0/N4/N7) | Overview map; NN00/NN01; Band Open | Overview N7 chip shows “labs” only (no `reg 3700 · master 3701`) — minor vs N0/N4 and vs Labs page. |
| R26, R27 | Small Files Decided | Verbatim Matthew quotes (t171u). |
| R36 | Locked Face 00 Decided | Verbatim t200u (typo “nevere” preserved). **No** C28 “compute writes open fields” on page — roadmap need, omitted. |
| R32 item 3 | Page Index S4-D4 | “I agree” + read text on face 00 vs index — **good**. |
| R37 item 2 | Five-Step S4-D5 | “a delivery id can't change its content” — **good** (not paraphrased). |
| B5 | Page Index diagram | Three-box flow + “planned, not seated” line — acceptable framing; little plain-word “derived signposts / boot catch damage”. |
| B6 | Five-Step + Recovery (+ Labs cards) | **Under-drawn**: no step plain words, no crash table, no commit/fsync/re-read, no damage vs unfinished split. |
| K5 | Start-up Check | **Proposed answer** in warn card + figcaption — **good** labeling; diagram is three chips only. |
| K1, K2, C28 | — | Not in batch — **good** (not smuggled in as decided). |

**Overrides:** None found. Seated law not claimed; `proposal, not seated` and parked passes (S4-A2 / S4-Q3 on Band Open) throughout.

**Proposal / assumption labeling**

| Page | OK? | Detail |
|------|-----|--------|
| Start-up Check | **yes** | K5 in **warn** “Proposed (spec)”; S4-A4 cited; no Matthew quote faked. |
| Page Index B5 | **yes** | On-diagram “planned, not seated”. |
| Recovery footnote | **yes** | Power-cut `9` until VM loop — matches spec tone. |
| Band Open / NN00 | **yes** | S4-Q1 / S4-Q3 cards marked Prima assumption. |
| Labs §2 | **yes** | Lab titles “framing only” + S4-A8 assumption card. |

**Id consistency (design hygiene, not blocker):** `STAGE4-ASSUMPTIONS.md` uses **S4-A1** for N0-first; Band Open titleblock and diagrams say **S4-Q1**. Labs cites **S4-Q4** for example desk; index has **S4-A3** for `90.50.10`. Pages and rewind index should align in a later pass.

---

## 3 · Per-page: fit for Matthew + what is missing

Scale: **fits** = Matthew can follow the built item from this page; **thin** = needs spec or sibling pages; **gap** = roadmap item barely represented.

| # | Page | Fit | What is missing (for Matthew) |
|---|------|-----|--------------------------------|
| 1 | **Stage 4 Overview** | **thin → fits** for map only | Thousand map and built strip **good**. Missing: one sentence each on *why* Stage 4 unlocks Part F on storage; no pointer diagram to child cores (Stage 2 Overview does more). **On screen** shows draft `wf build` — better than generic parked line on siblings. |
| 2 | **Small Files** | **thin** | R26/R27 quotes **good**; diagram shows stored copy vs export vs face 04. Missing: folder/page/face file layout (even one example path); seq export “not live store” could use one plain sentence in §2 (not only figcaption). |
| 3 | **Page Index and Chain Hash** | **thin** | B5 three-box chain **OK** for framing. Missing: plain words from spec (derived signposts, running hash, boot halts on damage); link from face 00 type/face list to index (R32); no chain direction example. |
| 4 | **Five-Step Write** | **gap** | **Prima’s concern confirmed.** Five numbered chips (`0 lock` … `4 book`) + “commit” — **no** plain-word step text from §B6 (“hold OS lock and check memory”, “face piece fsynced”, “09 line books it”, “04 after 09”, “signpost + band + book line”; book line = commit). Missing: fsync/re-read before “booked”; tie to R37 **K4** retry row (only R37 item 2 on card). Missing **§2** prose section (Stage 3 Guardianship pattern). Generic parked screen. |
| 5 | **Recovery and Power-Cut Test** | **gap** | Three boxes (last book line / after = unfinished / move aside·journal·raise once) — **no** step-by-step boot story. Missing: spec **crash table** (after step 0–4b × on disk / boot / caller told); damage vs unfinished (chain head); power-cut **test method** (VM hard-reset loop) beyond one `9` footnote; duplicate **S4-D1** id with Overview (Recovery should use its own id or subsume roadmap sub-quote only). |
| 6 | **Locked Face 00** | **thin** | R36 split diagram **good**; verbatim quote **good**. Missing: examples of open fields (`state`, `faces`, … per spec C28 proposal); who may write open fields (**C28** proposal — at least a dashed “proposal” callout, not silent). |
| 7 | **Start-up Check** | **thin** | K5 proposal labeling **excellent**. Missing: what the check *does* (B11 rebuild, index, chain — even one line); duration example (1.3 s / 183 MB from spec); reads vs writes behavior in plain words beside chips. |
| 8 | **NN00 Register** | **fits** | Three-band map, NN99 continuation text, S4-Q1 card — **Stage 2/3 parity**. |
| 9 | **NN01 Master** | **fits** | Masters link to registers + B5/B6 goals strip; S4-Q3 parked — **OK**. |
| 10 | **Band Open** | **fits** | Full vertical wf session (N0→N4→N7), SEQ-FILE-PLAN copy on 3000, templates, Prime fields — **readable**. |
| 11 | **Stage 4 Labs** | **fits** | N7 band + lab cards tie to B5/B6 smoke — **good** framing; §2 cards are thin detail but acceptable for labs. |

**Cross-cutting (all substance pages):** **On screen** is almost always `Stage 4 framing only — passes parked.` Stage 2/3 cores often show example `wf:` lines. **Decided** sections are strong where Matthew ruled (R26–27, R36, R32, R37, roadmap built on Overview); B6 recovery rule has only a **partial** roadmap quote on Recovery page, not Matthew’s words for the roll-back proposal (spec marks proposal `9` — should stay in Open/Assumption, not Decided, unless Matthew adopts).

---

## 4 · Render check (12 pages)

- **Engine:** Playwright Chromium on HTML extracted from `6bf26f38`; light `color-scheme` (pages use always-dark CSS).
- **Always dark:** `body` bg `rgb(18, 22, 20)` on all **12** (11 Stage 4 + Lock).
- **Flow text:** min **12.5px** inside `figure.flow` on all **12**.
- **aria-label:** **Missing** on flow SVG for: Five-Step Write, Locked Face 00, Page Index, Recovery, Small Files, Stage 4 Overview, Start-up Check. **Present** on Band Open, NN00, NN01, Stage 4 Labs, Lock (unchanged from Stage 2).
- **Markup:** one `<main>` per page; no duplicate `</main>`.
- **Line through box:** spot-check — Five-Step horizontal edges between boxes; Recovery/Start-up edges box-to-box; Lock vertical at x=110 between Person boxes — **no** edge through box interiors; Lock callout at x=8 does not intersect AFTER-zone boxes.
- **Artifacts:** `/opt/cursor/artifacts/stage4-v1-screens/` (`*-diagram.png`, `*-full.png`).

*`google-chrome --headless` still fails on this VM (profile lock); Playwright Chromium used.*

---

## 5 · Assumption indexes

| File | Complete? | Notes |
|------|-----------|-------|
| `STAGE4-ASSUMPTIONS.md` | **partial** | S4-A1–A8 cover band order, parked passes, K5 draw, B6 `9`, labs themes. **Missing rows** for ids used on HTML as **S4-Q1**, **S4-Q3**, **S4-Q4** (or rename pages to S4-A*). |
| `QUESTIONS-FOR-PRIMA.md` | **yes** | Batch 1 empty; REVIEW-3 cross-stage relay rule noted — **good**. |

---

## 6 · Recommended next design pass (for Prima, not checker)

1. **Five-Step Write:** Add §2 plain words per B6 step 0–4; optional second figure for commit (fsync → re-read → “booked”); K4 retry arrow or card (proposal).  
2. **Recovery:** Add simplified crash table or stepped boot flow; separate **proposal** block for roll-back rule vs **S4-D1** roadmap built line; power-cut test sketch.  
3. **Start-up Check:** One paragraph + optional B11 “rebuild” chip; keep K5 warn card.  
4. **Locked Face 00:** Dashed C28 proposal (compute-only open writes).  
5. **aria-label** on seven thin-page SVGs; align S4-A vs S4-Q ids; Overview N7 chips like Labs.  
6. Replace generic parked **On screen** on substance pages with one realistic `wf:` or read `9` example each.

---

## 7 · Questions for Prima

*None.* Assumption id alignment and page depth are normal design-batch follow-up; K1/K2/C28 stay out until Matthew rules or Prima assigns pages.

---

Model: Cursor (checker)
# REVIEW-22 — Narrow Matthew quote corrections (`89b02952`)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `89b0295258aca67c8bf2b0ecebbec6d3b09202a6`.  
Prior design: `8b008ef02243dfc5bda8f481000b8d365cdb0737` (REVIEW-21).  
Commit message: `fix: REVIEW-21 narrow Matthew quote corrections`.  
Date: 2026-12-10.

---

## Summary

| # | Check | Verdict |
|---|--------|---------|
| 1 | Overview **S2-D10** · t813u verbatim + new `DIRECTOR-WORDS-t813u.md` | **pass** |
| 2 | **C1** Band Open stages **2–6** · `"Yes that is correct."` · Decided | **pass** |
| 3 | **S2-D8** Decided → Answered only move; Follow-up A, unquoted | **pass** |
| 4 | **D156** t798u verbatim; **D141** unchanged | **pass** |
| 5 | **S3-Q6** t310u double space restored | **pass** |
| 6 | New `DIRECTOR-WORDS-t828u.md` ↔ Sign-in **t828u** card | **pass** |
| 7 | No other card moves; **wf** / **Pack** unchanged; structure / no `REVIEW-*` on design | **pass** |
| 8 | Residual Decided quotes (not Matthew chat, not seated ruling) | **listed** — no rebuild proposed |

**Morning report (stages 2–9):** **Ready** at `89b02952` — quote hygiene from REVIEW-21 feedback applied without Decided churn beyond **S2-D8**.

---

## Design diff vs `8b008ef0`

| Path | Change |
|------|--------|
| `stage2/Stage 2 Overview Core Design.html` | **S2-D10** full t813u quote |
| `stage2/Band Open Core Design.html` | **C1**; **S2-D8** → Answered |
| `stage2/Sign-in and Writer Core Design.html` | **D156** verbatim |
| `stage3–6/Band Open Core Design.html` | **C1** |
| `stage3/Guardianship Rule List Core Design.html` | **S3-Q6** spacing |
| `docs/review/DIRECTOR-WORDS-t813u.md` | **new** |
| `docs/review/DIRECTOR-WORDS-t828u.md` | **new** |
| `docs/design/cores/QUOTE-AUDIT-2026-12-09.md` | REVIEW-21 correction rows |

**11** files, **0** diff on `wf Core Design.html` or `Pack Design.html`.

---

## Item 1 — `stage2/Stage 2 Overview Core Design.html` · **S2-D10**

| Check | Result |
|-------|--------|
| Section | **Decided** (`q done`) |
| Card quote | Includes double spaces after *over working.* and *done.* and *later.* |
| `docs/review/DIRECTOR-WORDS-t813u.md` blockquote body | **Byte-identical** to card string (without `>` prefix) |
| **pa** | `DIRECTOR-WORDS-t813u.md (Matthew, t813u)` |

---

## Item 2 — Band Open **C1** (stages 2–6)

Each page: Decided **C1** body `"Yes that is correct."` — matches Matthew answer cited on wf / Pack **C1** and `INSTRUCTION-GUARD-t309u.md` / `DIRECTOR-WORDS-t312u.md` lead phrase.

| Stage | File | Verdict |
|-------|------|---------|
| 2 | `stage2/Band Open Core Design.html` | **pass** |
| 3 | `stage3/Band Open Core Design.html` | **pass** |
| 4 | `stage4/Band Open Core Design.html` | **pass** |
| 5 | `stage5/Band Open Core Design.html` | **pass** |
| 6 | `stage6/Band Open Core Design.html` | **pass** |

---

## Item 3 — `stage2/Band Open Core Design.html` · **S2-D8**

| | `8b008ef0` | `89b02952` |
|---|------------|------------|
| Section | **Decided** | **Answered** |
| Quotes around sentence | **yes** | **no** |
| **pa** | Follow-up A (lines 139–141) | Follow-up A — **notes, not Matthew's words** |

**Card section moves (Decided/Answered qids only):** **1** — **S2-D8** only. Changelog rows (`v4`, `v5`, …) are not cards; version notes were added under **Changes by version** without moving Q/A cards.

---

## Item 4 — `stage2/Sign-in and Writer Core Design.html` · **D156** / **D141**

| Card | Verdict |
|------|---------|
| **D156** | Quote **byte-identical** to `docs/design/DECISIONS-INDEX.md` D156 verbatim (t798u): *it's*, *MPV*, *yoyu*, *grok bots* preserved. Still **Decided**. |
| **D141** | **Unchanged** vs `8b008ef0` (prose summary, no new quote). Still **Decided**. |

---

## Item 5 — `stage3/Guardianship Rule List Core Design.html` · **S3-Q6**

| Check | Result |
|-------|--------|
| Substring | `"What is the why?  If the why is bad"` (double space after `?`) |
| `docs/design/INSTRUCTION-GUARD-t309u.md` | **Same** spacing |
| Section | **Answered** (`warn`) — not a Decided move |

---

## Item 6 — `docs/review/DIRECTOR-WORDS-t828u.md`

| | Text |
|---|------|
| File | `Ready should be the state where it's ready for building. The return is after it's been completed.` |
| Sign-in **t828u** Decided card | **Byte-identical** |

---

## Item 7 — Placement, parents, structure

| Check | Result |
|-------|--------|
| Decided/Answered card moves | **S2-D8** only (see Item 3) |
| `wf Core Design.html` / `Pack Design.html` | **0**-byte diff vs `8b008ef0` |
| `docs/design/cores/**/REVIEW-*.md` on design @ `89b02952` | **none** |
| Empty changelog `<p>` rows | **0** |
| `<main>` div/section balance (all stage `*Core Design.html`) | **0** issues |

---

## Item 8 — Decided quotes: not Matthew chat and not a seated ruling

**Method:** Parser scan of **Decided** blocks on stages **2–9** `*Core Design.html`; keep rows where the first `<p>` contains a quoted sentence **20+** chars and **pa** does **not** point to Matthew message ids, `DIRECTOR-WORDS*`, `DIRECTOR-RULINGS`, or `DECISIONS-INDEX` (D### seated). Compared cited **pa** file on branch @ `89b02952`.

These are **expected framing** from prior reviews (roadmap plan lines, seated spec notes, axioms, proposals). Listed for Prima; **no rebuild proposed**.

### A · `ROADMAP-2026-11-18.md` §3 plan text (not Matthew chat)

| Stage | Page | Card | Compared source |
|-------|------|------|-----------------|
| 2 | Lock the Door | **S2-D4** | Stage 2 **Built:** bullet (verbatim substring) |
| 3 | First Proof | **S3-D5** | Stage 3 built / unlock wording |
| 4 | Recovery and Power-Cut Test | **S4-D8** | Stage 4 built line |
| 4 | Stage 4 Overview | **S4-D1**, **S4-D10** | §3 Stage 4 bullets |
| 4 | NN01 Master | **S4-D10** | §3 unlock line |
| 5 | Bots Read from Compute | **S5-D2** | Stage 5 built |
| 5 | Stage 5 Overview | **S5-D2**, **S5-D4** | §3 built / unlock |
| 5 | NN01 Master | **S5-D4** | §3 unlock |
| 6 | Menus | **S6-D4** | §3 unlock (partial) |
| 6 | Stage 6 Overview | **S6-D2**, **S6-D4** | §3 built / unlock |
| 6 | NN01 Master | **S6-D4** | §3 unlock |

### B · Seated spec / notes (Matthew or design text in docs, not `DIRECTOR-WORDS`)

| Stage | Page | Card | Compared source |
|-------|------|------|-----------------|
| 2 | NN00 Register | **S2-D5** | `docs/spec/STAGE-PAGE-SPACES-NOTES.md` Note 1 |
| 2 | NN00 Register | **S2-D6** | Same Note 2 (ellipsis excerpt) |
| 2–6 | NN01 Master | **S2-D7** | `docs/spec/STAGE-PAGE-SPACES.md` §1.2 blockquote (NN01 phrase) |

### C · Non-ruling design doc / axiom (proposal or normative doc)

| Stage | Page | Card | Compared source |
|-------|------|------|-----------------|
| 3 | Stage 3 Overview | **S3-D2** | `GUARDIAN-LAYER.md` §2 — **pa** says *proposal until Q1* |
| 4 | Journal | **K1** | `CORE-AND-TOOLS-SPEC.md` §K1 — **proposed answer** |
| 5 | Who May Message Whom | **Ax.1** | `docs/spec/Axioms.md` axiom 1 |

### D · Matthew via wf/Pack (ellipsis)

| Stage | Page | Card | Compared source |
|-------|------|------|-----------------|
| 2 | Sign-in and Writer | **t823u** | wf / Pack v5 pass-cycle card (quoted segments with `…`; not a single contiguous Matthew line) |

**Not listed:** Decided cards whose quotes are tied to `DIRECTOR-WORDS-*.md`, `DIRECTOR-RULINGS` (R###), `DECISIONS-INDEX` (D141/D156), **C1** `"Yes that is correct."`, **t432**, **t828u**, **t212u**, **R35·2**, **S4-D9**, **S4-D2**, **S2-D2** / **S2-D10**, etc.

---

## Questions for Prima

| # | Question |
|---|----------|
| 1 | Should **ROADMAP §3** plan lines stay in **Decided** with quotes, or move to Answered / unquoted summary (like **S2-D8**)? |
| 2 | **S3-D2** and **K1** remain **Decided** with proposal sources — confirm still OK until Q1 / K1 seating. |
| 3 | **t823u** ellipsis card — file `DIRECTOR-WORDS-t823u.md` or leave composite from wf? |

---

## Checker cross-links

| Artifact | Location |
|----------|----------|
| Quote audit (updated) | `docs/design/cores/QUOTE-AUDIT-2026-12-09.md` @ `89b02952` |
| Prior checker | `REVIEW-21.md` @ `127976f7` (design `8b008ef0`) |
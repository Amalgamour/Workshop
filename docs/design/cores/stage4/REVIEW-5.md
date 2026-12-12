# REVIEW-5 — Stage 4 batch 2 (12 cores @ v2 depth)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `11a4654ccec6957a78e93ca2d30c4f6828a1664a`.  
Prior: `REVIEW-4.md` @ `8acf54c6`.  
Date: 2026-12-09.

---

## Summary

**Batch 2** deepens storage cores (Five-Step, Recovery, Start-up, Small Files, Page Index, Overview stack), adds **Journal** (K1/K2 proposals), and draws **C28** on Locked Face 00. **REVIEW-4 recommended pass items are largely done.** Band pages unchanged in spirit; assumption ids **S4-A1–A10** align across HTML and `STAGE4-ASSUMPTIONS.md`.

**Blocker:** **NN01 Master** card **S4-D10** still quotes the **Stage 3** roadmap unlock line while citing **Stage 4** — Prima’s find **confirmed**. No other Stage 4 file repeats that sentence; **Overview** still has no correct Stage 4 unlock quote (REVIEW-4 gap **partly** open).

**Minor:** **S4-D9** (Journal) paraphrases Matthew’s R37 item 9 (not verbatim). Overview §2 stack diagram arrows run on the **horizontal midline through chip rectangles** (strict “no line through box” may flag — cosmetic).

---

## 1 · REVIEW-4 recommended pass — item tracker

| # | REVIEW-4 item | Status | Evidence |
|---|----------------|--------|----------|
| 1 | **Five-Step:** §2 plain words 0–4; fsync/re-read; K4 proposal; aria-label; realistic screen | **done** | `Five-Step Write Core Design.html` v2: §1 prose, §2 diagram + numbered lines 250–257, `rulegrid`, host “re-read → booked”, §3 K4 **warn** card, `aria-label` on svg, POST trace screen. |
| 2 | **Recovery:** crash table; damage vs unfinished; S4-D8 vs roll-back proposal; power-cut VM; aria-label | **done** | `Recovery…` v2: §3–5 prose, simplified table §4, B6 **warn** proposal + S4-A5, S4-D8 roadmap excerpt (not full S4-D1 dup), VM §5, boot screen, `aria-label`. |
| 3 | **Start-up:** B11/rebuild paragraph; 1.3 s; K5 reads `9` / writes refused; keep proposal labeling | **done** | `Start-up Check` v2: §1 rebuild/B11/recovery/journal, §2 diagram + plain sentences matching §K5 proposed answer, K5 only under **Proposal** (S4-A4), screen with `marked 9` + 403, `aria-label`. |
| 4 | **Locked Face 00:** C28 dashed proposal (compute-only open writes) | **done** | v2 §2 C28 prose + `host` “C28 PROPOSAL · NOT SEATED” figure; **warn** C28 card; R36 verbatim S4-D6; screen locked vs open. |
| 5 | **aria-label** on seven thin-page SVGs; S4-A vs S4-Q alignment; Overview N7 chips | **done** | Playwright: **0** flow SVGs missing `aria-label` on all **12** pages. **S4-A1** (not S4-Q1) on Band Open / NN00; **S4-A3** on Labs (was S4-Q4). Overview N7: `reg 3700 · master 3701 · labs`. |
| 6 | Replace generic parked **On screen** on substance pages | **done** | Small Files, Five-Step, Recovery, Start-up, Page Index, Locked Face, Journal have example boot/`wf:`/API lines; Overview keeps `wf build`. |

**REVIEW-4 per-page “missing” (batch 1) — residual**

| Page | Status | Notes |
|------|--------|-------|
| Overview unlock sentence | **partly** | §2 stack + built strip **good**; still no Decided/Related card with Stage 4 unlock: *“the storage Matthew ruled for, on a proven base; Part F re-run on it.”* (ROADMAP line 91). |
| NN01 unlock | **not done** | S4-D10 uses Stage 3 line — see §3. |
| Journal in roadmap built list | **partly** | Overview built strip adds “journal”; roadmap §3 built list does not name journal/K1/K2 — OK as framing if journal = needs K1/K2 coverage via new core. |

---

## 2 · Batch 2 answers (Prima)

| Topic | Expected | Status | Evidence |
|-------|----------|--------|----------|
| **K5** drawn as spec proposal | Reads answered, marked `9`; writes refused until check ends | **done** | Start-up §2 diagram + warn K5 card text matches `CORE-AND-TOOLS-SPEC.md` §K5 proposed answer; figcaption “proposal, not seated”. |
| **Journal** core K1/K2 as proposals | New page; not seated as law | **done** | `Journal Core Design.html` v2; K1/K2 **warn** cards; S4-A9 in assumptions; diagram labels “K1 PROPOSAL”; S4-D9 separates Matthew min/max *shape* (R37.9) from K2 floor content. |
| **C28** on Locked Face 00 | Proposal callout | **done** | §2 + warn C28 card; S4-A10. |

---

## 3 · Roadmap unlock line error (Prima)

**Confirmed on NN01 only.**

`NN01 Master Core Design.html` Decided card **S4-D10** (design branch): quote *“Proof one model acts on another's review, nothing typed by hand.”* with pa *“ROADMAP … §3 Stage 4 unlock line”*.

| Roadmap | Correct unlock text |
|---------|---------------------|
| Stage 3 (line 86) | “Proof one model acts on another's review, nothing typed by hand.” ← **what S4-D10 says** |
| Stage 4 (line 91) | **“the storage Matthew ruled for, on a proven base; Part F re-run on it.”** ← **should be on Stage 4** |

**Repo grep** (`/tmp/s4-b2`): that Stage 3 sentence appears **only** on NN01 S4-D10 (+ assumptions footer saying “S4-D10 Stage 4 unlock line”). **No** other Stage 4 HTML file mis-cites it. `STAGE4-ASSUMPTIONS.md` index inherit the wrong expectation until fixed.

**Fix (design):** Replace quote + pa on S4-D10; consider card title “Stage 4 unlock” vs “B5/B6 goal”; optional matching line on Overview or master 3401 strip.

---

## 4 · Compliance pass (batch 2)

| Check | Result |
|-------|--------|
| Matthew quotes verbatim (Decided) | **mostly yes** — S4-D2–D6, S4-D5, S4-D1, S4-D8 excerpts match sources. **Exception:** S4-D9 quotes “Design with a min and a max for what the journal can keep.” — Matthew said *“Design with a min and a max, so we can shift the amount of logging we do up or down, we don't really know how much information we should be capturing in a log yet.”* (R37 item 9). Card notes K2 floor is still proposal — **partly**. |
| No decision overridden | **pass** — proposals in **Proposal** / **warn**; B6 recovery not in Decided as Matthew law. |
| Proposals marked (K5, K1, K2, C28, K4, B6 roll-back) | **pass** |
| Assumptions marked (S4-A*) | **pass** — Answered sections use S4-A1/A2; index S4-A1–A10. |
| Id consistency | **pass** — S4-Q* retired on band pages; S4-D10 id choice documented in `QUESTIONS-FOR-PRIMA.md` (text still wrong). |
| Always dark | **pass** — `body` `rgb(18, 22, 20)` all 12. |
| SVG text ≥ 12.5px | **pass** — min 12.5px in `figure.flow` all 12. |
| aria-label on flow SVGs | **pass** — all 12. |
| Lines crossing boxes | **mostly pass** — Five-Step/Recovery/Band verticals box-to-box; **Overview §2** horizontal connectors at y=56 run through chip box interiors (5 segments on automated midline check). |
| Markup | **pass** — one `<main>` per page. |

---

## 5 · Per-page verdict (Matthew can follow?)

| Page | v1 (REVIEW-4) | v2 (batch 2) |
|------|---------------|--------------|
| Stage 4 Overview | thin | **fits** — stack §2 + journal in strip; unlock line still absent. |
| Small Files | thin | **fits** — path, folder diagram, list, export screen. |
| Page Index and Chain Hash | thin | **fits** — B5 plain words, R32, halt screen. |
| Five-Step Write | gap | **fits** — full B6 teaching path + K4 proposal. |
| Recovery and Power-Cut Test | gap | **fits** — table + damage split + VM test. |
| Locked Face 00 | thin | **fits** — R36 + C28 proposal. |
| Start-up Check | thin | **fits** — check scope + K5 behavior. |
| Journal | *(new)* | **fits** — K1/K2 proposals linked to stack. |
| NN00 / Band Open / Labs | fits | **fits** — id hygiene improved. |
| NN01 Master | fits | **thin** — **S4-D10 unlock mis-quote** undermines roadmap tie-in; on-screen master prompts still good. |

Read order in `STAGE4-CORE-LIST.md`: Small Files before Five-Step (list order 2–3); Five-Step §1 still says “after small files” — **consistent**.

---

## 6 · Render check (12 pages)

- **Engine:** Playwright Chromium, HTML from `11a4654c` archive (`/tmp/s4-b2`).
- **Artifacts:** `/opt/cursor/artifacts/stage4-v2-screens/` (`*-full.png`, `*-diagram.png` where multi-figure).

---

## 7 · Questions for Prima

| # | Question | Why checker asks |
|---|----------|------------------|
| — | *(none blocking)* | NN01 unlock text is a **known error** (§3), not an open ruling gap. Optional items already in `QUESTIONS-FOR-PRIMA.md` (S4-D10 **id**, journal path on Band Open, Stage 5 hold). |

**Checker note:** Fix S4-D10 quote to roadmap Stage 4 line 91 before treating NN01 Decided as authoritative for Matthew.

---

Model: Cursor (checker)
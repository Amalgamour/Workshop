# REVIEW-7 — Stage 5 batch 2 (`c31441da` + `f1c4d24f`)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `f1c4d24f8057325d20e39b69e3fc0a2a93789066` (depth in `c31441da`; Labs fix + `REVIEW-6.md` copy in `f1c4d24f`).  
Prior: `REVIEW-6.md` @ `c06ee940` (checker branch only).  
Date: 2026-12-09.

---

## Summary

**Batch 2** closes **REVIEW-6** substance and Labs gaps: the four message cores are **v2** with plain-word steps and a shared **msg-8f3c / pass 05.12 / page 4412** worked path; **S5-A6** and **S5-A7** are on assumptions and pages; **Labs** shows **4000 / 4400 / 4701** and message/grant labs.

**Still open from REVIEW-6:** **S5-D2** omits *nothing can be edited or lost*; **Ax.1** Decided card still uses an ellipsis; **S5-D4** Decided cards quote only the unlock **outcome** sentence (verbatim for that sentence), not the full two-sentence roadmap unlock paragraph.

**Process:** Designer added **`docs/design/cores/stage5/REVIEW-6.md`** on the **design** branch (`f1c4d24f`). Checker artifacts belong on **`cursor/stage2-cores-review-2026-12-09` only** — report only; checker did **not** delete it on design.

---

## 1 · REVIEW-6 / Prima answers tracker

| Item | Status | Evidence |
|------|--------|----------|
| **S5-D4** on Overview + NN01 | **done** (outcome sentence) | Both cards: *"After this, every word between bots can be checked by a person."* — matches ROADMAP §3 Stage 5 unlocks sentence 2 **verbatim**. **Partly:** sentence 1 (*today bots talk outside the record… lost in chat*) is in Overview §2 prose, **not** quoted on S5-D4 cards. |
| **S5-A6** page log authoritative; inbox/day view projection | **done** | `STAGE5-ASSUMPTIONS.md` S5-A6; Pass Messages §2 + **Answered** card; Message diagram “read-only projection”; Bots Read §1–2 axiom 2 / views. |
| **S5-A7** logged grant; shape TBD | **done** | Assumptions + Who May §3 **host** TBD callout; **Answered** S5-A7; worked `POST /grant/message` screen. |
| Four thin pages → steps + one worked example each | **done** | Message: §2–3 table + screen; Pass: §3 steps + observer screen; Who May: grant→message→append/refuse screen; Bots: 4-step diagram + inbox/reply screen (shared ids). |
| **Stage 5 Labs** 4000, 4400, 4701, S5-A3, message/grant labs | **done** | Diagram: N0 **4000**, N4 **4400** message/grant build, N7 **4701**, footnote **S5-A3**; Labs A–C grant refuse / chain replay / deliver round-trip (`v2` changes card). |
| **S5-D2** full built bullet | **not done** | Overview S5-D2 + Message S5-D2 summary still omit *nothing can be edited or lost* (REVIEW-6 carryover). |
| **Ax.1** verbatim on Who May | **not done** | Decided card still *"Authority is granted, never claimed. … Do not choose."* — §2 body paraphrases fully. |

---

## 2 · Depth for Matthew (post batch 2)

| Page | REVIEW-6 | Batch 2 |
|------|----------|---------|
| Stage 5 Overview | fits | **fits** — S5-A6 in list; core-chain svg; unlock + t288u. |
| Message as Log Entry | thin | **fits** — stack position, 3 steps, field table, five-step note, authority vs inbox, booked screen. |
| Pass Messages on Page Log | thin | **fits** — S5-A6 authority, pass binding steps, WF observer + day-view projection screen. |
| Who May Message Whom | thin | **fits** — logged grant flow, refuse reasons, grant/message worked screen. |
| Bots Read from Compute | thin | **fits** — learn/answer chain, poll inbox, reply `in_reply_to`, ties S5-A6. |
| NN00 / NN01 / Band Open | fits | **fits** (unchanged band parity). |
| Stage 5 Labs | gap | **fits** — addresses and lab themes fixed. |

**Residual (optional depth):** K14 still prose+card only; push vs poll not named beyond “polls”; Stage 2 grant cross-link still light — acceptable for framing.

---

## 3 · Misplaced `REVIEW-6.md` on design branch

| | Checker branch | Design branch `@ f1c4d24f` |
|--|----------------|---------------------------|
| Path | `docs/design/cores/stage5/REVIEW-6.md` | **same path** (added in `f1c4d24f`) |
| SHA-256 | `b0bb89ae9a08b9effd6c13d4dcc10eac28b0e37e` | **identical** (copy of checker `c06ee940` content) |

**Rule:** Reviews live on **`cursor/stage2-cores-review-2026-12-09`** only. Designer should **remove** `REVIEW-6.md` from design HTML batches (checker will **not** delete on design).

---

## 4 · Compliance

| Check | Result |
|-------|--------|
| Matthew quotes | **S5-D1 t288u verbatim yes**. **S5-D4** outcome sentence verbatim yes. **Ax.1** ellipsis on card — **partly**. **S5-D2** compressed — plan text, missing built clause. |
| No overrides | **pass** — K14, QD56, S5-P1 warn; S5-A6/A7 in Answered not Decided as Matthew law. |
| Proposals / assumptions | **pass** |
| Unlock right stage | **pass** — no Stage 3/4 unlock strings under `stage5/`. |
| Always dark | **pass** (9 pages). |
| SVG ≥ 12.5px | **pass** |
| aria-label | **pass** (0 missing on flow SVGs). |
| Lines crossing boxes | **pass** on spot checks (Overview chain at y=50 between boxes; grant flow horizontal between boxes). |
| Markup | **pass** |

---

## 5 · Render check

- **Engine:** Playwright Chromium, HTML from `f1c4d24f` archive.
- **Artifacts:** `/opt/cursor/artifacts/stage5-b2-screens/`.

---

## 6 · Questions for Prima

| # | Topic |
|---|--------|
| 1 | Remove **`REVIEW-6.md`** from design branch when convenient? |
| 2 | **S5-D4:** Keep outcome-only on cards, or quote **full** roadmap unlock (both sentences) on Overview/NN01? |
| 3 | **S5-D2:** Add *nothing can be edited or lost* to Overview built card? |
| 4 | **S5-A5** Decided text still mentions *power-cut trial plan* while labs are message-themed — align wording? |

*(Open items in `QUESTIONS-FOR-PRIMA.md` Stage 6 dependency on S5-A6 — still valid.)*

---

Model: Cursor (checker)
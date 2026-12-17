# REVIEW-6 — Stage 5 batch 1 + Stage 4 REVIEW-5 fixes (same commit)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `6fa2b1a7e2aa2bb6d103fb6ae7d5dfcb321df688`.  
Prior: `docs/design/cores/stage4/REVIEW-5.md` @ `7efe7287`.  
Date: 2026-12-09.

---

## Summary

**Stage 5 batch 1** adds nine framing cores plus `STAGE5-CORE-LIST.md`, `STAGE5-ASSUMPTIONS.md`, and `QUESTIONS-FOR-PRIMA.md`. **Overview**, **Band Open**, **NN00**, and **NN01** match Stage 2–4 band pattern; **Matthew t288u** (S5-D1) and **Stage 5 unlock** on Overview + NN01 (S5-D4) are on the right stage. **Substance cores** (Message as Log Entry, Pass Messages on Page Log, Who May Message Whom, Bots Read from Compute) are **thin** versus Stage 4 post–batch 2: each has a short §1 and one small diagram — **enough to orient Matthew**, **not enough** to implement or review grants, delivery, and pass-local logs without the roadmap and spec.

**Same commit (`6fa2b1a7`):** Stage 4 **REVIEW-5** fixes are **done** (S4-D10 unlock, S4-D9 verbatim, Overview stack arrows).

**Design hygiene:** **Stage 5 Labs** copied Stage 4 addresses (`3000`, `3701`) and **S4-A3** — **wrong for Stage 5** (see §4).

---

## 1 · Stage 4 REVIEW-5 fixes (in `6fa2b1a7`)

| Fix | Status | Evidence |
|-----|--------|----------|
| NN01 **S4-D10** → Stage 4 unlock quote | **done** | `NN01 Master Core Design.html`: *"the storage Matthew ruled for, on a proven base; Part F re-run on it."* · pa Stage 4 unlocks. **No** Stage 3 “Proof one model…” in stage4 tree. |
| Overview **S4-D10** same unlock | **done** | `Stage 4 Overview Core Design.html` Decided card S4-D10 (with S4-D1). |
| Journal **S4-D9** R37 item 9 verbatim | **done** | Full Director quote in `Journal Core Design.html` S4-D9. |
| Overview stack arrows not through chip midlines | **done** | Stack svg connectors at **y=80** between boxes (y=32, h=48), not y=56 through interiors. |

---

## 2 · Stage 5 vs sources

| Source | Coverage | Notes |
|--------|----------|-------|
| `ROADMAP-2026-11-18.md` §3 Stage 5 | Overview thousand + built strip; per-topic pages | Built bullet omits *“nothing can be edited or lost”* on S5-D2 summary (Overview + child cards). **Goal** line (bots only through compute) in Overview §2 prose, not Decided. |
| Matthew **t288u** | S5-D1 | Verbatim block quote matches roadmap epigraph. |
| `STAGE-PAGE-SPACES.md` §4 row 5 | Overview, NN00 S5-D3 | **4000–4999** · N0/N4/N7 — **good**. |
| **K14** | Message as Log Entry §3 | **warn** proposal card + prose — **good**; not on Who May / Bots pages. |
| **QD56** | Bots Read §3 | **warn** working path D426 — **good** (not Matthew’s words). |
| **Ax.1** / grants need | Who May | Axiom cited; grant **shape** TBD on diagram footnote — matches open design. |
| **S5-P1** (pass on page log) | Pass Messages | **warn** S5-P1 + S5-A4 — **good**. |
| Stage 2–4 pattern | Band / NN00 / NN01 / Labs | Band + NN00/NN01 **parity**; Labs **broken copy** (§4). |

**Unlock lines (right stage)**

| Page | Quote | Stage |
|------|-------|-------|
| Stage 5 Overview S5-D4 | *"After this, every word between bots can be checked by a person."* | **Stage 5** (roadmap unlock sentence 2) |
| NN01 S5-D4 | same | **Stage 5** |
| — | Roadmap unlock sentence 1 (*WF bench … lost in chat*) | **Not** on a Decided card — OK in Overview §2 prose |

**No** Stage 3/4 unlock mis-citations found under `stage5/`.

---

## 3 · Depth for Matthew (REVIEW-4 scale)

| # | Page | Fit | What is missing |
|---|------|-----|-----------------|
| 1 | **Stage 5 Overview** | **fits** | Thousand map, t288u, core chain list, wf screen, S5-D2/D4, needs K14/QD56 pointer — **readable**. |
| 2 | **Message as Log Entry** | **thin** | §1 + field list diagram **good start**; missing: append-only correction story (new line not edit), explicit tie to **five-step write** when seated (one walkthrough), sample line bytes / JSON shape; K14 paragraph only (no relay workflow diagram). |
| 3 | **Pass Messages on Page Log** | **thin** | Prima proposal clear; **one** small figure + two bullets; missing: how pass id binds to page address, interaction with band/global inbox (noted as open), example face 09 lines beside a write line. |
| 4 | **Who May Message Whom** | **thin** | Ax.1 prose + A→compute→B + refuse box **minimal**; missing: grant record shape (token vs band page), relation to Stage 2 grants, refuse/haltraise path in plain words (QUESTIONS-FOR-PRIMA #3). |
| 5 | **Bots Read from Compute** | **thin** | Rule + delivery diagram + QD56 **warn** + GET /inbox screen; missing: poll vs push, push refusal of side channels, lost-message vs compute log (roadmap “lost in chat” link). |
| 6 | **NN00 Register** | **fits** | Three-band + door pair; S5-A1; S5-D3 map. |
| 7 | **NN01 Master** | **fits** | Masters 4001/4401/4701; S5-D4 unlock correct; master screen prompts on-message goal. |
| 8 | **Band Open** | **fits** | N0 **4000** first; message-log draft copy on open; S5-A1/A2. |
| 9 | **Stage 5 Labs** | **gap (addresses)** | Lab **ideas** OK (grant replay); figure still says **N0 · 3000**, **master 3701**, **storage build packs**, **S4-A3** — Stage 4 leftovers (§4). |

**Prima’s thin-page read: confirmed** for Message, Pass, Who May, Bots — Overview compensates with §2 list only; Matthew still needs deeper pass 2 or spec for those four.

---

## 4 · Stage 5 Labs copy-paste errors

`Stage 5 Labs Core Design.html` §1 diagram (design @ `6fa2b1a7`):

| Element | Shows | Should be (Stage 5) |
|---------|--------|---------------------|
| N7 master chip | `master 3701` | `master 4701` |
| N0 box | `N0 · 3000 spec` | `N0 · 4000` (message spec) |
| N4 subtitle | `storage build packs` | e.g. message / grant build (N4 4400) |
| Footnote | `S4-A3` | `S5-A3` |
| Lab A/B cards | B6/B5 crash themes | Stage 4 smoke — **Lab C** message grant is Stage-5-relevant; A/B read as wrong stage |

§2 Decided uses **S5-A5** — **good**; §1 figure undermines trust.

---

## 5 · Compliance (Stage 5 batch 1)

| Check | Result |
|-------|--------|
| Matthew quotes verbatim | **S5-D1 t288u yes**. **S5-D2** roadmap built — compressed plan text (not Matthew). **Ax.1** card uses ellipsis (*"Authority is granted, never claimed. … Do not choose."*) — **partly** verbatim. **S5-D2** child quote on Bots is one roadmap bullet — **ok**. |
| No overrides | **pass** — proposals (K14, QD56, S5-P1) in **warn**; pass log not Decided as Matthew law. |
| Proposals marked | **pass** |
| Assumptions marked | **pass** — S5-A1–A5; S5-A4 on Pass core. Index footer says S5-D4 on NN01 only but **Overview also has S5-D4** — index **partly** stale. |
| Unlock right stage | **pass** (Stage 5 outcome sentence). |
| Always dark | **pass** — 9 pages `rgb(18, 22, 20)`. |
| SVG ≥ 12.5px | **pass** |
| aria-label | **pass** — 0 missing on flow SVGs (9 pages). |
| Lines crossing boxes | **pass** on spot checks; grant refuse line drops below compute box (y=200), not through Bot boxes. |
| Markup | **pass** — one `<main>` each. |

---

## 6 · Render check

- **Engine:** Playwright Chromium on HTML from `6fa2b1a7` archive.
- **Pages:** 9 Stage 5 + 3 Stage 4 fix spot-checks.
- **Artifacts:** `/opt/cursor/artifacts/stage5-b1-screens/`.

---

## 7 · Recommended next pass (Prima — design)

1. **Labs:** Fix 4700/4801 chips, 4000 N0 link, S5-A3, N4 labeling; align Lab A/B to message/grant smoke (or label as cross-stage regression).  
2. **Substance cores:** Stage 4–style §2 plain words + one worked screen each (grant refuse → append → deliver → read).  
3. **S5-D2:** Optional full roadmap built bullet including *nothing can be edited or lost*.  
4. **S5-D4:** Optional full unlock paragraph (WF bench / lost in chat + outcome) on Overview.  
5. **STAGE5-ASSUMPTIONS.md:** Note S5-D4 on Overview + NN01.

---

## 8 · Questions for Prima

| # | Topic | Note |
|---|--------|------|
| — | *(none blocking checker)* | Open items already in `QUESTIONS-FOR-PRIMA.md` (S5-D4 placement — **Overview now has it**; pass vs global inbox; grant shape). Coordinator answered journal path + Stage 5 start. |

---

Model: Cursor (checker)
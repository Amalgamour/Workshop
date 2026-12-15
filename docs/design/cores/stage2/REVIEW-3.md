# REVIEW-3 — Stage 2/3 cores v3

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `16eec1c5`.  
Prior: `REVIEW-2.md` @ `e3186556`.  
Date: 2026-12-09.

---

## Summary

**Stage 2 v3** closes all REVIEW-2 carryover items Prima named (NN99 §2, Lock callout, Overview Answered, fonts, section numbering).  
**Stage 3 v3** adds eight parity cores (Overview, NN00, NN01, Band Open, Guardianship, First Proof, Review Tool, Labs) aligned to roadmap First proof, `STAGE-PAGE-SPACES.md` §3, and `GUARDIAN-LAYER.md` with **proposal until Q1** labels kept (S3-Q7).

---

## 1 · Stage 2 — REVIEW-2 items

| Item | Status | Evidence |
|------|--------|----------|
| **Fix 9** (text ≥12.5px) | **done** | All seven pages: `.flow` tokens 12.5px; `.fixnote span` and `.part .tag` **12.5px** (e.g. `NN00` CSS). Playwright: **min font in flow svg = 12.5** on all seven. Dead `.g-txt` **10px** remains unused in diagrams. |
| **Fix 12** / **NR3** (Lock refuse label) | **done** | `Lock the Door` v3: dashed `host` callout at x=8 with "direct write" / "refused" **left of** yellow stroke (lines 246–248). Render matches Prima (callout, not on stroke). *Polish:* callout slightly overlaps "AFTER STAGE 2 LOCK" zone title — cosmetic only. |
| **Fix 13** / **NR2** (Overview Q + S2-D10) | **done** | `Overview` v3: **§3 · Door sense**; **S2-D10** t813u in Decided; **S2-Q1/Q2** in **Answered**; note "Open questions empty". `CHANGES-v3.md` corrects v2 overclaim. |
| **RQ5 / NR1** (NN99 §2 chain) | **done** | `NN00` v3: **§2 · NN99 continuation** svg NN00 → NN99 → next NN00 + Note 2 quote (lines 246–262). |
| **NR3** | *(same as fix 12)* | — |
| **NR2** | *(same as fix 13)* | — |
| **New issue 1** (duplicate §2) | **done** | Door sense is **§3** (`Overview` eyebrows 2 MVP / 3 Door). |
| **New issue 2** (`CHANGES-v2` vs HTML) | **done** | `CHANGES-v3.md` documents fix; HTML matches v3. |
| **New issue 3** (answered in wrong blocks) | **done** | `NN00`, `NN01`, `Band Open`, `Labs`, `Lock`: **Answered** sections; Open empty + `PRIMA-ANSWERS.md` pointer. |
| **New issue 4** (S2-D1/D2 ellipses) | **done** | `Overview` S2-D1/S2-D2 use full Note 5 / Note 6 Matthew quotes (no mid-quote `…`). |

**Stage 2 v3 page verdicts:** all seven **fits** (optional: trim dead `.g-txt` 10px CSS; bump `Sign-in` eyebrow to v3 for consistency).

---

## 2 · Stage 3 — eight pages vs sources

| Page | Roadmap §3 First proof | STAGE-PAGE-SPACES §3 | GUARDIAN-LAYER | INSTRUCTION-GUARD-t309u | PRIMA-ANSWERS-STAGE3 |
|------|------------------------|----------------------|----------------|------------------------|----------------------|
| Stage 3 Overview | Map + dependency strip; S3-D5 roadmap unlock line labeled plan text | N0/N4/N7 2000/2400/2700 | Principles; proposal until Q1 on S3-D2 | — | S3-Q1–Q5 lumped card (assumption) |
| NN00 Register | — | Three registers + door pair text | — | — | S3-Q1, S2-Q5 draft wording |
| NN01 Master | Part F framing on masters | 2001/2401/2701 | §6 bullets in host | — | S2-Q6 workflow+master |
| Band Open | — | N0 **2000 first** | Copy draft on 2000 open | — | S3-Q1, S3-Q3 |
| Guardianship Rule List | Guard before proof | — | §2–4, Option A, G01–G12 grid | **§3 cross-link only** (S3-Q6); t310u/t311u quotes on card | S3-Q2/Q6/Q7; **Proposal until Q1** on cards and note |
| First Proof | Built list: 09, T5, K11, B11, Part F ×10 | — | §6 axiom bullets | — | S3-Q3 parked |
| Review Tool | T5 bound version + 09 view | — | G10/G11 in diagram | — | T5 pairing from WORKFLOW-TOOLS (proposed 7) |
| Stage 3 Labs | Trials N7 | 2700 band | §3 N4 build / N7 trials quote on S3-D6 | — | S3-Q4 desk on diagram |

**Quotes and overrides**
- Relayed guardianship principles use **"Rules block; AI flags."** and **"The guard is separate from the kernel."** — matches `GUARDIAN-LAYER.md` §2 items 1–2 (semicolon in source). Cards say **proposal until Director confirms Q1** (S3-Q7). **Good.**
- Instruction-guard split: **S3-Q6** quotes t310u/t311u per `INSTRUCTION-GUARD-t309u.md` §1; no merge with guardianship. **Good.**
- **S3-D1** / batch lump **S3-Q1–Q5** on Overview are **Prima assumption** cards, not Matthew Decided — **OK** for proposal.
- **No seated law claimed**; Stage 3 passes parked (S3-Q3) throughout. **No override** of Stage 2 lock, D141/D156, or Note 6 map found.

**Stage 3 gaps (design scope, not blockers)**
- Roadmap **needs** line (S5, K9, K11, Q-A) not drawn on cores — acceptable framing-only.
- **Guard compute** is folded into Guardianship call-path diagram, not a ninth page — matches `STAGE3-CORE-LIST.md`.
- **S3-Q1–Q5** on Overview is one summary card; detail is in md + sibling pages — readable.

**Stage 3 verdicts:** all eight **fits**.

---

## 3 · Render check (15 pages)

- **Engine:** Playwright Chromium on `16eec1c5` HTML; light `color-scheme`.
- **Always dark:** `body` bg `rgb(18, 22, 20)` on all 15.
- **Flow text:** min **12.5px** inside `figure.flow` on all 15 (including Stage 3 Review Tool / NN01 after v3 CSS).
- **Markup:** one `<main>` open/close per page; **no duplicate `</main>`** (v2 Stage 3 bug fixed).
- **Geometry:** NN01 Stage 2 link below frame **OK**; Lock callout **OK**; no line-through-box issues flagged on spot diagrams.
- Artifacts: `/opt/cursor/artifacts/stage3-v3-screens/` (`*-diagram.png`, `*-full.png`).

*`google-chrome --headless=new` still fails on this VM (profile lock); Playwright Chromium used.*

---

## 4 · Assumption indexes

| File | Complete? | Notes |
|------|-----------|-------|
| `STAGE2-ASSUMPTIONS.md` | **yes** | S2-A1–A15 map to pages and PRIMA answers. Line 3 **"Do not edit until REVIEW-2"** is stale for rewind — update wording only, not HTML. |
| `STAGE3-ASSUMPTIONS.md` | **yes** | S3-A1–A12 cover S3-Q1–Q7 themes, T5, instruction-guard split, Q1 labels. |

---

## Questions for Prima (only uncovered gaps)

**Q1 · GUARDIAN-LAYER Q1 seating**  
When Matthew confirms the relayed §1–2 decision in his own words, do we add a new `DIRECTOR-RULINGS` entry and then drop **"proposal until Q1"** on S3-D2–D4 only, or keep historical cards?  
*No seated ruling yet; S3-Q7 says keep labels until then.*

---

## References

- `CHANGES-v3.md`, `PRIMA-ANSWERS.md`, `PRIMA-ANSWERS-STAGE3.md`, `STAGE2/3-ASSUMPTIONS.md`, `STAGE3-CORE-LIST.md` @ `16eec1c5`.  
- `docs/design/ROADMAP-2026-11-18.md` § Stage 3; `docs/spec/STAGE-PAGE-SPACES.md` §3.  
- `docs/spec/drafts/GUARDIAN-LAYER.md`; `docs/design/INSTRUCTION-GUARD-t309u.md`.
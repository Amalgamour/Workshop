# Page-kinds catalog checker report

**Checker:** Cursor (checker), overnight fire-sale pass for Matthew (Director).  
**Subject:** `docs/journal/firesale-2026-12-10/page-kinds/CATALOG.md`  
**Checked ref:** `firesale/page-kinds-2026-12-10` at `3ef645d3bd966a2ae67126ca9dee59c6a1a55a19`  
**Report branch:** `firesale/page-kinds-check-2026-12-10`  
**Scope:** Report only. No catalog or core page edits.

Recorded rulings for this pass are the bullet list in the checker brief (two books, `0000`, faces, checks, seated address, pass cycle, Stage 2 / lock-the-door, axioms desk placement, below-`0100` bands). Proposals in source material are not rulings.

---

## Executive summary

The catalog’s § “Rulings this catalog keeps” aligns with almost every recorded ruling and labels most per-kind material correctly as **Ruling** vs **Proposal**. The main gap is **axioms at desk level (R6 / `00.axioms`)**: omitted from that table and marked **Proposal** in §F1. One wording nuance on face **04** (“user why” vs “user why-face”) is cosmetic. Document header status (“proposal for Matthew”) is appropriate for the whole survey; it does not override the cited rulings inside.

---

## Matches (recorded ruling ↔ catalog)

| Ruling | Catalog alignment |
| --- | --- |
| **Two books** — work book records building Workshop; template book `00.00.02` “templates” on kernel desk | §9 table and §C match (`90.50.10`, `00.00.02`, **t743u** / **D2**). |
| **Valid container** — missing page **`0000`** → not valid | §9, **A1** purpose and **Ruling** status. |
| **Faces (D24)** — 01 law · 02 schema/templates · 03 operate · 04 user why · 05 tasks · 06 notes · 07 reserved · 08 map | §9 table; **B5**, **C2** expand the same jobs on job/template pages. |
| **Guardian checks** — face **02**, beside each field (**t746u**) | §9; **B2**, **B5**, **C2**, **D7** compute paths. |
| **Seated face address** — `DD.SS.BB.PPPP.FF`, no tail | §9; **F1** notes N/A for non-page desk items. |
| **Pass cycle (display)** — draft → packed → ready → open → return → review → closed; **ready** = ready for building; **return** = after work completed; stored tail **`pack`** where seqAddr uses that word | §9; **B5**, **D1**, **G K3** (keeps full chain). |
| **Stage 2** — toward **Workshop Manager**; **lock the door** moved to a **later stage** (2026-12-09); later stage **unnamed** | §9 cites **S2-D12** and later stage without naming it. |
| **Below `0100`** — **`0000`–`0019`** static; **`0020`–`0099`** working (**R17**) | §9, **A6**; static subdivisions (door, overrides, contents band) are detail inside the static range, not a contradiction. |
| **Do not treat proposals as rulings** | Pervasive **Proposal** tags on templates, seating, WM extras; §G keeps tensions on record without resolving as law. |

**Additional catalog content that is not in the checker brief but does not conflict:** wf-only pass log writer (**§9** line 21), **K4** / **H4** (NN01 master vs job range), WM views (**§E**), template shapes **T1–T5** (all proposal unless tied to a cited ruling).

---

## Conflicts (recorded ruling ↔ catalog)

| ID | Ruling | Catalog | Severity |
| --- | --- | --- | --- |
| **C-A1** | Axioms live **outside books**, as **`00.axioms` on the desk** (R6; `docs/spec/DIRECTOR-RULINGS.md`) | Not in § “Rulings this catalog keeps”. **F1** labels desk axioms **Proposal** and cites “QD09 address open,” as if location were unset. | **Material** — location outside books is seated ruling; catalog downgrades it. |
| **C-A2** | R6 text: **`00.axioms`** | Working path and build often use **`00.00.axioms`** and `books/00.00.axioms.jsonl` | **Documentation tension** — catalog does not surface R6 wording; repo has both forms. Checker brief uses `00.axioms`. |

No other recorded ruling in the brief is contradicted by the catalog’s stated rulings. **G** (K1–K4, etc.) records source disagreements without overriding seated items from the brief.

---

## Proposal-only (catalog correctly not presented as ruling)

These match the checker instruction to treat proposals as non-ruling:

- Entire document banner: **Status: proposal for Matthew** (fire-sale survey, not seated).
- **A1** door field shape, kernel door stamp template, `type: door`.
- **A2–A5**, **A7–A8**, most **B** template paths and **NN02–NN98** job range until **K4** amendment.
- **C2** seated template pages in `00.00.02` (**G6** not started).
- **D1–D6**, **D7** pack template shape (`PACK-TEMPLATE.md`); only timing bits tied to **t828u** are rulings.
- **F2** model register book (**N1**).
- **§H1–H7** Director questions and suggested defaults (including **H5** five states + badges — **not** the full seven-word display ruling).

---

## Mislabeling (ruling ↔ proposal tags)

| Location | Issue |
| --- | --- |
| **§F1 Axioms** | **Ruling mislabeled as Proposal** for “outside any book / desk level.” R6 is seated; catalog should list it in §9 and mark **F1** **Ruling** (desk placement) with **Proposal** only for type name `axioms`, QD09 nuance, and automation. |
| **§F1 “QD09 address open”** | Overstates openness vs R6’s **`00.axioms`**; QD09 in `page-types.md` is largely “type + exact address refinement,” not “axioms might live inside a book.” |

No clear case found of a **pure proposal** tagged **Ruling** without a cited seated source (e.g. **D1** “pass meanings” cites **t828u**; **B7** WM read log cites **G5**). Split labels (**Ruling** range + **Proposal** membership) in **A6** are correct.

---

## Parked Director questions (new for this check)

Questions **H1–H7** already appear in the catalog; not duplicated here.

### Q-CHK1 — Axioms desk address in the page-kinds canon

**Question:** For catalogs and compute, is the authoritative desk address **`00.axioms`** (R6 wording), **`00.00.axioms`** (working path / build), or both with a defined alias rule?

**Why it matters:** **F1** omits R6 from §9; hand-offs and cites use mixed forms; grammar and boot paths may disagree (`page-types.md` QD09, BUILD-LOG).

**Options:** (1) R6 string only in all new docs; (2) `00.00.axioms` only with R6 footnote; (3) Published alias table (display vs storage vs jsonl path).

**Suggested default:** (3) — R6 display form `00.axioms`, working seated `00.00.axioms`, storage `books/00.00.axioms.jsonl` — until Matthew seats one line in DIRECTOR-RULINGS.

### Q-CHK2 — R6 in the catalog rulings table

**Question:** Should every fire-sale catalog § “Rulings this catalog keeps” explicitly include **R6** axioms-off-book, matching the brief’s kernel desk list?

**Why it matters:** Overnight checkers use that table as the fast ruling index; omission caused **C-A1**.

**Options:** (1) Yes, always mirror Director brief + DIRECTOR-RULINGS rows cited in fire-sale scope; (2) Only when axioms affect page kinds in that doc; (3) Leave to designer discretion.

**Suggested default:** (1) for firesale page-kinds and book-setup companions.

---

## Suggested read order for Matthew (this pass)

1. This **CHECK.md** (gaps and mislabels).  
2. Catalog §9 + **F1** + **G K3**.  
3. `docs/spec/DIRECTOR-RULINGS.md` **R6** if axioms placement is on the agenda.

---

Model: Cursor (checker)
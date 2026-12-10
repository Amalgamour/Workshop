# Book-setup walk-through check — fire-sale 2026-12-10

**Checker:** Cursor (checker)  
**Subject:** `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md`  
**Subject ref:** `8b673f9a` on branch `firesale/book-setup-2026-12-10`  
**Check branch:** `firesale/book-setup-check-2026-12-10`  
**Director:** Matthew  

This report compares the walk-through to **recorded rulings** supplied for the overnight fire-sale. It does not re-litigate seated law. The walk-through itself is marked **proposal, not seated** — that status is consistent with this check.

---

## Summary

| Verdict | Count |
| --- | --- |
| **Matches** (ruling reflected clearly) | 8 |
| **Conflicts** (wording or structure fights a ruling) | 0 hard; 1 soft (axioms placement) |
| **Gaps** (ruling not stated; no contradicting claim) | 1 |
| **Proposal-only** (correctly labeled or additive) | Most band layout, WM demo, template catalog, parked Q-A–Q-E |

Overall: the walk-through **aligns with the ruling set** on two books, validity, faces, guardian on templates, Stage 2 / lock-the-door, low-page bands, and R21 overrides. Gaps are **desk axioms** (not named) and **static sub-ranges** (merged into Q30). No edit was made to the walk-through or any core page.

---

## Ruling-by-ruling

### 1. Two books — work book vs template book

**Ruling:** The work book records building Workshop; the template book is **`00.00.02` "templates"**, a desk book on the kernel desk.

**Walk-through:** § "The big picture" table — work book role and **`90.50.10`** as Stage 1 work book; template **`00.00.02`**, title **templates**, kernel desk (**t743u**, **D2**). § "Walk-through: the template book" — separate book, not renamed work book.

**Verdict:** **Match.** Work book is anchored to the seated Stage 1 kit address; template book matches ruling address and role.

---

### 2. Missing `0000` sentinel → container not valid

**Ruling:** Without **`0000`**, the container is not valid.

**Walk-through:** § "What valid means at the door"; § work book step 1 (Door).

**Verdict:** **Match.** Stated twice as **Ruling**; template door `00.00.02.0000` repeats the pattern.

---

### 3. Faces 01–08 jobs

**Ruling:** 01 law; 02 schema/templates; 03 operate; 04 user why-face; 05 tasks; 06 notes; 07 reserved; 08 map of links.

**Walk-through:** Table "Face jobs (ruling D24)" on work pages; parallel table on template pages with template-specific face 02/03 content.

**Verdict:** **Match.** Numbering and roles line up. Face **00** (registry/stamp) is additional context, not a conflict. Face **04** is "User why" (same as why-face). Work-page face **02** correctly describes **filled values**, not guardian field rows (those belong on template pages per t746u).

---

### 4. Guardian checks on face 02 next to each field

**Ruling:** Guardian checks go on face **02** next to each field.

**Walk-through:** Template book § "How one template page works" — face **02**: "Every field with guardian check **beside** the field (**t746u**)"; hand-back step 5 runs checks from face **02**.

**Verdict:** **Match** for the template book, where the ruling applies. Work pages do not claim per-field guardian rows on face 02 — correct.

---

### 5. Axioms outside books — `00.axioms` on the desk

**Ruling:** Axioms live **outside books** as **`00.axioms`** on the desk (kernel lineage also uses **`00.00.axioms`** in build log / R6).

**Walk-through:** Does **not** state desk axioms location or the "outside books" rule. Template face **01** is described as "Law: **axioms**, who may use it."

**Verdict:** **Gap** on desk axioms. **Soft conflict risk:** a reader may infer axioms **live** on template face 01 rather than on the desk artifact with **pull** into law. Recommend Director clarify (see **Q-F** below). Not a explicit contradiction if face 01 means "references desk axioms."

---

### 6. Stage 2 → Workshop Manager; lock the door later

**Ruling:** Stage 2 works toward the Workshop Manager. **Lock the door** moved to a **later unnamed stage** (2026-12-09).

**Walk-through:** § big picture — Stage 2 toward WM (**S2-D11**); **Lock the door** is a **later stage**, not named (**S2-D12**). Build-order stack ends with lock the door in a **later stage**.

**Verdict:** **Match.**

---

### 7. Below `0100`: `0000`–`0019` static, `0020`–`0099` working pages

**Ruling:** Static band `0000`–`0019`; working pages `0020`–`0099`.

**Walk-through:** Door **`0000`** (ruling); **`0001`–`0019`** static band including overrides + contents/dictionary/concordance (**Proposal**, Q30); **`0020`–`0099`** working pages (**Proposal**, cites R17).

**Verdict:** **Match in spirit.** Splitting **`0000`** as door and labeling **`0001`–`0019`** as "proposal shape" is consistent with research (`0001`–`0009` overrides, `0010`–`0019` required static). The walk-through does **not** contradict `0020`–`0099` working pages. Exact static numbering remains **proposal** (Q30) — acceptable.

---

### 8. No override pages while building the Workshop app

**Ruling:** No override pages during Workshop app build.

**Walk-through:** § static low pages — "Overrides stay empty while the app is built (**R21** in research cites)."

**Verdict:** **Match**, cited as research/ruling pattern. Correctly not seated as new law in this journal doc.

---

## What is proposal-only (not seated)

The walk-through labels these honestly; the checker treats them as **proposals**, not conflicts with rulings:

| Area | Walk-through label | Notes |
| --- | --- | --- |
| Entire document | Status: proposal, not seated | Header |
| `0001`–`0019` layout (contents, dictionary, concordance; override slot) | Proposal; Q30 open | Aligns with `book-layout.md` draft |
| `0100`–`0999` kernel bands on work book | Proposal | Stage 2 focus is stage thousand |
| Band-open flow details | Proposal until templates seated | NN00/NN01 flow |
| Job pages `NN02`–`NN98` | Proposal; SeqAddr amendment pending | Keeps **K4** ruling (NN01 = master) |
| Stage 2 WM screens / read-only views | Proposal WM-DEMO-01 | Ruling kept: log truth, no drag-dispatch |
| Template catalog numbering inside `00.00.02` | Proposal; Q30 | Parked as Q-A |
| Five template shapes to seat first | Proposal | RESEARCH-TEMPLATES §4.4–4.8 |
| Build order stack | Proposal RESEARCH §5.1 | Includes lock-the-door later |
| Parked Director items | Q-A through Q-E | Four-part format in walk-through |

**Work book address:** Using **`90.50.10`** as the concrete Stage 1 work book is **spec kit fact**, not a new ruling.

**Pass cycle / WM read-only / templates only in `00.00.02`:** Documented under "Where research disagreed — ruling kept" (**K2**, **K3**, **K9**) — **matches** keeping rulings.

---

## Conflicts

**None hard.** The walk-through explicitly keeps rulings over research in **K1–K4**, **K2**, **K3**, **K9** and labels open layout as proposal.

**Soft:** Template face **01** "axioms" without desk **`00.axioms` / `00.00.axioms`** pointer — see **Q-F**.

---

## Parked for the Director (new from checker)

Items **Q-A–Q-E** already appear in the walk-through; they are **not duplicated** here.

### Q-F — Where axioms live vs what template face 01 holds

**Question:** Should the walk-through (and future cores) state explicitly that **axioms live on the desk** at **`00.axioms` / `00.00.axioms`**, outside any book, and template face **01** only **pulls** law — not stores axiom text?

**Why it matters:** Builders seating template pages may copy axiom bodies into face **01** and fork truth away from the desk record (axiom 6 / R6 direction).

**Options:** (1) One sentence in every template-law face: `pull: 00.00.axioms`; (2) Face **01** holds only "who may use" plus pointers; (3) Leave implicit until kernel Q28 settles exact address form.

**Suggested default:** **(1)** plus a single line in the walk-through big-picture table — **proposal** until Matthew seats wording.

---

## Artifacts

| Item | Value |
| --- | --- |
| Checked file | `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` @ `8b673f9a` |
| Output | `docs/journal/firesale-2026-12-10/book-setup-check/CHECK.md` |
| Edits to walk-through / core pages | **None** |

Model: Cursor (checker)
# Redraft core design — Supplement 02 (private)

**Status:** **Superseded by Draft 03 body** (2026-12-15) — retained for audit; do not delete.

**Beside:** `Redraft Core Design - Draft 03.html` (seated). **Date:** 2026-12-15. **Branch:** `cursor/redraft-core-2026-12-15` @ `8578663b`. **Author:** Cursor (core designer). **After:** race 2 **round 1** (hand redraft); **before** round 2 (final). **Design page not edited**—Director loop: test → compare → fix (here) → run again.

**Evidence:** Round 1 note integration stripped mid-paragraph units, split table rows, out-of-order renumbering, unsourced “facts,” duplicate claims with different wording, colliding notes, kind label drift (`replace` vs `replace-whole`), RS05 missing from briefs, and one writer script-applied batch edits without disclosure.

---

## Entry index

| ID | Short title |
| --- | --- |
| RS07 | Paragraph as one edit unit |
| RS08 | Table notes after the table |
| RS09 | Apply order on notes |
| RS10 | Sourced facts only (SYNTHETIC if not) |
| RS11 | Cross-section claim match |
| RS12 | One note per collision |
| RS13 | Kind vocabulary (`replace` only) |
| RS14 | RS05 checklist in every brief |
| RS15 | Hand means by hand (no hidden scripts) |

---

## RS07 — Paragraph as one edit unit

| Field | Text |
| --- | --- |
| **Rule** | When a note’s anchor is **inside** a paragraph (mid-passage cite), the writer **edits and strikes against the whole paragraph as one unit**—never a sentence splice and never strike while leaving the rest of the paragraph unchanged from memory. |
| **Why (round 1)** | Note-strip integration split one anchored paragraph into two broken lines and orphan lowercase continuations. |
| **Writer** | Re-read the full paragraph containing the anchor; apply the note to the **entire** paragraph block; one strike covers the whole paragraph edit. |
| **Reviewer** | Anchor by paragraph id or quote the **opening phrase** of the whole paragraph; say “integrate as one paragraph unit (RS07).” |

---

## RS08 — Table notes after the table

| Field | Text |
| --- | --- |
| **Rule** | Multiple notes on one table: integrate **all** row/cell edits first; place **all** struck note blocks **after the table’s last row**, in **note-id order**—**never** between rows or inside cells. |
| **Why (round 1)** | In-row note blocks broke a pipe table into a multi-line row. |
| **Writer** | Edit rows in place without inserting note markers between `<tr>` / pipe lines; when done, append struck notes below the closing table. |
| **Reviewer** | One note per row or per table-level change; list table notes with ids in apply order; state “struck blocks after table (RS08).” |

---

## RS09 — Apply order on notes

| Field | Text |
| --- | --- |
| **Rule** | Reviewers **number** notes in the order they must be applied: **renumber** before any note that cites new section numbers; **definitions** before **uses**; structural **`add`** / **`replace`** before dependent **`change`**. |
| **Why (round 1)** | Notes applied out of order left cross-refs pointing at headings that did not exist yet. |
| **Writer** | Integrate in reviewer apply order (or sort OPEN notes by `apply:` field when present); re-read after renumber before editing citing notes. |
| **Reviewer** | Prefix reviewer words with `apply: 1`, `apply: 2`, … or deliver an ordered list in the review pack; call out renumber as apply 1 when needed. |

### Apply-order examples

| Situation | Order |
| --- | --- |
| New §5 inserted; §6–§9 renumbered | 1 = `renumber` · 2+ = notes citing new numbers |
| New term in §2 used in §4 | 1 = definition note in §2 · 2 = §4 usage |
| `replace` whole subsection | 1 = `replace` · 2+ = tweaks inside new text |

---

## RS10 — Sourced facts only (SYNTHETIC if not)

| Field | Text |
| --- | --- |
| **Rule** | A note may demand facts **only if it supplies them** (quote, number, or pointer to a **fact sheet** in the review pack). If the writer must illustrate without a supplied source, label the text **`SYNTHETIC`** in the draft. **Never invent evidence.** |
| **Why (round 1)** | A metric example in the draft had no fact sheet; readers treated it as verified. |
| **Writer** | Copy supplied facts verbatim into the draft with the note id; mark unsourced illustrations `SYNTHETIC` inline or in a one-line tag under the example. |
| **Reviewer** | Paste the fact or attach a fact sheet row; forbid “add a plausible number”; use `question` if source is missing. |

---

## RS11 — Cross-section claim match

| Field | Text |
| --- | --- |
| **Rule** | When one review adds the **same claim** in two places, the note (or paired notes) must state whether wording must **match exactly** or may **paraphrase**. |
| **Why (round 1)** | Abstract and body both gained the same week-one story with different numbers. |
| **Writer** | If “exact match required,” use the same sentence in both places; if not, still align numbers and strength of claim. |
| **Reviewer** | Say `wording: exact` or `wording: may paraphrase` on cross-section adds; link note ids for the pair. |

---

## RS12 — One note per collision

| Field | Text |
| --- | --- |
| **Rule** | When two notes conflict, reviewers file **one collision note** naming which note **wins** (by id) and what happens to the loser (withdraw, merge, or defer). |
| **Why (round 1)** | Two OPEN notes on the same paragraph contradicted each other; writer guessed. |
| **Writer** | Stop on collision; do not integrate either until collision note is STRUCK with a winner. |
| **Reviewer** | Do not leave contradictory OPEN notes; write `collision: R012 wins over R009 because …` as a single note. |

---

## RS13 — Kind vocabulary (`replace` only)

| Field | Text |
| --- | --- |
| **Rule** | Use **one** kind name set everywhere: `change` · `add` · `remove` · `question` · `move` · `renumber` · **`replace`** (whole subsection) · `loose` · `collision`. **Do not** use `replace-whole` or other aliases—**`replace`** is the R9 wholesale swap (Draft 02 §2). |
| **Why (round 1)** | Review pack mixed `replace` and `replace-whole`; writers mis-filed strikes. |
| **Writer** | Strike notes using the exact kind in the header; map colloquial “replace whole section” → kind `replace`. |
| **Reviewer** | Always kind=`replace` for subsection swap; never invent parallel kind names. |

---

## RS14 — RS05 checklist in every brief

| Field | Text |
| --- | --- |
| **Rule** | Every **writer brief** repeats the full **RS05 final-read checklist** (from Draft 02 §2b / Supplement 01 RS05)—not only “run final read” and not only a link to the design. |
| **Why (round 1)** | A brief said “clean file ready” without the gate; lowercase line-start defects shipped. |
| **Writer** | Run every RS05 row on the **clean** file before hand-on; report pass/fail per row in the return. |
| **Reviewer** | Paste the checklist table into the brief unchanged; fail returns that omit a row. |

### RS05 (copy for briefs — must repeat verbatim in brief)

| Check | Pass condition |
| --- | --- |
| Note-free | No `>>> NOTE` / `<<< END NOTE` residue in clean file |
| Line starts | No line begins with a lowercase continuation unless a list item |
| Table rows | Each table row is exactly one source line |
| Numbered lists | Numbering runs on |
| Move marks | No leftover cut/paste/move marks |

---

## RS15 — Hand means by hand

| Field | Text |
| --- | --- |
| **Rule** | **Hand mode** = integrate edits **by hand** in the working draft. **No scripts** to apply note batches unless the **brief explicitly allows** a named script; if used, the writer **states it in the report** (what ran, what files touched). |
| **Why (round 1)** | A writer ran a batch replace; struck notes did not match actual edits (UNASKED-class drift). |
| **Writer** | Default: one note, one edit, one strike; disclose any brief-allowed automation in the return. |
| **Reviewer** | Brief says “hand only (RS15)” unless automation is approved; reject returns that used undeclared scripts. |

---

## Proposed seat in Draft 03 (not applied yet)

| ID | Seat |
| --- | --- |
| RS07–RS08 | §2 Note format (placement) |
| RS09 | New row in review pack template |
| RS10–RS11 | Brief + fact sheet convention |
| RS12–RS13 | Kind table + collision kind |
| RS14 | Prime brief template |
| RS15 | §1b hand mode |

*Use **Redraft Hand Card** for round 2 writer single-page execution.*
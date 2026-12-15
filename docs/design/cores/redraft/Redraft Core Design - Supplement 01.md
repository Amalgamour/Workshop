# Redraft core design — Supplement 01 (private)

**Status:** **Superseded by Draft 03 body** (2026-12-15) — retained for audit; do not delete.

**Beside:** `docs/design/cores/redraft/Redraft Core Design.html` (private v1 · 2026-12-15). **Date:** 2026-12-15. **Branch:** `cursor/redraft-core-2026-12-15`. **Author:** Cursor (core designer). **Seated after:** first redraft race (hand trial); design page **not** edited for these holes—this supplement holds the lessons until the next test.

**Evidence bundle:** Writer W1 followed the seated design by hand on Clay Draft 02 and reported **14 mid-sentence line breaks** and **one broken table row**. Writer W2 independently argued for copy-forward-then-patch and admitted it never verified untouched text for drift.

---

## Entry index

| ID | Short title |
| --- | --- |
| RS01 | Hand mode is not CLI mode |
| RS02 | Note placement (whole unit) |
| RS03 | Passage markers optional in plain Markdown hand mode |
| RS04 | Move is its own note kind |
| RS05 | Final read gate on the clean draft |
| RS06 | Working draft and clean draft |

---

## RS01 — Hand mode is not CLI mode

| Field | Text |
| --- | --- |
| **Hole** | Builders assume `redraft start`, sample `pre` blocks, and the public use-test CLI checklist apply when redraft is done **by hand** before the tool exists. |
| **Evidence** | W1 hand redraft race report: followed design narrative but did not run commands; process drifted because only tool-shaped steps were visible in the design. |
| **Rule** | When **hand mode** (no `redraft` binary yet), use this cycle **on its own**—do not map steps to CLI names until the tool is running. |
| **Example** | Hand cycle: **(1)** copy draft N forward to N+1 in full; **(2)** place all review notes in the copy; **(3)** integrate notes **one at a time**, striking each when done; **(4)** reread whole draft; **(5)** add and integrate more notes if needed; **(6)** clean for hand-off; **(7)** final read per RS05 on the **clean** file (RS06). |

### Hand-mode step list (normative for race 2)

| Step | Hand action | Do not |
| --- | --- | --- |
| 1 · Copy forward | Duplicate prior draft to new filename/version; verify byte or word parity on demand | Paste from memory; empty “v2” |
| 2 · Notes in | Every review comment becomes an inline note at the anchored unit (RS02) | Notes only in chat |
| 3 · Integrate | One note → one edit → strike note | Bulk rewrite; strike before edit |
| 4 · Reread | Read entire N+1; add notes for anything missed | Stop with open notes |
| 5 · Loop | Repeat integrate → strike → reread until no OPEN notes | Skip reread |
| 6 · Clean | Produce **clean** draft per RS06 | Hand off the working file only |
| 7 · Final read | RS05 gate on clean draft only | “Looks fine” without gate |

---

## RS02 — Note placement (whole unit)

| Field | Text |
| --- | --- |
| **Hole** | Notes pasted **inside** a sentence or **inside** a table cell split units and produced 14 mid-sentence line breaks and one broken table row (W1). |
| **Evidence** | W1 race report: structural damage from in-line note blocks; table row wrapped across visual lines. |
| **Rule** | Place each note **after** the whole paragraph, **after** the whole table row as its own paragraph, or **at end of section**—never inside a sentence or cell. **Anchors are for finding, not splicing:** apply each edit to the smallest containing **paragraph** or **table row**; a unit that was **one line** in the old draft stays **one line** in the new draft unless a note explicitly changes that unit. |
| **Example** | Wrong: `The Clay of Experience treats >>> NOTE R003 ... <<< layered intelligence.` Right: full paragraph text, then blank line, then `>>> NOTE R003 | change | OPEN ...`, then integrate by editing **only** that paragraph as a block. |

---

## RS03 — Passage markers optional in plain Markdown hand mode

| Field | Text |
| --- | --- |
| **Hole** | Hand writers treat `<!-- redraft:passage id="pNNN" -->` as mandatory and spend effort on markers instead of notes. |
| **Evidence** | W1 hand work on plain Markdown; design §0 allows markers but hand race showed the **plain note block** alone carried the process. |
| **Rule** | In **plain Markdown hand mode**, passage markers are **optional**. The inline note block (id, kind, state, reviewer words, passage id in the note header if needed) is **enough** for integrate → strike → reread. Add markers when preparing for `redraft check` or tool mode later. |
| **Example** | Note after a paragraph: `>>> NOTE R008 | change | OPEN | passage=p044 | reviewer=Director` + quoted words + `<<< END NOTE R008`—no HTML comment markers required until tool audit. |

---

## RS04 — Move is its own note kind

| Field | Text |
| --- | --- |
| **Hole** | “Move this paragraph” was modeled as remove + add without linkage; reviewers lost where text went. |
| **Evidence** | W1/W2 discussion during race 1; design lists `change` · `add` · `remove` · `question` but not move semantics. |
| **Rule** | **`move`** is its own kind: **cut mark** at source (what leaves), **paste mark** at destination (what arrives), **one** note struck only after **both** sides are integrated. One note id covers the pair. |
| **Example** | `>>> NOTE R010 | move | OPEN | passage=p020` with cut at end of §2 and paste at start of §4; strike R010 only when source is cut and destination contains the moved text verbatim (or edited per reviewer words). |

---

## RS05 — Final read gate on the clean draft

| Field | Text |
| --- | --- |
| **Hole** | Hand-off happened on a draft that still read like a marked-up workbook: broken wraps, orphan lower-case line starts, multi-line table rows. |
| **Evidence** | W1: 14 mid-sentence line breaks; broken table row; notes struck but **layout** not revalidated. |
| **Rule** | Before hand-on, read the **clean** draft once with **all notes removed** (RS06). Fail the gate if any check fails—fix in the working draft, re-clean, re-read. |
| **Example** | Gate checklist (all must pass): |

### Final read checklist

| Check | Pass condition |
| --- | --- |
| Note-free | No `>>> NOTE` / `<<< END NOTE` / strike residue in clean file |
| Line starts | No line begins with a lowercase continuation **unless** it is a legitimate list item (`-`, `*`, `1.`) |
| Table rows | Every table row is **exactly one line** in source (pipe table) |
| Numbered lists | Numbering runs on without gaps or restarts mid-list |
| Note marks | No leftover cut/paste/move marks or orphan anchors |

---

## RS06 — Working draft and clean draft

| Field | Text |
| --- | --- |
| **Hole** | Single-file workflow: reviewers received struck-note history **or** a strip that hid layout bugs; `check` was equated with “delete notes.” |
| **Evidence** | W1 single-file hand-off; W2 copy-forward advice without drift check on untouched passages. |
| **Rule** | Writer keeps **two files**: **(A)** working draft with struck notes **visible**; **(B)** clean draft for readers. The clean draft is validated by **RS05**, not only by stripping notes from (A). Copy-forward (RS01 step 1) preserves untouched text; W2’s lesson is absorbed: **copy first, then patch**, and **diff mentally or mechanically** against N for any passage with no note. |
| **Example** | `clay-draft-02-v03-working.md` (notes + strikes) and `clay-draft-02-v03-clean.md` (gate-passed); never email (B) until RS05 passes on (B) alone. |

---

## Proposed design change (not applied in v1 drawing)

| ID | Proposed seat in `Redraft Core Design.html` (future redraft) |
| --- | --- |
| RS01 | New subsection **Hand mode (before tool)** with step table above |
| RS02 | Note format §: placement diagram + “one line per row” |
| RS03 | Scope table footnote: Markdown hand mode |
| RS04 | Note kind enum: add `move` |
| RS05–RS06 | New § **Clean hand-off** with checklist + two-file rule |

*Director recursive rule: holes live here until the next test seats them in the design.*
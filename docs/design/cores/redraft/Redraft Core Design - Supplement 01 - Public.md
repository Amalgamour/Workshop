# Redraft core design — Supplement 01 (public)

**Status:** **Superseded by Draft 03 public hand-out** (2026-12-15) — retained for audit; do not delete.

**Beside:** Redraft Core Design Draft 03 (public hand-out). **Date:** 2026-12-15. **Version:** public supplement 01.

Lessons from the **first hand redraft race** (before the next test). The seated design drawing is **unchanged**; this supplement holds holes found until they are seated in a later design version.

**Evidence (summary):** First hand writer followed the design by hand and reported **14 mid-sentence line breaks** and **one broken table row**. A second hand writer independently recommended **copy the draft first, then patch**, and admitted it never checked untouched text for drift.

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
| **Hole** | The design’s CLI commands, sample output, and use-test checklist read like the only path when redraft is still done **by hand**. |
| **Evidence** | First hand race report: process followed in spirit but tool-shaped steps were assumed; commands were not run. |
| **Rule** | **Hand mode** uses its **own** steps until the tool exists—do not require CLI names for a hand cycle. |
| **Example** | Copy forward → place notes → integrate one by one and strike → reread → add and integrate more notes → clean → **final read on clean draft** (RS05–RS06). |

### Hand-mode steps

| Step | Hand action | Do not |
| --- | --- | --- |
| 1 · Copy forward | Duplicate prior draft to new version; confirm copy matches prior where untouched | Paste from memory; empty “v2” |
| 2 · Notes in | Every review comment becomes an inline note at the anchored unit | Notes only in side chat |
| 3 · Integrate | One note → one edit → strike | Bulk rewrite; strike before edit |
| 4 · Reread | Read entire new draft | Stop with open notes |
| 5 · Loop | Integrate → strike → reread until no open notes | Skip reread |
| 6 · Clean | Produce clean draft (RS06) | Hand off working file only |
| 7 · Final read | RS05 on clean file only | Informal “looks fine” |

---

## RS02 — Note placement (whole unit)

| Field | Text |
| --- | --- |
| **Hole** | Notes inside sentences or table cells split text and break rows. |
| **Evidence** | First hand race: 14 mid-sentence line breaks; one broken table row. |
| **Rule** | Put each note **after** the whole paragraph, **after** the whole table row (as its own paragraph), or **at section end**—never inside a sentence or cell. Anchors locate units; edits apply to the smallest whole **paragraph** or **row**. One line in the old draft → one line in the new draft unless a note changes that unit. |
| **Example** | Wrong: note markers spliced into a sentence. Right: complete paragraph, blank line, note block, then integrate by editing the paragraph as one block. |

---

## RS03 — Passage markers optional in plain Markdown hand mode

| Field | Text |
| --- | --- |
| **Hole** | Hand writers over-invest in passage comment markers instead of notes. |
| **Evidence** | Plain Markdown hand race; inline note blocks alone carried integrate → strike → reread. |
| **Rule** | In plain Markdown **hand mode**, passage markers are **optional**. The plain note block (id, kind, state, reviewer words) is enough until tool audit. |
| **Example** | Note after paragraph with id/kind/OPEN and quoted reviewer words—no HTML comment markers required for hand integrate. |

---

## RS04 — Move is its own note kind

| Field | Text |
| --- | --- |
| **Hole** | Moves modeled as unrelated remove + add lose traceability. |
| **Evidence** | Hand race discussion; move semantics were unclear. |
| **Rule** | Kind **`move`**: cut mark at source, paste mark at destination, **one** note struck only after **both** sides are integrated. |
| **Example** | Single note id documents cut at end of section A and paste at start of section B; strike only when both are done. |

---

## RS05 — Final read gate on the clean draft

| Field | Text |
| --- | --- |
| **Hole** | Hand-off still looked like a workbook: broken wraps, bad table rows, lowercase line continuations. |
| **Evidence** | First hand race layout damage after notes were struck. |
| **Rule** | Before hand-on, read the **clean** draft once with **all notes removed** (RS06). Fail → fix in working draft → re-clean → re-read. |
| **Example** | See checklist below; all rows must pass. |

### Final read checklist

| Check | Pass condition |
| --- | --- |
| Note-free | No note open/close markers in clean file |
| Line starts | No line starts lowercase continuation unless a list item |
| Table rows | Each table row is exactly one source line |
| Numbered lists | Numbering runs on |
| Note marks | No leftover cut/paste/move marks |

---

## RS06 — Working draft and clean draft

| Field | Text |
| --- | --- |
| **Hole** | One file used for both history and reader copy; stripping notes hid layout bugs. |
| **Evidence** | First hand single-file hand-off; second hand copy-forward without drift check on untouched text. |
| **Rule** | Keep **two files**: **working** (struck notes visible) and **clean** (reader copy). Validate **clean** with RS05—not by stripping alone. Copy forward first, then patch; verify untouched passages against prior draft. |
| **Example** | `…-working` and `…-clean` pairs; send only clean after RS05 passes on clean alone. |
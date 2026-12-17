# Redraft Core Design — Draft 03 · Supplement 01 (public)

**Beside:** Redraft Core Design Draft 03 (public hand-out) and Redraft Hand Card (public). **Purpose:** Lessons from the SeqAddr competency test (hand redraft)—**not** seated in Draft 03 until a future design version. **Audience:** A model that already has Draft 03 and this page.

---

## RD03-S01 — Deleted-line check on final reread

**Lesson:** A full-document reread can still drop a closing sentence when no note asked for removal—classic memory loss at hand-off.

**Evidence:** On one paper, integration obeyed the note pack (13/14 done) yet the final section lost its closing discipline sentence; no `remove` note authorized it (SeqAddr competency test score: **LOST**).

**Rule to add:** On the **final reread** (after the last integration, before the clean file), run a **deleted-line check**: compare draft **N** to draft **N+1** line by line (or passage by passage). Every line present in **N** but missing from **N+1** must match a **STRUCK** note of kind `remove`, `change`, `replace`, `move`, or another note whose reviewer words explicitly authorize deletion of that text. If no note covers the gap, **restore** the line or add an OPEN note before hand-on.

**Amends Draft 03:** *§1b Hand redraft* (step 4 reread / step 7 final read); *§2b Two files and a final read* (new RS05 row); *§5 Check* (reinforce **LOST**); *§2c Writer return* (report deleted-line pass fail or “none”); **Redraft Hand Card** (final-read checklist + cycle).

---

## RD03-S02 — Anchor text must exist in the draft

**Lesson:** A note that quotes anchor text not in the current draft forces the writer to guess placement and weakens the audit trail.

**Evidence:** One note cited opening wording that did not appear in draft-01; the writer still integrated the intent in the Abstract, but the anchor failed the copy-forward contract (SeqAddr competency test score: note done with anchor mismatch called out).

**Rule to add:** Each note’s anchor (passage id, quoted phrase, or table-row marker) must quote text that **exists verbatim** in the **current** working draft at note placement time. **Note authors** verify every anchor against the draft before the pack is handed to the writer; **writers** refuse or escalate OPEN notes whose anchor string cannot be found.

**Amends Draft 03:** *§2 Visible, inline, strikable history* (`passage` field and placement); *§2c Writer return* (checker refuses orphan anchors); **Redraft Hand Card** (note template / reviewer duty line).

---

## RD03-S03 — Blank line after tables and code blocks

**Lesson:** A struck note block placed immediately after a pipe table or fenced code block can render as part of that structure, breaking RS05 “one row per line” hygiene.

**Evidence:** In the SeqAddr competency test, hand integration placed a struck note directly after a table without a separating break; the working file needed an explicit blank line so the note could not merge into the table.

**Rule to add:** When a struck note block follows a **table** or **code block**, insert **one blank line** (and in HTML/Markdown hand mode, ensure the note is its own paragraph) **before** the `>>> NOTE` opener so the strike cannot append to the prior layout unit. Table edits still follow RS08 (integrate rows first; all struck notes after the table, in id order)—this rule governs the **break** between the closing table/code and the first note marker.

**Amends Draft 03:** *§2 Note placement* (RS08 paragraph); *§2b Two files and a final read* (table-rows check); **Redraft Hand Card** (Tables bullet).

---

*End of supplement · three items only.*
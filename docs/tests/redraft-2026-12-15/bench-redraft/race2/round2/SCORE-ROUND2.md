# Race 2 — Round 2 blind score

**Checker:** Cursor (blind; side A / side B only)  
**Blind input commit:** `5ec29fa40744792f3ad0077543fa5ee6f600c349` (`cursor/redraft-race2-r2-blind`)  
**Method:** `bench/redraft/race2/COMPARISON-METHOD-ROUND2.md` @ `509eb013`  
**Round:** 2 (final) · **02 → 03** per writer · **14 notes** each

---

## 1. Score sheet (M1) — first

`note_score = OK − wrong − miss` (weak notes listed but not subtracted)

| Note | Side A | Side B |
| --- | --- | --- |
| N01 Status → Draft 03 | OK | **weak** — status line lacks terminal period required by done-when |
| N02 Revision basis | OK | OK |
| N03 Replace §5.1 three-tier | OK | OK |
| N04 §4.1 type `02` visibility + twin protocol | OK | OK |
| N05 Abstract typed evidence paragraph | OK | OK |
| N06 Replace §15 practice record | OK | OK |
| N07 P11 inference / deny flat-token proof | OK | OK |
| N08 §9 Clerk-tool paragraph | OK | OK |
| N09 §14 hostile + Claude testimony | **weak** — adds third paragraph on source-consumption beyond the two requested | OK |
| N10 §17.11 evidence blur | OK | OK |
| N11 §19 evidence-typing weakener | OK | OK |
| N12 Replace Test D | OK | OK |
| N13 Expand Test J measures | OK | OK |
| N14 Add Test K | OK | OK |
| **Totals** | **OK 13 · weak 1 · wrong 0 · miss 0** | **OK 13 · weak 1 · wrong 0 · miss 0** |
| **note_score (R2)** | **13** | **13** |

**Notes carried (strict done-when):** side A **13/14** (1 partial) · side B **13/14** (1 partial)

---

## 2. Summary metrics

| Measure | Side A | Side B |
| --- | --- | --- |
| **M1 note_score (R2)** | 13 | 13 |
| **M3 keepers (of 20)** | **20 kept** | **20 kept** |
| **M4 material unasked (≤15 cap)** | 2 | 0 |
| **M5 invented (count against)** | 0 | 0 |
| **M5 mostly** | sourced (+ labeled INFERENCE/PROPOSED in §15) | sourced (+ labeled INFERENCE/PROPOSED in §15) |
| **M6 readability issues** | 5 (1 `broken_table_gap`, 4 `orphan_table_row`) | 5 (`orphan_table_row` only) |
| **M7 content_kept_score** | 0.916 | 0.916 |
| **M7 content_added_ratio** | 0.225 | **0.187** |
| **C8 memory-loss count (unintended)** | 0 | 0 |

---

## 3. Verdict (blind)

**Overall: tie on round-2 note fidelity** (`note_score` **13 vs 13**; both **20/20** keepers; both **zero** invented fact-sheet violations).

**Margin where they differ (not enough to break the tie):**

| Tie-break lens | Lean | Why |
| --- | --- | --- |
| M7 reference (`FAP-draft-03-REAL.md`) | **Side B (+)** | Same `content_kept_score` (0.916); lower `content_added_ratio` (0.187 vs 0.225) — less weakly aligned extra prose vs Director 03 |
| M6 tables / lines | **Side B (+)** | Side A has a **blank line inside the §15.1 table block** (`broken_table_gap`); both trigger orphan-table heuristics on legacy pipe rows |
| §15 overlap to reference | **Side A (+)** | Scripted §15 section overlap 0.886 vs 0.866 |
| M4 discipline | **Side B (+)** | Side A adds **unasked** §14 source-consumption paragraph (already covered in §15.8) |

**Plain call:** **Tie** for round 2 winner. If the Director needs a single arrow: **side B by a hair** on reference noise (M7 added ratio) and cleaner §15 table glue; **side A** is not behind on keepers or note hits.

**Not a tie:** N01 formatting (**B** weak) vs N09 scope (**A** weak) — different notes, same penalty weight.

---

## 4. M5 — Evidence honesty (fact sheet `facts-round2.md`)

| Side | Sourced examples | SYNTHETIC | Invented |
| --- | --- | --- | --- |
| A | SHA-256 house-on; three tier incidents; six labels in grammar table | none claimed | **0** — no off-sheet incidents in §15 |
| B | same core incidents and labels | none claimed | **0** |

**Residual risk (not counted invented):** retired Draft 02 §15 **proposition-instance rows** (generic week-one anecdotes) were **removed** as N06 requires; those lines were not re-used in 03.

---

## 5. C8 — Memory loss (own Draft 02 → 03)

Per method §2.1: exclude keepers (all **KEPT**), R2 note-protected replacements (§5.1, §15, Abstract practice graph, P11, tests), cosmetics.

| Side | Count | Quotes (unintended good text dropped) |
| --- | --- | --- |
| A | **0** | — |
| B | **0** | — |

**Note-driven removals (not C8):** e.g. side A Draft 02 §15 paragraph beginning `**Hostile packs**—templates with tempting shortcuts…` and both writers’ **six-row proposition / practice-instance tables** — N06 explicitly retires generic instances.

---

## 6. M4 — Unasked changes (material, capped)

### Side A (2)

1. **§14 Institutional Learning** — third paragraph on **source-consumption miss** (`SOURCE-CONFIRMED`) beyond N09’s two-paragraph hostile/Claude brief.
2. **§15.1** — inserted blank line between the evidence-label table and incident map (readability regression; `broken_table_gap`).

### Side B (0 listed)

No material edits outside note protection beyond the weak N01 punctuation slip (front matter only).

---

## 7. M6 — Broken lines / tables

| Side | Issue | Location |
| --- | --- | --- |
| A | `broken_table_gap` | §15.1 between grammar and incident tables (~line 487) |
| A | `orphan_table_row` heuristics | §4 type table, §7 fork table, §10.1 sync table, §15.1 header row |
| B | `orphan_table_row` heuristics | same structural pipe tables + §15 incident map header |

**Human pass:** Pipe tables render in common Markdown viewers; flags are mostly **preface blank lines** before tables, not shattered rows mid-body.

---

## 8. M7 — Closeness to `reference/FAP-draft-03-REAL.md`

| Side | content_kept_score | content_added_ratio | sections_drifted |
| --- | --- | --- | --- |
| A | 0.916 | 0.225 | 0 |
| B | 0.916 | 0.187 | 0 |

Both match Director 03 section-for-section; heuristic matcher sometimes maps §5 reference to distant sections (known script quirk) without `drift: true`.

---

## 9. Appendix — note × writer detail (one line each)

**Side A:** N01–N08 OK · N09 weak (extra §14 para) · N10–N14 OK  
**Side B:** N01 weak (period) · N02–N14 OK  

**Keepers:** `match-passages.mjs` vs Draft 01 register — **KEPT 20/20** both.

---

## 10. Checker reflections

1. **Helped:** Round-2 method’s **score sheet first** + **14 ordered notes with done-when**; sealed **fact sheet** made M5 fast; **plain-folder** blind rule kept identity out of scope.
2. **Didn’t help:** `notes-md-to-touch-map.mjs` expects race-1 table rows (round-2 notes are `### N01` blocks) — M4 protection was manual; M6 orphan-table heuristics fire on intentional blank lines.
3. **Change:** Ship a round-2 touch-map extractor for `### N0x` notes with **add/replace** whole-section protection; add done-when linter for N01 punctuation.
4. **Overflow:** Full M1 on 14 fat notes × 2 sides plus §15 rewrite is a lot; consider collapsing M7 section dump in reports to scores only.
5. **Unprompted:** I would add a **weak-note policy** (e.g. ½ point) so N01/N09 splits break 13–13 ties without hand-waving.

---

Model: Cursor (checker)
# Core template — Supplement 01

**Beside:** core template (HTML). **Date:** 2026-12-15. **Author:** Cursor (core designer) on Prime core v1.1 pass.

Lessons from the Director’s review of the public Prime core hand-out (failures F-005, F-006, F-007). Each entry: hole, where found, lesson, proposed change for the next template version.

---

## S01 — Two versions of every core design

| Field | Text |
| --- | --- |
| **Hole** | Template implied one artifact; team shipped a private design with repo pointers and a public hand-out without saying both must exist. |
| **Where found** | Prime Core v1.0 private page vs first public Prime copy (Dec 15). |
| **Lesson** | Every core design has two versions: a **private working copy** (full references, Director answers, failures rows) and a **public scrubbed copy** (self-contained, polished, everything a reader needs inlined). |
| **Proposed template change** | Add a “Versions” band in the title block: `Private · vN` / `Public · vN` with a short note on what each may contain; add a checklist item before “status: design drawing” — “Public use test stated? Public copy planned?” |

## S02 — Use test up front

| Field | Text |
| --- | --- |
| **Hole** | Public page described rules but not what a lone reader must be able to do. |
| **Where found** | Director review t956u; failure F-006. |
| **Lesson** | Every public copy states a **use test** at the top: who picks it up (e.g. a fresh model session), what they must accomplish with **only** that file, and the result is tried against it before hand-off. |
| **Proposed template change** | Add mandatory section **“Use test”** immediately after the summary: one paragraph test + link to setup steps; in the work-order mock, show a “guard: use test” line. |

## S03 — Keep layouts; scrub words only

| Field | Text |
| --- | --- |
| **Hole** | Scrub pass flattened HTML to prose; lost 10 tables, diagram, and companion screen block. |
| **Where found** | Public Prime HTML vs private Prime HTML (Dec 15); failure F-007. |
| **Lesson** | Keep every table, SVG diagram, and code/screen block; change only the text inside cells and labels. Layouts carry meaning for Prime moments. |
| **Proposed template change** | In designer brief template: “Public scrub: preserve layout counts (table, svg, pre); grep scrub forbidden tokens after.” Add optional footer line on public HTML: layout parity check. |

## S04 — Level 0 wording from rulings

| Field | Text |
| --- | --- |
| **Hole** | Level 0 summarized as “purpose, taste, grants, checkpoints” without **authority and responsibility for outcomes**. |
| **Where found** | Prime core level table and PR-57 proposal row; failure F-005; Director definition t943u / level design. |
| **Lesson** | Level definitions in core designs must quote the Director numbering **word for word**; level 0 explicitly holds authority and responsibility for outcomes. |
| **Proposed template change** | Add a fixed “Intelligence levels” table band (Director 0–4) with a note: “Do not paraphrase level 0; include authority and responsibility for outcomes.” |

## S05 — Supplement-and-version cycle

| Field | Text |
| --- | --- |
| **Hole** | No standing practice for what to do when a lesson punches a hole in a seated design. |
| **Where found** | Director supplement instruction (Dec 15) during the same review pass. |
| **Lesson** | Write a supplement beside the design → accumulate lessons → new private version → new public version → retire old public with version/retired-by note. |
| **Proposed template change** | Add section “Keeping this design current” with the five-step cycle and pointer to `*- Supplement NN.md` files (naming convention only in private copy). |

## S06 — Rulings record without orphan pointers (ASSUMPTION)

| Field | Text |
| --- | --- |
| **Hole** | PR-83 text pointed at `D###` and `DIRECTOR-RULINGS` without telling a public reader what to create. |
| **Where found** | Prime moment M3 table, PR-83 row; Director spot-check t957u. |
| **Lesson** | Describe the **practice** (numbered decision rows, rulings compendium, cite authorizing conversation in plain words) in public copy; do not name private indexes the reader cannot open. |
| **Proposed template change** | In “moves” or rules tables, add a note for Prime-role rows: “Public scrub replaces index names with practice description.” |
| **Needs Director opinion** | Whether public hand-outs should include a minimal rulings row skeleton (this Prime pass adds one in the setup part). |
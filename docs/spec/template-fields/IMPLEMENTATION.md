# DRAFT — Implementation plan as future wf packs

**DRAFT. Not seated. No pack here is issued.** Lab 90.50.10.0706.05.03. Cite keys: DESIGN.md §0.
Each pack below is a seed for Prima. Page hints and grant hints are guesses, marked `7` where they depend on an open question. Every pack is wf-issued, one worker per page, and checked by someone who is not the builder (KD §4; axiom 9).

Order: first seat the design and the return work template as a SeqAddr page. Then migrate the kit files, then grants, then face 00 (TF Q6; pack w11).

| # | Pack (seed) | Page hint | Grant hint | Task seeds | Waits on |
|---|---|---|---|---|---|
| P1 | **Seat this design** as the templates band's plan | the band's NN01 master page, once Q9 names the band (`7`) | `docs/spec/template-fields/` (move from DRAFT to the seated text only on a person's yes) | resolve Q9, Q10 and Q11; check it against 0706's check report; record Matthew's yes on face 04 | this lab checked; Q9 |
| P2 | **Return work template page** | first job page of the templates band (`7`) | that page's faces through wf only; `tests/page_<page>.rs` | write face 02 cards and face 04 whys for v4 return; a test that prints the return from the page and diffs it with `templates/v4/return.txt`, which must be equal | P1 |
| P3 | **Compute-filled return fields** | the wf page that owns returns (0404 holds template code today; PACK.md "Why this lab") | `src/cmd.rs`, `src/render.rs`, its own test | fill `pack`, `return-commit` and `changed-files` from wf; refuse a typed value in a compute-owned card (Q4) | P2; 0404 free |
| P4 | **Render from the page** | same wf page as P3 | `src/render.rs`, its own test | print v4 from the seated page; keep `templates/vN/` bytes unchanged; old packs still verify | P2, P3; a pin move so workers run it |
| P5 | **Pack template page** | templates band (`7`) | page faces; test | cards for WORKED-PACK.md; `template-seat` and `return-template` cards | P2 |
| P6 | **v5 as a reseat** | the return template page | page faces; test | climb 05.CC from the v4 seat; trial; reseat only on a yes (R24) | 0404.05.03 closed; Matthew's yes on why-first |
| P7 | **Migrate older kit versions** | the return and pack template pages | page faces; test | record v1, v2 and v3 as earlier lineage steps (Q14) | P4 |
| P8 | **Grant template page** | templates band (`7`) | page faces; `src/cmd.rs` (`grant`); test | cards for WORKED-GRANT.md; `grant-ask` as a return `need` | P4 |
| P9 | **Face 00 registry template page** | templates band (`7`) | page faces; test | cards for WORKED-FACE00.md | F9 ruled; R36 field split named |
| P10 | **Show command** (a view only) | wf page that owns board and status views | `src/` view code; test | PRESENT.md steps 1-5 against a page; under construction (t643u) | P2 |

Not in any seed: a sidecar store, a new id scheme, a new page type without a ruling, or a change to v1-v5 bytes (FORK-CHECK.md).

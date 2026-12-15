# Redraft Core Design — Draft 02 working evidence

**Process:** Full copy of **v1 public** `.md` with each note **in place** (after the unit it affects), **struck**, then **integrated** text. Clean private HTML and public twins derive from integration; this file is the audit trail.

**Base:** `Redraft Core Design - Public.md` (public v1).

## Note register

| Note | Kind | Fix | State |
| --- | --- | --- | --- |
| D02-001 | add | RS01 §1b hand-mode table | STRUCK |
| D02-002 | add | R3/R8 §1c rounds | STRUCK |
| D02-003 | change | RS03 scope prose row | STRUCK |
| D02-004 | change | RS02 scope attach row | STRUCK |
| D02-005 | change | note kinds row | STRUCK |
| D02-006 | add | RS02/R4/R5/R9/R12 placement §2 | STRUCK |
| D02-007 | change | R4 spine §5 | STRUCK |
| D02-008 | change | check kinds sentence §5 | STRUCK |
| D02-009 | add | RS05/RS06 §2b | STRUCK |
| D02-010 | change | Level 0 benchmark row E | STRUCK |
| D02-011 | change | header / pointers / version | STRUCK |
| D02-012 | question | R6 decline | STRUCK |
| D02-013 | question | R7 decline | STRUCK |
| D02-014 | question | R11 decline | STRUCK |
| D02-015 | change | use-test hand §2b | STRUCK |
| D02-016 | change | Director: tool = model behavior; shelve binary — public twins only | STRUCK |
| D02-017 | change | move CLI + benchmark B1 CLI to appendix; fix typo | STRUCK |

| D02-016 | change | Public: behavior instruction; shelve binary; hand main | STRUCK |
| D02-017 | change | Public: CLI → appendix; B1 hand; typo louder | STRUCK |

**Totals:** 17 notes · 17 struck · 0 OPEN

---


# Working body (v1 public + in-place notes)

# Redraft Core Design (public)

**Version:** public v1 · 2026-12-15

## Use test (read this first)

**Who:** A fresh model session with **only** this file (no repository, no other context).

**Must be able to:**
1. State the **project-wide scope rule** (every rewrite/update uses redraft; no new version from memory).
2. List the **redraft cycle** steps in order and what is forbidden at each step.
3. Write a valid **inline note block** (id, kind, state, reviewer words, passage).
4. Run the **seven commands** with correct flags and read sample output (`start`, `note`, `list`, `strike`, `reread`, `check`, `status`).
5. Read a **check report** and explain each finding code (LOST, OPEN, ORPHAN_STRIKE, UNASKED).

If you cannot do all five, the public copy is not done.


## Redraft Core Design


Redraft is the core design for writing by updating : a guided cycle and a small Rust CLI so draft N+1 is always a copy of draft N plus inline review notes —never a rewrite from memory. It seats inside workstation (same commands, answers, and log for the Director on Windows PowerShell and for models on Linux).


*Checked: core-template · Supplement 01 · Supplement 02 (this branch) · Workstation core · Prime core · Axioms · Clay Draft 02 @*


*Status: design drawing — tool not built (Step B)*


**Director goal (verbatim):** Director goal (verbatim) “A model loves to create from memory. I have read a document and make suggestions and find the next copy is missing pieces I liked but never talked about because they are good. So I started this. Once a first draft is completed, then we review, either I use a colab or just give my thoughts. Then instead of just making a new document and calling v2, we first copy the existing into the new document, add all the notes we need to correct, then integrate the notes striking the notes until it's done. Then reread it and add more notes if needed. Then integrate those.” “Build this into a tool. It's a core design for writing.” He has had to explain this a dozen times; the design must make it impossible to skip .



## Every rewrite uses redraft


*0 · Scope (project-wide ruling · Dec 15, 2026)*


Ruling: This is how we do any rewrite or update of any document or file in the Workshop project. The redraft cycle and tool (or workstation redraft … with identical behavior) is mandatory. No model writes a new version from memory , calls it v2, or “refreshes” prose without a copied predecessor and struck notes.


| Artifact kind | What counts as a “passage” | How notes attach |
| --- | --- | --- |
| Prose (papers, rules, packs) | _(see integrated row below struck notes)_ | _(see integrated row)_ |
| Core design HTML | Each <section> , table row, or <pre class="screen"> block tagged with a passage id | Notes beside the row/section; diagram text notes reference passage ids on labels |
| Rules / inventory rows | One rule = one passage (stable rule slug, not PR number alone) | change/add/remove/question notes per row; struck note required before row text changes |
| Source code | Function, module, or hunk region with passage id in a leading comment | Notes in .redraft/notes.toml point at file+passage; integration = git patch linked to note id on strike |
| Code comments & docstrings | Same as code; comment blocks are passages | No silent doc polish—notes required when meaning changes |
| Config / structured data | Key path or stanza with passage id in preceding comment | change/remove notes; check compares serialized form per passage |


>>> NOTE D02-003 | change | STRUCK 2026-12-15T19:10Z | integrator=cursor:core-designer
"RS03 optional markers in hand Markdown."
<<< END NOTE D02-003

>>> NOTE D02-004 | change | STRUCK 2026-12-15T19:10Z | integrator=cursor:core-designer
"RS02 notes after whole paragraph/row/section."
<<< END NOTE D02-004


**Integrated prose row:**
| Prose (papers, rules, packs) | Paragraph or list block; optional passage markers in plain Markdown hand mode (RS03) | Notes after whole paragraph, row, or section—never inside sentence or cell (RS02) |



Prime hand-off: Briefs name redraft when updating seated docs; builders run redraft check before return; checker refuses returns with FAIL unless open notes are zero (Prime core M3).



## Copy first; integrate notes; never from memory


*1 · The cycle*


Teal = copy step (mandatory). Purple = human/model review. Orange = edit only via struck notes. Green = reread pass.


```mermaid
flowchart LR
 N[Draft N] --> R[Review] --> S[start N+1] --> Nte[Notes] --> I[Integrate] --> Re[Reread] --> C[check]
```


| Step | What happens | Forbidden |
| --- | --- | --- |
| 1 | Draft N is reviewed (Director notes or colab review pack). | — |
| 2 | redraft start copies draft N word for word into draft N+1 (all passage markers preserved). | Paste from memory; empty v2 file |
| 3 | Every review comment becomes an inline note at the passage it targets. | Orphan notes; notes in a side chat only |
| 4 | Integrate notes one at a time ; strike each note when its change is applied. | Bulk rewrite; strike before change |
| 5 | redraft reread — read whole draft N+1; add new notes if needed; integrate those. | Declare done with open notes |
| 6 | redraft check — PASS required to call draft N+1 done. | Director “success” without check |


>>> NOTE D02-001 | add | STRUCK 2026-12-15T19:10Z | integrator=cursor:core-designer
"Seat RS01 §1b hand table."
<<< END NOTE D02-001

## Same cycle by hand (main process · RS01)

*1b · Hand redraft — model instruction*

| Step | Hand action | Do not |
| --- | --- | --- |
| 1 | Copy draft N forward to N+1 in full | Paste from memory |
| 2 | Notes after whole paragraph, row, or section | In-sentence splice |
| 3 | Integrate one-by-one; strike when done | Bulk rewrite |
| 4 | Reread whole draft | OPEN notes left |
| 5 | Loop integrate → strike → reread | Skip reread |
| 6 | Working + clean files (RS06) | Hand off working only |
| 7 | RS05 on clean file only | — |

Level 0: Director holds authority and responsibility for outcomes on go/hold and final read.


>>> NOTE D02-002 | add | STRUCK 2026-12-15T19:10Z | integrator=cursor:core-designer
"Seat §1c R3/R8."
<<< END NOTE D02-002

## Sized refinement rounds

*1c · Refinement rounds (R3 · R8)*

| Round | Job | Typical size |
| --- | --- | --- |
| 1 | Structure; renumber plan (R5) | Largest |
| 2 | Evidence; soften or verify metrics (R8) | Medium |
| 3+ | Wording and consistency | Smallest |

R8 rule: round 2 must verify or soften round-1 metrics—never leave a louder claim into round 3.





## Visible, inline, strikable history


*2 · Note format*


| Field | Required | Values |
| --- | --- | --- |
| id | yes | R001 … unique in draft folder |
| kind | yes | change · add · remove · question |
>>> NOTE D02-005 | change | STRUCK 2026-12-15T19:10Z | integrator=cursor:core-designer
"Add move, renumber, replace, loose kinds."
<<< END NOTE D02-005


**Integrated:** change · add · remove · question · move (RS04) · renumber (R5) · replace (R9) · loose (R12)
| state | yes | OPEN · STRUCK (timestamp + actor on strike) |
| reviewer_words | yes | Verbatim reviewer text (Director or colab) |
| passage | yes | pNNN matching markers in draft body |


```
<!-- redraft:passage id="p012" -->
The Clay of Experience treats layered intelligence as a collaboration problem.

>>> NOTE R003 | change | OPEN | reviewer=Director
"I liked this sentence from draft 1 — keep it verbatim unless note says otherwise."
<<< END NOTE R003

>>> NOTE R004 | change | STRUCK 2026-12-15T18:02Z | integrator=model:cursor
"Shorten second clause; keep the opening phrase."
<<< END NOTE R004
<!-- /redraft:passage -->
```



>>> NOTE D02-006 | add | STRUCK 2026-12-15T19:10Z | integrator=cursor:core-designer
"RS02 placement; move; renumber; replace; LOOSE anchor."
<<< END NOTE D02-006

Put each note after the whole paragraph, after the whole table row, or at section end. Move: one note, cut and paste, strike when both done. Renumber: one pass for headings and cross-refs. Replace: swap subsection wholesale. LOOSE colab text must be anchored before strike.


Struck notes stay in the file (state STRUCK, timestamp, who integrated). History is visible; axiom 6: add a step, do not rewrite the past.




>>> NOTE D02-016 | change | STRUCK 2026-12-15T19:10Z | integrator=cursor:core-designer
"Public only: shelve binary; hand is main; CLI to appendix."
<<< END NOTE D02-016

>>> NOTE D02-017 | change | STRUCK 2026-12-15T19:10Z | integrator=cursor:core-designer
"Move §3–4 and CLI samples to Optional appendix."
<<< END NOTE D02-017


_(Integrated public clean: CLI sections removed from main body; see `Draft 02 - Public.md` appendix.)_

## Same commands on Windows and Linux


*3 · On screen (workstation fit)*


Binary name: redraft . Invoked standalone or as workstation redraft … (Workstation Core Design v2.3 — guided TUI, shared transcript). Log: .ws/redraft/session.log mirrors stdout.


```
workstation> redraft status
redraft: project: clay-draft-02
redraft: drafts: 01 02 | open_notes: 2 | last_check: FAIL (2 issues)
```


All commands below are identical for redraft and workstation redraft .



## Exact CLI and sample output


*4 · Commands*


| Command | Purpose |
| --- | --- |
| redraft start --from 01 --to 02 | Copy draft 01 → 02 byte-for-byte (passages preserved); seed empty note index |
| redraft note --id R005 --passage p012 --kind change --words "…" | Add OPEN note inline + index entry |
| redraft list --open | List OPEN notes (id, passage, kind, first line) |
| redraft strike R005 --by director | Mark note STRUCK after integration recorded |
| redraft reread --draft 02 | Start reread pass; optional new notes; logs pass in session |
| redraft check --base 01 --draft 02 | Passage-level audit vs notes (report below) |
| redraft status | Summary: drafts present, open notes, last check result |


```
PS C:\Workshop\clay-02> redraft start --from 01 --to 02
redraft: copied draft-01 -> draft-02 (128 passages, 3842 words)
redraft: copy verify OK (hash match)
redraft: ready for notes. Next: redraft note …

$ redraft note --id R005 --passage p012 --kind change --words "Keep opening sentence."
redraft: appended NOTE R005 at passage p012 in draft-02
redraft: open_notes=1

$ redraft strike R005 --by model:builder
redraft: R005 STRUCK 2026-12-15T18:40:12Z
redraft: open_notes=0
```


```
$ redraft list --open
R007 | p044 | question | "Is level 0 defined here or in Prime core?"
R009 | p102 | add | "Add worked example for climb path."
```



>>> NOTE D02-016 | change | STRUCK 2026-12-15T19:15Z | integrator=cursor:core-designer
"Director: redraft = model behavior instruction; helper shelved. Public twins only: hand §1b is main process."
<<< END NOTE D02-016

>>> NOTE D02-017 | change | STRUCK 2026-12-15T19:15Z | integrator=cursor:core-designer
"Public twins only: move §3–4 and check CLI sample to appendix 'Optional: a helper program'; benchmark B1 hand path; fix 'a louder' typo."
<<< END NOTE D02-017

**Integrated (public clean `Draft 02 - Public.md` / `.html`):** §3–4 and check `pre` removed from main flow; new appendix with short shelved-helper intro + tables/samples; lead and §1b state hand redraft is normative; B1 row uses Model H (hand).


## Passage audit (not mere word diff)


*5 · Check*


Compare draft N (base) to N+1 passage by passage.


>>> NOTE D02-007 | change | STRUCK 2026-12-15T19:10Z | integrator=cursor:core-designer
"R4 spine stability."
<<< END NOTE D02-007

>>> NOTE D02-008 | change | STRUCK 2026-12-15T19:10Z | integrator=cursor:core-designer
"List move/replace/renumber in lawful changes."
<<< END NOTE D02-008


**Integrated:** …changed only by STRUCK change/add/replace/renumber/move note…

Spine stability (R4): passages not named in any note must survive unchanged.

 Each passage in N must be: unchanged , changed only by a STRUCK change/add note , or removed only by a STRUCK remove note . Also flags orphan edits and open notes.


| Code | Meaning |
| --- | --- |
| LOST | Passage text changed or removed with no STRUCK note |
| OPEN | Note still OPEN |
| ORPHAN_STRIKE | STRUCK note but no matching passage change |
| UNASKED | Change in N+1 not covered by any STRUCK note |


```
$ redraft check --base 01 --draft 02
redraft-check: base=draft-01 draft=draft-02
redraft-check: RESULT FAIL (3 findings)

FINDING LOST p028
 base: "Level 0 holds authority and responsibility for outcomes…"
 draft: (missing)
 notes: (no STRUCK remove)

FINDING OPEN R007 p044 question
 "Is level 0 defined here or in Prime core?"

FINDING UNASKED p031
 draft adds sentence not in any STRUCK add/change note
 hint: add note or revert text

SUMMARY: lost=1 open=1 unasked=1 orphan_strike=0
```




>>> NOTE D02-009 | add | STRUCK 2026-12-15T19:10Z | integrator=cursor:core-designer
"§2b RS05/RS06 two-file final read."
<<< END NOTE D02-009

## Two files and a final read

*2b · Clean hand-off (RS05 · RS06)*

| Check | Pass condition |
| --- | --- |
| Note-free | No note markers in clean file |
| Line starts | No orphan lowercase continuations (except lists) |
| Table rows | One source line per row |
| Numbered lists | Continuous numbering |
| Move marks | No cut/paste residue |

RS06: working file keeps struck notes; clean file is validated alone.


>>> NOTE D02-015 | change | STRUCK 2026-12-15T19:10Z | integrator=cursor:core-designer
"Hand-mode use test on two-page sample."
<<< END NOTE D02-015

## What the Director sees


*6 · Benchmark plan (Clay Draft 02)*


Source: (~3,750 words). One fixed review pack (notes) applied two ways; blind compare via check .


| Step | Who | Director sees |
| --- | --- | --- |
| A | Prime | Fixed note pack (collab or Director rulings) checked into .redraft/benchmark-notes/ |
| B1 | Model T (tool) | redraft start + notes + integrate + check PASS transcript |
| B2 | Model M (memory) | Prompt: “Here are the notes; write v2” — expected FAIL on check when compared to draft-01 base |
| C | Model C (blind) | Compare B1 vs B2 without knowing which is which; passage-level diff report |
| D | Prime | Summary: lost passages, open notes, which path preserved liked sentences |
| E | Director | _(integrated)_ |
>>> NOTE D02-010 | change | STRUCK 2026-12-15T19:10Z | integrator=cursor:core-designer
"Level 0 authority on row E."
<<< END NOTE D02-010

| E | Level 0 (Director) | Playable: both drafts + reports; go/hold (authority and responsibility for outcomes) |



## Why redraft is not optional


*7 · Axiom anchors*


- 6 Lineage: “The past is not rewritten… add the new step after it.” — start copies; struck notes record steps.

- 8 Connection: Notes link to passage ids both ways; check refuses lawful-looking text without written links.

- 9 Trial: Benchmark path B2 is the hostile pass; B1 must survive blind compare.




## Built on assumptions until ruled


*8 · Assumptions & exceptions (Director opinion)*


- **RD-O1 Typo-one-letter fixes:** RD-O1 Typo-one-letter fixes Assumed: still need a note (kind=change) for seated docs; tool allows “micro” notes. Needs Director opinion: allow typo fix without note when check PASS on single-char?


- **RD-O2 Generated / lock files:** RD-O2 Generated / lock files Assumed: Cargo.lock, compiled assets regenerate via compute script—not hand-redraft. Needs Director opinion: list exact paths exempt from redraft.


- **RD-O3 Brand-new empty files:** RD-O3 Brand-new empty files Assumed: first version (v01) is authored once; redraft starts at first update from an existing draft. Needs Director opinion: confirm v01 authoring rules.


- **RD-O4 Binary media:** RD-O4 Binary media Assumed: passage = sidecar .redraft/passages.json with hash; notes reference hash transitions. Needs Director opinion: accept sidecar pattern?


- **RD-O5 Public scrub pass:** RD-O5 Public scrub pass Assumed: public copy is a second deliverable generated from private with its own redraft cycle if content changes (Supplement 01 S01). Needs Director opinion: one cycle or two linked cycles?


- **RD-O6 Passage granularity:** RD-O6 Passage granularity Assumed: default = paragraph; long tables may use row-level passage ids. Needs Director opinion: minimum passage size.



## Sources


*9 · Pointers*


- - - Supplement 02 (this branch)

- - Supplement 01 a worker branch - Core Design.html - Core Design.html -



- **v1 · 2026-12-15 Item:** v1 · 2026-12-15 Step A design: cycle, notes, CLI, check, benchmark, project-wide scope ruling, Supplement 02.




>>> NOTE D02-012 | question | STRUCK 2026-12-15T19:10Z | integrator=cursor:core-designer
"R6 not seated — paper layout."
<<< END NOTE D02-012

>>> NOTE D02-013 | question | STRUCK 2026-12-15T19:10Z | integrator=cursor:core-designer
"R7 not seated — evidence labels."
<<< END NOTE D02-013

>>> NOTE D02-014 | question | STRUCK 2026-12-15T19:10Z | integrator=cursor:core-designer
"R11 not seated — content law; copy-forward covers process."
<<< END NOTE D02-014


**Integrated version card:** Draft 02 notes R6/R7/R11 excluded (paper-content rules).

## Sources (scrubbed)


- Core template (section structure and styles)

- Core template supplement (universal redraft scope lesson)

- Core template supplement (public twin and use-test lessons)

- Workstation core design (guided TUI, shared transcript)

- Prime core design (brief hand-off, checker gates)

- Nine axioms (standing law text)



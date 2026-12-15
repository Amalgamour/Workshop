# Redraft Core Design (public)

**Version:** public Draft 03 · 2026-12-15

## Use test (read this first)

**Who:** A fresh model session with **only** this file (no repository, no other context).

**Must be able to:**
1. State the **project-wide scope rule** and that **hand redraft (§1b)** is normative (helper program optional).
2. List **hand-mode** steps on a **two-page sample**: copy forward, notes after whole units (including list blocks), integrate and strike, reread, working + clean files, **RS05 final read** on clean only (including stale cross-ref search).
3. Write a valid **inline note block** (id, kind, state, optional `apply:`, reviewer words; kinds include collision, replace).
4. Describe **writer return**: RS05 pass/fail per row, stale-xref list, scripts disclosed (RS14–RS15).
5. Explain **LOST / OPEN / ORPHAN_STRIKE / UNASKED** and **spine stability (R4)**; name race stop-rule outcomes at a high level.

If you cannot do all five, the public copy is not done.


## Redraft Core Design


Redraft is the core design for **writing by updating**: an **instruction for how a model behaves** so draft N+1 is always a **copy** of draft N plus **inline review notes**—never a rewrite from memory. The normative path is **hand redraft (§1b)**.


*Checked: core-template · Workstation · Prime · Axioms · Redraft hand card*


*Status: seated design — hand redraft normative*


**Director goal (verbatim):** Director goal (verbatim) “A model loves to create from memory. I have read a document and make suggestions and find the next copy is missing pieces I liked but never talked about because they are good. So I started this. Once a first draft is completed, then we review, either I use a colab or just give my thoughts. Then instead of just making a new document and calling v2, we first copy the existing into the new document, add all the notes we need to correct, then integrate the notes striking the notes until it's done. Then reread it and add more notes if needed. Then integrate those.” “Build this into a tool. It's a core design for writing.” He has had to explain this a dozen times; the design must make it impossible to skip .



## Standalone hand-out · Draft 03


*Use test*


A fresh model session with only this page, the Markdown twin, and the Hand Card must pass all five checks—including hand mode on a two-page draft with RS05 on the clean copy; the appendix helper is optional.



## Every rewrite uses redraft


*0 · Scope (project-wide ruling · Dec 15, 2026)*


Ruling: This is how we do any rewrite or update of any document or file in the Workshop project. The redraft cycle and tool (or workstation redraft … with identical behavior) is mandatory. No model writes a new version from memory , calls it v2, or “refreshes” prose without a copied predecessor and struck notes.


| Artifact kind | What counts as a “passage” | How notes attach |
| --- | --- | --- |
| Prose (papers, rules, packs) | Paragraph or list block; optional <!-- redraft:passage id="pNNN" --> markers in plain Markdown hand mode (RS03) | Inline note blocks immediately after the whole paragraph, row, or section—never inside a sentence or cell (RS02) |
| Core design HTML | Each <section> , table row, or <pre class="screen"> block tagged with a passage id | Notes beside the row/section; diagram text notes reference passage ids on labels |
| Rules / inventory rows | One rule = one passage (stable rule slug, not PR number alone) | change/add/remove/question notes per row; struck note required before row text changes |
| Source code | Function, module, or hunk region with passage id in a leading comment | Notes in .redraft/notes.toml point at file+passage; integration = git patch linked to note id on strike |
| Code comments & docstrings | Same as code; comment blocks are passages | No silent doc polish—notes required when meaning changes |
| Config / structured data | Key path or stanza with passage id in preceding comment | change/remove notes; check compares serialized form per passage |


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



## Hand redraft (main process)


*1b · Hand redraft (main process · RS01)*


This is the main process . Follow the table below on every update. The optional appendix describes a shelved helper program; you do not need it to comply.


| Step | Hand action | Do not |
| --- | --- | --- |
| 1 | Copy draft N forward to N+1 in full (byte or word parity on demand) | Paste from memory; empty “v2” |
| 2 | Place every review note after its whole paragraph, list item block , table row, or section end (RS07) | Notes inside bullets; in-sentence splice |
| 3 | Integrate notes one at a time; strike each when done | Bulk rewrite; strike before edit |
| 4 | Reread entire N+1; add notes for misses, repetition, breakage | Stop with open notes |
| 5 | Loop integrate → strike → reread until no OPEN notes | Skip reread |
| 6 | Produce working file (struck notes visible) and clean file (RS06) | Hand off working copy as reader copy |
| 7 | Run §2b final-read gate on the clean file only (RS05) | “Looks fine” without gate |


Level 0: The Director holds authority and responsibility for outcomes on go/hold and on whether hand-off passes the final read.



## Sized passes when a document needs several reviews


*1c · Refinement rounds (R3 · R8)*


Long papers (e.g. FAP refinement) shrink each round. Name the round goal in the brief so notes stay on-scope.


| Round | Job | Typical size |
| --- | --- | --- |
| 1 | Structure: new sections, role definitions, renumber plan (R5) | Largest growth |
| 2 | Evidence and claim strength: verify metrics, soften overclaim (R8), expand proof blocks | Medium |
| 3+ | Wording and consistency: repetition, cross-refs, capitalization—no new section numbers unless noted | Smallest edits |


R8 rule: If round 1 states a metric or comparative cost claim, round 2 must verify with source or soften the claim in a struck note—never leave a louder claim unchallenged into round 3.



## Visible, inline, strikable history


*2 · Note format*


| Field | Required | Values |
| --- | --- | --- |
| id | yes | R001 … unique in draft folder |
| kind | yes | change · add · remove · question · move (RS04) · renumber (R5) · replace (R9, not replace-whole —RS13) · loose (R12) · collision (RS12) |
| apply | when needed | apply: N integration order (RS09)—renumber before cites; definitions before uses |
| state | yes | OPEN · STRUCK (timestamp + actor on strike) |
| reviewer_words | yes | Verbatim reviewer text (Director or colab); include wording: exact when cross-section (RS11) |
| passage | yes | pNNN matching markers in draft body |


Put each note after the whole paragraph, after the whole list item block, after the whole table row (as its own paragraph), or at section end —never inside a sentence, list item, or table cell. RS07: when the anchor is mid-paragraph, edit and strike the whole paragraph as one unit; same for list items —never strike a note inside a bullet (race 2 lesson e). RS08: integrate all table edits, then place all struck note blocks after the table’s last row, in note-id order.


Move (RS04): one move note documents cut at source and paste at destination; strike only when both sides are integrated. Renumber (R5): one note lists downstream heading/section shifts and every numbered cross-reference fix in a single pass. Replace (R9/RS13): swap a wrong subsection wholesale—kind replace only. Collision (RS12): one note names which note id wins when two notes conflict.


LOOSE colab tone (R12): reviewers may phrase a note loosely in chat; before integration it becomes a passage-anchored note (no orphan LOOSE at strike time).


Sourced facts (RS10): notes must supply facts or a fact sheet; otherwise writer labels SYNTHETIC —never invent evidence. Cross-section claims (RS11): state wording: exact or wording: may paraphrase .


Integrate OPEN notes in reviewer order: renumber before notes citing new section numbers; definitions before uses ; structural add / replace before dependent change . Use the apply: N field when the pack is numbered.


When a note asks to spread N items over M subsections , the note (or review pack) must include an item → subsection map and a per-subsection length (words or bullets)—not “distribute evenly.”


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


Struck notes stay in the file (state STRUCK, timestamp, who integrated). History is visible; axiom 6: add a step, do not rewrite the past.



## Passage audit (not mere word diff)


*5 · Check*


Compare draft N (base) to N+1 passage by passage. Each passage in N must be: unchanged , changed only by a STRUCK change/add/replace/renumber/move note , or removed only by a STRUCK remove note . Also flags orphan edits and open notes.


Spine stability (R4): Passages never named in any review note must survive unchanged—good text the reviewer did not mention is not “free to rewrite.” Hand mode and tool mode share this rule; LOST/UNASKED cover silent drift.


| Code | Meaning |
| --- | --- |
| LOST | Passage text changed or removed with no STRUCK note |
| OPEN | Note still OPEN |
| ORPHAN_STRIKE | STRUCK note but no matching passage change |
| UNASKED | Change in N+1 not covered by any STRUCK note |



## What the Director sees


*6 · Benchmark plan (Clay Draft 02)*


Source: (~3,750 words). One fixed review pack (notes) applied two ways; blind compare via check .


| Step | Who | Director sees |
| --- | --- | --- |
| A | Prime | Fixed note pack (collab or Director rulings) checked into .redraft/benchmark-notes/ |
| B1 | Model H (hand + design) | Race 2: copy-forward + notes + RS05; tied notes 13/14; 0 memory loss; 0 invented facts; 0 UNASKED vs plain writer 2 |
| B2 | Model P (plain) | Same note pack without redraft discipline—higher UNASKED / noise in race 2 blind round |
| C | Model C (blind) | Compare B1 vs B2 without knowing which is which; passage-level diff report |
| D | Prime | Summary: lost passages, open notes, which path preserved liked sentences |
| E | Level 0 (Director) | Playable: both drafts + check reports + Prime summary; go/hold on seating redraft (authority and responsibility for outcomes) |



## Two files and a final read


*2b · Clean hand-off (RS05 · RS06)*


RS06: Keep a working draft (struck notes visible) and a clean draft for readers. Validate the clean file on its own—not by deleting notes from the working copy alone.


| Check | Pass condition (RS05 final read on clean draft) |
| --- | --- |
| Note-free | No >>> NOTE / <<< END NOTE residue in clean file |
| Line starts | No line begins with a lowercase continuation unless a list item |
| Table rows | Each table row is exactly one source line (HTML: one <tr> per row) |
| Numbered lists | Numbering runs on without broken sequences |
| Move marks | No leftover cut/paste/move marks |
| Stale cross-refs | After each change, search the draft for older statements the change contradicts; flag with a new note or fix in a struck note—do not silently edit (race 2 lesson c) |


Word counts (lesson a): Brief length targets and race metrics count the clean file only— exclude struck notes in the working file.


Hand mode use test: a fresh model with only the public Markdown twin + Hand Card should complete §1b on a two-page sample including RS05 on the clean copy.



## What the writer hands on


*2c · Writer return & checker (RS14 · lessons b,f)*


Every return includes: (1) clean draft · (2) working draft with struck notes · (3) report with RS05 pass/fail per row (RS14—brief must embed the checklist) · (4) list of stale cross-refs found or “none” · (5) scripts used, if any (lesson f).


Scripts (RS15 + lesson f): integrations stay by hand . A brief may allow a helper script to strip markers or run checklist probes on the clean file only—the writer names each script in the report. Batch apply scripts that edit body text without one note per edit are forbidden unless Director rules otherwise.


Checker / Prime: Refuse returns missing RS05 row report; treat missing stale-xref line as FAIL; compare UNASKED rate in races.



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



## Optional: a helper program


*Appendix · Optional helper program (shelved)*


Redraft is model behavior first. A compiled helper was explored and shelved ; it is optional and not needed to follow §1b. When a brief allows, scripts may only strip markers or run checklist probes on the clean file—integrations stay by hand.


```
workstation> redraft status
redraft: project: clay-draft-02
redraft: drafts: 01 02 | open_notes: 2 | last_check: FAIL (2 issues)
```


| Command | Purpose (optional helper) |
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






## Further reading


*Sources (scrubbed)*


- Core template (section structure and styles)

- Workstation core design (guided TUI, shared transcript)

- Prime core design (brief hand-off, checker gates)

- Nine axioms (standing law text)

- Redraft hand card (one-page execution)




## Sources (scrubbed)


- Core template (section structure and styles)

- Workstation core design (guided TUI, shared transcript)

- Prime core design (brief hand-off, checker gates)

- Nine axioms (standing law text)

- Redraft hand card (one-page execution)


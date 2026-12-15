# Redraft Core Design (public)

**Version:** public v1 · 2026-12-15

## Use test (read this first)

**Who:** A fresh model session with **only** this file (no repository, no other context).

**Must be able to:**
1. State the **project-wide scope rule** and when **hand mode** applies vs the CLI.
2. List **hand-mode** steps (§1b) on a **two-page sample draft**: copy forward, notes after whole units, integrate and strike, reread, working + clean files, **RS05 final read** on clean only.
3. Write a valid **inline note block** (id, kind, state, reviewer words; kinds include move, renumber, replace).
4. Name **refinement round goals** (structure → evidence → wording) and **R8** metric rule.
5. Run the **seven CLI commands** when the tool exists; explain **LOST / OPEN / ORPHAN_STRIKE / UNASKED** and **spine stability (R4)**.

If you cannot do all five, the public copy is not done.


## Redraft Core Design


Redraft is the core design for writing by updating : a guided cycle and a small Rust CLI so draft N+1 is always a copy of draft N plus inline review notes —never a rewrite from memory. It seats inside workstation (same commands, answers, and log for the Director on Windows PowerShell and for models on Linux).


*Checked: core-template · Redraft Supplement 01 (RS01–RS06) · Supplement 02 · race2 refinement lessons R3–R5,R8,R9,R12 · Workstation · Prime · Axioms · Clay Draft 02 @*


*Status: Draft 02 — hand redraft seated; tool still Step B*


**Director goal (verbatim):** Director goal (verbatim) “A model loves to create from memory. I have read a document and make suggestions and find the next copy is missing pieces I liked but never talked about because they are good. So I started this. Once a first draft is completed, then we review, either I use a colab or just give my thoughts. Then instead of just making a new document and calling v2, we first copy the existing into the new document, add all the notes we need to correct, then integrate the notes striking the notes until it's done. Then reread it and add more notes if needed. Then integrate those.” “Build this into a tool. It's a core design for writing.” He has had to explain this a dozen times; the design must make it impossible to skip .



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



## Same cycle without the CLI


*1b · Hand mode (before tool · RS01)*


When the redraft binary is not running, the cycle still applies. Commands in §4 are not the checklist for hand mode—use the steps below instead.


| Step | Hand action | Do not |
| --- | --- | --- |
| 1 | Copy draft N forward to N+1 in full (byte or word parity on demand) | Paste from memory; empty “v2” |
| 2 | Place every review note after its whole paragraph, table row, or section end | Notes only in chat; in-sentence splice |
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


R8 rule: If round 1 states a metric or comparative cost claim, round 2 must verify with source or soften the claim in a struck note—never leave an louder claim unchallenged into round 3.



## Visible, inline, strikable history


*2 · Note format*


| Field | Required | Values |
| --- | --- | --- |
| id | yes | R001 … unique in draft folder |
| kind | yes | change · add · remove · question · move (RS04) · renumber (R5) · replace (R9) · loose (R12, must anchor before strike) |
| state | yes | OPEN · STRUCK (timestamp + actor on strike) |
| reviewer_words | yes | Verbatim reviewer text (Director or colab) |
| passage | yes | pNNN matching markers in draft body |


Put each note after the whole paragraph, after the whole table row (as its own paragraph), or at section end —never inside a sentence or table cell. Anchors locate the unit; edits apply to the smallest containing paragraph or row. A line that was one row in draft N stays one row in N+1 unless a note changes that unit.


Move (RS04): one move note documents cut at source and paste at destination; strike only when both sides are integrated. Renumber (R5): one note lists downstream heading/section shifts and every numbered cross-reference fix in a single pass. Replace (R9): swap a wrong subsection wholesale instead of endless patches—kind replace names the subsection boundary.


LOOSE colab tone (R12): reviewers may phrase a note loosely in chat; before integration it becomes a passage-anchored note (no orphan LOOSE in the draft at strike time).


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


Hand mode use test: a fresh model with only the public Markdown twin should complete §1b on a two-page sample draft including RS05 on the clean copy.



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


- - Core Design - Supplement 01 (RS01–RS06)

- - Supplement 02 (this branch)

- bench/redraft/race2/REFINEMENT-LESSONS (R3–R5, R8, R9, R12)

- - Supplement 01 a worker branch - Core Design.html - Core Design.html -



- **v1 · 2026-12-15 Item:** v1 · 2026-12-15 Step A design: cycle, notes, CLI, check, benchmark, project-wide scope ruling, Supplement 02. Retired by Draft 02; file kept.


- **Draft 02 · 2026-12-15 Item:** Draft 02 · 2026-12-15 Hand redraft of v1: Supplement 01 RS01–RS06; refinement lessons R3–R5, R8, R9, R12; hand mode §1b; rounds §1c; placement and note kinds; clean hand-off §2b. R6/R7/R11 excluded (paper-content rules).



## Sources (scrubbed)


- Core template (section structure and styles)

- Core template supplement (universal redraft scope lesson)

- Core template supplement (public twin and use-test lessons)

- Workstation core design (guided TUI, shared transcript)

- Prime core design (brief hand-off, checker gates)

- Nine axioms (standing law text)

- Redraft Supplement 01 (hand-mode lessons RS01–RS06)

- Refinement lessons from benchmark paper passes (round sizing)



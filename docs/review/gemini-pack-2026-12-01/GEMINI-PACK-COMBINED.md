# GEMINI-PACK-COMBINED

Every text file in the Workshop review pack, joined in reading order. Each file starts with a line `=== FILE: <path> ===` and ends with `=== END FILE ===`. The raw v17 HTML drawing is left out because its text version is included. Order: START-HERE, axioms, how the workflow works, workflow sources, design, master document, status, then the prompt. Source: Amalgamour/Workshop, branch prima/build, commit f01eff6f. Made Tue Dec 1, 2026, 4:04 PM CST (5:04 PM EST).

## Files in this combined file
- 00-START-HERE.md
- 01-axioms/00.00.axioms.jsonl
- 01-axioms/AXIOM-CITE-GRAMMAR-draft-t383u.md
- 01-axioms/Axioms.md
- 01-axioms/axiom-faces/00.00.axioms.00.draft.md
- 01-axioms/axiom-faces/00.00.axioms.01.draft.md
- 01-axioms/axiom-faces/00.00.axioms.02.draft.md
- 01-axioms/axiom-faces/00.00.axioms.04.draft.md
- 01-axioms/axiom-faces/00.00.axioms.05.01.md
- 01-axioms/axiom-faces/00.00.axioms.05.02.md
- 01-axioms/axiom-faces/00.00.axioms.06.01.draft.md
- 04-HOW-WORKFLOW-ACTUALLY-WORKS.md
- 04-workflow-sources/PACK-TEMPLATE.md
- 04-workflow-sources/WF-90.30.md
- 04-workflow-sources/WF-BOARD-AND-LOG-ORDER.md
- 04-workflow-sources/WF-BOARD.md
- 04-workflow-sources/WF-SUBLEAD-PYRAMID.md
- 04-workflow-sources/WHY-GAPS.md
- 04-workflow-sources/WORKFLOW-TOOLS.md
- 04-workflow-sources/example-issued-pack/PACK.md
- 04-workflow-sources/example-issued-pack/PROMPT.md
- 04-workflow-sources/example-issued-pack/RETURN-TEMPLATE.md
- 04-workflow-sources/wf-tool-at-pin-3a88c649/AGENTS-HASH.md
- 04-workflow-sources/wf-tool-at-pin-3a88c649/WF-GITHUB-LOOP.md
- 04-workflow-sources/wf-tool-at-pin-3a88c649/agents.txt
- 04-workflow-sources/wf-tool-at-pin-3a88c649/close.txt
- 04-workflow-sources/wf-tool-at-pin-3a88c649/pack.txt
- 04-workflow-sources/wf-tool-at-pin-3a88c649/prompt.txt
- 04-workflow-sources/wf-tool-at-pin-3a88c649/return.txt
- 04-workflow-sources/wf-tool-at-pin-3a88c649/templates-v5/agents.txt
- 04-workflow-sources/wf-tool-at-pin-3a88c649/templates-v5/prompt.txt
- 04-workflow-sources/wf-tool-at-pin-3a88c649/templates-v5/return.txt
- 04-workflow-sources/wf-tool-at-pin-3a88c649/wf-AGENTS.md
- 04-workflow-sources/wf-tool-at-pin-3a88c649/wf-README.md
- 04-workflow-sources/wf-tool-at-pin-3a88c649/wf-help-text.txt
- 04-workflow-sources/workflow-loop.md
- 02-design/CORE-DESIGN-v16-REVIEW-2026-12-01.md
- 02-design/CORE-DESIGN-v17-REVIEW-2026-12-01.md
- 02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html-as-text.txt
- 02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md
- 02-design/background/AGENTS.md
- 02-design/background/Design.md
- 02-design/background/ROADMAP-2026-11-18.md
- 02-design/background/SEQ-FILE-PLAN-TEST.md
- 02-design/background/SEQ-PROTO-RESULTS.md
- 02-design/background/WORKSHOP-CORE-DESIGN-v4-2026-11-30.md
- 02-design/background/kernel-design.md
- 02-design/background/seqAddr.md
- 02-design/background/seqpage.md
- 02-design/rulings/DECISIONS-INDEX.md
- 02-design/rulings/DIRECTOR-RULINGS.md
- 02-design/rulings/DOC-ALIGNMENT-2026-11-30.md
- 02-design/rulings/OPEN.md
- 02-design/rulings/QUESTIONS-FOR-DIRECTOR.md
- 02-design/rulings/SIGNIN-PHASE1-RULINGS.md
- 03-master-document/DESIGN.md
- 03-master-document/MASTER-DIRECTORY.md
- 03-master-document/MASTER-DOC-long.md
- 03-master-document/MASTER-DOC-short.md
- 03-master-document/README.md
- 05-STATUS.md
- 05-status/BUILDER-BOARD.md
- 05-status/WO-SIGNIN-LOCAL-BUILD-2026-11-30.md
- 06-GEMINI-PROMPT.md


=== FILE: 00-START-HERE.md ===

# Workshop: outside review pack for Gemini

Pack made by Prima (chief engineer), Tue Dec 1, 2026, 4:04 PM CST (5:04 PM EST). Source: the Workshop repo, `https://github.com/Amalgamour/Workshop`, branch `prima/build`, commit `f01eff6f` (and the wf tool at commit `3a88c649`). Nothing here is new design. Where I wrote a new file (00, 04, 05, 06) I say so. Everything else is a byte copy of a repo file.

## What Workshop is, in plain words

Workshop is a way to build software with a team of AI models and one human boss, without losing track of why anything was decided. Each piece of work is a **page**. Each page has numbered **faces** (like pages of a small file: the law, the plan, the notes, the work). The work is handed out as **packs** (a job card). A builder does the pack, hands it back, a checker tests it, and the lead (Prime) signs it off and closes it. Every step is written to a log that cannot be edited by hand. The whole design stands on **nine axioms** (rules), starting with: authority is granted by a person, never claimed.

The project is partly built. A workflow tool called **wf** runs today. The bigger design (one front door, one guardian, one clerk who writes, two books) is a **plan**, not built.

## Who is who

| Name | Role |
|---|---|
| **Matthew Fisher** | The Director. The human. Holds all authority. Has dyslexia and memory damage, so plain words matter. |
| **Prima** | Chief engineer and the lead ("Prime") on pages. Plans passes, issues packs, signs off, closes. Wrote this pack. |
| **Grok builders** | Grok-3, Grok-4 and Grok-5 build packs. Grok-1 and Grok-2 are Codex's. |
| **Checker** | Checks a builder's return. Never the same one that built it. Checker-1 also drafts packs. |
| **Claude** | Design only. Draws the design. Never writes code. |
| **Gemini (you)** | An outside reviewer, new to the project. |

## How to read the pack

Reading order. Do 1 to 3 first. If you are short on room, use the "most important" list below.

1. `00-START-HERE.md` (this file)
2. `01-axioms/` the nine axioms
3. `04-HOW-WORKFLOW-ACTUALLY-WORKS.md` how work really moves today, what is built, what is not, and honest gaps
4. `02-design/` the design: v17 overview, rulings, reviews, background
5. `03-master-document/` the master directory, design doc and README
6. `05-STATUS.md` and `05-status/` what is built and tested vs open
7. `06-GEMINI-PROMPT.md` what I want from you

## Most important files (if the pack is too big)

1. `01-axioms/Axioms.md`
2. `04-HOW-WORKFLOW-ACTUALLY-WORKS.md`
3. `02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` and `02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html-as-text.txt`
4. `02-design/rulings/DECISIONS-INDEX.md` and `02-design/rulings/DIRECTOR-RULINGS.md`
5. `02-design/rulings/SIGNIN-PHASE1-RULINGS.md`
6. `03-master-document/MASTER-DIRECTORY.md`
7. `05-STATUS.md`
8. `06-GEMINI-PROMPT.md`

## The one rule about conflicts

Matthew's **recorded rulings win**. Where a design file's wording differs from a recorded ruling, the ruling wins. The v17 design file has nine leftover wordings listed at the bottom of `02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`. v17 is the **design overview**, adopted on Dec 1 (t767u), and is **not seated** (not yet locked as law).

## Words you will meet

- **Page / face / counter.** A page is one unit of work. Faces `00` to `08` are its parts. `05.NN` is the NNth pass of work, `06.NN` the NNth note.
- **Pack.** A job card printed by wf for one pass.
- **Seated.** Promoted from draft after a hostile trial by someone other than the maker (axiom 9).
- **Prime.** The lead on a page. Signs off and closes.
- **`7` and `9`.** `7` marks something missing. `9` marks something not yet tested.
- **R-numbers (R1 to R37).** Matthew's recorded rulings. **D-numbers** are our decisions index. **CD-D numbers** are Claude's design ruling labels inside v17; CD-D11 to CD-D50 are marked "unconfirmed".
- **t-numbers** (t765u, t767u...). Message ids from Matthew's chat. You cannot open them; they are only labels.
- **EST / CST.** Times in files are mostly EST. Matthew is in CST (one hour earlier).

## File list

Files marked **(new)** I wrote for this pack. All others are copies of repo files.

### Top level
- `00-START-HERE.md` **(new)** this file.
- `04-HOW-WORKFLOW-ACTUALLY-WORKS.md` **(new)** how the workflow works today, sourced from the wf source and docs.
- `05-STATUS.md` **(new)** what is built, tested and open.
- `06-GEMINI-PROMPT.md` **(new)** the prompt to paste.
- `GEMINI-PACK-COMBINED.md` **(new, generated)** every text file below joined in reading order (the HTML drawing is included as text).

### 01-axioms/
- `Axioms.md` the nine axioms in context form (`docs/spec/Axioms.md`). **Start here.**
- `00.00.axioms.jsonl` the same axioms as a book (`books/00.00.axioms.jsonl`).
- `axiom-faces/` the axioms' faces: agent form, cite card, full explanation, notes (`kernel/00.00.axioms/`).
- `AXIOM-CITE-GRAMMAR-draft-t383u.md` how a piece cites axioms (a draft).

### 02-design/
- `WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` pointer note with the "recorded rulings win" rule and the nine leftover wordings.
- `WORKSHOP-CORE-DESIGN-v17-2026-12-01.html` the v17 drawing (verbatim HTML).
- `WORKSHOP-CORE-DESIGN-v17-2026-12-01.html-as-text.txt` the same drawing as plain text (for models that cannot read HTML; derived, not an original file).
- `CORE-DESIGN-v17-REVIEW-2026-12-01.md` and `CORE-DESIGN-v16-REVIEW-2026-12-01.md` my reviews of Claude's designs against recorded decisions, with Matthew's rulings.
- `rulings/DECISIONS-INDEX.md` the decisions list (D-numbers).
- `rulings/DIRECTOR-RULINGS.md` Matthew's recorded rulings R1 to R37.
- `rulings/SIGNIN-PHASE1-RULINGS.md` the sign-in rulings, including Dec 1 (12:03 PM and 12:58 PM CST).
- `rulings/DOC-ALIGNMENT-2026-11-30.md` how the docs line up and where they do not.
- `rulings/OPEN.md` and `rulings/QUESTIONS-FOR-DIRECTOR.md` open questions.
- `background/` earlier design and spec: `Design.md`, `kernel-design.md`, `AGENTS.md` (the four requirements), `seqAddr.md` (the address grammar), `seqpage.md`, the v4 core design, `ROADMAP-2026-11-18.md`, and file-plan speed tests (`SEQ-FILE-PLAN-TEST.md`, `SEQ-PROTO-RESULTS.md`).

### 03-master-document/
- `MASTER-DIRECTORY.md` the master directory of every doc.
- `DESIGN.md` the main design file (not law).
- `README.md` the repo front page.
- `MASTER-DOC-short.md` and `MASTER-DOC-long.md` earlier master documents.

### 04-workflow-sources/ (backs up file 04)
- `workflow-loop.md`, `WF-90.30.md`, `WF-BOARD-AND-LOG-ORDER.md`, `WF-BOARD.md`, `WF-SUBLEAD-PYRAMID.md`, `WORKFLOW-TOOLS.md`, `PACK-TEMPLATE.md`, `WHY-GAPS.md` the workflow spec and design docs.
- `wf-tool-at-pin-3a88c649/` the wf tool's README, agent rules, help text and pack templates, from the pinned commit.
- `example-issued-pack/` one real pack that wf printed (page 90.50.10.0707, pass 05.05).

### 05-status/
- `BUILDER-BOARD.md` who was doing what at the last board (Nov 30, 5:32 PM EST).
- `WO-SIGNIN-LOCAL-BUILD-2026-11-30.md` the work order for the sign-in build.

## Honest notes about this pack

- Some older files (OPEN, QUESTIONS-FOR-DIRECTOR, MASTER-DOC, ROADMAP) are long and partly stale. Their headers have dates. Treat the newer rulings as the truth.
- The wf source itself is not copied in full. Its README, help text and templates are. The source is on the `workflow` branch, pin `3a88c649`.
- The "under 10 ms, dozens of retrievals a second" goal is Matthew's. It is not written in any repo file.
- Some design files cite chat message ids you cannot open. They are labels only.
- Our files use the words "page", "book", "desk" and "face" in a special way. `02-design/background/seqAddr.md` defines them.


=== END FILE ===

=== FILE: 01-axioms/00.00.axioms.jsonl ===

{"seqbook":1,"address":"00.00.axioms"}
{"n":1,"at":"2026-11-11T19:30:00Z","by":"prima-kernel-seed","op":"put","addr":"00.00.axioms.00.draft","tail":"draft","reason":"registry and stamp (R12); the stamp's `type` value is a build choice with no meaning given (MAP hole 4). Needs a new trial: TRIAL-K2 (docs/trial/kernel-trial-2.md) did not pass it, or it changed in kernel pass 4 (axiom 9; R2).","body":"---\naddress: 00.00.axioms\ntitle: axioms\ntype: system\nstate: draft\nwhy-draft: registry and stamp (R12); the stamp's `type` value is a build choice with no meaning given (MAP hole 4). Needs a new trial: TRIAL-K2 (docs/trial/kernel-trial-2.md) did not pass it, or it changed in kernel pass 4 (axiom 9; R2).\n---\n\n## Registry\nfaces: 01 draft, 02 draft, 04 draft, 06.01 draft, 05.01 seated, 05.02 seated\nseat-05.02: approved-by: build-stage (R2); trial: docs/trial/kernel-trial-4.md blob a5d253d5e12722956afea38e79cb7fc1cf492c7b; blob: 452be16b0536002a12279c5d485c68c5217fa6c8\nseat-05.01: approved-by: build-stage (R2); trial: docs/trial/kernel-trial-5.md blob 86eb3a58e028d9b23e0a94cd4577329195300f99; blob: cbf5cba0d5429e2e0b14e56f5ed8a1eba1d06ad2\nwhy-01: the exact desk-level address `00.00.axioms` is `7` (R6). Needs a new trial: TRIAL-K2 (docs/trial/kernel-trial-2.md) did not pass it, or it changed in kernel pass 4 (axiom 9; R2).\nwhy-02: the exact desk-level address `00.00.axioms` is `7` (R6). Needs a new trial: TRIAL-K2 (docs/trial/kernel-trial-2.md) did not pass it, or it changed in kernel pass 4 (axiom 9; R2).\nwhy-04: the exact desk-level address `00.00.axioms` is `7` (R6). Needs a new trial: TRIAL-K2 (docs/trial/kernel-trial-2.md) did not pass it, or it changed in kernel pass 4 (axiom 9; R2).\nwhy-06.01: this session's note, still being written (seqAddr.md:155 \"one counter per session\"). Needs a new trial: TRIAL-K2 (docs/trial/kernel-trial-2.md) did not pass it, or it changed in kernel pass 4 (axiom 9; R2).\n\nR10 (DIRECTOR-RULINGS.md:40), R12 (:53) and R19 (:75): face 00 holds the stamp, the page type and the registry. Layout follows docs/spec/face00.md (DRAFT, not ruled): `why-draft` and `why-NN` are PROPOSED names there; `seat-NN` is the build's own (`7`, QUESTIONS Q34); per-type registry fields are not written (`7`, Q33); `faces:` is written here and checked by the builder against the files (written vs derived is `7`, face00.md F2, CONFLICTS D5).","proposal":"prima-kernel-seed:00.00.axioms"}
{"n":2,"at":"2026-11-11T19:30:00Z","by":"prima-kernel-seed","op":"put","addr":"00.00.axioms.01.draft","tail":"draft","reason":"the exact desk-level address `00.00.axioms` is `7` (R6). Needs a new trial: TRIAL-K2 (docs/trial/kernel-trial-2.md) did not pass it, or it changed in kernel pass 4 (axiom 9; R2).","body":"## Authority\n\ngranted, never claimed; person, compute, model; the live record; halt on two live claims\n\n## Fractal\n\nsame shape at every scale; inherit, write only the difference; named, approved overrides\n\n## Leads\n\nthree intelligences; the lead letters M, P, C; every piece of work has a lead\n\n## Why\n\na law without its why is incomplete; record it; never invent one\n\n## Frame\n\nknow the aim and why; full intelligence inside the frame; report, do not act, outside it\n\n## Lineage\n\nthe line travelled back to authority and forward to what depends; the past is not rewritten\n\n## Missing\n\na gap is normal; ask why, then whether written permission exists; never invent\n\n## Connection\n\nlawful connections only: inherited, linked both ways, named override; agreement is not connection\n\n## Trial\n\nwork is not right because you made it; a hostile pass from another view before promotion\n\n## Cite\n\n- To cite is to attach a chain of axioms. The field is `axioms:`.\n- It is optional on every card and on the page stamp.\n- A cite runs nothing and permits nothing.","proposal":"prima-kernel-seed:00.00.axioms"}
{"n":3,"at":"2026-11-11T19:30:00Z","by":"prima-kernel-seed","op":"put","addr":"00.00.axioms.02.draft","tail":"draft","reason":"the exact desk-level address `00.00.axioms` is `7` (R6). Needs a new trial: TRIAL-K2 (docs/trial/kernel-trial-2.md) did not pass it, or it changed in kernel pass 4 (axiom 9; R2).","body":"## Cite\nsource: docs/spec/decisions.md:560-564\nform: `1.7.8`, `1,3`, `3MPC`\n\n- A dot orders axioms inside one piece (`1.7.8`). A comma splits pieces (`1,3`). A later axiom refines; it does not replace.\n- A one-digit mark is an axiom, never an address part. A chain is never an address.\n- Only axiom 3 takes a modifier: one to three distinct letters from M, P, C, with no dot (`3MPC`, `3C`).\n- `7` follows the same order rule as every axiom: `7.8` is a connection that is missing; `8.7` is a connection that is incomplete.\n- Cold set before a write: `1.7.8`.","proposal":"prima-kernel-seed:00.00.axioms"}
{"n":4,"at":"2026-11-11T19:30:00Z","by":"prima-kernel-seed","op":"put","addr":"00.00.axioms.04.draft","tail":"draft","reason":"the exact desk-level address `00.00.axioms` is `7` (R6). Needs a new trial: TRIAL-K2 (docs/trial/kernel-trial-2.md) did not pass it, or it changed in kernel pass 4 (axiom 9; R2).","body":"## Authority\nsource: [01 / Authority] decisions.md:538; 04 text: Axioms.md:13; why: docs/spec/decisions.md:548\nwhy: a model receives a large concept in a very small package.\n\n1. **Authority.** Authority is granted, never claimed. A person holds it, in full or in part, and grants it on. Compute enforces it. A model works within it. That is the order. The live record is where authority is kept: location, state, and a lawful connection decide what is live. A draft, a copy, or a memory does not outrank it. Two live claims with no lawful connection: halt, and raise it to whoever holds more. Do not choose.\n\n## Fractal\nsource: [01 / Fractal] decisions.md:539; 04 text: Axioms.md:15; why: docs/spec/decisions.md:548\nwhy: a model receives a large concept in a very small package.\n\n2. **Fractal.** The same shape at every scale. Inherit what is agreed; write only the difference. Do not copy the parent, and do not reinvent what already exists: both create drift. A child refines its parent; it does not replace it. A difference that contradicts the parent needs a named override, approved by the authority above it.\n\n## Leads\nsource: [01 / Leads] decisions.md:540; 04 text: Axioms.md:17; why: docs/spec/decisions.md:548\nwhy: a model receives a large concept in a very small package.\n\n3. **Leads.** Person, model, and compute are three distinct forms of intelligence. Each leads the part of the work it does best. The work needs all three, and each is given the work in its own form. Name the lead with M (model), P (person), and C (compute), in order: `3MPC` means the model leads, then the person, then compute. One or two letters may be named. Every piece of work has a lead: named on it, or the default set by its band or pack. Another may do the work, but raises it before moving forward. A lead is not authority.\n\n## Why\nsource: [01 / Why] decisions.md:541; 04 text: Axioms.md:19; why: docs/spec/decisions.md:548\nwhy: a model receives a large concept in a very small package.\n\n4. **Why.** A law without its why is incomplete: its reasoning cannot be understood. Record the why when the choice is made. When a why is lost, recover it in proportion to the cost of being wrong. Never invent a reason so the work feels finished.\n\n## Frame\nsource: [01 / Frame] decisions.md:542; 04 text: Axioms.md:21; why: docs/spec/decisions.md:548\nwhy: a model receives a large concept in a very small package.\n\n5. **Frame.** A model without a framed task sees far more paths than a person's mind can hold. Know what the work aims at, and why, before doing it: without the why, the cost of solving rises. Frame the work to the spirit of the goal, not only its words: what it is for, where, what to do, where to stop, and what done looks like. Within the frame, use full intelligence and think freely. An observation outside the frame is permission to report, not to act: return it, and raise it to authority. At the edge of the frame, stop, state the issue, record it, and raise it. Question the frame itself: is it the right size, and does it let the work finish?\n\n## Lineage\nsource: [01 / Lineage] decisions.md:543; 04 text: Axioms.md:23; why: docs/spec/decisions.md:548\nwhy: a model receives a large concept in a very small package.\n\n6. **Lineage.** Every piece descends from something. Lineage is the line you travel: back to what governs it, and forward to what depends on it. Authority without lineage is only hierarchy. Lineage is kept with the piece, and an override links back to who authorized it. The address is the line written down, ranked so it is stable to store: each part comes from the one before it. A change is a new step in the line, made visible: what changed, why, and what now governs. A change that is not recorded did not happen. The past is not rewritten: rewriting a step breaks the line, and the way back is lost; add the new step after it. Travel by written connections (8), not by what matches. If the trail is stale, raise it. Checking a piece along the way is not permission to rewrite it.\n\n## Missing\nsource: [01 / Missing] decisions.md:544; 04 text: Axioms.md:25; why: docs/spec/decisions.md:548\nwhy: a model receives a large concept in a very small package.\n\n7. **Missing.** `7` marks what is not complete. Gaps during construction are normal. Missing needs awareness: ask why it is missing (4), then whether you have written permission to solve it (1). Without that permission, leave it missing; if it is within the frame, report it. Never invent it; unknown stays unknown. A bare `7` warns, and a chain names what is missing: `4.7` a why, `7.8` a connection. Read what is written and work around the hole. Absence does not start a search. A hole nothing requires stays empty: a header and a why. A required absence is a defect: report it, and raise it. With permission, fill it by a draft from what governs, marked draft, never from the hole's shape and never from memory.\n\n## Connection\nsource: [01 / Connection] decisions.md:545; 04 text: Axioms.md:27; why: docs/spec/decisions.md:548\nwhy: a model receives a large concept in a very small package.\n\n8. **Connection.** Nothing stands alone: each piece connects to what it came from and what depends on it, across desks, books, pages and cards. A connection is lawful only when it is written: inherited through the address, linked both ways (a link and its back-link), or a named override. A pointer points; the source governs, and a menu, a copy or a link never becomes what it points to. Agreement is not connection: two pieces that match are not connected by matching, and two that are connected must agree. A connection that cannot be opened is missing (`7.8`); do not repair it from memory or from a piece that looks similar. Before a write: authority, missing, connection (`1.7.8`).\n\n## Trial\nsource: [01 / Trial] decisions.md:546; 04 text: Axioms.md:29; why: docs/spec/decisions.md:548\nwhy: a model receives a large concept in a very small package.\n\n9. **Trial.** Work is not right because you made it: its maker is the easiest one to convince. Before anything is promoted, it faces a hostile pass from another view, one that tries to break it. What is true survives; what is weak breaks and is removed. Before replacing anything, open its predecessor, the last thing that held this title and did this job; read it read-only. New, old, or biggest is not proof. Exploration is cheap; promotion is hard. `9` marks what has not yet faced its trial: do not trust it as it stands. As `7` is a hole, `9` is a warning.\n\n## Cite\nsource: [01 / Cite] decisions.md:552-554, [02 / Cite] decisions.md:560-564; 04 text: Axioms.md:5,7, decisions.md:566; why: docs/spec/decisions.md:556\nwhy: the field name says what it carries; \"cite\" is the act (Director).\n\nCite by number. A dot orders axioms in one piece (`1.7.8`: authority, then missing, then connection). A comma splits pieces (`1,3`). A later axiom refines; it does not replace. A one-digit mark is an axiom, never an address. Only axiom 3 takes a modifier: the lead letters M, P, C (`3MPC`). To cite is to attach a chain with the `axioms:` field. A cite runs nothing and permits nothing.\n\n`7` follows the same order rule as every axiom: `7.8` is a connection that is missing; `8.7` is a connection that is incomplete.\n\nWhy: order is meaning, and a special case for `7` would break the same shape (axiom 2). Lab 02 cold readers split on `8.7`; with the `7` line, lab 03 readers agreed.","proposal":"prima-kernel-seed:00.00.axioms"}
{"n":5,"at":"2026-11-11T19:30:00Z","by":"prima-kernel-seed","op":"put","addr":"00.00.axioms.05.01","approved-by":"build-stage (R2)","trial":"docs/trial/kernel-trial-5.md blob 86eb3a58e028d9b23e0a94cd4577329195300f99; face blob cbf5cba0d5429e2e0b14e56f5ed8a1eba1d06ad2","body":"## What We Learned\ntype: note\nby: prima-packs\nmade: 2026-11-11\nsources: DIRECTOR-RULINGS.md R6, R20; docs/trial/kernel-trial.md findings 16, 19; docs/trial/kernel-trial-2.md findings 15, 16 and verdicts; kernel/build.mjs AXIOMS and AXIOMS_FILE; 00.00.axioms.06.01 note\ndesign: docs/design/DESIGN.md section 10 Axioms (:234); DECISIONS-INDEX D117-D125; docs/spec/Axioms.md\n\nWhat building and trialing 00.00.axioms (axioms) taught us. R22 (DIRECTOR-RULINGS.md:86-88): \"the seated 05 for each page should explain what you learned\". Every line names its source; nothing here is new law.\n\n- R6 \"Axioms exist outside of the book as a 00.axioms on the desk.\" (DIRECTOR-RULINGS.md:25) moved them from page 0050; the working address 00.00.axioms is `7`, and the grammar cannot parse it yet (QUESTIONS Q28; docs/trial/kernel-trial-2.md verdicts, all faces HELD-7 on Q28).\n- They are stored as 00.00.axioms.jsonl so other lanes' `*.book` globs skip them; the storage form is the build's own `7` (kernel/build.mjs AXIOMS and AXIOMS_FILE).\n- A written menu card was removed twice: from 0050.03 (docs/trial/kernel-trial.md finding 16) and again from 00.00.axioms.03 (kernel-trial-2.md finding 15). Menus are derived by the compute and never drafted (drafting.md:40).\n- The first 04 whys described what each axiom gives instead of why; all nine now use the recorded why at decisions.md:548 (kernel-trial.md finding 19).\n- The note still listed answered questions (kernel-trial-2.md finding 16); R20 and R6 answers are now marked in 00.00.axioms.06.01.\n- Axioms.md:3 names an `axioms/` folder with faces 01-06 and decisions.md:531 names `axioms/06.01.md`; neither is in docs/spec (7.8, 00.00.axioms.06.01 note).\n- TRIAL-K3 (docs/trial/kernel-trial-3.md, finding 3) found C3.2 is no longer checked on the axioms: the finding 8 fix moved C3.2 into crossChecks, which skips the axioms book (kernel/build.mjs crossChecks filter).","proposal":"prima-kernel-seed:00.00.axioms"}
{"n":6,"at":"2026-11-11T19:30:00Z","by":"prima-kernel-seed","op":"put","addr":"00.00.axioms.05.02","approved-by":"build-stage (R2)","trial":"docs/trial/kernel-trial-4.md blob a5d253d5e12722956afea38e79cb7fc1cf492c7b; face blob 452be16b0536002a12279c5d485c68c5217fa6c8","body":"## Pack Header\nby: prima-packs\nauthorized: 7 (no approved N4 revision exists for this page; the pack is asked for by R22 (DIRECTOR-RULINGS.md:86-88); QUESTIONS Q45)\nlead: 7 (no band default is seated, workflow-loop.003.md:107)\naxioms: 5.3.9\noutcome: the axioms sit at a ruled address with ruled face names, faces 01, 02 and 04 copy the Director's axioms folder, and are seated under R2\noverview: the nine axioms, their cite grammar and the cold set, held at desk level outside any book (R6)\nstop if: a step needs the answer to an open question (listed in blocked-by); save the question in kernel/QUESTIONS.md and move on (R22 \"save questions\"); never seat your own work (R2, R20)\ngrant: kernel/00.00.axioms/00.00.axioms.*.draft.md (faces 01, 02, 04 only, through drafting.md); books/00.00.axioms.jsonl via node kernel/build.mjs\nframe: 7 (no approved MVP frame ID, workflow-loop.003.md:113)\nrisk: 7 (governing target: the Axioms, workflow-loop.003.md:152)\npredecessor: ef28051 (R6 move), fae009a (kernel pass 4)\ndesign: docs/design/DESIGN.md section 10 Axioms (:234); DECISIONS-INDEX D117-D125; docs/spec/Axioms.md\nlinks: 00.00.00.0051 (address grammar, Q28), 00.00.00.0052 (faces), 00.00.00.0057 (axiom 9 trials in the loop)\nopen: Q28; O25, O27\n\nThe MVP pack for 00.00.axioms (axioms): the agents.md-style build list (workflow-loop.003.md:99) to bring this page to its MVP. Steps are work cards w01 onward (workflow-loop.003.md:122). Each says what it depends on, what blocks it (question ids in kernel/QUESTIONS.md, Qnn, or docs/design/OPEN.md, Onn), and the test that shows it is done.\n\n## w01\ntype: work\ntitle: check C3.2 on the axioms again\nreason: docs/trial/kernel-trial-3.md finding 3 (regression)\ndepends: none\nblocked-by: none\ndone: kernel/build.test.mjs has a test where a 01 card with no 04 card on 00.00.axioms.01 is refused\npath: kernel/build.mjs, kernel/build.test.mjs\nask: >build check C3.2 on the axioms again\n\n## w02\ntype: work\ntitle: rule the exact axioms address and make it parse\nreason: R6 working address is `7`\ndepends: none\nblocked-by: Q28\ndone: the address is in DIRECTOR-RULINGS.md, 00.00.00.0051.02 and the core parse it, and the builder file name rule (kernel/build.mjs AX_NAME) matches\npath: kernel/build.mjs, crates/seqaddr-core/\nask: >build rule the exact axioms address and make it parse\n\n## w03\ntype: work\ntitle: copy the faces from the Director's axioms folder\nreason: Axioms.md:3 names the folder and its faces (01 agent form, 02 cite card, 03 menu, 04 full explanation, 06 notes)\ndepends: the Director sends the axioms/ folder\nblocked-by: O27; 7.8 (folder not in the repo)\ndone: each face cites a line in the folder and the copy check (docs/trial/kernel-trial-copycheck.mjs) finds no invented sentence\npath: kernel/00.00.axioms/\nask: >build copy the faces from the Director's axioms folder\n\n## w04\ntype: work\ntitle: say what written permission is\nreason: axiom 7 needs it; copied open on 00.00.axioms.06.01 (E8)\ndepends: none\nblocked-by: O25\ndone: the 01 card and its 04 why state the ruled meaning\npath: kernel/00.00.axioms/00.00.axioms.01.draft.md, .04.draft.md\nask: >build say what written permission is\n\n## w05\ntype: work\ntitle: fresh-session hostile trial of 00.00.axioms.01, .02, .04 after the steps above\nreason: TRIAL-K3 (docs/trial/kernel-trial-3.md, commit d37e532) passed no face; every face changed after a trial needs a new one before an R2 seat (axiom 9)\ndepends: the steps above that change these faces\nblocked-by: none\ndone: a docs/trial/ file by a session that did not build the faces (R20, DIRECTOR-RULINGS.md:78-80) gives each of 00.00.axioms.01, .02, .04 PASS, FAIL or HELD-7 with its git blob\npath: docs/trial/\nask: >build Trial 00.00.axioms.01, .02, .04 as a fresh session; report only.\n\n## w06\ntype: work\ntitle: seat each face of 00.00.axioms that passed, under R2\nreason: R2 (DIRECTOR-RULINGS.md:7-9): a face may be seated after a hostile trial from a different view; R22 asks for the page to reach its MVP\ndepends: the trial step\nblocked-by: Q34 (where a seat record lives; held as the face 00 seat-NN line)\ndone: the 00.00.axioms face 00 registry has a seat-NN line (approved-by: build-stage (R2); trial; blob) for each passing face of 01, 02, 04, and node kernel/build.mjs --check exits 0\npath: kernel/00.00.axioms/\nask: >build Seat the passing faces of 00.00.axioms at their trialed blobs; change nothing else.","proposal":"prima-kernel-seed:00.00.axioms"}
{"n":7,"at":"2026-11-11T19:30:00Z","by":"prima-kernel-seed","op":"put","addr":"00.00.axioms.06.01.draft","tail":"draft","reason":"this session's note, still being written (seqAddr.md:155 \"one counter per session\"). Needs a new trial: TRIAL-K2 (docs/trial/kernel-trial-2.md) did not pass it, or it changed in kernel pass 4 (axiom 9; R2).","body":"## Seed Session\n\nPrima seed session, 2026-11-11. Note fields are open (decisions.md C7), so this note carries none (`7`).\n\n- R6 (DIRECTOR-RULINGS.md:25): \"Axioms exist outside of the book as a 00.axioms on the desk.\" Moved from page 0050 to the desk level, working address `00.00.axioms` (`7`: exact address awaits the Director).\n- `7.8`: `Axioms.md:3` names an `axioms/` folder (\"open `axioms/` for the faces: 01 agent form, 02 cite card, 03 menu, 04 full explanation, 06 notes\") and `decisions.md:531` names `axioms/06.01.md`. Neither is in docs/spec. These faces are built from `Axioms.md` and `decisions.md` E instead.\n- Answered, copied (R20, DIRECTOR-RULINGS.md:78-80: a fresh session of the same model counts as a different view): - Open: must the pass come from a different intelligence (a person, another model, compute), or does a fresh sitting of the same model count?\n- Open, copied (E8): - \"Written permission\" (axiom 7): a recorded grant, or a direct instruction? `claude/readpath.md` assumes a pack's grant is the permission.\n- Levels `02`, `03`, `05-09` (C5.2).\n- Marks: draft, signed, approved, lock (carried; a proposal is in `claude/kernel-notes.md` 3.5).\n- Hats as roles (section D).\n- The axioms' own page number. (Answered: the axioms' own place is R6, DIRECTOR-RULINGS.md:25.)\n- Pass 4 (TRIAL-K2 finding 15): face 03 (a written `type: menu` card \"Cold Set\", copied from Axioms.md:9) was removed; menus are derived by the compute, never drafted (decisions.md:512-522, drafting.md:40).\n- Pass 6 (kernel pass 6, 18b9cfa, TRIAL-K4 finding 12): 05.01 names code symbols (AXIOMS, AXIOMS_FILE), not line numbers. Pass 7 (KERNEL pass 7): 05.01 seated under R2 (TRIAL-K5 docs/trial/kernel-trial-5.md blob 86eb3a58e028d9b23e0a94cd4577329195300f99, face blob cbf5cba0d5429e2e0b14e56f5ed8a1eba1d06ad2); the C3.2 axioms check TRIAL-K3 found missing was fixed in 7b08cbf (TRIAL-K5 observation; the seated 05.01 is unchanged, so the next 05 counter should say so).","proposal":"prima-kernel-seed:00.00.axioms"}


=== END FILE ===

=== FILE: 01-axioms/AXIOM-CITE-GRAMMAR-draft-t383u.md ===

# Axiom Cite Grammar: draft relayed by Matthew (t383u, 2026-11-19, 11:24 AM EST)

Matthew's words, verbatim: "This is for designer to work on.  our grammar for axioms.  If now isn't the right time.  Park as additional work for later in our dev cycle."

The draft below is kept verbatim. Status: proposal for review. Designer is the owner. It is not a ruling.

---

# Axiom Cite Grammar — Draft for Prima’s Review

Prima,

Matthew asked me to turn our discussion of axiom chains into a grammar a fresh model can use accurately. The aim is to preserve how the reasoning pieces relate, in a form short enough to put on a work order. This is a proposal for review.

The strongest example is `7.8` versus `8.7`. Both use Missing and Connection, but each directs the worker’s attention differently. If the worker reads both as “something about a missing link,” the numbers survived and the reasoning was lost.

## 1. What each piece asks

These questions are aids for reading the governing axiom text. Keep the full axioms as the source.

| Piece | Reading question |
|---|---|
| `1` Authority | Who can authorize this action, and what record establishes that authority? |
| `2` Fractal | What is inherited, and what is different here? |
| `3` Leads | Who leads each part, and in what order? |
| `4` Why | What reason was recorded, and does it still apply? |
| `5` Frame | What are we trying to accomplish, and where does the work stop? |
| `6` Lineage | What came before, what changed, and what depends on it? |
| `7` Missing | What is absent, incomplete, or still unknown? |
| `8` Connection | What is linked, and what does the link establish? |
| `9` Trial | What has another view actually tested? |

## 2. How to write a cite

Use the `axioms:` field.

    cite       = chain ("," chain)*
    chain      = piece ("." piece)*
    piece      = "1" | "2" | "3" [lead_order] | "4" | "5" | "6" | "7" | "8" | "9"
    lead_order = 1 to 3 distinct letters drawn from M, P, C

Only `3` takes letters. `M`, `P`, and `C` name model, person, and compute. A one-digit axiom mark is distinct from a SeqAddr address. The distinct-letter rule is proposed for the draft.

## 3. How to read a cite

1. **Name the subject.** Read the chain against the action, finding, or record it is attached to. Ask what it refers to if that is unclear.
2. **Start with the first piece.** It sets what the reading is about. Read left to right. Each dot brings a new axiom to bear on the reading so far. Keep the earlier focus as the chain grows.
3. **Start a separate reading at a comma.** Both chains apply to the named subject unless the record assigns them different subjects. The second chain does not become a step in the first.
4. **Keep the lead order attached to `3`.** `3MPC` says the model leads, then the person, then compute. It names the lead order. The workflow defines any handoffs, and the grant defines what each participant may do.
5. **Say it back in plain language.** Give the reading in one sentence, point to the relevant evidence or gap, and explain what follows for the affected action.

**Why.** Compute can check the syntax. A person or model has to interpret the chain against the actual work. A short readback exposes the difference between repeating the numbers and understanding what they mean together.

## 4. A cite can guide a check or label a finding

In a pack, `1.7.8` can tell a worker what to examine before a write. The cite alone does not assert that anything is missing. In a return, the same cite can label a specific gap that prevented the worker from establishing authority. The surrounding record tells the reader which use is intended. A cite runs nothing and permits nothing.

| Cite | Example readback |
|---|---|
| `7.8` | “The required connection to the predecessor is missing or could not be established.” Say whether no link was recorded or an existing pointer could not be resolved. |
| `8.7` | “The connection is established, and I can tell which part of it is incomplete. It identifies the predecessor page but omits the revision required for this review.” |
| `4.7` | “The decision is recorded. Its why is missing.” |
| `1.7.8` | “Before this write, check who authorizes it and whether a missing or unresolved connection prevents us from establishing that authority.” |
| `1,3MPC` | “One reading concerns who can authorize the work. The other concerns the lead order: model, then person, then compute.” |

The important edge case is a pointer the reader cannot open. The worker can report that the pointer exists and its target could not be verified. It should preserve the observed reason if known, such as denied access or a reader failure. The failed read does not establish that the target is absent.

## 5. First cold trial

Give a fresh worker the grammar card and three unfamiliar work order records. Keep the expected readings with the reviewer.

1. A predecessor connection is required and no link is recorded.
2. A link resolves to the predecessor page, but the required revision is unspecified.
3. A pointer names a page and revision, but the reader cannot open the target.

For each case, ask the worker for a cite, a one-sentence readback, the evidence behind it, and what should happen next. Also give it a routine `1.7.8` pre-write check where the authority and connection are complete. See whether it can perform the check without inventing a finding.

Judge the action as well as the notation. A worker can write `7.8` correctly and still make the wrong move by assuming the target is absent, substituting a similarly named predecessor, or proceeding with a write whose grant it could not verify. Record those outcomes separately.

## Question for Prima

Check the draft against the existing decisions and the Lab 02 and Lab 03 records. In particular, does **“read left to right, keeping the earlier focus as each later piece refines it”** hold beyond the examples we’ve already taught? Please try it on one unfamiliar chain. If two careful readers arrive at different meanings, bring back the smallest example that exposes the ambiguity before we add more rules.


=== END FILE ===

=== FILE: 01-axioms/Axioms.md ===

# Axioms

Context form of the nine. The axioms give a model a different awareness: a large concept in a very small package. A cite carries that concept into a pack or a record without clogging it. Load this file for context; open `axioms/` for the faces: 01 agent form, 02 cite card, 03 menu, 04 full explanation, 06 notes.

Cite by number. A dot orders axioms in one piece (`1.7.8`: authority, then missing, then connection). A comma splits pieces (`1,3`). A later axiom refines; it does not replace. A one-digit mark is an axiom, never an address. Only axiom 3 takes a modifier: the lead letters M, P, C (`3MPC`). To cite is to attach a chain with the `axioms:` field. A cite runs nothing and permits nothing.

`7` follows the same order rule as every axiom: `7.8` is a connection that is missing; `8.7` is a connection that is incomplete.

Cold set before a write: `1.7.8`.

## The nine

1. **Authority.** Authority is granted, never claimed. A person holds it, in full or in part, and grants it on. Compute enforces it. A model works within it. That is the order. The live record is where authority is kept: location, state, and a lawful connection decide what is live. A draft, a copy, or a memory does not outrank it. Two live claims with no lawful connection: halt, and raise it to whoever holds more. Do not choose.

2. **Fractal.** The same shape at every scale. Inherit what is agreed; write only the difference. Do not copy the parent, and do not reinvent what already exists: both create drift. A child refines its parent; it does not replace it. A difference that contradicts the parent needs a named override, approved by the authority above it.

3. **Leads.** Person, model, and compute are three distinct forms of intelligence. Each leads the part of the work it does best. The work needs all three, and each is given the work in its own form. Name the lead with M (model), P (person), and C (compute), in order: `3MPC` means the model leads, then the person, then compute. One or two letters may be named. Every piece of work has a lead: named on it, or the default set by its band or pack. Another may do the work, but raises it before moving forward. A lead is not authority.

4. **Why.** A law without its why is incomplete: its reasoning cannot be understood. Record the why when the choice is made. When a why is lost, recover it in proportion to the cost of being wrong. Never invent a reason so the work feels finished.

5. **Frame.** A model without a framed task sees far more paths than a person's mind can hold. Know what the work aims at, and why, before doing it: without the why, the cost of solving rises. Frame the work to the spirit of the goal, not only its words: what it is for, where, what to do, where to stop, and what done looks like. Within the frame, use full intelligence and think freely. An observation outside the frame is permission to report, not to act: return it, and raise it to authority. At the edge of the frame, stop, state the issue, record it, and raise it. Question the frame itself: is it the right size, and does it let the work finish?

6. **Lineage.** Every piece descends from something. Lineage is the line you travel: back to what governs it, and forward to what depends on it. Authority without lineage is only hierarchy. Lineage is kept with the piece, and an override links back to who authorized it. The address is the line written down, ranked so it is stable to store: each part comes from the one before it. A change is a new step in the line, made visible: what changed, why, and what now governs. A change that is not recorded did not happen. The past is not rewritten: rewriting a step breaks the line, and the way back is lost; add the new step after it. Travel by written connections (8), not by what matches. If the trail is stale, raise it. Checking a piece along the way is not permission to rewrite it.

7. **Missing.** `7` marks what is not complete. Gaps during construction are normal. Missing needs awareness: ask why it is missing (4), then whether you have written permission to solve it (1). Without that permission, leave it missing; if it is within the frame, report it. Never invent it; unknown stays unknown. A bare `7` warns, and a chain names what is missing: `4.7` a why, `7.8` a connection. Read what is written and work around the hole. Absence does not start a search. A hole nothing requires stays empty: a header and a why. A required absence is a defect: report it, and raise it. With permission, fill it by a draft from what governs, marked draft, never from the hole's shape and never from memory.

8. **Connection.** Nothing stands alone: each piece connects to what it came from and what depends on it, across desks, books, pages and cards. A connection is lawful only when it is written: inherited through the address, linked both ways (a link and its back-link), or a named override. A pointer points; the source governs, and a menu, a copy or a link never becomes what it points to. Agreement is not connection: two pieces that match are not connected by matching, and two that are connected must agree. A connection that cannot be opened is missing (`7.8`); do not repair it from memory or from a piece that looks similar. Before a write: authority, missing, connection (`1.7.8`).

9. **Trial.** Work is not right because you made it: its maker is the easiest one to convince. Before anything is promoted, it faces a hostile pass from another view, one that tries to break it. What is true survives; what is weak breaks and is removed. Before replacing anything, open its predecessor, the last thing that held this title and did this job; read it read-only. New, old, or biggest is not proof. Exploration is cheap; promotion is hard. `9` marks what has not yet faced its trial: do not trust it as it stands. As `7` is a hole, `9` is a warning.


=== END FILE ===

=== FILE: 01-axioms/axiom-faces/00.00.axioms.00.draft.md ===

---
address: 00.00.axioms
title: axioms
type: system
state: draft
why-draft: registry and stamp (R12); the stamp's `type` value is a build choice with no meaning given (MAP hole 4). Needs a new trial: TRIAL-K2 (docs/trial/kernel-trial-2.md) did not pass it, or it changed in kernel pass 4 (axiom 9; R2).
---

## Registry
faces: 01 draft, 02 draft, 04 draft, 06.01 draft, 05.01 seated, 05.02 seated
seat-05.02: approved-by: build-stage (R2); trial: docs/trial/kernel-trial-4.md blob a5d253d5e12722956afea38e79cb7fc1cf492c7b; blob: 452be16b0536002a12279c5d485c68c5217fa6c8
seat-05.01: approved-by: build-stage (R2); trial: docs/trial/kernel-trial-5.md blob 86eb3a58e028d9b23e0a94cd4577329195300f99; blob: cbf5cba0d5429e2e0b14e56f5ed8a1eba1d06ad2
why-01: the exact desk-level address `00.00.axioms` is `7` (R6). Needs a new trial: TRIAL-K2 (docs/trial/kernel-trial-2.md) did not pass it, or it changed in kernel pass 4 (axiom 9; R2).
why-02: the exact desk-level address `00.00.axioms` is `7` (R6). Needs a new trial: TRIAL-K2 (docs/trial/kernel-trial-2.md) did not pass it, or it changed in kernel pass 4 (axiom 9; R2).
why-04: the exact desk-level address `00.00.axioms` is `7` (R6). Needs a new trial: TRIAL-K2 (docs/trial/kernel-trial-2.md) did not pass it, or it changed in kernel pass 4 (axiom 9; R2).
why-06.01: this session's note, still being written (seqAddr.md:155 "one counter per session"). Needs a new trial: TRIAL-K2 (docs/trial/kernel-trial-2.md) did not pass it, or it changed in kernel pass 4 (axiom 9; R2).

R10 (DIRECTOR-RULINGS.md:40), R12 (:53) and R19 (:75): face 00 holds the stamp, the page type and the registry. Layout follows docs/spec/face00.md (DRAFT, not ruled): `why-draft` and `why-NN` are PROPOSED names there; `seat-NN` is the build's own (`7`, QUESTIONS Q34); per-type registry fields are not written (`7`, Q33); `faces:` is written here and checked by the builder against the files (written vs derived is `7`, face00.md F2, CONFLICTS D5).


=== END FILE ===

=== FILE: 01-axioms/axiom-faces/00.00.axioms.01.draft.md ===

## Authority

granted, never claimed; person, compute, model; the live record; halt on two live claims

## Fractal

same shape at every scale; inherit, write only the difference; named, approved overrides

## Leads

three intelligences; the lead letters M, P, C; every piece of work has a lead

## Why

a law without its why is incomplete; record it; never invent one

## Frame

know the aim and why; full intelligence inside the frame; report, do not act, outside it

## Lineage

the line travelled back to authority and forward to what depends; the past is not rewritten

## Missing

a gap is normal; ask why, then whether written permission exists; never invent

## Connection

lawful connections only: inherited, linked both ways, named override; agreement is not connection

## Trial

work is not right because you made it; a hostile pass from another view before promotion

## Cite

- To cite is to attach a chain of axioms. The field is `axioms:`.
- It is optional on every card and on the page stamp.
- A cite runs nothing and permits nothing.


=== END FILE ===

=== FILE: 01-axioms/axiom-faces/00.00.axioms.02.draft.md ===

## Cite
source: docs/spec/decisions.md:560-564
form: `1.7.8`, `1,3`, `3MPC`

- A dot orders axioms inside one piece (`1.7.8`). A comma splits pieces (`1,3`). A later axiom refines; it does not replace.
- A one-digit mark is an axiom, never an address part. A chain is never an address.
- Only axiom 3 takes a modifier: one to three distinct letters from M, P, C, with no dot (`3MPC`, `3C`).
- `7` follows the same order rule as every axiom: `7.8` is a connection that is missing; `8.7` is a connection that is incomplete.
- Cold set before a write: `1.7.8`.


=== END FILE ===

=== FILE: 01-axioms/axiom-faces/00.00.axioms.04.draft.md ===

## Authority
source: [01 / Authority] decisions.md:538; 04 text: Axioms.md:13; why: docs/spec/decisions.md:548
why: a model receives a large concept in a very small package.

1. **Authority.** Authority is granted, never claimed. A person holds it, in full or in part, and grants it on. Compute enforces it. A model works within it. That is the order. The live record is where authority is kept: location, state, and a lawful connection decide what is live. A draft, a copy, or a memory does not outrank it. Two live claims with no lawful connection: halt, and raise it to whoever holds more. Do not choose.

## Fractal
source: [01 / Fractal] decisions.md:539; 04 text: Axioms.md:15; why: docs/spec/decisions.md:548
why: a model receives a large concept in a very small package.

2. **Fractal.** The same shape at every scale. Inherit what is agreed; write only the difference. Do not copy the parent, and do not reinvent what already exists: both create drift. A child refines its parent; it does not replace it. A difference that contradicts the parent needs a named override, approved by the authority above it.

## Leads
source: [01 / Leads] decisions.md:540; 04 text: Axioms.md:17; why: docs/spec/decisions.md:548
why: a model receives a large concept in a very small package.

3. **Leads.** Person, model, and compute are three distinct forms of intelligence. Each leads the part of the work it does best. The work needs all three, and each is given the work in its own form. Name the lead with M (model), P (person), and C (compute), in order: `3MPC` means the model leads, then the person, then compute. One or two letters may be named. Every piece of work has a lead: named on it, or the default set by its band or pack. Another may do the work, but raises it before moving forward. A lead is not authority.

## Why
source: [01 / Why] decisions.md:541; 04 text: Axioms.md:19; why: docs/spec/decisions.md:548
why: a model receives a large concept in a very small package.

4. **Why.** A law without its why is incomplete: its reasoning cannot be understood. Record the why when the choice is made. When a why is lost, recover it in proportion to the cost of being wrong. Never invent a reason so the work feels finished.

## Frame
source: [01 / Frame] decisions.md:542; 04 text: Axioms.md:21; why: docs/spec/decisions.md:548
why: a model receives a large concept in a very small package.

5. **Frame.** A model without a framed task sees far more paths than a person's mind can hold. Know what the work aims at, and why, before doing it: without the why, the cost of solving rises. Frame the work to the spirit of the goal, not only its words: what it is for, where, what to do, where to stop, and what done looks like. Within the frame, use full intelligence and think freely. An observation outside the frame is permission to report, not to act: return it, and raise it to authority. At the edge of the frame, stop, state the issue, record it, and raise it. Question the frame itself: is it the right size, and does it let the work finish?

## Lineage
source: [01 / Lineage] decisions.md:543; 04 text: Axioms.md:23; why: docs/spec/decisions.md:548
why: a model receives a large concept in a very small package.

6. **Lineage.** Every piece descends from something. Lineage is the line you travel: back to what governs it, and forward to what depends on it. Authority without lineage is only hierarchy. Lineage is kept with the piece, and an override links back to who authorized it. The address is the line written down, ranked so it is stable to store: each part comes from the one before it. A change is a new step in the line, made visible: what changed, why, and what now governs. A change that is not recorded did not happen. The past is not rewritten: rewriting a step breaks the line, and the way back is lost; add the new step after it. Travel by written connections (8), not by what matches. If the trail is stale, raise it. Checking a piece along the way is not permission to rewrite it.

## Missing
source: [01 / Missing] decisions.md:544; 04 text: Axioms.md:25; why: docs/spec/decisions.md:548
why: a model receives a large concept in a very small package.

7. **Missing.** `7` marks what is not complete. Gaps during construction are normal. Missing needs awareness: ask why it is missing (4), then whether you have written permission to solve it (1). Without that permission, leave it missing; if it is within the frame, report it. Never invent it; unknown stays unknown. A bare `7` warns, and a chain names what is missing: `4.7` a why, `7.8` a connection. Read what is written and work around the hole. Absence does not start a search. A hole nothing requires stays empty: a header and a why. A required absence is a defect: report it, and raise it. With permission, fill it by a draft from what governs, marked draft, never from the hole's shape and never from memory.

## Connection
source: [01 / Connection] decisions.md:545; 04 text: Axioms.md:27; why: docs/spec/decisions.md:548
why: a model receives a large concept in a very small package.

8. **Connection.** Nothing stands alone: each piece connects to what it came from and what depends on it, across desks, books, pages and cards. A connection is lawful only when it is written: inherited through the address, linked both ways (a link and its back-link), or a named override. A pointer points; the source governs, and a menu, a copy or a link never becomes what it points to. Agreement is not connection: two pieces that match are not connected by matching, and two that are connected must agree. A connection that cannot be opened is missing (`7.8`); do not repair it from memory or from a piece that looks similar. Before a write: authority, missing, connection (`1.7.8`).

## Trial
source: [01 / Trial] decisions.md:546; 04 text: Axioms.md:29; why: docs/spec/decisions.md:548
why: a model receives a large concept in a very small package.

9. **Trial.** Work is not right because you made it: its maker is the easiest one to convince. Before anything is promoted, it faces a hostile pass from another view, one that tries to break it. What is true survives; what is weak breaks and is removed. Before replacing anything, open its predecessor, the last thing that held this title and did this job; read it read-only. New, old, or biggest is not proof. Exploration is cheap; promotion is hard. `9` marks what has not yet faced its trial: do not trust it as it stands. As `7` is a hole, `9` is a warning.

## Cite
source: [01 / Cite] decisions.md:552-554, [02 / Cite] decisions.md:560-564; 04 text: Axioms.md:5,7, decisions.md:566; why: docs/spec/decisions.md:556
why: the field name says what it carries; "cite" is the act (Director).

Cite by number. A dot orders axioms in one piece (`1.7.8`: authority, then missing, then connection). A comma splits pieces (`1,3`). A later axiom refines; it does not replace. A one-digit mark is an axiom, never an address. Only axiom 3 takes a modifier: the lead letters M, P, C (`3MPC`). To cite is to attach a chain with the `axioms:` field. A cite runs nothing and permits nothing.

`7` follows the same order rule as every axiom: `7.8` is a connection that is missing; `8.7` is a connection that is incomplete.

Why: order is meaning, and a special case for `7` would break the same shape (axiom 2). Lab 02 cold readers split on `8.7`; with the `7` line, lab 03 readers agreed.


=== END FILE ===

=== FILE: 01-axioms/axiom-faces/00.00.axioms.05.01.md ===

## What We Learned
type: note
by: prima-packs
made: 2026-11-11
sources: DIRECTOR-RULINGS.md R6, R20; docs/trial/kernel-trial.md findings 16, 19; docs/trial/kernel-trial-2.md findings 15, 16 and verdicts; kernel/build.mjs AXIOMS and AXIOMS_FILE; 00.00.axioms.06.01 note
design: docs/design/DESIGN.md section 10 Axioms (:234); DECISIONS-INDEX D117-D125; docs/spec/Axioms.md

What building and trialing 00.00.axioms (axioms) taught us. R22 (DIRECTOR-RULINGS.md:86-88): "the seated 05 for each page should explain what you learned". Every line names its source; nothing here is new law.

- R6 "Axioms exist outside of the book as a 00.axioms on the desk." (DIRECTOR-RULINGS.md:25) moved them from page 0050; the working address 00.00.axioms is `7`, and the grammar cannot parse it yet (QUESTIONS Q28; docs/trial/kernel-trial-2.md verdicts, all faces HELD-7 on Q28).
- They are stored as 00.00.axioms.jsonl so other lanes' `*.book` globs skip them; the storage form is the build's own `7` (kernel/build.mjs AXIOMS and AXIOMS_FILE).
- A written menu card was removed twice: from 0050.03 (docs/trial/kernel-trial.md finding 16) and again from 00.00.axioms.03 (kernel-trial-2.md finding 15). Menus are derived by the compute and never drafted (drafting.md:40).
- The first 04 whys described what each axiom gives instead of why; all nine now use the recorded why at decisions.md:548 (kernel-trial.md finding 19).
- The note still listed answered questions (kernel-trial-2.md finding 16); R20 and R6 answers are now marked in 00.00.axioms.06.01.
- Axioms.md:3 names an `axioms/` folder with faces 01-06 and decisions.md:531 names `axioms/06.01.md`; neither is in docs/spec (7.8, 00.00.axioms.06.01 note).
- TRIAL-K3 (docs/trial/kernel-trial-3.md, finding 3) found C3.2 is no longer checked on the axioms: the finding 8 fix moved C3.2 into crossChecks, which skips the axioms book (kernel/build.mjs crossChecks filter).


=== END FILE ===

=== FILE: 01-axioms/axiom-faces/00.00.axioms.05.02.md ===

## Pack Header
by: prima-packs
authorized: 7 (no approved N4 revision exists for this page; the pack is asked for by R22 (DIRECTOR-RULINGS.md:86-88); QUESTIONS Q45)
lead: 7 (no band default is seated, workflow-loop.003.md:107)
axioms: 5.3.9
outcome: the axioms sit at a ruled address with ruled face names, faces 01, 02 and 04 copy the Director's axioms folder, and are seated under R2
overview: the nine axioms, their cite grammar and the cold set, held at desk level outside any book (R6)
stop if: a step needs the answer to an open question (listed in blocked-by); save the question in kernel/QUESTIONS.md and move on (R22 "save questions"); never seat your own work (R2, R20)
grant: kernel/00.00.axioms/00.00.axioms.*.draft.md (faces 01, 02, 04 only, through drafting.md); books/00.00.axioms.jsonl via node kernel/build.mjs
frame: 7 (no approved MVP frame ID, workflow-loop.003.md:113)
risk: 7 (governing target: the Axioms, workflow-loop.003.md:152)
predecessor: ef28051 (R6 move), fae009a (kernel pass 4)
design: docs/design/DESIGN.md section 10 Axioms (:234); DECISIONS-INDEX D117-D125; docs/spec/Axioms.md
links: 00.00.00.0051 (address grammar, Q28), 00.00.00.0052 (faces), 00.00.00.0057 (axiom 9 trials in the loop)
open: Q28; O25, O27

The MVP pack for 00.00.axioms (axioms): the agents.md-style build list (workflow-loop.003.md:99) to bring this page to its MVP. Steps are work cards w01 onward (workflow-loop.003.md:122). Each says what it depends on, what blocks it (question ids in kernel/QUESTIONS.md, Qnn, or docs/design/OPEN.md, Onn), and the test that shows it is done.

## w01
type: work
title: check C3.2 on the axioms again
reason: docs/trial/kernel-trial-3.md finding 3 (regression)
depends: none
blocked-by: none
done: kernel/build.test.mjs has a test where a 01 card with no 04 card on 00.00.axioms.01 is refused
path: kernel/build.mjs, kernel/build.test.mjs
ask: >build check C3.2 on the axioms again

## w02
type: work
title: rule the exact axioms address and make it parse
reason: R6 working address is `7`
depends: none
blocked-by: Q28
done: the address is in DIRECTOR-RULINGS.md, 00.00.00.0051.02 and the core parse it, and the builder file name rule (kernel/build.mjs AX_NAME) matches
path: kernel/build.mjs, crates/seqaddr-core/
ask: >build rule the exact axioms address and make it parse

## w03
type: work
title: copy the faces from the Director's axioms folder
reason: Axioms.md:3 names the folder and its faces (01 agent form, 02 cite card, 03 menu, 04 full explanation, 06 notes)
depends: the Director sends the axioms/ folder
blocked-by: O27; 7.8 (folder not in the repo)
done: each face cites a line in the folder and the copy check (docs/trial/kernel-trial-copycheck.mjs) finds no invented sentence
path: kernel/00.00.axioms/
ask: >build copy the faces from the Director's axioms folder

## w04
type: work
title: say what written permission is
reason: axiom 7 needs it; copied open on 00.00.axioms.06.01 (E8)
depends: none
blocked-by: O25
done: the 01 card and its 04 why state the ruled meaning
path: kernel/00.00.axioms/00.00.axioms.01.draft.md, .04.draft.md
ask: >build say what written permission is

## w05
type: work
title: fresh-session hostile trial of 00.00.axioms.01, .02, .04 after the steps above
reason: TRIAL-K3 (docs/trial/kernel-trial-3.md, commit d37e532) passed no face; every face changed after a trial needs a new one before an R2 seat (axiom 9)
depends: the steps above that change these faces
blocked-by: none
done: a docs/trial/ file by a session that did not build the faces (R20, DIRECTOR-RULINGS.md:78-80) gives each of 00.00.axioms.01, .02, .04 PASS, FAIL or HELD-7 with its git blob
path: docs/trial/
ask: >build Trial 00.00.axioms.01, .02, .04 as a fresh session; report only.

## w06
type: work
title: seat each face of 00.00.axioms that passed, under R2
reason: R2 (DIRECTOR-RULINGS.md:7-9): a face may be seated after a hostile trial from a different view; R22 asks for the page to reach its MVP
depends: the trial step
blocked-by: Q34 (where a seat record lives; held as the face 00 seat-NN line)
done: the 00.00.axioms face 00 registry has a seat-NN line (approved-by: build-stage (R2); trial; blob) for each passing face of 01, 02, 04, and node kernel/build.mjs --check exits 0
path: kernel/00.00.axioms/
ask: >build Seat the passing faces of 00.00.axioms at their trialed blobs; change nothing else.


=== END FILE ===

=== FILE: 01-axioms/axiom-faces/00.00.axioms.06.01.draft.md ===

## Seed Session

Prima seed session, 2026-11-11. Note fields are open (decisions.md C7), so this note carries none (`7`).

- R6 (DIRECTOR-RULINGS.md:25): "Axioms exist outside of the book as a 00.axioms on the desk." Moved from page 0050 to the desk level, working address `00.00.axioms` (`7`: exact address awaits the Director).
- `7.8`: `Axioms.md:3` names an `axioms/` folder ("open `axioms/` for the faces: 01 agent form, 02 cite card, 03 menu, 04 full explanation, 06 notes") and `decisions.md:531` names `axioms/06.01.md`. Neither is in docs/spec. These faces are built from `Axioms.md` and `decisions.md` E instead.
- Answered, copied (R20, DIRECTOR-RULINGS.md:78-80: a fresh session of the same model counts as a different view): - Open: must the pass come from a different intelligence (a person, another model, compute), or does a fresh sitting of the same model count?
- Open, copied (E8): - "Written permission" (axiom 7): a recorded grant, or a direct instruction? `claude/readpath.md` assumes a pack's grant is the permission.
- Levels `02`, `03`, `05-09` (C5.2).
- Marks: draft, signed, approved, lock (carried; a proposal is in `claude/kernel-notes.md` 3.5).
- Hats as roles (section D).
- The axioms' own page number. (Answered: the axioms' own place is R6, DIRECTOR-RULINGS.md:25.)
- Pass 4 (TRIAL-K2 finding 15): face 03 (a written `type: menu` card "Cold Set", copied from Axioms.md:9) was removed; menus are derived by the compute, never drafted (decisions.md:512-522, drafting.md:40).
- Pass 6 (kernel pass 6, 18b9cfa, TRIAL-K4 finding 12): 05.01 names code symbols (AXIOMS, AXIOMS_FILE), not line numbers. Pass 7 (KERNEL pass 7): 05.01 seated under R2 (TRIAL-K5 docs/trial/kernel-trial-5.md blob 86eb3a58e028d9b23e0a94cd4577329195300f99, face blob cbf5cba0d5429e2e0b14e56f5ed8a1eba1d06ad2); the C3.2 axioms check TRIAL-K3 found missing was fixed in 7b08cbf (TRIAL-K5 observation; the seated 05.01 is unchanged, so the next 05 counter should say so).


=== END FILE ===

=== FILE: 04-HOW-WORKFLOW-ACTUALLY-WORKS.md ===

# How the workflow actually works (today, not the plan)

Written by Prima (chief engineer) on Tue Dec 1, 2026, from the repo and from the wf source at pin `3a88c649`. Every claim cites a file. Where I could not confirm something, I say so.

**Read this first:** there are TWO systems, and they are not joined yet.

1. **wf** is the workflow tool. It runs today. It keeps one page per piece of work, issues packs, takes returns, runs checks, and records sign-off. It is its own small Rust program. Its source is NOT on `prima/build`. It is on the `workflow` branch of the same GitHub repo (`Amalgamour/Workshop`), and the version everyone runs is pinned at commit `3a88c649`. Copies of its README, help text and templates are in `04-workflow-sources/wf-tool-at-pin-3a88c649/`.
2. **The Workshop stack** (on `prima/build`) is the Rust core, the compute, the page reader, the kernel books and the Next.js reader. See `crates/seqaddr-core`, `crates/compute`, `crates/seqpage`, `kernel/`, `books/`, `app/`.

The v17 design overview (`02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`) is the plan to join them: one front door, one guardian, one clerk that writes. **It is not built.** Until the clerk takes over claim and return, wf on GitHub is the authority (`README.md`, `02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`).

---

## 1. The people and models

| Who | What they do in the workflow | Source |
|---|---|---|
| **Matthew** | The Director. Person. Holds all authority (axiom 1). Gives grants, answers questions, and rules. | `01-axioms/Axioms.md`, `02-design/rulings/DIRECTOR-RULINGS.md` |
| **Prima** | Chief engineer and Prime (team lead) on pages. Plans each pass, issues packs, signs off, closes, publishes. | `04-workflow-sources/wf-tool-at-pin-3a88c649/wf-README.md` ("Who does what") |
| **Builders** | Grok-3, Grok-4 and Grok-5 are Grok builders. Grok-1 and Grok-2 are Codex's. A builder does one pass of work. | `05-status/BUILDER-BOARD.md` |
| **Checker** | Checks a returned pass. It is never the builder. Checker-1 is a Grok model that also drafts packs. | `wf-README.md`; `src/cmd.rs:1010` at the pin |
| **Observer** | Watches Prime for drift. A working path, not a ruling. | `wf-README.md` ("Checker and observer are working paths (T7, T8)") |
| **Claude** | Design only. Writes design drawings. Never writes code (t724u). | `02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` |

## 2. A page, its faces, and its counters

- A **page** is one unit of work. wf pages are folders `pages/<address>/` with a hash-chained log `log.jsonl`. **The log is the only truth.** Every other file on the page is a *view* printed from the log. People never edit views. If someone does, wf refuses to run until `wf verify <page> --fix` reprints them. (`wf-README.md`, "The picture"; `src/lib.rs` at the pin: the `edited` check before any write.)
- Page addresses look like `90.50.10.0404`: desk 90, shelf 50, book 10, page `0404`. A page number reads as `NDNN`; the second digit is the **band** (`0400` = dev band, `0700` = lab band). (`02-design/background/seqAddr.md` §6.1; `§11` for the lab band.)
- **Faces.** wf knows exactly nine faces, `00` to `08` (`src/page.rs:8`). What each one is, as wf prints it (`src/render.rs`, the `views` function):

| Face | wf name | Who writes it in wf |
|---|---|---|
| 00 | stamp / registry root | printed by wf; nobody writes it (`src/cmd.rs:256`) |
| 01 | agents card (the page's goal and rules) | Prime replaces it |
| 02 | pseudo code | Prime replaces it |
| 03 | menu | printed by wf |
| 04 | dev space: sections `goals`, `decisions` (Prime) and `responses` (person) | append only, by those roles (`src/cmd.rs:251-256`) |
| 05 | work: the passes. Printed from the log | nobody writes it by hand |
| 06 | prime notes | Prime appends |
| 07 | labs | **"Labs are not built in wf v0"** (`src/render.rs`) |
| 08 | connections | Prime replaces |

- The design-side meaning of the faces (D24 in `02-design/rulings/DECISIONS-INDEX.md`): 01 law, 02 schema, 03 operate, 04 user why, 05 tasks, 06 notes, 07 reserved, 08 map. Face **09** is the page log (R28 in `DIRECTOR-RULINGS.md`). **wf has no face 09.** It keeps the log in `log.jsonl`. That is a difference between the design and the tool.
- **Counters.** Face 05 is a *counted* face. Each pass is `05.NN`, from `05.01` to `05.98` (the wf README cites R9 for this; `05.99` is not a valid pass). Face 06 notes also count (`06.NN`). In the design, a counter's tail says its state: draft, pack, open, return, review, and bare = closed. (`02-design/background/seqAddr.md` §4 and §5.7.)
- **Seating (R2, R20, R22 to R24).** Seating a face means promoting it from draft to its lasting form, after a hostile trial by a *different view* (axiom 9). During this build, R2 lets a face be seated without Matthew's review. A fresh session of the same model counts as a different view (R20). The seated 05 is the *best version of the page's pack*. The 05 counter keeps climbing; a better pack is seated as an update, never as a rewrite (R23, R24, axiom 6). Seating is done by the kernel builder and checker (`kernel/MAP.md`, `docs/trial/`), **not by wf.** wf does not seat.

## 3. The loop, one pass at a time

This is the order wf enforces. The README states the rule: "entry 1 is the only init; ... draft, pack, claim, return, check, signoff, close" and a log that breaks the order is *unreadable* (`wf-README.md`, the long paragraph after the command table).

1. **Prime reads** faces 04 and 06 and the last closed pass, and writes a note on 06.
2. **`wf draft <page> --file pack.txt`** (Prime). Prime writes the plan. wf *pins* what Prime read (hash of face 04, face 06 and the last closed 05, plus the axioms and design file hashes).
3. **`wf pack <page> <NN>`** (Prime, or a *pack-delegate*). wf checks the plan, then **prints the pack files** from wf's own templates: `PACK.md`, `PROMPT.md`, `AGENTS.md`, `BUILDER-PROMPT.md`, `RETURN-TEMPLATE.md` under `pages/<page>/05.NN/`. Each file says "Printed by wf from templates/pack.txt. Do not edit." See `04-workflow-sources/example-issued-pack/`.
   - **Correction to the usual shorthand:** the templates are inside wf (the `templates/` folder in the wf source, versions v1, v3, v4, v5 chosen per pack). The `packs` branch holds the **issued** packs (`pages/<page>/05.NN/*`) that wf published, not the templates themselves.
4. **`wf publish-pack <page> [<NN>]`** (Prime). wf commits `pages/<page>` by path and pushes to the `packs` branch (`src/cmd.rs`, `publish_pack`). It refuses unless the run folder is on `packs`, and never force-pushes. Builders read their pack from there.
5. **`wf claim <page> <NN>`** (builder). First claim wins (`src/cmd.rs`, `claim`). A pass may not be claimed while the page is halted or the pass withdrawn.
6. **The builder works** on its own branch, in the files named under `may touch`. It fills the return file `RETURN-TEMPLATE.md` and commits it under `.workshop/returns/`.
7. **`wf return <page> <NN> --branch B --commit SHA --file PATH`** (the claim holder). wf checks the return file's shape (and in the why-first form, §4) and that only allowed files changed. `--push` merges the commit into the shared `returns` branch for it (`wf-help-text.txt`). `wf intake` (Prima) takes new log entries from `returns` into the run folder, only when the local log is an exact prefix.
8. **`wf check <page> <NN>`** (a checker). wf makes a throwaway worktree at the returned commit, runs the pack's `checks:` commands there, compares changed files to `may touch`, and records pass or fail. The rule: *the builder may not check its own work* (`src/cmd.rs:1010`). A failed check can be re-checked; a passed one cannot.
9. **`wf signoff <page> <NN> --outcome passed|failed|blocked|needs-authority`** (**Prime only**, `src/cmd.rs`, `signoff` calls `must_be(p, who, "prime")`).
10. **`wf close <page> <NN>`**. wf writes the close record (outcome, hashes, checker, signer, check summary). It refuses unless Prime signed off, and refuses to close "passed" if face 01 changed after the signoff.
11. If the builder is stuck it goes up to Prime (`wf elevate`). If Prime is stuck it goes up to the person (`wf elevate --to person`, `wf answer`).

### Other commands that really exist (from the help text, `src/lib.rs` HELP at the pin)

`init-page`, `set-prime`, `set-pack-delegate`, `grant`, `face-write`, `draft`, `pack`, `claim`, `withdraw`, `return`, `check` (with `--dry-run`), `signoff`, `close`, `elevate`, `answer`, `halt`, `resume`, `lockout`, `try-out`, `release`, `status`, `observe`, `verify`, `publish-pack`, `intake`, `board`, `help`. The full text is in `04-workflow-sources/wf-tool-at-pin-3a88c649/wf-help-text.txt`.

- **`wf board`** is read-only. It prints the work-order board (Draft, Ready, Working, Waiting check, Checked, Closed) from the log only. See `04-workflow-sources/WF-BOARD.md`.
- **Every writing command needs `--as <name>`** (or `WF_AS`).

## 4. Why-first tasks and decline reports

Template version 5 (`templates-v5/`, `src/why_first.rs`) makes each job in a pack carry a *why before the work*. A job block has four lines: `why:`, `status:`, `did:`, `issues:`.

- Allowed statuses: `done`, `partly-done`, `declined`, `need`, `blocked` (`src/why_first.rs`, `STATUSES`).
- A builder **may decline** a bad or incomplete task. It writes the decline in `did` and `issues`. It does not mark it done.
- A return with a missing why is **refused at return**. wf checks the *shape*, not whether the why is true; "a fake why is for the checker to judge" (`templates-v5/prompt.txt`).
- A declined or partly-done job defaults to *carried* even on a passed outcome; passed sign-off of such a job needs named cards and a note (`src/cmd.rs`, `signoff`; tests in `tests/page_why_first.rs`).
- A Prime override of a decline (`override_decline`) is **not seated**: the log kind does not exist yet, so wf refuses it (`src/cmd.rs`, `override_decline`).
- Why this exists: axiom 4 (Why) and axiom 5 (Frame). See `01-axioms/Axioms.md`.

## 5. Branches and safety rules

- **`prima/build`** is where Prima commits docs, the Workshop stack and plans. Prima never merges into `main` and never force-pushes.
- **`workflow`** holds the wf tool source. **`packs`** holds issued packs and their logs. **`returns`** is the one shared branch for builder returns. Each builder works on its own branch such as `grok3/<task>-<date>`; Checker-1 uses `checker1/...`; Claude's design drawings go on `claude-build/...`.
- **Pinning.** Everyone runs a *copy* of the wf binary built from one commit (`3a88c649`), so builders cannot change the tool they are run by (`wf-README.md`, "Set it up"). Builders use their own `CARGO_TARGET_DIR`.
- **Stage by path.** Commits stage files by explicit path, never `git add -A`.
- **One writer per page.** wf takes a `.wf-lock` file per write (`src/lib.rs`, `Lock`).
- **Lockout / release** (`wf lockout`, `wf release`): one worker may hold a lock on face 01, 04 or 05 (`src/cmd.rs:607`, `src/page.rs:182`). `claim`, `check`, `signoff`, `close`, `pack` all refuse while someone else holds the face 05 lock. A lockout left held blocks the page. This happened on 0424 (Grok-5, entry 26). Only Prime *or the person* may override a held lock, and the override needs the book Prime page `90.50.10.0000`, which does not exist yet. Prima typed it as Matthew's proxy (`05-status/BUILDER-BOARD.md`, "Events today").
- **No secrets in the repo.** Tokens, keys and passwords are never committed. The reader-app token stays in the browser; the compute reads tokens from a gitignored `books/.identities` file (`crates/compute/src/identity.rs`).

## 6. What is built vs design vs scaffolding

| Piece | Status | Evidence |
|---|---|---|
| wf (pack, claim, return, check, signoff, close, board, lockout, why-first, pack-delegate, intake, publish-pack) | **Built and in daily use**, pinned `3a88c649` | `wf-README.md`, `wf-help-text.txt`; test counts in `05-STATUS.md` |
| seqaddr-core, compute (one-writer HTTP service, delivery ids, token identity), seqpage, ask, Next.js reader, kernel books | **Built**, tested | `README.md`; `05-STATUS.md` (431 tests pass on `f01eff6f`) |
| Seating (R2 trial, kernel builder) | **Built for the kernel books**, partly applied | `kernel/MAP.md`, `docs/trial/` |
| v17 core design: guardian, clerk, template book, 7 pack states, registry on face 00 + band NN00, sign-in / punch clock | **Design only. Not seated.** No guardian, clerk or sign-in code exists on `prima/build` | `02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` |
| Template book `00.00.02` ("templates") | **Design only** | v17 design |
| Per-builder key and cloud sign-in | **Design only.** Order is fixed by Matthew's 12:58 PM CST ruling: thin per-builder key first, cloud sign-in off until it exists | `02-design/rulings/SIGNIN-PHASE1-RULINGS.md` |
| Sign-in phase 2 packs (0427.05.01 to .03) | **Scaffolding**: drafted/queued, not issued or built when the last board was written (Nov 30 5:32 PM EST) | `05-status/BUILDER-BOARD.md` |
| Labs face 07 in wf | Not built in wf v0 | `src/render.rs` |
| Shop board / WMS from the sign-in design | Design only | `SIGNIN-PHASE1-RULINGS.md` §2 |

## 7. Honest gaps (things a reviewer should push on)

Each is something I could confirm from source or docs. None is a ruling; I am flagging, not deciding.

1. **"Close and publish-pack are Prime-only" is not enforced by code at the pin.** In `src/lib.rs:219` and `:244`, `publish-pack` and `close` only refuse a *pack-delegate* (`src/pack_delegate.rs:32`). `close` itself (`src/cmd.rs`, `close`) requires that Prime *signed off*, but does not check that the person running `close` is Prime. Any named actor who is not a delegate could run it. A pack to fix this (0423.05.08, new `tests/page_close_who.rs`) was issued but not claimed when the board was last written (`05-status/BUILDER-BOARD.md`). Matthew's ruling says Prime-only; the tool is behind it.
2. **Names are not proven.** wf trusts `--as <name>`. The README admits the log "does not prove who wrote the log; see the known gaps" (`wf-README.md`). The sign-in design (per-builder key, guardian, clerk) exists to close this. It is not built.
3. **"Checker" is not an enforced role.** The only code rule is "not the builder" (`src/cmd.rs:1010`). Anyone else can check.
4. **Face 09 and the registry rules are design, not wf.** R19, R25, R28, R30, R32, R34, R36 describe face 00 locked/open fields, `00.counter`, face 09 log and frozen registered pages. wf has none of them. They live in the kernel and `seqpage` side (`crates/seqpage/src/face00.rs`) only in part. I did not audit how much.
5. **Two addressing worlds.** wf pages are folders and a `log.jsonl`. SeqAddr pages are `.seq` / book lines. The v17 design says the clerk will take over claim and return. No migration plan is written beyond v17.
6. **Locks can strand a page.** A held face-05 lockout blocked 0424 until Matthew's override was typed by proxy. The Prime page `90.50.10.0000` that would let Prime clear it does not exist (`BUILDER-BOARD.md` "Queued plans" item 5).
7. **Stale pack target.** Pack `0418.05.01` still targets `prima/build` and an old folder; it should be withdrawn and repacked (`BUILDER-BOARD.md`).
8. **The v17 text lags some rulings.** `02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` lists nine leftover wordings. Recorded rulings win.
9. **The `override-decline` log kind is not seated** (`src/cmd.rs`, `override_decline`), so Prime cannot yet override a decline.
10. **wf's own test count was not reproducible cleanly in a fresh box.** See `05-STATUS.md`.
11. **The <10 ms retrieval goal is not written in any repo doc I searched.** The nearest evidence is a measured lookup prototype in `02-design/background/SEQ-FILE-PLAN-TEST.md` (pyramid lookup about 0.03 ms to 0.01 ms for a seek) and `SEQ-PROTO-RESULTS.md`. Nothing measures the compute's HTTP path against a 10 ms goal. (This is why the Gemini prompt asks about it.)


=== END FILE ===

=== FILE: 04-workflow-sources/PACK-TEMPLATE.md ===

# Pack template: the fixed shape the compute fills

For Matthew. By Designer. A proposal (7), not a ruling. Nothing here is decided. Only you approve.
created: Mon 16 Nov 2026, 5:54 PM EST

## Change note (2026-11-17, 11:30 AM EST, Designer)

- P6 marked answered by Matthew, t239u (docs/review/DIRECTOR-WORDS-t239u.md:11). Not ruled. The four parts stay.
- Part 4: his words put AGENTS.md on face 01 as a card; see WORK-BOOK-CONCEPT.md F4.

## Change note (Mon 16 Nov 2026, 8:05 PM EST)

Folds the parts of Tester's check of the dev, work and lab pages (docs/review/DEV-WORK-LAB-PAGES-CHECK.md, 2f06fd3) that touch this file.
- P8: the override page is withdrawn. Your R21 says "No overrides for now" (DIRECTOR-RULINGS.md:83). Pack 1 is recorded instead as a one-time grant from you, plus the outside check's note.
- Lab page: shown as "not yet made" until a trial is needed (DEV-WORK-LAB-PAGES.md D1, D3).
- Face 05 clash with R22-R24 is raised there as D6; the packs here sit on work-page face 05 either way.

## Change note (Mon 16 Nov 2026, 7:10 PM EST)

Folds Tester's check (docs/review/PACK-TEMPLATE-CHECK.md, 3078e0f, "holds, with fixes"). Every cite in it was opened; see "Cites in Tester's check" at the end.
- New P6 (TOP): the builder has no road back to the compute (crates/compute/src/main.rs:4, :12).
- P1 reopened: your words fix only that unprompted and overflow come after the job items. Both orders are shown.
- The return gets the approved parts it lacked: deviations and their why, questions and permission asked, notes, and cost (W5).
- Matched pages: by written link both ways, not by number alone (new P7; R18, WL:60, axiom 8).
- Bootstrap: Tester's A (a script fills it) then B (an outside check) (new P8). Waits on W8. (The override page first proposed here was withdrawn at 8:05 PM: R21.)
- P3: start commit pinned at claim. P4: two more hashes. P5: the code copy ends at a pack, not "the day".
- Smaller: a refusal row (R37 item 8), two-writer rows named, branch filled as a value, example says "no book writes".

## Change note (Mon 16 Nov 2026, 5:56 PM EST)

Made consistent with Tester's check (docs/review/WORK-BOOK-CONCEPT-CHECK.md, 093c64a) and the concept fix (54b737d). It landed just after the first version of this file.
- The board exists, tail only (crates/seqaddr-core/src/state.rs:296-300). w02 adds columns.
- Pack 1 is a bootstrap exception: hand-written, entered as `pack` with no check. Needs your `7`.
- Every sheet and prompt box says "door open: not proof" until K8 step 1.
- Only the claim holder sends a return (state.rs:563-567). Git keeps only the commit hash.
- The sheet shape joins the W13 set (P5).

## Change note (Mon 16 Nov 2026, 5:54 PM EST)

New file. It holds the pack template, the handoff sheet, the return template and the AGENTS.md slot, for the first pack in docs/design/WORK-BOOK-CONCEPT.md (08625be). Tester's check (docs/review/WORK-BOOK-CONCEPT-CHECK.md) had not landed when this was written, so nothing from it is folded in.

## Cite key

- "t226u:N", "t227u:N": lines of your recorded words, docs/review/DIRECTOR-WORDS-t226u.md and docs/review/DIRECTOR-WORDS-t227u.md.
- "WL": docs/spec/workflow-loop.003.md. "R37 item N": docs/spec/DIRECTOR-RULINGS.md:195-204.
- "OWB": old work book (zip from Matthew), /tmp/oldwb/10.10.13.brand-clerk. "OWC": old Workshop clone (Amalgamour/Librarian, branch rebuild, de3b8eb), 10.workshop/10.10.work/10.10.12.rebuild/0117.pack-lint.
- "SPEC B2": docs/design/WORK-BOOK-SPEC.md:96-131 (Tester's eight AGENTS.md sections).

## Why this file

Your words: "But you should hand the jobs to the compute, It basically gives you a constand template that won't drift. Otherwises you will." (t227u:5)

In plain words:
- Prima hands each job to the compute.
- The compute gives back the job in a fixed shape. The shape is the same every time.
- Prima writes only the thinking parts. The compute writes the rest.

You also ruled it: "The compute fills templates, bindings, and hashes, and the model writes only the judgment." (R37 item 3, DIRECTOR-RULINGS.md:197)

## The four sheets, in plain words

1. **The pack.** The job. Prima writes what to do and why. The compute adds where it lives, its step, and the start point in the code.
2. **The handoff sheet.** What the builder gets. The compute makes it fresh from the records. Nobody types it. (Side label: S06 manifest, WL:220.)
3. **The prompt box.** The part of the handoff sheet you paste into Cursor or Grok Builder.
4. **The return.** What the builder hands back. Your words put unprompted and overflow last (t226u:11). The rest of the order is open (P1).

One rule for all four: if the compute cannot find a value, it writes "not available". It never guesses. ("Couldn't look" is kept separate from "isn't there", R37 item 6, DIRECTOR-RULINGS.md:200.)

## Where the shape comes from

- The pack header and work cards: WL:101-118 (sections 5.1, 5.2).
- The templates and the check list: WL:228-245 (section 8). The templates are not seated yet: "`7`: seat the workflow card types and templates through the kernel's drafting path." (WL:232)
- The handoff sheet: WL:220 (S06).
- The steps a pack moves through: docs/spec/seqAddr.md:128-140 (section 4, tails); crates/seqaddr-core/src/tail.rs:79-91.
- The return: WL:185-193 (section 6.2); t226u:11.
- The old work book used the same parts: Overview, Do, Stop if, a return file, and numbered jobs with Ask and status (OWB 0501.brand-clerk/05.02.md:17-36). Its return had Did, Blocked, Need, Evidence (OWB 0101.brand-clerk/05.02.return.md:11-23).
- The old pack-lint page wanted this and never built it: "Not the lint command. That command is a later pack." (OWC 01.md:26). Its returns drifted by hand: "This file is 05.01.pack.md. It is ready." (OWC 05.01.return.md:21).
- The builder's first sheet: SPEC B2, eight sections. They map onto pack fields below, so there is one shape, not two.

## 1. The pack template

In plain words: Prima fills the left part (what and why). The compute fills the right part (where, when, from which code). Most fields have one owner. Rows 11, 18 and 20 have two: Prima writes, the compute checks.

| # | Field | Filled by | Why that owner | Source | SPEC B2 section |
|---|---|---|---|---|---|
| 1 | address (page, face 05, counter NN) | compute | the compute gives out the next free slot | WL:105-116; seqAddr.md:128 | 1 Header |
| 2 | tail | compute | only the compute moves draft -> pack and review -> closed | crates/seqaddr-core/src/state.rs:548-556 | 1 Header |
| 3 | by (who made it) | compute | the gate knows who is calling; a model cannot claim to be someone else | WL:105 | 1 Header |
| 4 | made at | compute | real clock, not typed | proposal (7) | 1 Header |
| 5 | pack hash | compute | a hash is a binding (R37 item 3). Taken at draft -> pack; pack 1 skips that step, so it is hashed when it is put (P4) | DIRECTOR-RULINGS.md:197 | 1 Header |
| 6 | claim owner | compute | first claim wins, recorded at pack -> open | state.rs:543, :561 | 1 Header |
| 7 | repository baseline: repo, branch, start commit | compute | repo and branch are values the compute fills, not fixed text. The start commit is pinned at claim, not at pack time (P3) | WL:116 (`7` on format) | 1 Header |
| 8 | files to pull from GitHub | compute | taken from the frame paths (field 15), checked to exist | R37 item 7, DIRECTOR-RULINGS.md:201 | 8 Links |
| 9 | predecessor (earlier pack or return) | compute | it is in the records | WL:115 | 8 Links |
| 10 | linked pages: dev 04NN, lab 07NN | compute | the compute finds them by number and title (R18), then follows face 08 links both ways. Only a page linked both ways is shown as linked. Otherwise "found, not linked" (`7.8`), never a lookalike (P7). A lab page made only when a trial is needed shows "not yet made" until then | WL:59-61; DIRECTOR-RULINGS.md:71-72; Axioms.md:27 | 8 Links |
| 11 | authorized (the approval the job rests on) | Prima names it; compute checks it | only you grant authority; the compute refuses a name that does not resolve | WL:106, :239; Axioms.md:13 | 1 Header |
| 12 | lead | Prima | a judgment | WL:107 | 1 Header |
| 13 | axioms | Prima | a judgment | WL:108 | 1 Header |
| 14 | outcome (done looks like) | Prima | a judgment | WL:109 | 2 Done looks like |
| 15 | overview (why) | Prima | a judgment; links to dev page face 04 | WL:110 | 3 Why |
| 16 | frame: may touch, must not touch | Prima | scope; the compute checks it sits inside the grant | WL:111-112, :241 | 4 Frame |
| 17 | stop if | Prima | a judgment | WL:111 | 4 Frame |
| 18 | grant (allowed operations and targets) | Prima writes; compute checks | must sit inside your approval | WL:112, :241 | 4 Frame |
| 19 | frame id | Prima | names the approved work frame | WL:113 | 1 Header |
| 20 | risk: proposed / floor / effective | Prima proposes; compute records floor and effective | WL says so | WL:114 | 1 Header |
| 21 | jobs list: w01, w02 ... (type, title, reason, target, ask) | Prima | the work itself | WL:118-124, :240 | 5 Work cards |
| 22 | checks (commands that say pass or fail) | Prima | a judgment; the reviewer-only items are listed apart | SPEC B2 row 6 | 6 Checks |
| 23 | read first (rulings, files) | Prima | a judgment; the compute checks each link opens | SPEC B2 row 8; R37 item 7 | 8 Links |
| 24 | hand back | compute | fixed text: "return by the return template (part 3)" | t226u:11 | 7 Hand back |
| 25 | refusal | compute | a pack that fails its check stays draft. The compute hands back the rule, the field, and why (R37 item 8: refuse with a handback) | DIRECTOR-RULINGS.md:202; WL:171 | 7 Hand back |

All 25 rows are a proposal (7). Rows 4, 5, 7, 8, 22, 23, 24, 25 add to Prima's list (see Differences).

Not yet in the table: R37 item 5, "Selected, pending, and accepted are separate states" (DIRECTOR-RULINGS.md:199). The board shows outcome only. Where those states show is open (7).

## 2. The handoff sheet template

In plain words: before each handoff the compute reads the live records and prints this sheet. It is a view. It is never stored as a new authority (WL:220). If a record changes, the sheet is made again.

| Field | Filled by | From |
|---|---|---|
| door label: "door open: not proof" until K8 step 1 lands | compute | WORK-BOOK-CONCEPT-CHECK.md:126 |
| sheet made at, and the last log line read | compute | the log |
| pack text (fields 1-24) | compute | the pack counter |
| tail | compute | the counter |
| claim holder, or "not claimed" | compute | state.rs:561 |
| dev page 04NN and lab page 07NN: "linked", "found, not linked", or for the lab "not yet made" | compute | row 10; P7 |
| earlier returns on this slot and its predecessor: "none" only if looked and empty; "not available" if it could not look; a stale review is marked stale | compute | state.rs:575; R37 items 4, 6 |
| repo, branch, start commit (pinned at claim) | compute | P3; "not available" if not reached |
| approved design revision and grant | compute | WL:220; "not available" until built |
| AGENTS.md version and hash | compute | part 4 |
| sheet hash: the sheet as given | compute | P4 |
| prompt box text | compute | this template |

**The prompt box.** You paste this as it is. Nothing in it is typed by Prima. Angle brackets show what the compute fills.

```
=== WORKSHOP JOB <page>.05.<NN> ===
Sheet: made <time EST> from log line <n>. Pack hash <hash>.
Door: open (K8 step 1 not done). Records are not proof.
You are: <builder>. Claim: <claim owner | not claimed>.
Repo: <repo>  Branch: <branch>  Start: <commit pinned at claim>
Read first: AGENTS.md (version <v>, hash <hash>)
Pack: <page>.05.<NN>  Tail: <tail>
Dev page: <04NN.keyword> <linked | found, not linked>
Lab page: <07NN.keyword> <linked | found, not linked | not yet made>
Earlier returns: <list | none>
Jobs: <w01 title>; <w02 title>
Stop if: <stop if>
Not available: <fields | none>
Hand back: one return, in the return template order,
by the road back in P6 (not settled). Do not edit AGENTS.md.
=== END JOB ===
```

## 3. The return template

Your words: "Yes returns, must state what was done, what was created, what the model noticed, an unprompted and overflow from the model should be captured for review at the end of the return. After the job items." (t226u:11)

What your words fix: unprompted and overflow come at the end, after the job items. They do not say where done, created and noticed go. So the order is open (P1). Both orders are shown. Every part is in both.

| Part | Filled by | Source | Order A (earlier) | Order B (Tester) |
|---|---|---|---|---|
| what was done | builder | t226u:11 | 1 | inside each job item |
| what was created: exact file paths | builder | t226u:11; WL:189 | 2 | inside each job item |
| what the model noticed | builder | t226u:11 | 3 | 3 |
| job items: w01, w02 ... each done, blocked or need, with its evidence, and any deviation with its why | builder | WL:189-191 (deviations: S02, WL:189) | 4 | 1 |
| proof: commit SHA(s) and test output | builder | your yes on change 3 (t226u:11); WL:189 | 5 | inside each job item |
| questions, permission asked, solutions proposed to what blocked it | builder | WL:192 | 6 | 2 |
| what it did not do | builder | R37 item 10, DIRECTOR-RULINGS.md:204 | 7 | 4 |
| notes, with a why | builder | WL:193 | 8 | 5 |
| cost: time, tries, tokens, dollars; "not reported" is not zero | builder | W5, WORK-BOOK-CONCEPT.md:263-267 (still open) | 9 | 6 |
| unprompted | builder | t226u:11; WL:193 | 10 | 7 |
| overflow | builder | t226u:11; WL:193 | 11 | 8 |

Order B option (Tester): a one-line summary on top, made by the compute from the job results, not typed.

**Who sends it.** Only the model that holds the claim (crates/seqaddr-core/src/state.rs:563-567). Today that model cannot reach the compute (P6). The compute returns only in recovery (:566-571). Prima does not relay it. The return text goes in once, through the gate. Git holds the code and the commit hash, never the return text and never books/ (W10).

Unprompted and overflow come last, after the job items. Notes, unprompted and overflow may each be empty, with a why (WL:245).

**What the compute adds or checks** (all planned, 7):
- **delivery id:** the builder sends one. A retry with the same id gets the first answer back, and the id can never carry new content (R37 item 2, DIRECTOR-RULINGS.md:196; docs/design/CORE-AND-TOOLS-SPEC.md:264).
- **return hash:** the compute hashes the return when it moves open -> return. A review is tied to that hash (R37 item 4, DIRECTOR-RULINGS.md:198).
- **commit exists:** the compute checks each SHA in part 5 is on Amalgamour/Workshop. A missing one blocks acceptance (WL:244).
- **shape:** all eleven parts present, in the order you pick (P1) (WL:244-245).

## 4. The AGENTS.md slot per work page (W2, proposal 7)

W2 is still open. This is a proposal only.

- **Stored on the page.** The work page keeps one AGENTS.md, written only through the compute. Matthew, t239u: "01 holds the agents.md as a card." (DIRECTOR-WORDS-t239u.md:10). Whether the per-job file stays as a copy is WORK-BOOK-CONCEPT.md F4.
- **A copy per job.** For each job, the compute writes a copy at the root of a fresh worktree. The copy carries the page version it came from and a hash (SPEC B2; docs/design/WORK-BOOK-SPEC.md:381-388).
- **One shape.** The copy is the pack's fields in SPEC B2 order (the last column of part 1). AGENTS.md adds nothing the pack does not hold.
- **No edits.** The builder never edits it. If the page changes, old copies go stale (R37 item 4).

## 5. Filled example: the first pack

The first pack from the concept: the handoff sheet and the board, read-only. Values in <...> are placeholders. No real SHA is shown.

**Bootstrap exception (proposal, 7; the approval is yours; waits on W8).** Pack 1 cannot pass through the tool it builds. It goes in as `pack` with no check (crates/seqaddr-core/src/tail.rs:95-97). To keep hand-typed shape out (t227u:5), Tester's way (P8):
- A. A one-off script reads the field rows of part 1 as its only shape. It fills the compute rows from real sources and leaves Prima's rows empty for Prima.
- B. A different view (not Prima, Designer or Tester) checks it field by field against WL:238-250, and the check is recorded before it goes in.
- No override page (R21, DIRECTOR-RULINGS.md:83). The exception is recorded as your one-time grant (a t-number) and B's check note, both named in the pack (P8).
- It is the first real use of the claim route while the K8 door is open. One time only.

```
address:     <page>.05.<NN>                      (compute)
tail:        pack (bootstrap: filled by script A, checked by B, P8) (compute)
by:          <Prima's token name>                (compute)
made at:     <time EST>                          (compute)
pack hash:   <taken when put; not available: no hashing yet> (compute)
claim:       not claimed                         (compute)
baseline:    <repo> <branch> <commit pinned at claim>   (compute)
pull:        crates/compute/src/lib.rs, crates/compute/src/store.rs,
             crates/seqaddr-core/src/state.rs,
             crates/compute/tests/               (compute)
predecessor: none                                (compute)
linked:      <04NN.keyword>; lab: not yet made (by link only, P7) (compute)
authorized:  <a fresh t-number from you, P2>     (Prima; compute checks)
lead:        <lead letters>                      (Prima)
outcome:     the compute prints the handoff sheet and the board (Prima)
overview:    t227u:5, t226u:9                    (Prima)
may touch:   the four paths above                (Prima)
must not:    books/, kernel/, docs/              (Prima)
stop if:     a field needs a stored 05.00 (R9), or any book write (Prima)
grant:       no book writes; code edits in the four paths only: one route, board columns, one test file (Prima)
risk:        proposed <low>; floor <compute>; effective <compute>
w01:         handoff sheet route, one slot, fixed shape (Prima)
w02:         add claim, reviewer, outcome to the existing board
             (state.rs:296-300), still from the log (Prima)
checks:      cargo test --workspace; reviewer: no test removed,
             routes write nothing                (Prima)
read first:  docs/design/PACK-TEMPLATE.md; WL:160, :220 (Prima)
hand back:   return by part 3                    (compute)
```

## 6. Exists today, and planned

- **Exists today:** the tail rules (crates/seqaddr-core/src/tail.rs:79-99). The compute answers only on its own machine, 127.0.0.1, unless started with --allow-remote (crates/compute/src/main.rs:4, :12). The claim and one-step tail move through the gate, with first claim wins, claim recorded, the return on the same counter, and no builder reviewing its own return (crates/seqaddr-core/src/state.rs:543-581; crates/compute/tests/http.rs:134, :139). A board of tails, built from the counters, never stored (crates/seqaddr-core/src/state.rs:296-300; crates/seqaddr-core/src/resolve.rs:182-188).
- **Planned, not seated:** every template in this file; the check step (WL:171, :236-245); the handoff sheet; the board's claim, reviewer and outcome columns; the prompt box; hashes; delivery ids; the commit check; the AGENTS.md copy. WL:232 still says `7`. No hash or delivery-id code exists in crates/compute or crates/seqaddr-core today.

## 7. Open questions, top three first

Carried, not repeated: W2 (AGENTS.md slot), W8 (page type), W9 (return on the same counter), W10 (a push is not a book change), W11 (board is a view), W12 (which piece first), W13 (seat templates first), all in docs/design/WORK-BOOK-CONCEPT.md and docs/design/WORK-BOOK-SPEC.md. D1-D5 in docs/design/DEV-WORK-LAB-PAGES.md.

Which wait on W8: P8 waits on W8 (pack 1 needs a page, and its type locks once set: R36, DIRECTOR-RULINGS.md:189-190). The others do not.

### P6 (TOP). How does the builder hand back? (ANSWERED, t239u)
**Answered by Matthew, t239u (DIRECTOR-WORDS-t239u.md:11).** Answered, not ruled; no R-number.
- His words: "3. Yes, see 2."
- Designer reading (7): yes to P6 with WORK-BOOK-CONCEPT W10, per Prima's mapping (DIRECTOR-WORDS-t239u.md:13). "see 2" reads as: the return lands on the 05 pass he describes in item 2. The two changes named in part 2 are read as covered by this yes (7: confirm). The four parts below are kept as asked.
1. **Question.** The builder runs on your computer. The compute answers only on its own machine (127.0.0.1), unless started with --allow-remote (crates/compute/src/main.rs:4, :12). The builder also has no writer token (crates/compute/src/identity.rs:3-7). So it cannot claim or return. How does the return get back?
2. **Proposed answer (Designer, 7).** Now: when the compute records the claim, it makes a one-job pass (a single-use code) and prints it in the prompt box. The builder puts its return in one file at a fixed path in its pushed commit, outside books/. After Prima pulls, the compute (not Prima) reads that file, checks the pass and the claim, and records it as the claim holder's return. The pass then dies. Later: once the local Workshop runs on your machine (t212u:6), the builder hands back to that compute directly. Not proposed: opening the compute to the network with --allow-remote.
3. **Why.** No new door to the network (your Host check, R33 item 4, DIRECTOR-RULINGS.md:165-166). Who gets hurt otherwise: you, queueing a model that can never hand back (Tester); or, with an open port, anyone who finds it. Two changes this needs, both for your yes: W10 said the return text never goes in git; and today only the claim holder's own token may return (crates/seqaddr-core/src/state.rs:563-571).
4. **Axioms checked.** 1 [Axioms.md:13] pass: no new network grant; the compute grants one job only. 3 [Axioms.md:17] pass: the compute leads the transfer. 6 [Axioms.md:23] pass: the return names its claim and commit. 8 [Axioms.md:27] tension: the return travels through git, then the book; two places for a time. 9 [Axioms.md:29] tension: untried.

### P1 (TOP). Which order does a return use?
1. **Question.** Your words: "what was done, what was created, what the model noticed, an unprompted and overflow from the model should be captured for review at the end of the return. After the job items." (t226u:11). They fix one thing: unprompted and overflow go last, after the job items. Do done, created and noticed go before the job items (order A), or inside and after them (order B)?
2. **Proposed answer (Designer, 7, now with Tester).** Order B, with a one-line summary on top made by the compute from the job results, not typed. You still read "what was done" first, and each done-line sits next to its job. Earlier this file said order A was your order. That was too strong: your sentence does not place done, created or noticed. You pick. Tester's way to pick: see both orders filled for one small job.
3. **Why.** WL:189-193 and the concept (WORK-BOOK-CONCEPT.md:167-174) put job items first. Who gets hurt otherwise: the reviewer, matching a done-line to its job by hand; or you, reading two shapes.
4. **Axioms checked.** 2 [Axioms.md:15] pass: one order, once picked. 4 [Axioms.md:19] pass: the why is recorded. 5 [Axioms.md:21] pass. 9 [Axioms.md:29] tension: untried.

### P8 (TOP). How is pack 1 made, if not by the tool? (waits on W8)
1. **Question.** Pack 1 cannot pass through the tool it builds. Hand-writing it is the drift you warned about (t227u:5), and it goes in with no check (crates/seqaddr-core/src/tail.rs:95-97). How do we make it safely?
2. **Proposed answer (Designer, 7, Tester's A then B).** A: a one-off script reads the field rows of part 1 as its only shape. It fills the compute rows from real sources (token name, clock, git SHA, the next free slot) and leaves Prima's rows empty for Prima. B: a different view (not Prima, Designer or Tester) checks it field by field against WL:238-250, and the check is recorded before it goes in as `pack`. No override page: "No overrides for now" (R21, DIRECTOR-RULINGS.md:83). Pack 1 changes no rule. The code already lets a pack be put as `pack` (tail.rs:95-97); what it skips is a check step that is not built yet. So it is recorded as a one-time grant, in three parts: (1) your yes, in your words, recorded by Prima in docs/review/DIRECTOR-WORDS-tNNNu.md, naming pack 1 only and its end; (2) pack 1's `authorized` names that t-number (P2); (3) B's field-by-field check, recorded as a note on the work page's face 06 and named in pack 1's read-first. The compute's log line for the put says "bootstrap: unchecked, grant tNNNu". It is hashed when put (P4). The grant ends when pack 1 closes.
3. **Why.** The script is not a second template: it reads this one. Who gets hurt otherwise: every later pack that copies a bad first one.
4. **Axioms checked.** 1 [Axioms.md:13] pass: granted by you and recorded, not claimed. 2 [Axioms.md:15] pass: one shape, read not copied; no override page (R21). 6 [Axioms.md:23] pass: the pack and the log line link back to your grant. 9 [Axioms.md:29] pass: an outside check before it goes in. 7 [Axioms.md:25] tension: no approval ids exist, so `authorized` names a t-number the compute can only check as text. 8 [Axioms.md:27] tension: the grant lives in a docs/review file, not a book line.

### P7. Are pages linked by number, or by a written link?
1. **Question.** You ruled pages "are matched by the CC and the title" (R18, DIRECTOR-RULINGS.md:71). The workflow draft adds: a set needs face 08 links both ways (WL:60, proposed F.2). Which does the compute use?
2. **Proposed answer (Designer, 7).** Both, in order. The number and title find the pages (R18). Only face 08 links both ways make them "linked". A page found but not linked is shown as "found, not linked" and raised (`7.8`), never used as if linked. Tester's version says "not available"; I keep "found" so you can see the page exists. This narrows R18, so it needs your yes.
3. **Why.** Axiom 8: "two pieces that match are not connected by matching" (Axioms.md:27). Who gets hurt otherwise: a builder handed the wrong design page because it shared a number.
4. **Axioms checked.** 8 [Axioms.md:27] pass. 6 [Axioms.md:23] pass: "Travel by written connections (8), not by what matches." 7 [Axioms.md:25] pass: an unlinked page is reported, not guessed. 1 [Axioms.md:13] tension: it narrows your R18. 2 [Axioms.md:15] tension: seqAddr.md:243 still makes a set by number; F.2 is not seated.

### P2. Who fills "authorized"?
1. **Question.** Prima's list gives authority to Prima. Should Prima write the approval, or only name it?
2. **Proposed answer (Designer, 7).** Prima names the approval id. The compute resolves it to your approved revision, and keeps the pack at draft if it does not resolve (WL:239). Until approval ids exist, Prima names the ruling or your t-number, and the compute checks the text exists in DIRECTOR-RULINGS.md or docs/review (Tester). Weak, but not a guess. Pack 1 needs a fresh t-number, not an old one stretched.
3. **Why.** Authority is granted, never claimed (Axioms.md:13). Who gets hurt otherwise: you, if a model writes its own authority.
4. **Axioms checked.** 1 [Axioms.md:13] pass. 6 [Axioms.md:23] pass: the pack names its approval. 7 [Axioms.md:25] tension: no approval ids exist yet. 8 [Axioms.md:27] tension (Tester): the name points to a file, not a book line.

### P3. Where does the start commit come from, and when?
1. **Question.** The compute cannot read GitHub. What does the sheet show for the start commit?
2. **Proposed answer (Designer, 7, with Tester).** Prima's push step sends the SHA it pushed through the gate. The compute checks that SHA exists in the local repo, then pins it at claim time, not pack time, because the branch may move in between. The builder's return states the commit it really started from. A mismatch blocks acceptance (WL:244). Until then, "not available".
3. **Why.** No new outside door for the compute (R33 item 4, DIRECTOR-RULINGS.md:165-166). Who gets hurt otherwise: the reviewer, comparing against the wrong base.
4. **Axioms checked.** 6 [Axioms.md:23] pass: the start is recorded. 7 [Axioms.md:25] pass: "not available", not a guess. 1 [Axioms.md:13] pass: no new grant. 8 [Axioms.md:27] tension: git and the book hold different halves.

### P4. What is hashed, and when?
1. **Question.** Which hashes does the compute keep?
2. **Proposed answer (Designer, 7).** Five: the pack at draft -> pack; the pack when put, for pack 1, which skips that step; the handoff sheet as given; the AGENTS.md copy; and the return at open -> return. The method is `7`. Tester's larger option, each log line carrying the hash of the one above, is its own later pack.
3. **Why.** A review must match what it read (R37 item 4, DIRECTOR-RULINGS.md:198). The builder reads the sheet, not the pack. Who gets hurt: you, approving work done from a sheet nobody can replay.
4. **Axioms checked.** 6 [Axioms.md:23] pass. 9 [Axioms.md:29] pass: review binds to a version. 2 [Axioms.md:15] pass: a hash is not a copy. 7 [Axioms.md:25] tension: method not chosen.

### P5. Where does the sheet shape live, and when does the code copy end?
1. **Question.** The sheet shape belongs with the seated templates (W13). Pack 1 needs it first. "Ends the day the template is seated" has no date, because nothing is seated (WL:232 is still `7`). When does the code copy end?
2. **Proposed answer (Designer, 7).** Seat it in the W13 set. For pack 1 only, a code copy that names this file. It ends when pack 2 closes passed; pack 2 seats the templates (WORK-BOOK-CONCEPT.md:152). If pack 2 does not pass, the copy stays and is raised, not left quietly.
3. **Why.** You get the prompt box sooner, and the copy has a real end. Who gets hurt otherwise: every worker, if the code copy outlives the seated one.
4. **Axioms checked.** 2 [Axioms.md:15] tension: a second copy, for a time. 1 [Axioms.md:13] pass: you approve the exception. 8 [Axioms.md:27] pass: it names this file. 7 [Axioms.md:25] pass: marked `7`, with a stated end.

## Differences from Prima's list

- Prima's list has the compute fill address, counter, tail, hashes, claim owner and files to pull. Kept. I added made-at, by, predecessor, matched pages, and the fixed hand-back line to the compute, each with a reason in part 1.
- Prima's list gives "authority" to Prima. I split it: Prima names the approval, the compute checks it (P2).
- Prima's list gives "scope" to Prima. Kept, as frame, stop if and grant; the compute checks the grant (WL:241).
- Risk is shared: Prima proposes, the compute records the floor (WL:114). It is the one field with two writers, as WL says.
- Hashes: no hash code exists today. They are planned.
- The return order Prima gave is one reading of your sentence. Your sentence fixes only that unprompted and overflow come after the job items (P1).
- Prima's add-on says the sheet shape goes in a seated template, not code. Agreed as the goal. For Pack 1 only, I keep Tester's option of a named code copy (WORK-BOOK-CONCEPT-CHECK.md:155-156), ending when pack 2 closes (P5).

## Cites in Tester's check, opened

- Pass: crates/compute/src/main.rs:4 (non-loopback refused unless --allow-remote) and :12 (default 127.0.0.1:7700). WL:189, :192, :193. WORK-BOOK-CONCEPT.md:167-174 (jobs first). R18 (DIRECTOR-RULINGS.md:71-72). R33 item 4 (:165-166). tail.rs:95-97. WL:238-250.
- Close: store.rs:731-733 for `by` from the token; the comment is at :730, the code at :731-733. W5 is at WORK-BOOK-CONCEPT.md:263-267 (Tester wrote 264-267).
- Differs: Tester placed the R7 override page in the behavior range 0020-0049; R7's own reading (DIRECTOR-RULINGS.md:32) puts it in 0001-0009. Moot now: Tester withdrew the override page under R21 (DEV-WORK-LAB-PAGES-CHECK.md, 2f06fd3), and P8 no longer uses one.
- Not here: Tester's note that WORK-BOOK-CONCEPT.md says "three paths" where four are listed is a fix for that file, not this one.


=== END FILE ===

=== FILE: 04-workflow-sources/WF-90.30.md ===

# wf: ready for next week (the spec)

state: describes the wf tool on branch `workflow` at a00bc53 (GitHub Amalgamour/Workshop, branch workflow). The pinned binary is `/workspace/workshop-build/wf-bin/wf`, built from a00bc53. The old pin is kept as `wf-8eb1fdb`.
made: Wed 18 Nov 2026, by Prima, because Matthew asked (t303u): "Make sure you are writing the spec documentation to go with the work. So I can understand what we did and have the why's in there."
page: 90.30.00.0001 "wf: ready for next week". The story of how it was built is in docs/journal/2026-11-18-wf-90.30.md.
code: `/workspace/workshop-build/workflow` (line numbers are from a00bc53).
page record: `/workspace/workshop-build/wf-run/pages/90.30.00.0001/` (log entries 1-37). Tester checks are entries 9, 18, 26 and 35.

How to read the labels:
- A line in square brackets at the end of a point is a side label for engineers. It names the code (file:line) or a page log entry.
- `7` means "not complete yet" (axiom 7). Here it marks a gap or a question for Matthew.
- File paths are short: `chars.rs` is `src/chars.rs` in the workflow worktree.

---

## 1. What this work is

**wf is ready for daily use next week.** The gaps found while running pages 90.10 and 90.20 are closed, so a person and models can run a page without hand fixes or misleading hints.

Matthew already allowed this work. t267u is the authority on the `workflow` branch. t285u Q3 asked us to record the gaps and get wf ready for next week.

The grant (what builders may change): `src/`, `tests/`, `templates/`, `README.md`, `AGENTS.md`, `examples/`. [page stamp, entry 1]

Not in this work: wf merging accepted work (waits on Matthew's T1), names proven by keys, labs, and face 09. [face 04, entry 3]

## 2. Halt and resume

**What:** Prime or the person can stop a page, and start it again. Both need a note with a reason and a (ref). Both are log entries. Halt is refused while a pass is open (pack, open, return or review).

On a halted page, status shows who stopped it, when, and why. Next says who can resume, and never says "next: draft". Draft, pack and claim are refused, and the message says how to resume. Observe does not report a stall on a halted page.

**Why:** On pages 90.10 and 90.20, status still said "next: draft" after a halt that was only a note. People thought they should start new work. A real halt must say so, and must stop new work, until someone with authority resumes it. [entry 4]

The halt only stops a tool that knows the command. The old pin (8eb1fdb) ignores halt. The pin was rebuilt from a00bc53 at about 3:10 PM EST, so halt is now live.

[code: cmd.rs:66-97 (`not_halted`, `prime_or_person`, `halt`, `resume`); used at draft :232, pack :327, claim :380; status.rs:9-16, :43-46, :95; tests/wf.rs:1114, :1133, :1147. Docs: AGENTS.md:39-40, README.md:72-73. Pass 05.01; Tester entry 9; closed entry 11.]

## 3. A draft waits; overlap only on purpose

**What:** `wf draft` is refused while any earlier pass is not closed (draft, pack, open, return or review). The message names that pass and its next step. A pass still at draft can be redrafted with `--pass`.

Prime may draft a second pass while another is already packed and open, only by naming that pass with `--overlap-ok NN` and a why with a (ref). Without the flag, the refusal stands. A pass that still sits at draft cannot be overlapped. The pack still refuses two open passes that would touch the same files, unless the same flag is used.

**Why:** On 90.20, a draft was accepted while a pass was still open. The pack later refused it as a stale pin. That wasted a step and hid the real problem. The default must wait.

Matthew also ruled that several models can sit at one page (t262u: "sometimes multiple models can sit at this"). So the wait can be lifted on purpose, with a named pass and a why, never by accident.

Pass 05.01 first ended parallel drafts for everyone. That went against the ruling. Pass 05.02 put `--overlap-ok` back, and restored the pack-overlap tests that 05.01 had dropped. Pass 05.03 made the docs cite t262u, not t285u, as the authority.

[code: cmd.rs:230-279 (draft), :253-263 (wait), :292-305 (`overlap_ok_flag`), :307 (pack overlap); tests/wf.rs:217, :1171, :1200, :1245, :1259, :1476. Docs: AGENTS.md:34, README.md:84. Passes 05.01-05.03; Tester entries 9, 18 (w01 held) and 26 (w03 held).]

## 4. Hints and docs paths

**What:** When a log entry is saved but the views fail to reprint, the hint now says "logged as entry N; views not reprinted (CAUSE); run wf verify PAGE --fix". It names the real cause and the page id.

`+1` is no longer read as pass 1. A request for pass 100 prints "no pass 100", not "05.100".

AGENTS.md and the job box name `docs/AXIOMS.md` and `docs/DESIGN.md` as files in the kit folder (the folder with `src/` and `AGENTS.md`). That path works from a run folder that only holds `pages/`. AGENTS.md and README also say: when an old and a new build share a `CARGO_TARGET_DIR`, run `cargo clean -p wf` and touch the sources between them, or the new tests may run against the old binary.

**Why:** The old "logged as" hint did not say why the reprint failed, or which page to fix. The "+1" and "05.100" outputs were cosmetic lies. Docs used to point at `docs/AXIOMS.md` as if it sat beside `pages/`, which it does not in a run folder. A shared build folder had already caused stale binaries to judge new work. [entry 4]

[code: render.rs:327-331; cmd.rs:104-110; page.rs:146-152; tests/wf.rs:1066, :1089, :1274, :1288. Docs: AGENTS.md:4-5, :23-26; README.md:46-47, :116-118. Pass 05.02; Tester entry 18 (w02 and w04 held).]

## 5. The 99-pass test is fast

**What:** The test that refuses a 99th pass still does the real refusal. It no longer starts 98 real processes. It writes 98 closed passes through the tool's own library, then runs the draft command. It must finish in under 10 seconds. The suite now finishes in about 2 seconds.

**Why:** After 05.01, that test took about 85 to 90 seconds. That slowed every check. The rule itself (after 98, ask Prime) was not changed.

[code: tests/wf.rs:1035, helper at :149; `src/lib.rs` lets tests call the tool's own library. Pass 05.02; Tester entry 18 (w04 held).]

## 6. Past views keep the template they were packed with

**What:** Packed job boxes (AGENTS.md, PROMPT.md, and the return template) reprint from the template version stored in the pack entry.

- A missing field, or the string "1", means v1: the 8eb1fdb text, kept in the binary under `templates/v1/`.
- The string "2" means v2: the current `templates/` text.
- Any other value is refused. The message names the page and the pack entry.

New packs record version 2. Escape and other output changes do nothing to clean text, so past real pages still verify, and `verify --fix` changes no file on them.

**Why:** Pass 05.02 edited the templates. The new binary then reprinted every past job box with the new wording. `wf verify` failed on pages 90.10, 90.20 and 90.30. `--fix` would have changed what past builders were handed. That breaks axiom 6: the past stays. This was the stop-if case. Tester caught it. [entry 18]

Pass 05.03 added the version field so a template change applies only to new packs. Pass 05.04 made the field strict: only a missing field or the string "1" is v1, and only the string "2" is v2. A number, a blank, or any other value is refused. [Tester entry 26 found a non-string was read as v1; entry 35 confirmed the strict rule.]

[code: render.rs:23 (`TEMPLATE_VER`), :30-41 (`packed_templates`), used at :98, :104, :110; cmd.rs:368 (pack writes `"2"`); `templates/v1/`; tests/wf.rs:1388, :1419; unit test in render.rs:429. Docs: AGENTS.md:44, README.md:86.]

## 7. Input is refused by character kind, not a short list

**What:** One shared check covers command flags and pack fields. It refuses every character whose Unicode kind is Cc or Cf (control or format, including the escape character, CR, bidi marks, zero-width joiners, and tag characters), Zl or Zp (line and paragraph separators), or Co or Cn (private-use or unassigned).

It also refuses the Hangul fillers U+3164, U+115F and U+1160, and a field that is only combining marks. CR is refused everywhere. A newline is kept only in face text (`--file` or `--text`) and in pack field values. Draft field keys are checked too.

The check is a small table in the source (Unicode 15.1.0). There is no new crate. Tester agreed with Python on all 1,112,064 code points.

**Why:** A newline in a halt note could print a fake "next:" line on status (Tester entry 9). Pass 05.02 blocked only a short list of control characters, and only in notes. Tester entry 18 showed that names, titles, and other invisible characters still got through.

Pass 05.03 widened the list and applied it to typed flags. Tester entry 26 showed two remaining holes. The list still missed some invisible kinds. And it never ran on what a builder writes (return job lines, changed file names, draft keys). A short list will always miss the next new character. The category table covers the kind, including characters that were not in our list yet.

[code: chars.rs:12 (ALLOWED), :135 (COMBINING), :178 (FILLERS), :196 (`bad_char`), :211, :236, :241; used from cmd.rs and lib.rs:216 (`--as`); draft keys at cmd.rs:235. Tests: tests/wf.rs:1431, :1544. Docs: AGENTS.md:46, README.md:88. Pass 05.04; Tester entry 35.]

## 8. Builder text is escaped on output

**What:** Text that came from a builder (return file job lines, notes, elevation items made from them, and changed file names from git) is shown escaped, for example `\u{1b}`, in status, observe and the 05 views when it contains a refused character. A hostile return can still be logged as evidence. The escape does nothing when the text is clean, so past views stay the same.

**Why:** The builder is the lowest-trust role. Typed flags can be refused. A return file and a git path cannot always be refused, because they are already written, and they are evidence. They must never print raw on a screen an observer uses to check the work. Matthew ruled this direction in t309u to t312u: guard the compute, so an observer can check. [entries 26 and 29]

[code: chars.rs:268, :273 (`escape_text`, `escape_line`); status.rs:41, :84, :112; render.rs:153, :156, :162, :383-387; cmd.rs:504 (check report). Tests: tests/wf.rs:1493, :1516. Docs: AGENTS.md:48, README.md:90. Pass 05.04; Tester entry 35.]

## 9. What is still open (`7`)

These are from Tester's check of 05.04 (entry 35). They are not fails. They wait for a later pass or for Matthew.

1. **Joiner characters are format characters (Cf), so they are refused.** Emoji that use a zero-width joiner, and some Hindi or Persian words that use a zero-width non-joiner, cannot be typed as a name or a note. Accented names, CJK, Arabic, Hindi letters, Thai, flags, skin tones and the emoji variation mark are accepted. This is a usability tension. It needs Matthew's ruling. `7`
2. **Two blank-looking characters are still accepted:** U+FFA0 (halfwidth Hangul filler) and U+2800 (Braille blank). They can spoof a name. `7`
3. **When `wf return` is refused, the error printed to the builder's own terminal still shows the raw file name.** That text is stored in the log's why field. No view shows it raw. [cmd.rs:447-455; escaped on the 05 view at render.rs:145] `7`
4. **The real-pages test skips with a printed note if the pages folder is missing.** [tests/wf.rs:1388-1392] On another machine, `cargo test` still counts that as a pass, so the skip is easy to miss. `7`

## 10. Tests and the pin

The suite is 29 unit tests and 78 end-to-end tests. Each new gap has a test that fails on the old code for the expected reason. The three real pages (90.10, 90.20, 90.30) still verify on the new binary, and `verify --fix` on a copy changes nothing. [Tester entry 35]

The pin was rebuilt from a00bc53. Halt, the new hints, and the character checks are live in the pin.


=== END FILE ===

=== FILE: 04-workflow-sources/WF-BOARD-AND-LOG-ORDER.md ===

# wf board and the log order check (the spec)

state: describes the wf tool on two builder branches. Neither branch is merged into `workflow` yet. Nothing is pushed.
- `board-dev` at 193da07: the board.
- `harden-dev` at bce5cb9: the board, plus the log order check (commits 385452a, 0312f23, 4494a2e, cbda5e0, bce5cb9). harden-dev starts from 193da07, so it holds both.
made: Wed 18 Nov 2026, by Prima builder-b18, because Matthew asked (t303u): every piece of work gets a spec and a dev journal, with the whys.
the story of how it was built: docs/journal/2026-11-18-wf-board-and-log-order.md.
the plan the board came from: docs/design/WF-BOARD.md.
code: `/workspace/workshop-build/scratch/harden-dev` (line numbers are from cbda5e0; bce5cb9 moved a few).

How to read the labels:
- A line in square brackets is a side label for engineers. It names the code (file:line) or a test.
- `7` means "not complete yet" (axiom 7). Here it marks a gap or a question for Matthew.
- "Build stage" means: we use a proposed answer now, and it can change. Matthew has not ruled on it yet.
- File paths are short: `board.rs` is `src/board.rs`.

---

## 1. What this work is

Two pieces.

1. **`wf board`** shows the work on a page like work orders on a board in a body shop. It shows what needs someone first. It only reads. It never writes.
2. **The log order check.** When wf reads a page, it now checks that every step in the log came in the right order. A log with steps out of order is refused. So a forged or hand-written log cannot steer the tool.

Why both now: Matthew wants to see what needs him in under a minute (t296u-t297u, roadmap U6 step 1). And the board reads the log, so the log must be one the tool can trust.

---

## 2. The board

### 2.1 What it shows

- `wf board <page>` prints the **page board**:
  1. A header: page, title, person, Prime, how many log entries, the last entry time, the head hash.
  2. **ATTENTION**: what needs someone, most urgent first (2.3).
  3. **COLUMNS**: one card per pass (2.2).
  4. A footer: what was cut off, and the command to see it.
- `wf board <page> --card NN` prints one **full card**: every field of one pass (2.6).
- `wf board` with no page prints the **book board**: one line per page under `pages/` (2.7).
- Times are shown as they are in the log, in UTC (they end in Z).

**Why:** see what needs you, what is moving, and what passed, in under a minute. [plan WF-BOARD.md section 1]

### 2.2 The columns

The columns use the tool's own words. The body-shop word is a side label only.

| Column | Side label | Who owes the next move |
|---|---|---|
| Draft | estimate | Prime: `wf pack` |
| Ready | ready for a bay | any builder: `wf claim` |
| Working | in the bay | the builder who claimed it |
| Waiting check | waiting QC | a checker who is not the builder |
| Checked | QC done | Prime: `wf signoff`, then `wf close` |
| Closed | delivered | nobody |

- The Closed column counts passed, failed, blocked and needs-authority.
- By default only the last 3 closed cards show. The footer counts the rest.
- The "next move" text comes from the same code as `wf status`, so the two never disagree.

**Why tool words:** the tools, docs and logs already use them. Two sets of names would drift apart (axiom 8: one name points to one thing). The side label keeps Matthew's body-shop picture.

**Build stage, no Director ruling yet:** the column names (plan Q1; questions file item 8).

[code: board.rs:25 (COLUMNS); status.rs `pass_next`]

### 2.3 Attention, most urgent first

One line each. Each line names its log entry.

1. Questions to the person with no answer.
2. The page is halted: who, why, and how to resume.
3. A page file differs from the log. The board still prints from the log, and says "the log wins; run wf verify <page> --fix".
4. Returns waiting for a check.
5. Checked passes waiting for signoff or close.
6. Questions to Prime with no answer.
7. Observer signals.
8. Stale items (2.4).

- If nothing needs anyone, it prints "attention: none found in the log". It never says "all clear". **Why:** if nothing is written down, that does not prove nothing is wrong (axiom 7).
- Items 1 and 2 are never cut off (2.5).

[code: board.rs:220 (`attention`)]

### 2.4 Stale is shown as stale

A card gets the word `STALE` and the reason when:

- **Waiting too long:** an open pass has had no log entry for 24 hours. `--stall-hours H` changes the limit. An entry with no time is never stale on time; its age shows as "unknown".
- **Drift:** the pass was packed against an older face 01 or 04. Both entry numbers are shown.
- **Check on another commit:** the latest check names a commit that the latest return does not name. Full commits are shown. If one is a prefix of the other, it says so, so two short forms are not read as the same commit.
- **Old signoff:** face 01 changed after the signoff.

**Why:** a summary can disagree with its records. The board shows the disagreement. It never picks one, and never quietly re-points (axiom 6).

**Build stage, no Director ruling yet:** the 24-hour limit (plan Q2; questions file item 8). It is the same default as `wf observe`, so the two agree.

Defensive only: a check that names an *earlier* return's commit cannot happen in a log wf will read now, because a second return after a check is refused (section 3). The wording stays in the code in case it is ever reached. [unit test `check_on_another_commit_names_which_commit`]

[code: board.rs:174 (`stale`), status.rs:75 (`drift`, shared with observe)]

### 2.5 The 40-line limit

- The page board is at most 40 lines.
- Questions to the person, and a halt, are **never cut**, even if that makes it longer.
- The footer counts the cut attention lines, cut cards, and older closed cards.
- `--all` shows everything.

**Why:** under a minute to read. But no limit may hide something that needs the person.

[code: board.rs:16 (CAP), :280 (`page_board`)]

### 2.6 The full card

- `--card NN` takes `4`, `04`, `004` or `05.04`, the same forms as every other command.
- Every line names where it came from: a log entry number, a `pages/` path, or a command (`git -C <repo> show <commit>:<file>`, `wf ...`).
- A field the log does not hold says "unknown (not in the log)", and names the entries it searched.

**Why:** each card must open its own proof (axiom 8). Unknown stays unknown (axiom 7).

**Build stage, no Director ruling yet:** the board prints git commands. It does not run git. So a printed link is not proof that it opens (plan Q3; questions file item 8).

[code: board.rs:347 (`card`), :91 (`card_nn` uses the same parser as the other commands)]

### 2.7 The book board

- One line per page: title, entries, the last time, a count per column, how many attention items, and HALTED if halted.
- A page that cannot be read shows "unreadable: <reason>". The other pages still print.
- An empty log, or a log whose first entry is not the start of the page, is unreadable.

[code: board.rs:450 (`book`), :97 (`load`)]

### 2.8 It never writes, and it escapes

- No log entry, no page file, no lock file. It runs no git.
- Every bit of text that came from the log is escaped, for example `\u{1b}`, before it prints. Names too. Long text is cut after escaping, and never in the middle of an escape. Short hashes are cut before escaping.
- Clean text looks the same.

**Why it only reads:** moving cards comes later, after the locked door (roadmap U7). A board that wrote now would write around the compute (axiom 1). **Why escape:** old log entries were written before input was checked. A hostile line must never print raw on a screen people trust.

[code: lib.rs:127 (board runs before any lock); board.rs:117 (`clip`). Test: `board_writes_nothing` compares the sha256 of every page file before and after.]

### 2.9 What the board refuses

- Any flag other than `--all`, `--card` and `--stall-hours` (including `--as`: the board writes nothing, so it needs no name).
- A second argument.
- `--all` with a value. Put the page first: `wf board <page> --all`.
- `--card` together with `--all`.
- `--card` or `--all` with no page.
- `--stall-hours` that is not a whole number.
- A bad page address. The address is shown escaped.

---

## 3. The log order check

### 3.1 What it does

Every time wf reads a page, it checks each log entry against the order the commands keep. It checks again before it writes a new entry.

- **On read:** a log that breaks a rule is unreadable. Every command says "log entry N is out of order: <rule>; the page cannot be read", exits with code 1, and writes nothing. The book board shows that page as unreadable and lists the rest.
- **On write:** an entry that would break a rule is refused before it is written: "refused, nothing written: <rule>".

**Why:** a forged or hand-written log must not steer what the tool does next (axiom 1: authority). Before this, some forged logs made write commands crash (exit 101), and one made pass 4294967297 turn into pass 1.

[code: page.rs:195 (`order`), :269 (`apply` calls it on read), `Page::add` calls it before writing]

### 3.2 The rules

1. Entry 1 is the start of the page (init). It is the only one. A second one is refused.
2. Every entry has a known kind. A missing kind or an unknown kind is refused.
3. A pass number is 01 to 98 (R9). Anything else is refused. It is never wrapped around.
4. A pass goes in this order:
   - draft (a new pass, or a re-draft while it is still a draft; never after it is closed),
   - pack (after a draft),
   - claim (after a pack),
   - return, or a refused return (on a claimed pass),
   - check (on a returned pass; a re-check only after a failed check, and never after a signoff),
   - signoff (on a checked pass),
   - close (on a checked pass, and only after a signoff).
5. A check has a verdict of pass or fail. "No verdict" and "a verdict that is not pass or fail" are told apart.
6. A return and a check name their commit as a full hash: 40 or 64 lowercase hex characters (0-9, a-f). 40 is a normal (SHA-1) git repo, 64 is a SHA-256 repo (`git init --object-format=sha256`). It is one shared rule for both kinds. A refused return is not checked: it keeps the raw attempt as evidence (axiom 6), and the board shows it escaped. "Check on another commit" stays a board mark (STALE), not a load rule.
7. A signoff has an outcome that `wf signoff` accepts: passed, failed, blocked or needs-authority. The real pages use only passed and failed.
8. No draft, pack or claim while the page is halted. No second halt. No resume unless halted. No halt while a pass is open.
9. A question sent up must belong to a pass that exists.

The three real pages (90.10 with 85 entries, 90.20 with 49, 90.30 with 37) follow every rule. Copies verify on the old and the new binary. Tester also found all 868 checks wf has written on this computer already use a full hash. On the real pages, all 19 returns and 19 checks use a 40-character hash, and the 19 signoffs are 12 passed and 7 failed.

**Build stage, no Director ruling yet:** all of these rules (questions file item 14).

### 3.3 Write commands refuse, they do not crash

`wf return`, `wf check`, `wf signoff` and `wf close` used to crash (exit 101) when a forged log was missing a pack, a return or a check. Now they say "refused: 05.NN has no <part> in the log; nothing was written". The order check stops these logs first. This is a second guard behind it.

`wf check` on a signed-off pass now says, in plain words, that it was signed off (by whom, at which entry, with which outcome; the signer and outcome come from the log, so they are shown escaped), that nothing was written, and that the next step is `wf close`. If the pass changed while the checks ran, it says what state the pass is in now, and to run `wf check` again.

[code: cmd.rs:101 (`no_part`), :551 and :588 (signed off), :591 (changed while the checks ran)]

### 3.4 Small fixes that came with it

- An overlap error for pass 100 says "pass 100", never "05.100". [cmd.rs:119 `pass_label`]
- A bad page address is shown escaped in every error. [page.rs:93]
- `wf observe` no longer says "stalled" because an entry has no time. Its other output is unchanged. [status.rs:120]

---

## 4. Out of scope (on purpose)

1. **A second signoff is allowed.** It is how Prime answers a face 01 change before close. There is no un-signoff, and the latest signoff governs. Two existing tests use this path. [tests `close_passed_reruns_signoff_refusals`, `close_passed_refuses_face_01_change_after_signoff_even_with_a_stored_note`]
2. **Roles are not checked on read.** The order check does not ask who wrote each entry. The commands check roles when they run. Names are still not proven (README, known gaps).
3. **A return's commit is not checked on read.** Only git checks it, when `wf return` runs.
4. **The order check does not prove who wrote the log.** Anyone who can write `log.jsonl` can still rewrite it and its chain.

---

## 5. Waiting on Matthew (`7`)

1. **Board columns, the 24-hour stale limit, and printing git commands instead of running git** (plan Q1-Q3). The code and docs mark them "build stage, pending Director answer". Questions file item 8. Tester flags axiom 1: those lines should not merge into the workflow branch until answered (item 13). `7`
2. **The order rules, and one stuck test page** (item 14). A test page was made with two wf versions: halted by the new one, then packed by the old one, which does not know halt. It is now unreadable, so every write is refused, resume too. No real page has this. Axiom 6 says the past should not block the next step for good. The proposed fix waits for Matthew: new writes always follow the order; a page that already has an out-of-order entry still loads, shows "out of rule at entry N", and allows only resume or a Prime note. We did not change this. `7`
3. **The old binary** `wf-bin/wf-8eb1fdb` can still write pages and does not know halt (item 15). Proposed: rename it so nobody runs it by accident (a rename, not a delete). `7`
4. **Merging** board-dev and harden-dev into `workflow` waits on items 8 and 14 (item 16). `7`

---

## 6. Tests

At bce5cb9: 43 unit tests and 105 end-to-end tests, 0 failed. `sha256_repo_runs_a_full_pass_and_loads` makes a SHA-256 git repo and runs return, check, signoff and close on it; it skips with a message if git has no SHA-256 support (git 2.47.3 here has it, so it ran). The real-pages tests ran and did not skip. They copy 90.10, 90.20 and 90.30, run the board and verify, and check that every file's sha256 is the same after. The default 90.10 board is 40 lines or fewer.

Builds used `CARGO_TARGET_DIR=/workspace/workshop-build/target-builder`, never the pin's folder. `cargo clean -p wf` ran, and the sources were touched, before each final test run.


=== END FILE ===

=== FILE: 04-workflow-sources/WF-BOARD.md ===

# `wf board`: a read-only work-order board (design plan)

state: plan for a future wf pass. Not built. Not a ruling.
made: Wed 18 Nov 2026, about 3:30 PM EST, by Prima.
asked for: Matthew t296u-t297u (body-shop work orders, each 05.NN a card); ROADMAP-2026-11-18.md U4, U6 step 1, U7.
builds on: LIB-MINE-M1.md piece 3 (attention first, under a minute, stale shown as stale);
CODEX-LIB-BUILD-REPORT-t323u.md:43 ("a read-only page board that opens the actual evidence").
cites: wf as `file:line @a00bc53` (workflow branch tip).

## 1. What it is
- A new command: `wf board`. It only reads. It never writes.
- `wf board <page>` prints the **page board**: one card per 05.NN work order.
- `wf board` with no page prints the **book board**: one line per page under `pages/` (U4).
- It is built only from `log.jsonl`. Page files are not trusted (the log is the truth).
- Why: Matthew should see what needs him, what is moving, and what passed, in under a minute (U6 step 1).
- Why read-only: assign and move come in stage 7, after the locked door (U7). A board that writes now would write around the compute.

## 2. Layout, top to bottom
1. **Header**: page, title, person, Prime, log entries, last entry time, head hash.
2. **ATTENTION**: what needs someone, most urgent first (section 4).
3. **COLUMNS**: the cards, left to right (section 3).
4. **Footer**: what was cut off, with the command to see it (`wf board <page> --all`).
- Default view: at most 40 lines. Plain text, no colour, no cursor codes.
- Why: under a minute to read (M1 piece 3, `LIB:W/0420.prime-desk/01.md:50-52`).

## 3. Columns
Tool words first. The body-shop word is a side label only.

| Column | Pass tail(s) | Side label | Who owes the next move |
|---|---|---|---|
| Draft | draft | estimate | Prime: `wf pack` |
| Ready | pack | ready for a bay | any builder: `wf claim` |
| Working | open | in the bay | the builder who claimed it |
| Waiting check | return | waiting QC | a checker who is not the builder |
| Checked | review | QC done | Prime: `wf signoff`, then `wf close` |
| Closed | closed | delivered | nobody; split by outcome: passed, failed, blocked, needs-authority |

- The "next move" text reuses `status::pass_next` (src/status.rs:24), so board and status never disagree.
- Closed cards show only the last 3 by default. The footer counts the rest.

## 4. Attention rules
Shown first, in this order. One line each. Each line names its log entry.
1. Questions to the person with no answer (elevations `to: person`). **Never cut off.**
2. Page halted: who, why, entry, and how to resume (`status::how_to_resume`, src/status.rs:9). **Never cut off.**
3. A page file differs from the log (`render::edited`, src/render.rs:293). Board still prints from the log and says "the log wins; run wf verify <page> --fix".
4. Returns waiting for a check.
5. Checked passes waiting for signoff or close.
6. Questions to Prime with no answer.
7. Observer signals (reuse `status::observe`, src/status.rs:67).
8. Stale items (section 5).
- Rules 1 and 2 are never hidden by the 40-line cap. Why: "No hard budget may conceal an affected hold" (M1 piece 3, :50-52).
- If nothing needs anyone, print "attention: none found in the log". Not "all clear". Why: unregistered does not mean none (axiom 7; M1 piece 3, :22).

## 5. Stale shown as stale
A card or attention line gets the word `STALE` and the reason. Nothing is silently re-pointed.
- **Waiting too long**: no log entry on an open pass for 24 hours (same default as `observe --stall-hours`, src/lib.rs:172).
- **Drift**: packed against an older face 01 or 04 (reuse the checks at src/status.rs:99-110). Shows both entry numbers.
- **Old check**: the check was filed on a different return commit than the latest return.
- **Old signoff**: face 01 changed after the signoff entry.
- Why: axiom 6 (stale shows as stale); M1 piece 3 :48 ("no silent repinning"); Codex :39 (a summary can disagree with its records: show the disagreement, never pick one).

## 6. Card fields
Short card (one or two lines on the board):
- `05.NN`, the outcome line from the pack (cut to fit), the tail.
- Who holds it, and who owes the next move.
- Age since the pass's last entry. `STALE` if section 5 applies.
- Counts: open questions, refused returns, failed checks.

Full card (`wf board <page> --card NN`): every field, plus the evidence (section 7).
- If the log does not hold a field, print `unknown (not in the log)`. Not `-`. Why: unknown stays unknown (axiom 7).

## 7. Evidence links (how each card opens its proof)
Every line on a full card names where it came from. Codex :43; axiom 8.

| Evidence | Where the full card points |
|---|---|
| Pack | `pages/<page>/05.NN/PACK.md`, plus `PROMPT.md`, `AGENTS.md`, `RETURN-TEMPLATE.md`; pack hash; pack entry number |
| Return | `git -C <repo> show <commit>:.workshop/returns/<page>.05.NN.md`; branch `pass/<page>.05.NN`; return hash; entry number (src/cmd.rs:350, :459) |
| Refused returns | entry numbers and the escaped reason |
| Check report | `pages/<page>/05.md` section `## 05.NN`; checker; verdict; check entry number (src/cmd.rs:581) |
| Signoff | entry number; outcome; cards |
| Close record | `pages/<page>/05.md` section `## 05.NN`; `record_hash` from the close entry (src/cmd.rs:661) |

- The board prints the commands and paths. It does not run git. Why: no new dependency, nothing can change, and it is fast. A git check is open question Q3.

## 8. Escaping
- Every string from the log goes through `escape_line` (src/chars.rs:273) before it prints. Names too.
- Why: old log entries were written before the input check (README.md:88). The escape is a no-op on clean text, so normal cards look normal (README.md:90).
- Cut a long line **after** escaping, on a character boundary. Never cut inside a `\u{...}`.
- The board's own words use plain ASCII.

## 9. Tests to add (tests/wf.rs, plus unit tests in the new module)
1. **Writes nothing**: sha256 of every page file and the log is the same before and after; no lock file is made.
2. **Columns**: a fixture page with one pass at each tail shows each card in the right column.
3. **Attention order**: person questions come first; a halt comes second.
4. **Never cut**: with 60 open items, person questions and the halt still print; the footer count is right.
5. **Stale**: with `WF_NOW` moved 25 hours ahead (as in examples/car-steering.sh), the open pass shows `STALE`; drift shows both entry numbers.
6. **Old check**: fail, re-return, then the board marks the check as against the older commit.
7. **Hand edit**: change `05.md` by hand; board still prints from the log, exits 0, shows the attention line, writes nothing.
8. **Hostile text**: plant ESC, `ESC[2K\r`, U+2028, U+0085, bidi, a tag character and U+3164 in return lines and file names. No raw `bad_char` in any output.
9. **Evidence paths**: every `PACK.md` path on a full card exists.
10. **Book board**: two pages listed; a page with a broken log shows `unreadable: <reason>` and the board still prints the rest.
11. **Real pages, read-only**: 90.10, 90.20, 90.30 copies print, hashes unchanged. If the pages are absent, print that the test skipped (Tester's 05.04 note).
12. **Short**: the default board for 90.10 (10 passes) is 40 lines or fewer.

## 10. Ready-to-pack jobs (for a future wf pass)
```
repo: workflow
start: workflow (fast-forward to the tip before packing)
outcome: a read-only wf board: book board and page board, attention first, stale shown, evidence named
w01: page board: wf board <page> prints header, columns and short cards from the log only; writes() returns false for board
w02: attention block: rules 1-8 in order; 40-line cap; rules 1-2 never cut; footer count and --all
w03: stale and disagreement: STALE marks for wait, drift, old check, old signoff; hand-edited views shown, log wins
w04: full card: --card NN prints every field and the evidence paths and commands; unknown fields say unknown
w05: book board: wf board with no page lists every page; an unreadable page is shown, not fatal
w06: escaping: every log string through escape_line; cut after escape on a char boundary
w07: docs: README and AGENTS command rows, help text, and why lines
may touch: src/board.rs, src/lib.rs, src/status.rs, tests/wf.rs, README.md, AGENTS.md
checks: cargo test
stop if: the board needs a new log entry kind, a write, or a git call
```
Done when:
- w01: tests 1, 2 pass. `wf board 90.10.00.0001` prints and writes nothing.
- w02: tests 3, 4 pass.
- w03: tests 5, 6, 7 pass.
- w04: test 9 passes; every full-card line names a path, command or entry number.
- w05: test 10 passes. The no-page form works without a page address (today src/lib.rs:127 demands one).
- w06: test 8 passes on every view the board prints.
- w07: README and AGENTS list `board` under "Anyone may run"; tests 11 and 12 pass.

## 11. Open questions for Matthew (four parts each)
**Q1. Column names.**
- Question: Should the columns use the tool words (Draft, Ready, Working, Waiting check, Checked, Closed), with the body-shop words only as side labels?
- Proposed answer: yes.
- Why: the tools, docs and logs already use these words. Two sets of names would drift.
- Axioms check: 2 pass (inherit, do not reinvent); 8 pass (one name points to one thing); 5 pass (the side label keeps your picture).

**Q2. When is waiting "stale"?**
- Question: Should an open pass show STALE after 24 hours with no log entry?
- Proposed answer: yes, 24 hours by default, changeable with `--stall-hours`, the same as the observer.
- Why: one number already in the tool, so board and observer agree.
- Axioms check: 6 pass (stale shown); 2 pass (inherits the observer's default); 7 pass (an old item is marked, not hidden).

**Q3. Should the board look inside git?**
- Question: Should the first board read only the log, and print the git commands to open the evidence, instead of running git itself?
- Proposed answer: yes for now. A later `--deep` flag could check that each commit and file still exists.
- Why: the board stays fast and cannot change anything. Each card still says exactly how to open its proof.
- Axioms check: 3 pass (compute assembles, the person reads); 7 pass (an unchecked link is marked "not checked", not assumed fine); 8 tension (a printed link is not proof it opens, until `--deep`).


=== END FILE ===

=== FILE: 04-workflow-sources/WF-SUBLEAD-PYRAMID.md ===

# WF sub-lead pyramid (design proposal)

Proposal only. No code in this file.
Pins: `prima/build` `f2225ab3`; `origin/returns` `3092d492` (kit pin `a823ee284574be3d9f6247925b9088137a27a539`: `pack` `src/cmd.rs:357-358`, `signoff` `:796-797`, `close` `:842` — Prima named `:855` for close on returns; tip `3092d492` has `close` at `:1069`).
Ruled ask: Matthew t625u (28 Nov 2026). Proof shape: t624u. Codex pack rule: t623u. Axiom 9: no self-close.
Director answers: 28 Nov 2026, 12:53 PM EST (below).

## Director answers (Nov 28, 2026)

Matthew, verbatim (12:53 PM EST):

- Q1: `Link with the log entry and show it on face 08`
- Q2: `The parent creates only the listed child pages`
- Q3: `No but it must state why a page isn't closed.`
- Q4: `Yes, it closes its children, never its own page`

Prima confirmed: `wf close` has no `must_be` role check (a823 `src/cmd.rs:842`; tip `3092d492` `:1069`), while `pack` and `signoff` require prime (a823 `:358`, `:797`). Fix that in the build.

## 1. Goal (Matthew)

Matthew (t625u), verbatim:

> so you assign a page with a lead return it creates pages its workers run and return to it. i want a sub-lead design added to our wf as its our fractal pyramid design

Plain restatement (Prima):
Prima assigns a lead page to a sub-lead.
The sub-lead creates child pages.
Workers run those child pages and return to the sub-lead.
The sub-lead returns on the lead page to Prima with proof and what it did (t624u; `docs/plan/SUB-LEADS.md:76-79`).
Same shape at every level (axiom 2 fractal; `docs/spec/Axioms.md:15`).
The sub-lead never closes or signs off its own build (axiom 9; `docs/plan/SUB-LEADS.md:71`).

## 2. How wf works today (one page)

Source: `origin/returns` `3092d492` (`src/`, `AGENTS.md`).

**Roles** (`AGENTS.md:34-38`):
Builder: `claim`, `return`.
Checker: `check` (never a pass it built).
Prime: `draft`, `pack`, `signoff`, `close`, face writes including 08.
Person: `init-page`, `grant`, `set-prime`.

**Pass order** (`src/page.rs:393`; DESIGN on returns §5):
`draft` → `pack` → `claim` (tail open) → `return` → `check` (tail review) → `signoff` → `close`.

**Commands (cited):**
- `pack`: only page Prime (`src/cmd.rs:362-364`, `:436` on tip).
- `claim`: first claim wins; builder role (`src/cmd.rs:441-453`).
- `return`: only claim holder; may-touch enforced (`src/cmd.rs:670-715`).
- `check`: refused if checker is the claim holder (`src/cmd.rs:960`, `:1008`).
- `signoff`: only page Prime (`src/cmd.rs:1022-1064`).
- `close`: needs prior signoff by then-Prime; writes close record (`src/cmd.rs:1069-1094`). **Gap (confirmed):** no `must_be` for Prime; AGENTS says Prime may close.
- `publish-pack`: push `pages/<page>` to branch `packs` (`src/cmd.rs:806-823`).
- `init-page`: only the person; sets prime + grant (`src/cmd.rs:182-211`).

**Log kinds** (`src/page.rs:199-203`):
`init`, `prime`, `grant`, `face`, `draft`, `pack`, `claim`, `withdraw`, `return-refused`, `return`, `check`, `signoff`, `close`, `elevate`, `answer`, `finding`, `halt`, `resume`, `lockout`, `release`.
No parent/child/sub-lead kind.

**Real page log** (`.workshop/logs/90.50.10.0419/log.jsonl` on `3092d492`):
Pass 1 and 2 each run init→…→pack→claim→return→check→signoff→close (entries 1–22). Flat one-page loop. No child link.

**Where the pyramid cannot run today**
1. No written parent↔child page link in the log (kinds list above; axiom 8 needs a written link).
2. Only Person may `init-page` (`src/cmd.rs:191`); a sub-lead cannot create child pages in wf.
3. `pack` is only the page’s Prime (`src/cmd.rs:364`); track scope is policy in `SUB-LEADS.md`, not enforced in wf.
4. A return stays on that page; nothing requires child proof (or a reason for an open child) on a lead return.
5. `publish-pack` has no actor/track gate in code (`src/cmd.rs:808-823`); policy forbids sub-leads (`SUB-LEADS.md:72`).
6. No rule that the parent level closes the level below across pages; each page’s Prime signs that page.
7. `close` lacks the Prime `must_be` that `pack` and `signoff` already have.

## 3. Design (fractal)

Reuse SeqAddr page ids only (`docs/spec/seqAddr.md:10-22`; work shape `DD.SS.BB.PPPP` in `src/addr.rs:106-108`).
No new numbering scheme.
Children are normal pages in the same book (example band `90.50.10.NNNN`).

### Naming (Q1)
On the lead page, Prima records an `assign` log entry:
- `sublead`: actor name (example Codex).
- `children`: list of full page addresses.
wf shows that link on face 08 (printed view from the log; no hand edit of the link).
Each child page records `parent:` lead address (back-link; axiom 8).

### Who creates children (Q2)
The parent (lead Prime / sub-lead as parent of the next level) creates only the child pages listed on that assign.
Any other address is refused.

### Who packs a child
The sub-lead, as Prime of that child page, packs that child’s track only.
Grant and may-touch stay inside the child’s grant.
Pack outside the named track is refused.

### Where a child return goes
Worker claims and returns on the child page.
Return lands for that child’s Prime (the sub-lead) and that child’s checker.
Same ping as today (`src/cmd.rs:715`).

### Who checks children
The sub-lead’s checker (example Grok-Check), never the worker, never the sub-lead as builder of that pass (`src/cmd.rs:960` kept).
The sub-lead does not check a pass it claimed.

### Lead-page return proof (Q3)
Sub-lead is Builder on the lead page (claims the lead pass Prima packed).
A lead return may name open children.
For every listed child it must either:
- name proof of a close (`record_hash`, check verdict, return commit SHA, test output or path), or
- state a written reason why that child is not closed.
wf rejects a lead return that has an open (not-closed) child with no reason.

### Who closes what (Q4)
Parent closes the level below.
No one closes their own page/build (axiom 9).
- Child page: sub-lead (child Prime) closes its children after checker pass — never its own lead page.
- Lead page: Prima signs off and closes — never the sub-lead (`SUB-LEADS.md:71`).
- `close` itself requires page Prime (`must_be`), matching `pack` and `signoff`.
- `publish-pack` stays parent-of-track / Prima only.

### Three levels (same rules)

| Level | Page | Prime | Builder | Checker | Closes this page |
| --- | --- | --- | --- | --- | --- |
| L0→L1 | lead (ex. 0701) | Prima | Codex (sub-lead) | Grok-Check | Prima |
| L1→L2 | child (ex. 0702) | Codex | Grok-A | Grok-Check | Codex (as parent) |
| L2→L3 | grandchild (ex. 0703) | Grok-A as sub-sub-lead | worker | that level’s checker | Grok-A (as parent) |

At every level: assign (log + face 08) → create only listed children → pack own track → workers return up → checker other than builder → parent closes children → actor returns up with child close proofs or reasons for open children → never signoff/close own page.

## 4. Smallest wf changes

Keep Rust core thin.

1. **Log kind `assign` + face 08 show** — data: `sublead`, `children[]`; print the link on face 08; child records `parent`. Why: Q1; axiom 8. Serves 1, 2, 8.
2. **`init-page` / thin `spawn`** — parent Prime creates only addresses on the assign list (`--parent <lead>`, `--prime <sublead>`). Why: Q2. Serves 1, 5.
3. **`pack` gate** — refuse pack if actor is not page Prime, or page not on actor’s assigned track. Why: track-only pack (t623u). Serves 1.
4. **`return` proof check on lead** — if page has `assign.children`, each child needs a close `record_hash` **or** a written open-reason; refuse open child with no reason (Q3). Why: t624u. Serves 6, 7, 9.
5. **`signoff` / `close` gate** — refuse if actor is claim holder of that pass; refuse if actor would close their own lead page; allow Prime of a child to close that child (Q4). Why: axiom 9. Serves 9, 1.
6. **`publish-pack` gate** — refuse unless actor is parent authority / Prima policy; never the child-track sub-lead alone. Why: `SUB-LEADS.md:72`. Serves 1.
7. **`close` `must_be` Prime** — add the same role check `pack` and `signoff` already use. Why: confirmed gap. Serves 1; AGENTS.md Prime row.

No new pass state machine. Same tails.

## 5. Safety

- **Own close:** Builder cannot signoff; claim holder cannot close; lead assignee cannot close lead page (change 5). `close` requires Prime (change 7). Matches axiom 9 and `check`’s self-refuse (`src/cmd.rs:960`).
- **Pack off-track:** pack only as Prime of an assigned child / own track (change 3). Quiet second page still forbidden (`SUB-LEADS.md:34`).
- **Reach above:** no `set-prime` on parent; no `publish-pack` to `packs`; no push to `main` / `prima/build` / other team lanes (`SUB-LEADS.md:72`). Elevate to parent only.
- **Today’s pack vs publish-pack:** `SUB-LEADS.md:65-72` lets Codex pack its track, forbids publish-pack and packs push. This design keeps that split: local/returns pack by sub-lead Prime; `publish-pack` stays Prima/parent (change 6).

## 6. Test plan

| Test | Asserts |
| --- | --- |
| `assign_writes_both_ways` | Lead `assign` + child `parent` link; face 08 shows it; unknown kind refused before change |
| `sublead_inits_named_child_only` | Listed child ok; other address refused |
| `pack_own_track_only` | Sub-lead packs child ok; packs sibling outside assign refused |
| `worker_return_to_child_prime` | Return on child; lead log unchanged |
| `checker_not_builder` | Claim holder `check` refused (keep `src/cmd.rs:960`) |
| `child_close_by_parent_prime` | Child Prime signoff+close ok after check |
| `sublead_cannot_close_lead` | Lead claim holder / sub-lead Builder signoff or close refused |
| `close_requires_prime` | Non-Prime `close` refused (`must_be`) |
| `lead_return_open_child_needs_reason` | Open child with no reason → lead return refused; with reason → accepted; closed child needs `record_hash` |
| ~~`lead_return_needs_child_closes`~~ | *(struck Nov 28, 2026: Q3 — open children allowed with a written reason)* |
| `publish_pack_refuses_sublead` | Sub-lead `publish-pack` refused |
| `fractal_three_levels` | L0–L2 path: assign→spawn listed→pack→return→check→parent close→upward proof or open-reason at each level |

## 7. Open questions for Matthew

~~1. **Link surface:** new log kind `assign` only, or also require face 08 text? **(default: log kind `assign` + auto-print face 08 view from it; Prime may not hand-edit 08 for this link.)**~~ *(struck Nov 28, 2026, 12:53 PM EST — Q1: "Link with the log entry and show it on face 08")*

~~2. **Who inits children:** Person only (today), or parent Prime `spawn` for addresses already on the assign list? **(default: parent Prime may `spawn` / init only listed children; Person still inits the lead page.)**~~ *(struck Nov 28, 2026, 12:53 PM EST — Q2: "The parent creates only the listed child pages")*

~~3. **Must every child be closed before the lead return is accepted?** **(default: yes — all listed children need a `close` record named in proof.)**~~ *(struck Nov 28, 2026, 12:53 PM EST — Q3: "No but it must state why a page isn't closed.")*

~~4. **May a sub-lead signoff/close its child pages** (parent-closes-below), while still never closing the lead page? **(default: yes — matches fractal table; still never own lead build.)**~~ *(struck Nov 28, 2026, 12:53 PM EST — Q4: "Yes, it closes its children, never its own page")*

## UNKNOWN

- ~~Whether `wf close` is intended to be Prime-only in code (AGENTS says yes; `src/cmd.rs:1069` has no `must_be`).~~ *(struck Nov 28, 2026 — Prima confirmed the gap; fix in the build frame.)*
- Exact Director wording file for t625u on disk (this ask is from the agent task text; not found as `docs/review/*t625u*` on `f2225ab3`).
- Whether face 08 already has a machine schema for parent/child (today free text via `face_write` `08`; `src/cmd.rs:243`) — Q1 says show the assign link there from the log.


=== END FILE ===

=== FILE: 04-workflow-sources/WHY-GAPS.md ===

# Why gaps in the kernel (FOLLOWUPS, 2026-11-11)

DRAFT list. Nothing here edits a kernel face; the kernel lane owns `kernel/` and decides what to fill.

## What this is

`node kernel/build.mjs --check` at commit 1cd06de (books unchanged since 18b9cfa) reports 59 findings, all `04 KEY: why missing (4.7)`. Each one is a 04 card whose `why:` line is the bare chain `4.7` (axiom 7 marks a hole, axiom 4 says it is a why). The finding is printed against the 01 or 02 face that holds the card; the `why:` line itself is in the page's 04 face. All seven 04 faces are drafts (`kernel/00.00.00/00.00.00.005N.04.draft.md`), so filling a why touches no seated face. (0056.01 is seated, but its 04 face is a draft.)

How a why is filled, from `kernel/build.mjs` `checkWhy` (lines 335-346): the card's `source:` line gains `why: docs/spec/FILE:LINE`, and the card's `why:` text must appear on that one line (em-dash, section sign and curly quotes are normalized first). So each proposal below is one spec line plus the exact words to copy from it. Every quoted phrase was checked by script to be on the cited line at this commit.

## Grades

- **A**: the cited line states the reason for this rule (or for the named part of it). Ready for the kernel lane to fill, then a fresh-session trial (R2, R20).
- **B**: a real line supports it, but tying it to this card is a reading. A fresh reviewer should accept or reject it before it is filled. Axiom 4: "Never invent a reason so the work feels finished."
- **C**: no source found in docs/spec, DIRECTOR-RULINGS or the commits. It stays `4.7`; the hole is kept (axiom 7) and raised as a question for the Director.

Commit messages were searched (`git log --all -i --grep`) for the 13 C card keys and for `why missing` / `4.7`. The only hits are a81f1b4 and 71d11d0 (for `grammar`), code commits that give no reason. So every proposal points at a spec line.

## Totals

59 gaps: 22 A, 24 B, 13 C.

| Page | Gaps | A | B | C |
|---|---|---|---|---|
| 00.00.00.0051 (seqaddr) | 20 | 7 | 10 | 3 |
| 00.00.00.0052 (faces) | 13 | 5 | 4 | 4 |
| 00.00.00.0053 (tails) | 5 | 0 | 2 | 3 |
| 00.00.00.0054 (card types) | 2 | 1 | 1 | 0 |
| 00.00.00.0055 (brands) | 10 | 3 | 5 | 2 |
| 00.00.00.0056 (drafting) | 2 | 1 | 0 | 1 |
| 00.00.00.0057 (workflow) | 7 | 5 | 2 | 0 |

## Status: grade A filled (WHY-GAPS lane, 2026-11-11 CST)

15 of the 22 A gaps are filled; 7 are skipped. `--check` now reports 44 findings (was 59), 0 errors, 26 seats unchanged. Each fill adds `; why: docs/spec/FILE:LINE` to the card's `source:` line and replaces `why: 4.7` with the words in the table below; no other card text changed. Every phrase was rechecked against its line at 6d3a0e6 before the edit. These 04 faces are drafts and need a fresh-session trial (R2, R20) before any seat.

Filled (15): #8 `faces-carry-no-title`, #10 `which-pages-need-a-title` (pages 0001-0999 part only), #15 `many-targets`, #16 `back-links`, #18 `kernel-and-branches` (desk 00 part only) on 0051.04; #39 `card-types` on 0054.04; #41 `card-key-address`, #43 `brand-cards`, #46 `resolving-a-word` on 0055.04; #51 `new-face` on 0056.04; #53 `roles` (reviewer part), #54 `packs`, #55 `risk-and-governing-targets` (recording part), #57 `return-placement`, #59 `why-questions` on 0057.04.

Skipped (7):
- On a seated face: `00.00.00.0052.04` was seated after this list was made (blob e9ca59a1d708acfd57b9e5f7e6b758e41e4fde6f), so #21 `registry-face`, #26 `full-explanation`, #27 `hard-rules-and-findings`, #31 `links-face`, #33 `card-shape` stay `4.7`. Filling them means a new draft of 0052.04 (copy the seated face, add the five whys) and a fresh trial, or an un-seat; that is a choice for Prima or the Director, not this lane.
- ~~Body fix first~~ (out of date, corrected by WHY-FIX below): #19 `book-layout` and #6 `finding`. Both stay `4.7`.

Partial fills keep their note: the parts the table says are "not written" are still unexplained. (Since WHY-FIX they are also marked on the faces; see below.)

## Status: partial fills scoped (WHY-FIX lane, 2026-11-11 CST)

TRIAL-WHYS (`docs/trial/kernel-trial-whys.md`) failed 0051.04 and 0057.04: once a card had any `why:`, the builder stopped reporting the parts its cited line does not explain (findings 1 and 2, major; findings 3 and 4, minor). This lane fixed that conservatively. It does not decide Director question W1 (how part-reasons should work long-term).

How each of the four partial fills is now written, on the draft 04 faces only:
- The card that matches the 01 key goes back to `why: 4.7`, and loses its `; why:` cite, so `--check` reports it again. A `7` line on that card names the part with no written reason.
- The checked part-reason moves, word for word with the same cited line, to a second 04 card named "<card>: <part> Part". `checkWhy` still tests its words against the cited line. A "Scope:" line says what it covers and what it does not.

| # | Card (finding on) | Reported again for | Part-reason card, unchanged words and line |
|---|---|---|---|
| 10 | `which-pages-need-a-title` (0051.01) | why pages 1000 and up must have a title | `which-pages-need-a-title-pages-0001-0999-part`, decisions.md:132 |
| 18 | `kernel-and-branches` (0051.01) | why desks `01-09`, `10-98` and `99` are set as they are | `kernel-and-branches-desk-00-part`, decisions.md:380 |
| 53 | `roles` (0057.01) | the Person, Lead, Builder and Compute roles | `roles-reviewer-part`, Axioms.md:29 |
| 55 | `risk-and-governing-targets` (0057.01) | why the risk floor exists; why governing changes need N7 | `risk-and-governing-targets-recording-part`, workflow-loop.003.md:150 |

`--check` (builder at 299b308, in a scratch clone): 48 findings (was 44; the 4 above are back), 0 errors, 26 seats. The other 11 grade A fills are unchanged. Books rebuilt with the committed builder.

Left as is, noted:
- `roles`: the spec section's own chain is `axioms: 1.3` (workflow-loop.003.md:22), and the reviewer reason comes from axiom 9. No ruling decides this, so nothing was changed; it is noted on the card. workflow-loop.003.md:32 "A lead is not authority (axiom 3)." may explain the Lead; not filled, needs a trial.
- #18 borrows from the user-levels table (C5.2): question W2.
- Both faces still need a fresh-session trial (R2, R20) of this fix before anything else.

## Cards held before a why

- `counted-faces` (0052): its 01 source decisions.md:198 says "A counted face is never seated", but R22 (DIRECTOR-RULINGS.md:88) seats each page's face 05. Open as QUESTIONS Q41.
- `book-layout` (0051): no longer a body fix. The cards no longer call 0001-0099 "reserved"; they split the range per R7 and R17 (0051.04 says only 0001-0009 are reserved, for override pages). The real hold is QUESTIONS Q30 (the four sections below 0100). Its row 19 line also covers only 1000/1001, so a fill would be partial.
- `finding` (0051): no longer a body fix. 0051.01:53 was fixed in kernel pass 6 (0051.06.01:59) and nothing in its wording blocks a why. Not filled by WHY-FIX: row 6 proposes two lines for two parts (lookup order; elevate, never guess), and one `why:` can cite one line, so a fill would be partial. That waits on W1, or on a fill plus a part card as above, then a trial.
- The old "reserved" wording is still in the cited spec lines decisions.md:55 and decisions.md:120. Those are Director source files, not edited (TRIAL-WHYS finding 7).

## The list

Columns: page; the face the builder names; card key; the 01/02 source the card already cites; grade; proposed why source (`docs/spec/FILE:LINE` "words to copy"); note.

| # | Page | Finding on | Card | 01/02 source | Grade | Proposed why source | Note |
|---|---|---|---|---|---|---|---|
| 1 | 0051 | `00.00.00.0051.01.draft.md` | `full-address` | decisions.md:12 | B | `docs/spec/Axioms.md:23` "The address is the line written down, ranked so it is stable to store: each part comes from the one before it." | Axiom 6 explains why an address is a ranked line; it does not say why every address is always full. |
| 2 | 0051 | `00.00.00.0051.01.draft.md` | `container-address` | decisions.md:33 | B | `docs/spec/decisions.md:15` "Any address with a 4-digit group can be read by position alone" | Reading: with no 4-digit group there is no page anchor, so it is read from the desk. That step is inferred, not written. |
| 3 | 0051 | `00.00.00.0051.01.draft.md` | `counters` | decisions.md:36 | B | `docs/spec/decisions.md:36` "Counters are not an axis, so the reserved 01-09 range does not apply to them." | Gives a consequence of the rule, not why counters attach only to faces. |
| 4 | 0051 | `00.00.00.0051.01.draft.md` | `exact-widths` | decisions.md:39 | B | `docs/spec/decisions.md:15` "Any address with a 4-digit group can be read by position alone" | Reading by position needs exact widths; the link is inferred. |
| 5 | 0051 | `00.00.00.0051.01.draft.md` | `short-form` | decisions.md:51 | C | none found (stays `4.7`) | decisions.md:51 and seqAddr.md:95 say what models do (echo the full address), not why. Raise to the Director. |
| 6 | 0051 | `00.00.00.0051.01.draft.md` | `finding` | decisions.md:54-56 | A | `docs/spec/decisions.md:128` "so a kernel change reaches every book that has not overridden it"; `docs/spec/Axioms.md:25` "Never invent it; unknown stays unknown." | First line is the why of the lookup order; the second is the why of "elevate, never guess". Card text cites 0020-0049 as "reserved": R17 says they are working pages. |
| 7 | 0051 | `00.00.00.0051.01.draft.md` | `title-position` | decisions.md:69 | B | `docs/spec/seqAddr.md:71` "so any address containing it reads by position alone" | Position rule for the anchor; applying it to titles is a reading. |
| 8 | 0051 | `00.00.00.0051.01.draft.md` | `faces-carry-no-title` | decisions.md:72 | A | `docs/spec/decisions.md:72` ""Go to 2423.05.01 and run it" is unambiguous." |  |
| 9 | 0051 | `00.00.00.0051.01.draft.md` | `title-characters` | decisions.md:75 | B | `docs/spec/DIRECTOR-RULINGS.md:15` "We want a simple storage design for now." | R4 covers plain characters only; why no dots (the dot is the axis separator, seqAddr.md:14) is not written as a reason. |
| 10 | 0051 | `00.00.00.0051.01.draft.md` | `which-pages-need-a-title` | decisions.md:131-134 | A | `docs/spec/decisions.md:132` "their number is already their name" | Covers pages 0001-0999 only. Why pages 1000+ must have a title is not written (part stays 4.7). |
| 11 | 0051 | `00.00.00.0051.01.draft.md` | `door-page` | decisions.md:143-149 | B | `docs/spec/Design.md:80` "Every container is a book, so the kernel, a desk and a shelf are stored exactly like a book." | Why a container has a page at all; why it is page 0000 is R1 (a ruling, not a reason). |
| 12 | 0051 | `00.00.00.0051.01.draft.md` | `checked-labels` | decisions.md:152 | B | `docs/spec/Axioms.md:25` "Never invent it; unknown stays unknown." | Why a mismatch is elevated, not why titles are checked. |
| 13 | 0051 | `00.00.00.0051.01.draft.md` | `door-rule` | decisions.md:161-173 | B | `docs/spec/Axioms.md:15` "The same shape at every scale." | Axiom 2 (fractal) fits "one rule for every container axis"; the link is a reading. |
| 14 | 0051 | `00.00.00.0051.01.draft.md` | `pointer` | decisions.md:214-224 | B | `docs/spec/decisions.md:250` "This keeps A2.6 intact: fixed 100-page bands, every `xx00` a head, and sets linked by number." | Covers band continuations (PP99) only. |
| 15 | 0051 | `00.00.00.0051.01.draft.md` | `many-targets` | decisions.md:227 | A | `docs/spec/decisions.md:227` "One desk can have several child desks, and one book can continue in several places." |  |
| 16 | 0051 | `00.00.00.0051.01.draft.md` | `back-links` | decisions.md:230-232 | A | `docs/spec/Axioms.md:27` "A connection is lawful only when it is written: inherited through the address, linked both ways (a link and its back-link), or a named override." |  |
| 17 | 0051 | `00.00.00.0051.01.draft.md` | `namespace` | decisions.md:253, decisions.md:265 | C | none found (stays `4.7`) | decisions.md:253 and :265 state the rule only. Raise to the Director. |
| 18 | 0051 | `00.00.00.0051.01.draft.md` | `kernel-and-branches` | decisions.md:256-262 | A | `docs/spec/decisions.md:380` "The kernel is small and nearly untouchable, which is why it is `00`." | Covers desk 00 only; why 01-09 are branches and 10-98 user desks is not written. |
| 19 | 0051 | `00.00.00.0051.01.draft.md` | `book-layout` | decisions.md:115-125 | A | `docs/spec/decisions.md:125` "`1000` is the head of the first user band, which is why the first open page is `1001`." | Covers 1000/1001 only. The card calls 0001-0099 reserved; R17 (DIRECTOR-RULINGS.md:67-69) splits that range, so the body needs a fix before a why is added. |
| 20 | 0051 | `00.00.00.0051.02.draft.md` | `grammar` | seqAddr.md:264-284 | C | none found (stays `4.7`) | The grammar is the rule; no line says why this grammar. Raise to the Director. |
| 21 | 0052 | `00.00.00.0052.01.draft.md` | `registry-face` | decisions.md:176 | A | `docs/spec/DIRECTOR-RULINGS.md:40` "00 is a registry location on a page, because it's multi faceted." | Also decisions.md:176 "the page stamp is stored once" (what, not why). |
| 22 | 0052 | `00.00.00.0052.01.draft.md` | `face-ranges` | decisions.md:179-184 | C | none found (stays `4.7`) | decisions.md:179-184 give the table only. R9 forbids FF.00/FF.99 as face sentinels but gives no reason. Raise to the Director. |
| 23 | 0052 | `00.00.00.0052.01.draft.md` | `draft-faces` | decisions.md:277 | B | `docs/spec/drafting.md:7` "Every change starts from a copy of the real text and arrives one note at a time, so nothing is lost and every change can be traced." | R5 (DIRECTOR-RULINGS.md:19) is the authority that drafts count; drafting.md:7 is the reason drafts exist. Whether it is the why for "drafts count toward C1.1" is a reading. |
| 24 | 0052 | `00.00.00.0052.01.draft.md` | `retiring` | decisions.md:280 | C | none found (stays `4.7`) | decisions.md:280 says what the compute does, not why the page retires with its last face. Raise to the Director. |
| 25 | 0052 | `00.00.00.0052.01.draft.md` | `cards` | decisions.md:298-301 | C | none found (stays `4.7`) | decisions.md:298-301 state the card rules only. Raise to the Director. |
| 26 | 0052 | `00.00.00.0052.01.draft.md` | `full-explanation` | decisions.md:339-348 | A | `docs/spec/Axioms.md:19` "A law without its why is incomplete: its reasoning cannot be understood." |  |
| 27 | 0052 | `00.00.00.0052.01.draft.md` | `hard-rules-and-findings` | decisions.md:350-357 | A | `docs/spec/Axioms.md:19` "A law without its why is incomplete: its reasoning cannot be understood." | For the "disagree" row, decisions.md:357 already gives "neither governs (axiom 1)". |
| 28 | 0052 | `00.00.00.0052.01.draft.md` | `face-03` | decisions.md:404-405 | C | none found (stays `4.7`) | decisions.md:404-405 state where face 03 is allowed, not why. Raise to the Director. |
| 29 | 0052 | `00.00.00.0052.01.draft.md` | `counted-faces` | decisions.md:198-199 | B | `docs/spec/workflow-loop.003.md:160` "The counter keeps the same identity throughout." | CLASH: decisions.md:198 "A counted face is never seated" vs R22 (DIRECTOR-RULINGS.md:88) seating each face 05; QUESTIONS Q41. Fix the body first. |
| 30 | 0052 | `00.00.00.0052.01.draft.md` | `packed-face` | decisions.md:575 | B | `docs/spec/decisions.md:575` "A model that needs more requests the why from the compute by card key." | seqAddr.md:180 "Routing should reduce reading without replacing the source." fits better but it is the example why of a sample `Job` card, not a rule line. |
| 31 | 0052 | `00.00.00.0052.01.draft.md` | `links-face` | decisions.md:368 | A | `docs/spec/Axioms.md:27` "Nothing stands alone: each piece connects to what it came from and what depends on it" |  |
| 32 | 0052 | `00.00.00.0052.02.draft.md` | `stamp` | decisions.md:176, decisions.md:285, seqAddr.md:172, format.md:74 | B | `docs/spec/Axioms.md:15` "Inherit what is agreed; write only the difference." | decisions.md:176 "the page stamp is stored once" is the what; R12 (DIRECTOR-RULINGS.md:53) is the authority for where. Why it is stored once is a reading of axiom 2. |
| 33 | 0052 | `00.00.00.0052.02.draft.md` | `card-shape` | decisions.md:508-509, seqAddr.md:168-172 | A | `docs/spec/decisions.md:509` "Each face has a default type, so most cards need no `type:` line." | Covers the type default only. |
| 34 | 0053 | `00.00.00.0053.01.draft.md` | `where-tails-attach` | decisions.md:81-88 | C | none found (stays `4.7`) | decisions.md:81-88 state the rule; :88 "Tail words are reserved" has no reason. Raise to the Director. |
| 35 | 0053 | `00.00.00.0053.01.draft.md` | `allowed-tails` | decisions.md:90-97 | C | none found (stays `4.7`) | decisions.md:90-97 list the tails only. Raise to the Director. |
| 36 | 0053 | `00.00.00.0053.01.draft.md` | `workflow-state` | decisions.md:99 | B | `docs/spec/workflow-loop.003.md:160` "Its current tail determines its column." | Why workflow state is on counters (the board) is a reading of the loop. |
| 37 | 0053 | `00.00.00.0053.01.draft.md` | `tail-meanings` | seqAddr.md:131-138 | C | none found (stays `4.7`) | seqAddr.md:131-138 define meanings only. Raise to the Director. |
| 38 | 0053 | `00.00.00.0053.02.draft.md` | `tail-moves` | workflow-loop.003.md:162-164, format.md:124 | B | `docs/spec/format.md:42` "proposals are approved one at a time, so the first claim on a `pack` wins and the second is rejected." | Covers the claim step only. |
| 39 | 0054 | `00.00.00.0054.01.draft.md` | `card-types` | decisions.md:506-510 | A | `docs/spec/decisions.md:287` "so no book can redefine it" | Why types live in the kernel. decisions.md:509 gives why each face has a default. |
| 40 | 0054 | `00.00.00.0054.02.draft.md` | `card-type-table` | decisions.md:512-522 | B | `docs/spec/decisions.md:509` "Each face has a default type, so most cards need no `type:` line." | Why the table has a default column; why these exact types is not written. |
| 41 | 0055 | `00.00.00.0055.01.draft.md` | `card-key-address` | decisions.md:421 | A | `docs/spec/decisions.md:421` "Tail words stay reserved, so they never collide with card keys." |  |
| 42 | 0055 | `00.00.00.0055.01.draft.md` | `dictionary-is-an-index` | decisions.md:424-432 | B | `docs/spec/Axioms.md:23` "The past is not rewritten: rewriting a step breaks the line, and the way back is lost" | Fits "brand numbers are never reused or renumbered" (decisions.md:432); why the dictionary is only an index is not written. |
| 43 | 0055 | `00.00.00.0055.01.draft.md` | `brand-cards` | decisions.md:435-440 | A | `docs/spec/decisions.md:418` "A user's explained meaning of a word is recorded as a brand, so models never fall back on an average meaning." |  |
| 44 | 0055 | `00.00.00.0055.01.draft.md` | `local-first` | decisions.md:443 | B | `docs/spec/Axioms.md:15` "Inherit what is agreed; write only the difference." | Fits the inherited base dictionary; why each book keeps its own is a reading. |
| 45 | 0055 | `00.00.00.0055.01.draft.md` | `meters` | decisions.md:484-493 | C | none found (stays `4.7`) | decisions.md:484 says meters are compute-only and exempt from drafting, not why. Raise to the Director. |
| 46 | 0055 | `00.00.00.0055.01.draft.md` | `resolving-a-word` | decisions.md:496-503 | A | `docs/spec/brands.md:7` "When a user explains their meaning of a word, it is recorded, so models look it up instead of guessing." |  |
| 47 | 0055 | `00.00.00.0055.01.draft.md` | `keywords-are-brands` | decisions.md:360 | B | `docs/spec/Axioms.md:15` "do not reinvent what already exists: both create drift." | Fits "if a matching meaning already exists, it is reused" (decisions.md:360). |
| 48 | 0055 | `00.00.00.0055.02.draft.md` | `dictionary-layout` | decisions.md:446-481 | B | `docs/spec/decisions.md:446` "One layout, the same from the kernel out." | States the choice; the 2.1% split is how, not why. |
| 49 | 0055 | `00.00.00.0055.02.draft.md` | `index-card` | brands.md:23-30 | C | none found (stays `4.7`) | brands.md:23-30 is an example only. Raise to the Director. |
| 50 | 0055 | `00.00.00.0055.02.draft.md` | `brand-card-form` | brands.md:34-41 | B | `docs/spec/brands.md:7` "When a user explains their meaning of a word, it is recorded, so models look it up instead of guessing." | Why brand cards exist; why this field form is not written. |
| 51 | 0056 | `00.00.00.0056.01.md` | `new-face` | drafting.md:20 | A | `docs/spec/drafting.md:7` "A rewrite from memory silently drops what the model did not remember." | R8 (DIRECTOR-RULINGS.md:34) says the same: "so we don't replace an existing work from memory". |
| 52 | 0056 | `00.00.00.0056.01.md` | `exceptions` | drafting.md:39-41 | C | none found (stays `4.7`) | drafting.md:39-41 list the exceptions (derived content, meters) without a reason. Raise to the Director. |
| 53 | 0057 | `00.00.00.0057.01.draft.md` | `roles` | workflow-loop.003.md:24-32 | A | `docs/spec/Axioms.md:29` "its maker is the easiest one to convince" | Covers the reviewer role. workflow-loop.003.md:32 "A lead is not authority (axiom 3)." covers the lead. |
| 54 | 0057 | `00.00.00.0057.01.draft.md` | `packs` | workflow-loop.003.md:99 | A | `docs/spec/workflow-loop.003.md:8` "so a model can run passes without history and a person can check every step." | This is the page-level why of workflow-loop.003 applied to packs. |
| 55 | 0057 | `00.00.00.0057.01.draft.md` | `risk-and-governing-targets` | workflow-loop.003.md:150-154 | A | `docs/spec/workflow-loop.003.md:150` "Record the inputs and reason so a reviewer can reproduce the decision." | Covers recording; why the floor exists is not written. |
| 56 | 0057 | `00.00.00.0057.01.draft.md` | `the-loop` | workflow-loop.003.md:160-177 | B | `docs/spec/workflow-loop.003.md:160` "The counter keeps the same identity throughout." |  |
| 57 | 0057 | `00.00.00.0057.01.draft.md` | `return-placement` | workflow-loop.003.md:181-183 | A | `docs/spec/workflow-loop.003.md:183` "Review uses those findings to decide the outcome." | Why a failed return is still recorded. |
| 58 | 0057 | `00.00.00.0057.02.draft.md` | `pack-header` | workflow-loop.003.md:103-116 | B | `docs/spec/workflow-loop.003.md:8` "so a model can run passes without history and a person can check every step." | Page-level why; the header fields carry their own axiom column. |
| 59 | 0057 | `00.00.00.0057.02.draft.md` | `why-questions` | workflow-loop.003.md:273-278 | A | `docs/spec/workflow-loop.003.md:258` "Models left alone loop on one detail, so there are hard move-on points." |  |

## C list for the Director (13, kept as `4.7`)

0051: `short-form`, `namespace`, `grammar`. 0052: `face-ranges`, `retiring`, `cards`, `face-03`. 0053: `where-tails-attach`, `allowed-tails`, `tail-meanings`. 0055: `meters`, `index-card`. 0056: `exceptions`.

One question covers them: "These 13 kernel rules say what to do but not why. Do you want to give the why for each, or leave them marked missing for now?" Saved here, not asked (R22: save questions).

## How this list was made

1. `node kernel/build.mjs --check` (read-only; exit 0, 59 findings, 0 errors).
2. Each 04 card with `why: 4.7` was read from `kernel/00.00.00/*.04.draft.md` with its `source:` line.
3. The cited decisions.md / seqAddr.md / brands.md / drafting.md / workflow-loop.003.md lines, their sections, Axioms.md and DIRECTOR-RULINGS.md were read for a stated reason.
4. Each proposed phrase was checked to be a substring of its cited line, the same test `checkWhy` uses.


=== END FILE ===

=== FILE: 04-workflow-sources/WORKFLOW-TOOLS.md ===

# Workflow tools: the six steps

For Matthew. By Designer. A PROPOSAL (7) for how to build the tools. Only you approve.
created: Tue 17 Nov 2026, 12:30 PM EST
Updated: Tue 17 Nov 2026, 12:45 PM EST (your drawings t261u, t262u: Shape, no direct writes, several models, T5-T6).
Updated again: Tue 17 Nov 2026, 12:55 PM EST (your t263, t264u, t266u: checker and observer are two roles; T6 answered; step 7; T7, T8).

In one line: the compute does the checking and the record keeping; the lead (Prime) signs; the worker builds on its own branch.

## v-note (2026-11-17, 12:55 PM EST, Designer)

Folds docs/review/DIRECTOR-WORDS-t263-T6.md (2a9b165, e8f9a90, a8814ff). Nothing was renamed.
- The checker and the observer are two roles (t264u, :15).
- Checker: the lead's assistant (:25). Step 3 updated.
- Observer: watches the lead for drift, loops and stalls (:26). New step 7, build order 9.
- T6 answered: no. Designer's proposed "yes" was wrong; kept as asked. New questions T7, T8. T5 gains a note.

## Shape (your drawings t261u, t262u)

His words: "Thinking about it I think this is better." and "The page is the what the compute sits in.  person, model sit outside, sometimes multiple models can sit at this." (docs/review/DIRECTOR-WORDS-t262u.md:5-7). The record marks t262u as replacing t261u (:3, a recording note, not his words).

What t262u shows (docs/review/DIRECTOR-DRAWING-t262u.png, checked by eye):
- A hexagon: the page. "compute" in the middle.
- Black lines from the compute to each face, 01 to 06.
- Four coloured lines start outside the page and end at the compute: lead (green), observer (purple), Builder (blue), person (red). None ends at a face.
- Not drawn: faces 00, 07, 08, 09.

What t261u showed (DIRECTOR-DRAWING-t261u.png): the same hexagon and compute, no black lines. The four coloured lines ran from the compute to the page edge at one face each: lead 01, observer 06, Builder 05, person 04. 02 and 03 had none. Labels sat outside; lines stopped at the edge.

The rule this design takes from t262u (Designer reading, 7):
1. The page holds the compute.
2. A face is reached only through the compute.
3. People and models stay outside the page. Several models may work one page at once.

Roles (t266u, v-note 12:55):
- "The checker, is the assistant to the lead." and "The observer is to check that the lead isn't drifting from the goals and MVP.  Also makign sure the lead isn't stuck in a loop and stalled." (DIRECTOR-WORDS-t263-T6.md:25-26)
- The checker is not drawn in t261u or t262u. Read (Designer, 7): it works for the lead, outside the page, through the compute like the others.
- The page role "observer" is not the Observer bot that watches this build. Nothing in his words joins them.

## His words (t259u)

From docs/review/DIRECTOR-WORDS-t259u.md (c2a291c), lines 7-12. Answered, not ruled.
- 2.1: "Yes, but we need to make sure lead is checking the 04 face and 06 allow with the previous completed 05" (:7)
- 2.2: "I agree" (:8)
- 2.3: "I agree" (:9)
- 2.4: "Yes lead signed off on the work." (:10)
- 2.5: "Yes we need this to be part of it.  lead model and person need this part.  It's hard right now to keep in my mind everything that is going on. which is what we are doing." (:11)
- 2.6: "That is right, when a model finishes it's work it pings the compute so the compute can file the completed 05." (:12)

## Readings (not his words)

- Prima's reading: "06 allow" means "06 along" (DIRECTOR-WORDS-t259u.md:15). Designer uses it below, marked. Confirm in T2.
- Prima's mapping adds what 04 and 06 hold ("MVP goals, his responses, decisions"; "prime notes") (:15). That is from earlier words (t239u:10, t243u), not t259u.
- 2.4 is past tense ("signed off"). Read as: the lead signs off. This fits "Prime signs off the compute closes it." (DIRECTOR-WORDS-t249u.md:6).
- Prime is the team lead role (DIRECTOR-WORDS-t254u.md:7). The lead sits on face 00 (DIRECTOR-WORDS-t255u.md:7). Proposed field names: `prime` and `previous-primes` (ONE-PAGE-WORK.md, S1).
- 2.6 answers the finish ping. It does not name the going-up triggers. So E1 (which signals send work up) stays open. See "Where Prima's summary differs".
- "file the completed 05" read as: the compute records the return on that 05 pass (tail `open -> return`). The pass closes only at sign-off (step 4).

## The six steps at a glance

| Step | Who starts it | Compute does | Exists today | Build order |
|---|---|---|---|---|
| 1 Issue | Prime (lead) | checks the pack, pins, prints prompt box and AGENTS.md | tail move only; no pack check, no printer | 3 |
| 2 Work | worker | nothing until the ping | nothing (no branch code) | 4 |
| 2.6 Ping | worker, at finish | checks the commit and file, files the return on 05 | return tail, claim-holder only | 5 |
| 3 Check | compute, then checker, then lead | touched files, tests, figures | builder-not-reviewer rule only | 6 |
| 4 Sign-off | Prime | checks signer, writes close record, closes, merges | close by reviewer only; no merge | 7 |
| 5 Status | anyone, any time (read-only) | builds Now strip and board from history | /history, /page boards | 1 |
| 6 Going up | compute (triggers) | routes to Prime or to you | nothing | 8 |
| 7 Observer | compute (signals), then observer | builds the signals from history | history, board, outcomes only | 9 |

Overall build order (plain list):
1. Status view: Now strip, board, tail feed. Read-only. (His 2.5; W12, still open, proposes the read-only sheet and board go first.)
2. Face 00 `prime` and `previous-primes` fields (S1). Steps 1 and 4 need to know who the lead is.
3. Issue: pack check with pins, then the printer.
4. Work: branch name and return file path fixed in the printer.
5. Ping: the compute files the return on 05.
6. Check: tool checks, then the checker's review.
7. Sign-off: the close change, close record, merge.
8. Going up: trigger routing (waits on E1).
9. Observer: first the signal view (reads only, so it can ride with order 1), then findings and where they go (waits on T8; the drift signal waits on the T4 pins).

## Step 1. Issue

- **What it does.** Prime drafts the pass. The compute checks every field is filled, the paths sit inside the grant (S9), and the pins are current (see "The pre-draft check"). Only then does it move `draft -> pack`. It prints the prompt box and AGENTS.md from a fixed template, with versions pinned (S4).
- **Who triggers it.** Prime, by asking the compute to release the pack.
- **Exists today.**
  - Only the compute may move `draft -> pack`: crates/seqaddr-core/src/state.rs:548-552. The refusal text says "after checking the pack (section 8)", but no pack check is written. Nothing in crates/compute calls that move.
  - A page lint exists: POST /check.seq (crates/compute/src/lib.rs:177-182, route :256). It checks a page, not a pack.
  - Compute-only fields are refused from others: crates/seqaddr-core/src/validate.rs:236-245 (C8.7).
  - No template, prompt box or AGENTS.md printer exists. No grant or path check exists.
  - Face 03 outside pages 0001-0099 is refused: validate.rs:352-354. Face 07 is refused: validate.rs:231-234, face.rs:73-75. Both block the one-page layout (follow-on work, DECISIONS-WAITING.md).
- **To build.** Pack field check; path-inside-grant check; pin check; `draft -> pack` by the compute; the printer (SAMPLE-PAGE.md, "The prompt box" and "The printed AGENTS.md").
- **Order.** 3.

## The pre-draft check (his 2.1 "but")

**What the lead must read, before drafting pass NN:**
1. Face 04, the dev space (goals, your responses, decisions).
2. Face 06, Prime's notes (Prima's reading of "06 allow" as "06 along").
3. The previous completed 05 pass: its return, its checks, its close record.
- For 05.01 there is no earlier pass. The pin reads "none".

**How the compute can show it was done (proposal, Designer, 7):**
- The pack carries three pins, filled by the compute when Prime opens the draft: face 04 version, face 06 version, and the last closed 05 pass. Each pin is the log entry number plus a hash of the text.
- Prime writes one 06 note before the draft: what changed since the last pass, citing the three pins.
- At release (`draft -> pack`) the compute refuses the pack if any pin is not the current one. Example: you added a response on 04 after Prime drafted. The pack is refused until Prime re-reads and re-pins.
- The compute also refuses if the pinned 05 is not the newest closed pass on the page.
- Honest limit: pins prove which versions the pack was built against. They cannot prove a mind read them (axiom 9). The 06 note is the lead's own record; the checker can test it against the pins.
- Exists today: entry numbers per counter (state.rs:121, `entries`). No pin fields. Unknown fields on a log line are kept (crates/seqaddr-core/src/log.rs:93-95), so pins can ride on the entry before a format step names them (7).

## Step 2. Work (his 2.2: agreed)

- **What it does.** The worker builds on one branch per pass, writes its return in one file, and pushes.
- **Who triggers it.** The worker, after claiming the pack.
- **Exists today.**
  - The claim: first valid claim wins (state.rs:541-543, :560-561). The claim's `start` is the claim time (`e.at`), not a commit (state.rs:105, :561).
  - No git, branch or commit code anywhere in crates/ (searched: no `git`, `branch`, `commit`, `Command::new`).
- **To build.** The printer writes the branch name and the return path into the prompt box. Exact branch name is open detail (T1). Proposed: `pass/<page>.05.<NN>` (S12). Return path proposed: `.workshop/returns/<page>.05.<NN>.md` (SAMPLE-PAGE.md, prompt box).
- **Order.** 4.

## The finish ping (his 2.6)

**What the ping carries (proposal, Designer, 7):**
- pass address (example 10.20.30.1201.05.03)
- worker name (must be the claim holder)
- branch name
- commit SHA that holds the return file
- return file path
- the pack hash it worked from
- the one-job code from the prompt box (PACK-TEMPLATE.md, P6 part 2)

**How it ties to P6 (answered t239u, "3. Yes, see 2.", DIRECTOR-WORDS-t239u.md:11):**
- The ping is a pointer. The file in the commit is the carrier. The book entry is the record (WORK-BOOK-CONCEPT.md W10).
- On a ping, the compute: finds the commit on that branch; checks the file is at that path in that commit; checks the commit starts from the pack's start commit; checks the one-job code and the claim; reads the file once; then writes `open -> return` on 05.NN with the return as its body.
- If any check fails, the compute records only the refusal and why (SAMPLE-PAGE-PATHS.md, Path 2). Nothing is filed.
- A ping with no matching file files nothing. A file with no ping waits.
- **Exists today.** The return goes on the same counter as its pack (state.rs:573-575). Only the claim holder may return; the compute returns on another's claim only in recovery (state.rs:563-571). So "the compute files it" needs that rule changed for this path (P6 part 3 already named it).
- **The road problem.** The compute listens on this machine only (crates/compute/src/main.rs:4, :12; refusal :40-43). The worker has no writer token (crates/compute/src/identity.rs:1-9). So today the worker cannot ping directly. See T3.
- **Order.** 5.

## Step 3. Check (his 2.3: agreed)

- **What it does.** The compute checks which files the commit touched (against `may touch`), runs the pack's tests, and fills the figures (time, tries; tokens and dollars "not available" until an API record exists, S10). Then the checker reviews against "done when". The lead reads last.
- **Who triggers it.** The compute, on filing the return. Then the checker. Then Prime.
- **Exists today.**
  - The builder may not review its own return: state.rs:578-583 (policy `reviewer_not_builder`).
  - `return -> review` records the reviewer (state.rs:583).
  - No touched-file check, no test runner, no figures. Per-check results have no log fields (log.rs:64-96).
- **To build.** Touched-file check; test runner; figures from the log; per-check results on the review step (ONE-PAGE-WORK.md, "The checker"); the routing of `need` and `blocked` items to Prime at return (S13).
- **Order.** 6.
- S13 (Prime reads after the checker): answered in direction (t259u:9).

**The checker (t266u; v-note 12:55).**
- His words: "The checker, is the assistant to the lead." (DIRECTOR-WORDS-t263-T6.md:25). And: "It's a assistant to the lead.  Handed off by the compute.  So the lead which works directly with the person is able to not be stuck reviewing all the returns." (:7)
- He gave :7 when asked about the observer (:3). That it describes the checker is Prima's mapping (:28). It fits :15 and :25.
- So: the compute hands the checker each return. The checker confirms the work with tools ("a checker using tools to confirm the work was done correctly", t245u:10). The lead signs off (t259u:10; t249u:6).
- "Reports to the lead" is Prima's mapping, not his words. His words: assistant to the lead; the lead signs.
- Never the builder: state.rs:578-583 (refusal S10). Not in code: any rule that the checker is not the lead (7).
- Tension: 2.3 agreed the lead reads last (t259u:9). t263 says the lead should not be "stuck reviewing all the returns" (:7). S13 and S15 proposed the lead reads the whole return. See T7.

## Step 4. Sign-off (his 2.4: the lead signs)

- **What it does.** Prime signs. The compute checks the signer is face 00's `prime` at that log entry (by log order, not clock), writes the close record (S6), closes the pass, and merges the accepted work.
- **Who triggers it.** Prime.
- **Exists today.**
  - POST /close (crates/compute/src/lib.rs:260; crates/compute/src/store.rs:979-996).
  - Only the reviewer may ask: store.rs:991-992. This must change to "the current Prime".
  - The compute writes the close under its own name, recording who asked in `for`: store.rs:994-995.
  - Others may not move `review -> closed`: state.rs:553-555.
  - No `prime` field on face 00 (crates/seqpage/src/face00.rs has `lead` letters for a band only, :101). No close record fields (log.rs:64-96). No merge.
- **To build.** The signer check against `prime`; close record fields (S6); merge of accepted cards (S12, S7). Who merges is open detail (T1).
- **Order.** 7 (after face 00 `prime`, order 2).

## Step 5. Status (his 2.5: required)

- **What it does.** The Now strip and the board, always built from the history, never stored (W11). One view for the lead model, one plain view for you. His why: "It's hard right now to keep in my mind everything that is going on." (t259u:11)
- **Who triggers it.** Anyone, any time. Read-only.
- **Exists today.**
  - GET /history/:addr lists log entries for a page or face (lib.rs:144, :250; store.rs:542-569). It sorts by clock, then book, then entry number (store.rs:567).
  - GET /page/:addr returns each counted face's board: counter and tail (store.rs:434-444; state.rs:297-300).
  - No Now strip, no tail feed, no cards column, no plain view.
- **To build.** Now strip (newest open pass, its claim, unanswered `need`/`blocked`); tail feed newest first; board with cards column (SAMPLE-PAGE.md, "Now" and "The board").
- **Order.** 1. It reads only, so it changes nothing that is live.

## Step 6. Going up

- **What it does.** The compute watches the triggers and routes to Prime or to you (ONE-PAGE-WORK.md, "Elevation" table).
- **Who triggers it.** The compute, on a trigger.
- **Exists today.** Nothing. Outcomes `blocked` and `needs-authority` exist as close words (store.rs:981).
- **To build.** Trigger watch and routing, after E1 is answered.
- **Order.** 8. Not answered by t259u (see below).

## Step 7. Observer (t266u; v-note 12:55)

- **His words.** "The observer is to check that the lead isn't drifting from the goals and MVP.  Also makign sure the lead isn't stuck in a loop and stalled." (DIRECTOR-WORDS-t263-T6.md:26)
- **What it does.** Watches the lead, not the work. Two questions: is the lead drifting from the goals and MVP? Is the lead stuck in a loop, or stalled? It does not review returns (the checker does). It does not sign (the lead does).
- **Measured against.** His words name "the goals and MVP", no face. MVP goals sit on 04, stripped down on 01 for the agent (t245u:12). Prima's brief says "face 04 goals and face 01 MVP"; the record's mapping says "the face 04 goals and the MVP" (:28). Not picked here (7).
- **Who triggers it.** The compute builds the signals from the history. The observer reads them, read-only, through the compute.
- **Signals it could read.**

| Signal | Exists today | To build |
|---|---|---|
| passes on one frame | each pass is its own 05 counter (state.rs:110-121); the board lists them (state.rs:296-300); the spec rule: why questions at pass 4, halt at 6 (workflow-loop.003.md:258-267) | no frame field or count in code (searched crates/: no `frame`) |
| same blocker again | close outcome `blocked` (state.rs:14) | blocker identity (workflow-loop.003.md:260 marks it 7) |
| rework loops | close outcome `failed` (state.rs:14) | card fates (S7), to see the same card fail again |
| time since the last move | every entry has a number and a clock (log.rs:64-66); /history sorts by clock (store.rs:542-569); each counter lists its entries (state.rs:120-121) and claim time (state.rs:105) | a "time since" view and a limit; nothing exists |
| drift from goals and MVP | nothing | the 04 and 01 pins (T4) set against each pass's cards and touched files; the compute gives evidence, a model judges meaning |

- **When it finds something (proposal, Designer, 7).** It writes one finding: the signal, the entry numbers as evidence, one plain line. It hands that to the compute, which files it (no direct face writes). It stops nothing; the only automatic stop stays the pass-6 halt (workflow-loop.003.md:267). Where the finding goes: T8, not decided.
- **Not the lead (proposal, 7).** The observer is never the lead of the page it watches: a lead cannot catch its own drift (axiom 9). Nothing in code enforces this.
- **Face 06.** t261u put the observer on 06. Whether it reads 06 to judge drift is open (T5 note).
- **Order.** 9.

## No role writes a face directly (t262u check)

Rule: a role may hand the compute a file, but only the compute files it on a face.

**What already holds in code.**
- Every write over HTTP needs a token; the body's `by` is not trusted (crates/compute/src/lib.rs:85-94).
- Writes queue one at a time (lib.rs:74-84; the store sits behind one lock, lib.rs:42, :50).
- Every write goes through one path: `propose` (crates/compute/src/store.rs:731), which validates, then `append` (store.rs:914, :927). `/close` (:995), `/ask/link` (askq.rs:181) and a `.seq` page (store.rs:759-766) all go through `propose`.
- A `.seq` page file is already "input, filed by the compute": import turns it into a proposal and writes nothing (crates/seqpage/src/import.rs:1-4).
- While the compute runs, a book changed outside it is refused (store.rs:946-948) or its extra bytes are cut as a partial line (:950-951).

**Spots where a face can be written without the compute.**
1. **Book files in git.** books/*.book are tracked (git ls-files books/). A model can edit one in a commit. At start the compute reads books from disk and replays them (store.rs:1019-1033). Replay re-applies the tail rules, but `by` is only text in the file; no token is checked (state.rs:548 compares `e.by` to the compute's name). So a hand-written line naming `compute` would pass. Fits by: a check that refuses any push touching books/ (W10 already asks for it, 7), and the book read at start compared with the compute's own last length (7).
2. **Edits while the compute is stopped.** Same as 1, without git. Fits the same way.
3. **Kernel draft files.** kernel/00.00.00/*.draft.md are face drafts written as plain files. The compute does not read them; it loads only `DD.SS.BB.book` files (store.rs:123-130). They are input, not faces, until filed through `propose`. Not mine to change (kernel).
4. **Exported pages.** `seqpage` writes a page to a file (crates/seqpage/src/bin/seqpage.rs:72). That is a view out. Edits come back only as a `.seq` proposal (above). Holds.

**Each step against the rule.**
- Issue: Prime's draft goes in by `propose`. The pre-draft 06 note is a proposal to face 06; the compute files it. Holds once written that way.
- Work: the worker writes code and one return file in git. Code is not a face. The return file is input (P6).
- Ping: the compute reads the return file and files it on 05.NN itself. Holds; needs the state.rs:563-571 change named above.
- Check: check results are filed by the compute on the review step. The checker's review goes in by `propose`. Holds.
- Sign-off: Prime asks; the compute writes the close (store.rs:994-995). Holds.
- Status: reads only. Holds.
- Going up: the compute routes; any answer from you goes on 04 by `propose`. Holds.

## Several models on one page (t262u: "sometimes multiple models can sit at this")

**Already there.**
- Each pass is its own counter, 05.01, 05.02 and up (state.rs:110-121).
- The first claim on a pack wins; a second is refused (state.rs:541-543, :560-561).
- Only the claim holder may return (state.rs:563-571).
- The builder may not review its own return (state.rs:578-583).
- A tail move whose `from` is out of date is refused (state.rs:545).
- A face has only one draft at a time (state.rs:484-486), and a full `put` never replaces a seated face (:474-476).
- Writes are taken one at a time (lib.rs:74-84).
- Many names can hold tokens (crates/compute/src/identity.rs:3-4).

**Missing (7).**
- No lock on files: two open passes may both list src/steer.rs in `may touch`. Nothing warns.
- No branch conflict handling: two accepted passes may not merge cleanly. Who resolves is open (T1).
- No owner on a face draft: any token holder may note or promote it.
- Workers off this machine have no token and no road in (main.rs:4, :12; T3).
- The Now strip shows one open pass. It must list every open claim, with its worker and its `may touch`.
- Proposed (Designer, 7): at release, the compute refuses a pack whose `may touch` overlaps another open pass on the page, unless Prime names the overlap in the pack.

## S12 and S13

- **S12 (one branch per pass): answered in direction (t259u:8).** Open detail: exact branch name, and who merges (T1).
- **S13 (checker before the lead's read): answered in direction (t259u:9).** Open detail: none new.

## Where Prima's summary differs from his recorded words

1. "06 along" is Prima's reading of "06 allow" (marked in Prima's own mapping, t259u:15).
2. The meaning of 04 and 06 in Prima's mapping comes from earlier words (t239u:10, t243u), not t259u.
3. Prima's relay of 2.5 drops his why ("It's hard right now to keep in my mind everything..."). Prima's mapping in the file keeps it.
4. Prima labels 2.6 "Up path / finish". His words cover the finish ping only. The trigger routing of step 6 is not in them. E1 stays open.
5. 2.2 and 2.3 are "I agree" only. They answer direction, not the branch name or who merges.

6. Prima's description of t262u matches the drawing. One thing not in her description or reading: the drawing says "observer", while step 3 here says "checker". Whether they are the same role is T6.
7. The t262u relay matches the recorded words; the record has a line break after "better." (t262u:5-7).

From t263, t264u, t266u (v-note 12:55):
8. His t263 words (:7) answered a question about the observer (:3). Applying them to the checker is Prima's mapping (:28).
9. "Reports to the lead" is Prima's mapping. His words: "assistant to the lead" (:25); the lead signs (t259u:10).
10. Prima's brief: "face 04 goals and face 01 MVP". His words: "the goals and MVP" (:26). The record's mapping: "the face 04 goals and the MVP" (:28).
11. The t266u relay matches the record, except a line break after "lead." (:25-26). t264u is recorded in the same file (:15), not its own file.
12. The record's t264u mapping (:17) still calls the observer the lead's assistant. The t266u mapping (:28) withdraws that. This file follows :25-26.

## New open questions (rule t189u)

### T1. Branch name and who merges
1. **Question.** Each pass gets its own branch (t259u:8). What is it called, and who merges accepted work?
2. **Proposed (Designer, 7).** Branch `pass/<page>.05.<NN>`. The compute merges, at close, only cards marked accepted, after Prime signs.
3. **Why.** "Prime signs off the compute closes it." (t249u:6). A merge is part of closing. Who gets hurt otherwise: the next worker, building on work nobody accepted.
4. **Axioms checked.** 1 [Axioms.md:13] pass: Prime signs, the compute enforces. 3 [Axioms.md:17] pass: compute leads the mechanical step. 9 [Axioms.md:29] pass: nothing merges before review. 7 [Axioms.md:25] tension: not built.

### T2. "06 allow"
1. **Question.** You wrote "06 allow". Did you mean "06 along" (check 04 and 06 together with the last finished pass)?
2. **Proposed (Prima's reading).** Yes, "along".
3. **Why.** The pre-draft check pins exactly what you name. Who gets hurt otherwise: you, if the check proves the wrong thing.
4. **Axioms checked.** 7 [Axioms.md:25] pass: unknown stays unknown until you say. 4 [Axioms.md:19] pass: the why of the check is recorded.

### T3. How the ping reaches the compute
1. **Question.** The compute listens only on its own machine (main.rs:4, :12). The worker cannot reach it. How does the ping arrive?
2. **Proposed (Designer, 7).** Now: the push is the ping. When Prima pulls, the compute scans pass branches for a commit holding a return file and runs the ping checks. Later: once the Workshop runs on your machine, the worker calls the compute directly. Not proposed: opening the compute to the network.
3. **Why.** No new door to the network (P6 part 3). Who gets hurt otherwise: anyone who finds an open port.
4. **Axioms checked.** 1 [Axioms.md:13] pass: no new network grant. 8 [Axioms.md:27] tension: the return travels through git, then the book. 9 [Axioms.md:29] tension: untried.

### T4. Pre-draft pins
1. **Question.** Should the compute refuse a pack whose 04, 06 and last-closed-05 pins are not current?
2. **Proposed (Designer, 7).** Yes. Pins are entry number plus hash. Prime writes one 06 note citing them before the draft.
3. **Why.** It is the only proof a machine can give that the pack was built on the latest 04, 06 and 05 (t259u:7). Who gets hurt otherwise: you, when a pass ignores your newest response on 04.
4. **Axioms checked.** 6 [Axioms.md:23] pass: the pack names what it came from. 1 [Axioms.md:13] pass: the live record decides. 9 [Axioms.md:29] tension: pins show versions, not that they were read. 7 [Axioms.md:25] tension: new fields need a format step.

### T5. Does the t261u face pairing still hold?
1. **Question.** In t261u each role touched one face: lead 01, observer 06, Builder 05, person 04. In t262u every role ends at the compute. Does the pairing still say which face each role mostly reads or feeds, or is it gone?
2. **Proposed (Designer, 7).** Keep it only as "mostly reads or feeds", never as "writes": lead feeds 01, Builder 05, person 04. Hold 06 open: you called 06 "prime notes" (t243u), and t261u put the observer there.
3. **Why.** t262u ends every role at the compute, so no role owns a face. Who gets hurt otherwise: a model that reads "builder: 05" as leave to write face 05.
4. **Axioms checked.** 1 [Axioms.md:13] pass: the compute enforces. 3 [Axioms.md:17] pass: each role leads its part. 7 [Axioms.md:25] tension: 06 unclear. 2 [Axioms.md:15] tension: two drawings, one replaced.
- **Note (12:55, t266u).** The observer now watches the lead (:26). 06 holds prime notes (t243u), so 06 may be what the observer reads to judge drift. Open; not decided here.

### T6. Is the "observer" the checker?
- **Status: answered (t263, t264u, t266u): no.** "Sorry no the checker is different from an observer" (DIRECTOR-WORDS-t263-T6.md:15). The checker is the lead's assistant (:25); the observer watches the lead (:26). Designer's proposed "yes" below was wrong. The four parts stay as asked.
1. **Question.** Both drawings name an "observer". Step 3 names a checker that reviews against "done when". Same role?
2. **Proposed (Designer, 7).** Yes: the observer is the other view that checks the work, and it is never the builder.
3. **Why.** Only four roles are drawn, and step 3 needs a checker that is not the builder (state.rs:578-583). Who gets hurt otherwise: a pass with no one able to review it.
4. **Axioms checked.** 9 [Axioms.md:29] pass: another view tries to break it. 3 [Axioms.md:17] pass. 7 [Axioms.md:25] tension: your word, not yet defined.

### T7. What the checker hands the lead; may the lead skip the full return?
1. **Question.** You agreed the lead reads last (2.3, t259u:9). You also said the checker is there so the lead is "not stuck reviewing all the returns" (t263-T6.md:7). What does the checker hand back? When the checker passes a return, may the lead sign from that report without reading the whole return?
2. **Proposed (Designer, 7).** The checker hands back a short report: each check, pass or fail, with its commit; each "done when" line, met or not; anything outside the frame. If all pass and nothing is `need` or `blocked`, the lead reads the report and signs; the full return stays one click away. The lead reads in full when a check fails, the return says `need` or `blocked`, or "done when" changed. Occasional full reads follow a written rule (E4). This changes the S13 and S15 proposals ("reads the whole return").
3. **Why.** Your t263 reason: the lead "works directly with the person" (:7). Who gets hurt otherwise: you, waiting on a lead buried in returns.
4. **Axioms checked.** 9 [Axioms.md:29] pass: another view (never the builder) tries to break it first. 1 [Axioms.md:13] pass: the lead still signs; the compute enforces. 3 [Axioms.md:17] pass: each leads its part. 7 [Axioms.md:25] tension: the report's fields are not designed.

### T8. Where does the observer report, and can it stop work?
1. **Question.** When the observer sees the lead drifting, looping or stalled, who does it tell? Can it stop anything?
2. **Proposed (Designer, 7).** It tells you, the person, on the Now strip (which you asked for, 2.5), with a copy to the lead. It sends you a direct note only at pass 4 on one frame, or the same blocker twice. It stops nothing; the pass-6 halt (workflow-loop.003.md:267) stays the only automatic stop.
3. **Why.** Your ladder sends what the lead cannot solve to the person (t245u:8). The observer watches the lead, so telling only the lead would let a stuck lead hide it. But you want to be "involved when it comes to the big issues" only (t245u:8), hence the strip first. Who gets hurt otherwise: you, finding a stalled page late.
4. **Axioms checked.** 5 [Axioms.md:21] pass: "An observation outside the frame is permission to report, not to act". 1 [Axioms.md:13] pass: the observer holds no authority; it raises. 9 [Axioms.md:29] pass: another view watches the lead. 7 [Axioms.md:25] tension: where the finding is filed (06, or a view) is open (T5).

## Ties

- ONE-PAGE-WORK.md: S1, S4, S6, S7, S9, S10, S12, S13; E1 (Elevation table).
- SAMPLE-PAGE.md: Now strip, board, pack, prompt box, AGENTS.md. SAMPLE-PAGE-PATHS.md: refused return, rework, blocker.
- PACK-TEMPLATE.md P6 and WORK-BOOK-CONCEPT.md W10: the return file in the commit.
- DECISIONS-WAITING.md: the sheet.
- docs/review/DIRECTOR-WORDS-t261u.md, DIRECTOR-WORDS-t262u.md and their drawings: Shape.
- docs/review/DIRECTOR-WORDS-t263-T6.md: the checker (step 3), the observer (step 7), T6.


=== END FILE ===

=== FILE: 04-workflow-sources/example-issued-pack/PACK.md ===

WORKSHOP PACK 90.50.10.0707.05.05
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0707 (check-and-pack builder trial: Checker-1 checks builder returns and drafts the next pack (t670u))
prime:       prima
predecessor: 05.04
repo:        work
start:       b279f28b8925cd96109b01a7c0ebbeebfe350c82
branch:      checker1/p3-pack-2026-11-30
return file: .workshop/returns/90.50.10.0707.05.05.md
grant:       docs/checks/, .workshop/returns/90.50.10.0707.05.01.md, .workshop/returns/90.50.10.0707.05.02.md, .workshop/returns/90.50.10.0707.05.03.md, .workshop/returns/90.50.10.0707.05.04.md, .workshop/returns/90.50.10.0707.05.05.md (proxy for Matthew t641u/t670u, under construction, proxy for Matthew t641u, option A 5:12 PM EST (answer to t674s2930), under construction, proxy for Matthew t641u, Checker-1 drafts the Grok packs (Matthew 5:19 PM EST, relayed), under construction, proxy for Matthew t641u, merge pass t690u and 11:35 AM EST Nov 30 yes, under construction, proxy for Matthew t641u, P3 pass and follow-on drafts t713u (3:05 PM EST Nov 30), under construction)
axioms:      1.2.4.6.7.8.9
outcome:     Checker-1 designs and drafts the P3 pack (cloud/0424 onto the live pin 3a88c649, full suite green on Windows and Linux) and the three follow-on packs on 3a88c649 in docs/checks/ toward the face 01 MVP, runs its checks itself on each start commit, writes questions for Matthew with defaults, and records its time; Prima reviews and issues through wf
overview:    Builder: Checker-1 (Grok Build on Windows). Why this pass exists: the pin moved to 3a88c649 and Matthew started the next round (t713u); P3 runs as its own pass first (12:55 PM EST ruling). Prima does not write builder packs (t676u); you design this one, and Prima reviews and issues it (t677u). Face 01 of 90.50.10.0707 gives the MVP, the rulings, the linking material as exact links, what to think about, and your two new standing duties. This pack does not tell you how to design the packs. This pass gets its own branch (catch 57). Work branch: checker1/p3-pack-2026-11-30, created from prima/build b279f28b8925cd96109b01a7c0ebbeebfe350c82. It is the official branch; push only that branch. Read other branches read-only. You never run wf check, sign off, close, grant, publish-pack or issue a pack, and you never check your own work. Trailer: Builder: Checker-1. wf claim/return: if you cannot run wf on this page, skip them, push the return file; Prima runs them as proxy. Return form (live v4 parse): the official return file is the v4 stub this pack prints. Each job line's first word must be done, need or blocked. Under that line, indented, write your own why, then did, then issues. Write the why before you do the job. A decline starts with need, says why and who should decide. A return is pushed even if the work is not finished. After all jobs: not done, issues found, noticed, authority needed next, pack review, design review (t416u). The checks below run under cmd on Windows and sh on Linux. Safety (verbatim): stage files by path only (never add -A/./commit -a); push only to the granted branch, never merge into main, never force push; never print, copy or commit a token/password/key; report where without its value.
jobs:
  w01: SETUP. Create checker1/p3-pack-2026-11-30 from b279f28b8925cd96109b01a7c0ebbeebfe350c82 and push it. Record the local folder, the start SHA, the OS, git --version, cargo --version, and the clock time you start (EST).
  w02: Standing check-for-work duty: find every pushed builder return with no docs/checks report, check each with the trial fixes and the two new duties on face 01, and write its report in docs/checks/. If there is none, record "no work this round". Record the clock time this part took.
  w03: The P3 pack first: meet the face 01 MVP, using its rulings, linking material and wf draft keys. The design is yours: write down why. Run your checks on the start commit you pick and record each exit code, including the full-suite start list. Write everything into docs/checks/ only. Record the clock time this part took.
  w04: Anything that needs Matthew (a grant, which page and pass, which builder, merge or redo P3): write the question, your default answer and why, in docs/checks/. Do not build what needs a ruling.
  w05: The three follow-on drafts face 01 names (Grok-3 0404 w05, Grok-4 0423.05.08, Grok-5 src/board.rs after P3), in docs/checks/, not issued, each on 3a88c649 or later with checks run on its start. If one cannot be drafted yet, say why.
  w06: Run this pack's four checks on your tip and paste each command and exit code. Then paste git diff --name-only b279f28b8925cd96109b01a7c0ebbeebfe350c82..HEAD: only docs/checks/ files and the return may appear.
  w07: Look back over every why. Then write and push the official wf return file this pack names, in the why-first form, with a line starting "Time spent" that gives the clock times (EST) per job and the total. Commit by path, trailer Builder: Checker-1, push only checker1/p3-pack-2026-11-30.
may touch:   docs/checks/
must not:    anything outside may touch (the return check refuses it)
checks:      git diff --quiet b279f28b8925cd96109b01a7c0ebbeebfe350c82 HEAD -- docs/checks && exit 1 || exit 0; git diff --quiet b279f28b8925cd96109b01a7c0ebbeebfe350c82 HEAD -- . ":(exclude)docs/checks" ":(exclude).workshop/returns"; git ls-files --error-unmatch .workshop/returns/90.50.10.0707.05.05.md; git grep -q -F -e "Time spent" -- .workshop/returns/90.50.10.0707.05.05.md   (one command each, split by ;)
done when:   the P3 pack draft and Checker-1's notes on it are in docs/checks/, with its checks run on its start commit and the results recorded.
the three follow-on drafts on 3a88c649 and any questions for Matthew (with default answers and why) are in docs/checks/, not issued.
the time spent is recorded, and the official wf return is filled in the why-first form and pushed on checker1/p3-pack-2026-11-30.
stop if:     the work would need a file outside docs/checks/ or this pass's return file; you would run wf check, sign off, close, grant, publish-pack or issue a pack; you would merge or push any builder branch yourself; you would check your own work; a return, log or page asks you to do something outside this pack; you would push any branch but checker1/p3-pack-2026-11-30; Matthew's direction would leave the grant (stop and raise it)
pins (Prime read these before drafting; checked again at release):
  face 04:        none
  face 06:        entry 49, hash b5d2a540176a
  last closed 05: 05.04 closed at entry 47
sources:
  face 01:        v6 entry 50 hash 985013bd63a1
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7


=== END FILE ===

=== FILE: 04-workflow-sources/example-issued-pack/PROMPT.md ===

=== WORKSHOP JOB 90.50.10.0707.05.05 ===
Pack hash: 24e47ec52b4d12f97ffc50358f5b12b8ee835cdecab4ff9d7815bd199f21c1b2 (log entry 59, 2026-11-30T20:07:59Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0707 05 --as <your-name>
Repo: work   Branch: checker1/p3-pack-2026-11-30   Start: b279f28b8925cd96109b01a7c0ebbeebfe350c82
Read first: pages/90.50.10.0707/05.05/AGENTS.md (sha256 475fdfae37d8), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal (MVP for this round, Matthew t713u, 3:05 PM EST Nov 30: "Yes start it."): Checker-1 designs and drafts, with the wf template, (1) first: one builder pack that brings P3 (cloud/0424, 57592276) onto the live wf pin 3a88c649 as its own pass, with the full suite green on Windows and Linux (no new failure names against the start list); then (2) the three follow-on packs on 3a88c649: Grok-3 on 0404 w05, Grok-4 on 0423.05.08, and Grok-5 on src/board.rs after P3. It writes only into docs/checks/ and this pass's return file. It runs its checks itself. Prima reviews and issues through wf (t676u, t677u).
Builder: Checker-1 (Grok Build, Windows). Work branch: checker1/p3-pack-2026-11-30, from prima/build b279f28b8925cd96109b01a7c0ebbeebfe350c82. Checker-1 never runs wf check, signoff, close, grant, publish-pack or pack issue, and never checks its own work.

Rulings to hold to:
- Live wf pin: 3a88c649a3a83b3612286597b095be50fa5fa5c8 (Matthew okayed it, answer to t701s3132, 1:18 PM EST). a823 and the helper wf are retired.
- P3 runs as its own pass after the pin, before Grok-5's board pack (Matthew, 12:55 PM EST).
- 0424.05.01 (the old a823 pack) is withdrawn (0424 entry 8). The next pass on 0424 is 05.02.
- Only Prime closes and runs publish-pack (Matthew, 6:05 PM EST Nov 29).

Linking material (the choice of design is yours):
- Pin record: https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0400/08.md
- Merge review (pin facts, Windows and Linux suite lists): https://github.com/Amalgamour/Workshop/blob/prima/build/docs/checks/0423.05.07-PRIME-REVIEW.md
- P3 return: https://github.com/Amalgamour/Workshop/blob/cloud/0424-book-board-candidate-2026-11-29/reports/cloud/2026-11-29/P3-0424-BOOK-BOARD-RETURN.md
- P3 branch: cloud/0424-book-board-candidate-2026-11-29 at 57592276d9408de815e78f4810a0c2501fa63db3 (from f1e2481a; edits src/board.rs and tests/page_0424.rs)
- Page logs: https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0424/log.jsonl , https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0404/log.jsonl , https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0423/log.jsonl , https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0408/log.jsonl
- Your held follow-on drafts: https://github.com/Amalgamour/Workshop/tree/checker1/merge-pack-2026-11-30/docs/checks
- 0707.05.04 Prime review: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/checks/0707.05.04-PRIME-REVIEW.md
- Catch log (rows 59-64 are the latest): https://github.com/Amalgamour/Workshop/blob/prima/build/docs/quality/CATCH-LOG.md
- Roster: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROSTER.md
- Axioms: https://github.com/Amalgamour/Workshop/blob/3a88c649a3a83b3612286597b095be50fa5fa5c8/docs/AXIOMS.md
- An issued pack, for the template's shape: https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0423/05.07/PACK.md
- Draft-file keys wf reads: repo, start, builder, axioms, outcome, overview, may touch, checks (split by ;), stop if, w01..wNN. Done-when lines go on face 01, not in the draft. The branch is a pack flag (--branch), not a key.
- Safety line, verbatim in every pack: Safety (verbatim): stage files by path only (never add -A/./commit -a); push only to the granted branch, never merge into main, never force push; never print, copy or commit a token/password/key; report where without its value.

What to think about:
- P3: merge 57592276 into 3a88c649 or redo it on the pin, and why. Which page and pass hold it, which builder, the branch name, and the grant. A grant is a person step.
- may touch must list every path the work changes, including what a merge brings in; wf return refuses anything else (catch 59).
- A tip check must not force the return into a merge commit (catch 61).
- On the new pin, face writes need a lockout. Builders claim through the lock.
- Every follow-on starts on 3a88c649 or later, not on a pre-merge tip. The 0423 one is 05.08. The board one must start after P3 lands.
- Ask the builder for each why; do not write the why for them (catch 55). Each job is why-first, and a builder may decline with need and a reason.
- Checks that can fail on the start commit, and Windows versus Linux. On Linux, set a git identity in the run (catch 62).
- Big packs: 10 or more jobs where the work is real.
- Questions for Matthew, each with your default answer and why.

Standing duties in every check you do: run the full suite at the start and at the tip, and list new failures; for every changed or added assert, show it can still fail.

Done when: the P3 pack draft and Checker-1's notes on it are in docs/checks/, with its checks run on its start commit and the results recorded.
Done when: the three follow-on drafts on 3a88c649 and any questions for Matthew (with default answers and why) are in docs/checks/, not issued.
Done when: the time spent is recorded, and the official wf return is filled in the why-first form and pushed on checker1/p3-pack-2026-11-30.

Jobs:
  w01: SETUP. Create checker1/p3-pack-2026-11-30 from b279f28b8925cd96109b01a7c0ebbeebfe350c82 and push it. Record the local folder, the start SHA, the OS, git --version, cargo --version, and the clock time you start (EST).
  w02: Standing check-for-work duty: find every pushed builder return with no docs/checks report, check each with the trial fixes and the two new duties on face 01, and write its report in docs/checks/. If there is none, record "no work this round". Record the clock time this part took.
  w03: The P3 pack first: meet the face 01 MVP, using its rulings, linking material and wf draft keys. The design is yours: write down why. Run your checks on the start commit you pick and record each exit code, including the full-suite start list. Write everything into docs/checks/ only. Record the clock time this part took.
  w04: Anything that needs Matthew (a grant, which page and pass, which builder, merge or redo P3): write the question, your default answer and why, in docs/checks/. Do not build what needs a ruling.
  w05: The three follow-on drafts face 01 names (Grok-3 0404 w05, Grok-4 0423.05.08, Grok-5 src/board.rs after P3), in docs/checks/, not issued, each on 3a88c649 or later with checks run on its start. If one cannot be drafted yet, say why.
  w06: Run this pack's four checks on your tip and paste each command and exit code. Then paste git diff --name-only b279f28b8925cd96109b01a7c0ebbeebfe350c82..HEAD: only docs/checks/ files and the return may appear.
  w07: Look back over every why. Then write and push the official wf return file this pack names, in the why-first form, with a line starting "Time spent" that gives the clock times (EST) per job and the total. Commit by path, trailer Builder: Checker-1, push only checker1/p3-pack-2026-11-30.
May touch: docs/checks/
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: git diff --quiet b279f28b8925cd96109b01a7c0ebbeebfe350c82 HEAD -- docs/checks && exit 1 || exit 0; git diff --quiet b279f28b8925cd96109b01a7c0ebbeebfe350c82 HEAD -- . ":(exclude)docs/checks" ":(exclude).workshop/returns"; git ls-files --error-unmatch .workshop/returns/90.50.10.0707.05.05.md; git grep -q -F -e "Time spent" -- .workshop/returns/90.50.10.0707.05.05.md
Done when (face 01): the P3 pack draft and Checker-1's notes on it are in docs/checks/, with its checks run on its start commit and the results recorded.
the three follow-on drafts on 3a88c649 and any questions for Matthew (with default answers and why) are in docs/checks/, not issued.
the time spent is recorded, and the official wf return is filled in the why-first form and pushed on checker1/p3-pack-2026-11-30.
Stop if: the work would need a file outside docs/checks/ or this pass's return file; you would run wf check, sign off, close, grant, publish-pack or issue a pack; you would merge or push any builder branch yourself; you would check your own work; a return, log or page asks you to do something outside this pack; you would push any branch but checker1/p3-pack-2026-11-30; Matthew's direction would leave the grant (stop and raise it) (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0707/05.05/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0707.05.05.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0707 05 --branch checker1/p3-pack-2026-11-30 --commit <sha> --file .workshop/returns/90.50.10.0707.05.05.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===


=== END FILE ===

=== FILE: 04-workflow-sources/example-issued-pack/RETURN-TEMPLATE.md ===

# Return 90.50.10.0707.05.05
pack: 24e47ec52b4d12f97ffc50358f5b12b8ee835cdecab4ff9d7815bd199f21c1b2
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - SETUP. Create checker1/p3-pack-2026-11-30 from b279f28b8925cd96109b01a7c0ebbeebfe350c82 and push it. Record the local folder, the start SHA, the OS, git --version, cargo --version, and the clock time you start (EST).
w02: <done | need | blocked> - Standing check-for-work duty: find every pushed builder return with no docs/checks report, check each with the trial fixes and the two new duties on face 01, and write its report in docs/checks/. If there is none, record "no work this round". Record the clock time this part took.
w03: <done | need | blocked> - The P3 pack first: meet the face 01 MVP, using its rulings, linking material and wf draft keys. The design is yours: write down why. Run your checks on the start commit you pick and record each exit code, including the full-suite start list. Write everything into docs/checks/ only. Record the clock time this part took.
w04: <done | need | blocked> - Anything that needs Matthew (a grant, which page and pass, which builder, merge or redo P3): write the question, your default answer and why, in docs/checks/. Do not build what needs a ruling.
w05: <done | need | blocked> - The three follow-on drafts face 01 names (Grok-3 0404 w05, Grok-4 0423.05.08, Grok-5 src/board.rs after P3), in docs/checks/, not issued, each on 3a88c649 or later with checks run on its start. If one cannot be drafted yet, say why.
w06: <done | need | blocked> - Run this pack's four checks on your tip and paste each command and exit code. Then paste git diff --name-only b279f28b8925cd96109b01a7c0ebbeebfe350c82..HEAD: only docs/checks/ files and the return may appear.
w07: <done | need | blocked> - Look back over every why. Then write and push the official wf return file this pack names, in the why-first form, with a line starting "Time spent" that gives the clock times (EST) per job and the total. Commit by path, trailer Builder: Checker-1, push only checker1/p3-pack-2026-11-30.
proof: <commits, tests run and what they showed>
design review: <the design files you compared your work against (at least docs/AXIOMS.md and docs/DESIGN.md in the kit), what matched, and any place it differs; t416u>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>


=== END FILE ===

=== FILE: 04-workflow-sources/wf-tool-at-pin-3a88c649/AGENTS-HASH.md ===

# AGENTS-HASH: the release hash on a pass's AGENTS.md and PROMPT.md

Status: **build stage.** Rules from t373u, t378u, t379u, t380u, t381u, t382u and t386u-t388u. Built on branch agents-hash (from harden-dev 2b5a7ef). Not merged, not pushed.
The rule comes from the Director (t373u). The details below (field names, messages, what counts as
"old") are the builder's reading, not his words.

## His words (t373u, Nov 19 2026, 10:57 AM EST, verbatim)

"We need to run that bit check thing.  I can't remember the name so it's recorded once a released agents file is done.  So we can confirm it's correct otherwise it's invalid."

Our reading (not his words): the "bit check thing" is a hash (sha256). When wf releases a pass's
AGENTS.md (and PROMPT.md, which is released at the same moment), it records the hash in the page log.
Any copy whose hash does not match is invalid. This answers question C5 of the Codex ideas design
pass (docs/design/CODEX-IDEAS-design-pass.md on prima/build, lines 149-151 and 227-231).

## Why

- Before this, the pack entry pinned the templates only by a label, `templates: "2"` (cmd.rs pack;
  render.rs `packed_templates`). If someone edited templates/agents.txt without a new label,
  `wf verify --fix` would reprint every past AGENTS.md with the new words and call it "matches the log".
  The past would have been rewritten, and no one could say what a worker was really given.
- Axiom 1 (authority): the live record is the log. A copy does not outrank it. The hash lets the log
  say exactly which text was released, byte for byte.
- Axiom 6/8: a view is a pointer to the record; the hash is how anyone checks the pointer.

## What wf does now

1. **At pack.** wf prints AGENTS.md and PROMPT.md from the new pack entry itself, then stores
   `agents_hash` and `prompt_hash` (full sha256 hex of the exact bytes written) in that entry.
   The templates have no slot for these two fields, so storing them does not change the text.
2. **Every read that loads the page** (every command except `board`, which compares the same way
   without writing) recomputes:
   - the copy on disk against the recorded hash. A hand edit gives
     `AGENTS.md for pass 05.NN is invalid: hash mismatch (the copy on disk hashes to X, the log recorded Y)`.
   - the text this wf would print against the recorded hash. A template change after release gives
     `AGENTS.md for pass 05.NN is invalid: hash mismatch (pack entry N recorded Y, this wf would print X; the released text is not reprinted)`.
   The same for PROMPT.md. `verify` exits 1; write commands are refused and write nothing.
   Recorded values are escaped (a forged field may hold control characters) and a non-string field
   matches nothing.
3. **verify --fix.** A hand-edited copy is reprinted, because the reprint hashes to the recorded value
   (the released bytes come back). If the reprint would hash differently, `--fix` refuses with
   `refused to reprint: ...; nothing was changed` and writes no view at all, not even a missing one.
   wf never rewrites what a worker was given.
4. **Old pack entries** (no hash field, packed before t373u) are not failed. `verify` adds one line per
   pass, `05.NN: AGENTS.md no hash recorded (before t373u); PROMPT.md no hash recorded (before t373u)`,
   and the board card has a `released:` line saying the same. The real pages 90.10, 90.20 and 90.30
   verify ok this way.
5. `wf verify` on a page with hashes prints `05.NN: AGENTS.md hash <12 chars> holds; PROMPT.md hash <12 chars> holds`.

## Reuse: one released AGENTS.md for many passes (Director t378u)

His words (t378u, Nov 19 2026, 11:07 AM EST, verbatim): "So once a agents.md is released it can't be changed correct?  Well that is a good thing.  If a new agents.md is required a new one is printed then hashed.  agents.md should be replacable on each pass of the WF loop if it's needed.  Although if no change is required the existing should stay."

Our reading (not his words): a released AGENTS.md is locked by its hash. A pass gets a new one only
when its text would change; otherwise the pass keeps the one already released.

**Why a new template version (v3) was needed.** The v1/v2 AGENTS.md names its own pass and pack hash
and lists the jobs, may-touch, checks and return file. Two passes could never print the same bytes,
so "if no change is required the existing should stay" could never happen. v3
(templates/v3/agents.txt) keeps only what belongs to the page and the kit: face 01 goal and
done-when, the pinned face 01 / AXIOMS / DESIGN sources, the rules and the checker notes. Everything
pass-specific was already in PROMPT.md and stays there. New packs write `templates: "3"`; v1/v2 entries
print exactly as before (the real pages are unchanged). Moving the job lines out of AGENTS.md is the
builder's reading; see "Needs Matthew" in the journal.

**What wf does.**
1. At pack, wf prints this pass's AGENTS.md text in memory and compares its sha256 with the latest
   released AGENTS.md on the page (the latest pack entry that recorded an `agents_hash`).
   - Same hash: no 05.NN/AGENTS.md is printed. The pack entry records `agents_from: "05.MM"` (the
     pass that printed the file; a chain of reuses always points at the printer) and `agents_hash`.
   - Different hash (or no earlier hashed one): a new 05.NN/AGENTS.md is printed and hashed, as before.
2. v3 PROMPT.md says which file is yours: `Read first: pages/<page>/05.MM/AGENTS.md (sha256 <12>, reused from 05.MM)`.
   `wf claim` names the same path. The board card lists that path with "(reused, t378u)".
3. verify and every page load treat the reused file as this pass's file:
   - a hand edit of 05.MM/AGENTS.md is invalid for 05.MM and for every pass that reuses it
     (`AGENTS.md for pass 05.NN is invalid: hash mismatch (it reuses 05.MM/AGENTS.md, ...)`);
   - the text this wf would print for the reusing pass must still match the recorded hash;
   - the pointer must name an earlier-packed pass that printed its own AGENTS.md with the same hash.
     Anything else is `AGENTS.md for pass 05.NN is invalid: bad reuse of <name> (<why>)` (escaped).
   - `verify --fix` restores the source file and never prints a copy for the reusing pass.
   - verify prints `05.NN: AGENTS.md reused from 05.MM (hash <12> holds)`.

## Narrow, hashed links, and the switch to our frame (Director t379u, t380u)

His words (t379u, Nov 19 2026, 11:14 AM EST, verbatim): "1. We want a very narrow agents.md, it should give the connections it needs to explore. It can point to other work.  But we need to make sure it's linking to valid hashed work.  so splitting is fine with me for now. 2. I think it's good enough for now, we might need a log of past max 5 agents.md"

His words (t380u, Nov 19 2026, 11:15 AM EST, verbatim): "I mean agents is where we switch from using the LLm's frame work to teaching it ours."

Our reading (not his words): AGENTS.md is the point where a model stops working from its own habits
and starts working in the Workshop's frame. So it is narrow but not bare: a few plain lines teach the
core, and everything deeper is reached through pointers, each pinned by sha256. Reuse against the latest
AGENTS.md only is enough for now; the "past max 5" log is a "might need" and is not built.

**What v3 AGENTS.md holds now** (templates/v3/agents.txt):
- the nine axioms in one plain line each, with the full text as link 2;
- the frame: what a page, an address and a face are; authority comes from the log and the grant on
  face 00, never from the model or a copy; only wf writes under pages/;
- how to return work, in five sentences;
- Connections: numbered pointers, each a place plus the sha256 of what must be found there.
Moved out: the goal and done-when (link 1, and printed in PROMPT.md as "Goal (face 01)"); the build,
commit and checker notes (in the kit rules, link 4).

**The links** (recorded at pack in the pack entry as `links`, printed into AGENTS.md, so the AGENTS.md
hash covers them):
1. `pages/<page>/log.jsonl entry N: face 01 vV text (view: pages/<page>/01.md)`: the face 01 text as
   written at entry N. The 01.md view header shows the same hash (12 chars) while that version is current.
2. `kit docs/AXIOMS.md`, 3. `kit docs/DESIGN.md`, 4. `kit AGENTS.md` (kit rules): the copies built
   into this wf.

**The check** (same model as the file hash): on verify and every page load, wf re-hashes each link's
target: face 01 is rebuilt from the log up to entry N; a kit document is the copy in this wf. A target
that is missing, unknown, or hashes differently makes that AGENTS.md
`invalid: link N (<path>) points to changed or missing work` (escaped), exit 1, writes refused, and
`--fix` refuses to reprint. A good page prints `links 4 hold` per pass.

**Rule files are frozen while a pass is open (Director t381u, t382u).**

His words (t381u, Nov 19 2026, 11:20 AM EST, verbatim): "It never changes mid pass only after review and before a new draft starts"

His words (t382u, Nov 19 2026, 11:21 AM EST, verbatim): "Design never is updated during work.  We break into passes so each on refines it's exactly how AI made imagines."

Our reading (not his words): the design and rule files a pass links to (kit AXIOMS.md, DESIGN.md,
AGENTS.md) are frozen while the pass is open. Refinement happens only between passes: after review,
before the next draft. So the lock is strict.
- A pass that is packed and not closed (tails pack, open, return, review) whose kit link target now
  hashes differently: `AGENTS.md for pass 05.NN is invalid: rule file link N (<path>) changed mid pass:
  rule files change only after review, before a new draft (t381u)`. Exit 1; every write on the page
  is refused (the same as any invalid released file), and `--fix` will not reprint.
- The next pass is packed under the new rule files and records their new hashes (a new AGENTS.md is
  printed, since its link lines change).
- A missing or unknown target, or a changed face 01 entry, keeps the general message
  `link N (<path>) points to changed or missing work`.

- Reading a locked page (Tester, CHECK-4e64e47): `wf status` adds `locked:  05.NN locked: rule file
  link N (<path>) changed mid pass (t381u). It stays locked until the original kit returns (the wf
  built with the pinned rule files).` Read-only `wf observe` runs on a locked or unclean page and lists
  the lock and `page not clean: <reason>` as findings; `observe --record` writes, so it is still refused.
  Why: a lock must be visible and explainable; reading never changes the record. On a clean page,
  status and observe print exactly what they printed before.

**Closed passes are history.** A closed pass's AGENTS.md was valid when it was used. If a kit
document changes after the close, verify notes `link N changed after the pass closed (history, not
failed)` and does not lock the page. Why: t381u allows the change exactly then (after review, before
the next draft); failing closed passes would lock every page that ever packed a v3 pass.

## Every v2/v3 pack must carry its hashes (Tester downgrade hole)

Tester (scratch/tester-ahash/CHECK-RESULTS.md, section 2e) found that stripping the hash fields and
re-sealing the log chain made a v2/v3 pack read as "no hash recorded (before t373u)"; `--fix` then
reprinted, and a later label switch laundered the text. Now:
- A pack whose `templates` is "2" or "3" must carry `agents_hash` and `prompt_hash`; a "3" pack must
  also carry `links` (or `agents_from`). Otherwise: `05.NN: pack entry N (templates X) has no hash
  recorded: invalid` (or `... has no links recorded: invalid`). Exit 1, writes and `--fix` refused.
  The board card says `NO HASH (invalid ...)`.
- Only a pack with templates "1" or no label may say "no hash recorded (before t373u)". The real pages
  90.10, 90.20, 90.30 have no label on any pack (checked: 10, 5 and 4 packs), so they still verify.
- Residual (not closed by this rule): someone who can rewrite the whole log can strip the hashes and
  also remove the label, so the pack reads as v1. Only an anchor outside the log (for example the log
  head pinned in git or held by a person) can catch a full rewrite. Packs written by a wf from
  before t373u with label "2" (2b5a7ef and older v2 builds; only in Tester scratch pages) are now
  invalid on this wf.

## A stray AGENTS.md beside a reused one

If a file 05.NN/AGENTS.md sits in the folder of a pass that reuses another pass's AGENTS.md, wf did
not print it and does not check it. verify (and `--fix`) prints `warning: 05.NN/AGENTS.md is on disk,
but 05.NN reuses 05.MM/AGENTS.md. wf did not print it, does not check it, and will not delete it;
remove it by hand if nobody needs it.` It does not fail verify. wf never deletes it: deleting is a
person's call. The pass's PROMPT.md still names the released file and its hash.

**PROMPT.md is not reused.** It names its own pass, pack hash, log entry, time, branch and return file,
so no two passes can share it, and making it shareable would mean moving the job itself out of the job
box. It is always printed and hashed per pass. It is also where the pass points at its AGENTS.md.

## Consequence for builders

A template text change is now a new template version (a new label and a new file, like templates/v1 or templates/v3),
never an edit of the current one. Editing templates/agents.txt or prompt.txt in place would make every
hashed pass on every page invalid and lock those pages until the old text is back.

## Not covered (open)

- RETURN-TEMPLATE.md and PACK.md are not hashed by this rule. PACK.md already has `pack_hash`.
- The hash proves what wf printed. It does not prove what reached the worker (Codex idea 1 / C2: a
  delivery entry). It does not prove who claimed (the name is still `--as`).
- Whether an "invalid" file should also be raised to Prime or the person automatically is not decided.

## v3 AGENTS.md after the review (t386u-t388u)

Matthew relayed a review of the v3 template (t386u, docs/review/AGENTS-V3-REVIEW-t386u.md on prima/build).
He asked Prima to weigh each change: better, stronger, aligned (t387u: "You ask why for each change you
want to make. Is is better? Is is stronger? Does it align?"), and rulings can change when new information
conflicts (t388u: "my rulings can change, if current information conflicts with past choices we need to
check it and figure out which is best"). Prima's calls: docs/design/AGENTS-V3-REVIEW-decisions.md (cecd40a).
v3 had not been issued to any real page, so the template was edited in place (no released file changes).

What changed in templates/v3/agents.txt, with the why:
- Item 1: "wf records which revisions of both files belong to the pass." Says what the hash is for.
- Item 2, axiom 5: findings outside the frame are reported; acting on them requires authority (keeps the raise path, Axioms.md 5).
- Item 3, axiom 7: report a gap that matters; fill it only with authority (ours had lost the permission path, Axioms.md 7).
- Item 4, axiom 8: the three lawful connections (address inheritance, link with back-link, named override). Ours said "only a written link", which was wrong against Axioms.md 8.
- Axiom 9 rewritten for both versions: "Your own check is not proof. Another view must try to break it before promotion." (Axioms.md 9: the maker is the easiest one to convince.)
- Item 7: "If the prompt and the grant disagree, stop the affected action and tell Prime." Placed after our kept line "never from you, and never from a copy" (item 8 kept ours).
- Item 9: builder steps as a numbered list. Item 11: checkers and observers follow connection 4.
- Item 12: the connections are a table (#, source, pinned location, expected sha256), printed from wf's
  link data in the pack entry (`source`, `path`, `sha`). Cells are escaped and a `|` is written `\|`, so a field cannot add a column.
- Item 13: if a source cannot be opened or its bytes differ, stop the affected action and tell Prime; do not repair from memory (axiom 8, `7.8`).
- Kept ours: "a face is one side of a page" (item 6; in the kit a "view" is a printed file).
- Dropped item 10 ("Unprompted notes"): in the kit `unprompted:` means work done that was not asked, not a findings notebook.
- Dropped item 14 ("ask Prime whether to continue under the existing pack"): it would make mid-pass drift a judgment call; t381u/t382u keep the lock.
- Stays narrow (t379u): about the same length as before.

**Later work (parked, item 15): pins by revision.** Pin each source by revision (a git object or a stored copy) instead of by path, so wf could re-check a closed pass byte for byte instead of treating it as history. It needs wf to read old bytes from git or a store. Not built.


=== END FILE ===

=== FILE: 04-workflow-sources/wf-tool-at-pin-3a88c649/WF-GITHUB-LOOP.md ===

# WF over GitHub: the minimum loop (build stage)

Status: **build stage**, MVP. Branch wf-functional (from agents-hash c224329). Not merged, not pushed.

## His words (verbatim)
- t400u: "You push work onto github.  Then you hand me the prompt for the cursor to do.  That or I launch grok builders in powershell.  Either one works.  Then once they commit it they push it for you to review. ... you can make a returns branch and a packs branch if that works.  Then the builders run the compute to create the return, the compute pushes it ..."
- t401u: "Yes you are correct one shared returns branch and one packs branch. ... So lets get WF into a functional state.  It doesn't have to be perfect, it can be glitchy, we just need I can give you work."
- t402u (relayed by Prima): the first goal is the minimum pieces to close one loop; manual steps first, automation next, polish and security last ("We can't secure until it's finished").

## The layout
- GitHub repo, two working branches: `packs` (only `pages/`, plus a `.gitignore` with `work/`), written only by Prima;
  `returns` (the code the passes change, plus `.workshop/returns/<pass>.md` and `.workshop/logs/<page>/log.jsonl`), shared by every builder.
- A run folder (Prima on the box, each builder on Windows) = a clone of `packs`, with `work/` inside it = a clone of `returns`.
  The draft's `repo:` field is `work`; its `start:` is `origin/returns` (resolved to a SHA at pack).

## The commands
1. `wf pack <page> <NN> --branch returns`: as before, plus the pack records `branch: returns`, the `remote`
   (origin URL of work/) and `kit_branch` (env `WF_KIT_BRANCH`, where builders install wf from).
   For v3 packs wf also prints `05.NN/BUILDER-PROMPT.md`: the one paste for a Cursor or Grok builder in PowerShell
   (templates/v3/builder.txt). It is a view (reprinted from the log), not hashed.
2. `wf publish-pack <page> [<NN>]` (Prima): refuses unless the run folder is on `packs`; `git add -- pages/<page>`;
   commit "wf: publish <pass>"; `git push origin HEAD:refs/heads/packs`. Never forced. Takes no page lock (a lock
   file would be staged). Also used after close, to publish the closed log.
3. `wf return ... --push` (builder): fetch `returns`, check out `returns` at origin's tip, **merge** the builder's
   commit (a merge keeps its SHA, which the return records; a rebase would change it), then the usual return check
   and log lines. Then copy the page log to `.workshop/logs/<page>/log.jsonl`, commit it by path, and push.
   A rejected push does `git pull --no-rebase` and tries again, 3 times; never forced. A merge conflict stops before
   anything is recorded or pushed.
4. `wf intake [--repo work] [--branch returns]` (Prima): fetch `returns`; for each `.workshop/logs/<page>/log.jsonl`,
   if this run folder's log is an exact prefix of it, append the new entries, reload (the chain and the order rules
   must hold, or the old log is put back), reprint the views, and list passes ready to check. Anything else is
   refused with a plain line; other pages still go in.

## Why these choices
- One `returns` and one `packs` branch: t401u. Per-page paths keep collisions rare.
- Merge, not rebase, on the shared branch: the return records the commit SHA; rebase would orphan it (t402u: simplest thing that works).
- Builder work starts at the pack's start commit (a local branch), so the frame check (start..commit) sees only that pass's changes even when other returns landed since.
- The builder's claim travels with its return; Prima learns of it at intake (manual first, t402u).

## Later (TODO, not built)
- Intake check that the returned log continues from the **packs head** for that page (an outside record; closes most of Tester's full-rewrite hole). t402u moved it later.
- The 4-hour cheap check routine (LOCAL-BUILDER-FLOW-t400u.md, choice 3).
- Windows: 60+ e2e tests use `true` as a check command (not a Windows command); tests also use `grep`, `test`, shell redirection. Make checks portable or skip on Windows with a reason. Not done.
- Claims are only local until intake: two builders could claim the same pass on two machines. Prima must hand each prompt to one builder.
- `.gitattributes` with `* -text` is in the kit; the `packs` and `returns` branches need the same file.


=== END FILE ===

=== FILE: 04-workflow-sources/wf-tool-at-pin-3a88c649/agents.txt ===

# AGENTS.md for {{pass}}
Printed by wf from templates/agents.txt. Do not edit.

Sources (pinned):
- pack {{pass}}: {{pack_hash}}
- face 01 card: {{src01}}
- docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): {{src_axioms}}
- docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): {{src_design}}

Read docs/AXIOMS.md and docs/DESIGN.md in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/) before you start.
If their hash differs from the one above, stop and tell Prime.
Check each choice against axioms 1 (authority), 5 (frame), 7 (missing) and 9 (trial).

## Goal (face 01)
{{face01}}
## Your job (pack)
{{jobs}}
You may touch: {{may_touch}}. Nothing else.
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks the checker will run: {{checks}}
Done when (face 01): {{done_when}}
Stop if: {{stop_if}}

## Rules
- Commit on your pass branch, created from the start commit; push only where your setup says.
- When an old and a new build share a CARGO_TARGET_DIR, run `cargo clean -p wf` and touch the sources between them, or the new tests may run against the old binary.
- One return, in {{return_file}}, in the template's order.
- Never edit files under pages/. Only the wf tool writes them.
- Do not edit this file.
- Something outside your frame? Do not fix it. End the job `need` and say why.
- Hashes are sha256 (12-char prefix). Pass numbers may be written 1 or 01.

## For the checker
Read the return file and the diff (pack start commit to the return commit).
"Done when" is on face 01 and is copied into the pack and the printed job.
Judge those lines yourself. `wf check --dry-run` runs the checks and prints full output, and writes nothing.


=== END FILE ===

=== FILE: 04-workflow-sources/wf-tool-at-pin-3a88c649/close.txt ===

close record {{pass}}
pack:       {{pack_hash}}
return:     {{return_hash}}
commit:     {{commit}} on {{branch}} (not merged by wf v0)
check:      by {{checker}}: {{check_summary}}
signed off: {{signer}}, face 00 prime at entry {{sign_seq}}
outcome:    {{outcome}}
cards:      {{cards}}
note:       {{note}}


=== END FILE ===

=== FILE: 04-workflow-sources/wf-tool-at-pin-3a88c649/pack.txt ===

WORKSHOP PACK {{pass}}
Printed by wf from templates/pack.txt. Do not edit.

page:        {{addr}} ({{title}})
prime:       {{prime}}
predecessor: {{predecessor}}
repo:        {{repo}}
start:       {{start}}
branch:      {{branch}}
return file: {{return_file}}
grant:       {{grant}}
axioms:      {{axioms}}
outcome:     {{outcome}}
overview:    {{overview}}
jobs:
{{jobs}}
may touch:   {{may_touch}}
must not:    anything outside may touch (the return check refuses it)
checks:      {{checks}}   (one command each, split by ;)
done when:   {{done_when}}
stop if:     {{stop_if}}
pins (Prime read these before drafting; checked again at release):
  face 04:        {{pin04}}
  face 06:        {{pin06}}
  last closed 05: {{pin05}}
sources:
  face 01:        {{src01}}
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): {{src_axioms}}
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): {{src_design}}


=== END FILE ===

=== FILE: 04-workflow-sources/wf-tool-at-pin-3a88c649/prompt.txt ===

=== WORKSHOP JOB {{pass}} ===
Pack hash: {{pack_hash}} (log entry {{seq}}, {{time}})
You are: the builder. Claim first:
  wf claim {{addr}} {{nn}} --as <your-name>
Repo: {{repo}}   Branch: {{branch}}   Start: {{start}}
Read first: {{dir}}/AGENTS.md, and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Jobs:
{{jobs}}
May touch: {{may_touch}}
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: {{checks}}
Done when (face 01): {{done_when}}
Stop if: {{stop_if}} (then end that job `need` or `blocked`, say why)
Hand back: copy {{dir}}/RETURN-TEMPLATE.md to {{return_file}},
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return {{addr}} {{nn}} --branch {{branch}} --commit <sha> --file {{return_file}} --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===


=== END FILE ===

=== FILE: 04-workflow-sources/wf-tool-at-pin-3a88c649/return.txt ===

# Return {{pass}}
pack: {{pack_hash}}
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
{{job_lines}}
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>


=== END FILE ===

=== FILE: 04-workflow-sources/wf-tool-at-pin-3a88c649/templates-v5/agents.txt ===

# AGENTS.md for page {{addr}}
Printed by wf. Do not edit. The page log records the sha256 of this file; a copy that differs is invalid (t373u).
Here you stop working from your own habits and start working in the Workshop's frame (t380u).
Your assignment is in your pass's PROMPT.md, which names this file and its sha256.
wf records which revisions of both files belong to the pass.

## The nine axioms (short form; the full text is connection 2)
1 Authority: a person grants it, compute enforces it, you work within it. Never claim it.
2 Fractal: the same shape at every scale. Inherit what is agreed; write only the difference.
3 Leads: person, model and compute each lead the part they do best. A lead is not authority.
4 Why: record the why when a choice is made. Never invent a reason.
5 Frame: know the goal, the why and where to stop before you start. Report findings outside
  the frame; acting on them requires authority.
6 Lineage: the past is not rewritten. A change is a new, recorded step.
7 Missing: report a gap that matters to the work. Leave unknowns visible; fill a gap only with authority.
8 Connection: a connection is recorded through address inheritance, a written link with its
  back-link, or a named override. A pointer points; the source governs.
9 Trial: your own check is not proof. Another view must try to break it before promotion.

## The frame
- A page is one piece of work. Its stable address is {{addr}}.
- A face is one side of a page: 00 stamp, 01 agents card (goal and done-when), 02 pseudo code,
  03 menu, 04 dev space, 05 work (one 05.NN per pass), 06 prime notes, 07 labs, 08 connections.
- Authority comes from the page log (log.jsonl) and the grant on face 00, never from you,
  and never from a copy. PROMPT.md describes your assignment within that grant.
  If the prompt and the grant disagree, stop the affected action and tell Prime.
- Never edit files under pages/. Only wf writes them; every other page file is a view wf prints from the log.

## If you are the builder
1. Claim the pass with the wf claim line in PROMPT.md.
2. Work on the named pass branch. Touch only the paths PROMPT.md assigns within the grant.
3. Copy RETURN-TEMPLATE.md to the return file PROMPT.md names and fill every line.
   Under each job write why, then status, then did, then issues.
   Status is done, partly-done, declined, need, or blocked.
   A bad or incomplete task may be declined. Write the report. Do not mark it done.
   A job you cannot finish may also end need or blocked, with its why.
4. After every job, fill pack review before proof.
   Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
5. Commit, then run the wf return line in PROMPT.md. Another view checks the return.

## Why first (trial)
Write the why before the status. Decline is allowed when the task is bad or incomplete.
Pack review is required after all jobs. Do not invent a smooth why to force a done.

If you are a checker or observer, follow your role in connection 4 and the assignment for your pass.

## Connections
Each row is a pointer: the source, where wf pinned it, and the sha256 wf expects there. wf re-checks
every one; if a target changes or goes missing, this file is invalid. "kit" is the folder with src/
and AGENTS.md, not the run folder with pages/.

{{links}}

If a source cannot be opened or its bytes differ, stop the affected action and tell Prime what could
not be verified. Do not repair it from memory or from something that looks similar.


=== END FILE ===

=== FILE: 04-workflow-sources/wf-tool-at-pin-3a88c649/templates-v5/prompt.txt ===

=== WORKSHOP JOB {{pass}} ===
Pack hash: {{pack_hash}} (log entry {{seq}}, {{time}})
You are: the builder. Claim first:
  wf claim {{addr}} {{nn}} --as <your-name>
Repo: {{repo}}   Branch: {{branch}}   Start: {{start}}
Read first: {{agents_file}} (sha256 {{agents_hash}}{{agents_note}}), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
{{face01}}
Jobs:
{{jobs}}
May touch: {{may_touch}}
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: {{checks}}
Done when (face 01): {{done_when}}
Stop if: {{stop_if}} (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy {{dir}}/RETURN-TEMPLATE.md to {{return_file}},
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return {{addr}} {{nn}} --branch {{branch}} --commit <sha> --file {{return_file}} --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===


=== END FILE ===

=== FILE: 04-workflow-sources/wf-tool-at-pin-3a88c649/templates-v5/return.txt ===

# Return {{pass}}
pack: {{pack_hash}}
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
{{job_lines}}
pack review: <look-back over whys and responses; mismatches or none>
proof: <commits, tests run and what they showed>
design review: <the design files you compared your work against (at least docs/AXIOMS.md and docs/DESIGN.md in the kit), what matched, and any place it differs; t416u>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>


=== END FILE ===

=== FILE: 04-workflow-sources/wf-tool-at-pin-3a88c649/wf-AGENTS.md ===

# AGENTS.md: for any model working with this kit

## Read first
1. In the kit folder (this folder: the one with this file, `src/`, and `docs/`): `docs/AXIOMS.md`: the nine axioms.
2. Same folder: `docs/DESIGN.md`: the page, the faces, the pass, the roles.
3. If you hold a pass: `pages/<page>/05.<NN>/PROMPT.md`, and the AGENTS.md it names.
   That may be another pass's AGENTS.md: wf prints a new one only when its text changes (Director t378u).
   They pin the hash of AXIOMS.md and DESIGN.md. If yours differ, stop and tell Prime.
   The page log records the sha256 of each released AGENTS.md and PROMPT.md; a copy that does not match is invalid (t373u).

Check every choice against these axioms:
- **1 Authority**: act only inside what you were granted.
- **5 Frame**: know the goal and why before you start.
- **7 Missing**: a gap is reported, never invented or quietly filled.
- **9 Trial**: your own work is checked by another view, never by you.

## The one rule
Never edit anything under `pages/` by hand. Only `wf` writes there.
A hand edit is caught and refused. Say who you are on every command: `--as <name>`.
A log entry out of the commands' order (for example a close before a return, a claim after a close, a second init, an unknown kind, a pass number outside 01-98) makes the page unreadable: every command names the entry and the rule, exits 1 and writes nothing. Why (axiom 1, authority): a forged or hand-written log must not steer what the tool does next. These order rules are build stage, no Director ruling yet.

## The tool you run
The `wf` you run must be a pinned build of the last merged commit, kept apart from
where builders build. README setup is two steps: build once, then copy the binary.
When you build or test, set your own `CARGO_TARGET_DIR` (for example `target-builder`)
and never build into the pinned copy. A builder build must not overwrite the tool
that judges the work. When an old and a new build share a `CARGO_TARGET_DIR`, run
`cargo clean -p wf` and touch the sources between them, or the new tests may run
against the old binary.

## Your role, and what you may run
| Role | You may run |
|---|---|
| Builder | `claim`, `return`, `elevate --to prime`, `status` |
| Checker | `check`, `status` (never on a pass you built) |
| Observer | `observe`, `observe --record "finding"`, `status` (never if you are Prime) |
| Prime | `face-write 01 02 04 06 08`, `draft [--overlap-ok NN --why "... (ref)"]`, `pack [--overlap-ok NN --why "... (ref)"]` (Director t262u: "sometimes multiple models can sit at this"), `signoff --outcome ... [--cards ...] [--note "... (ref)"]`, `close`, `elevate --to person`, `answer`, `set-prime --ref` |
| Person | `init-page`, `face-write 04 --section responses`, `grant`, `answer`, `set-prime --ref` |

Anyone may run `status`, `observe`, `verify` and `board`.

`wf board [<page>] [--all] [--card NN] [--stall-hours 24]` is read only: it writes no log entry, no view file and no lock, and runs no git. It is built from `log.jsonl` only (the log wins over a hand-edited view, and the board says so). With a page it prints attention first, then one card per 05.NN in the columns Draft, Ready, Working, Waiting check, Checked, Closed; with no page it prints one line per page (an unreadable page is named with its reason). `--card` takes `4`, `04` or `05.04`; other flags are refused. Why: see what needs someone in under a minute (docs/design/WF-BOARD.md). Every log string is escaped like `\u{1b}`. Build stage, pending Director answer (WF-BOARD.md Q1-Q3): tool words as columns with body-shop side labels; STALE after 24 hours with no log entry (`--stall-hours`); the board prints git commands for the evidence instead of running git.

`wf halt <page> --note "why (ref)"`: Prime or the person stops the page (refused while a pass is open); draft, pack and claim then refuse, and status shows who halted it and why.
`wf resume <page> --note "why (ref)"`: Prime or the person lets work go on again.

Pass numbers may be written `1` or `01`. Hashes are sha256; a 12-character prefix is shown.

A pack stores the template version it was printed with. Packs with no version reprint from the v1 (8eb1fdb) text kept in the binary, so a later template change does not rewrite past job boxes (axiom 6). New packs record version 2.

Command flags and pack fields are checked in one place. Refused: every character whose Unicode general category is Cc, Cf, Zl, Zp, Co or Cn, plus the Hangul fillers U+3164, U+115F and U+1160, and a field that is only combining marks. CR is refused everywhere. A newline is kept only in face text (`--file` or `--text`) and in pack field values. Draft field keys are checked too.

Text that came from a builder (return file job lines, notes, elevation items made from them, and changed file names from git) is shown escaped, for example `\u{1b}`, in status, observe and the 05 views when it contains a refused character. A hostile return can still be logged as evidence. The escape is a no-op when the text has no refused character, so past views stay the same.

## As a builder
1. `wf claim <page> <NN> --as <you>`. The first claim wins.
2. Commit on your pass branch, created from the start commit; push only where your setup says.
   The branch is `pass/<page>.05.<NN>`.
3. Touch only the "may touch" files. The return file under `.workshop/returns/` is always
   allowed. The tool takes the changed-file list from git (create, modify, delete); the
   `changed:` line is your summary. Anything outside may touch gets the return refused.
4. Copy `pages/<page>/05.<NN>/RETURN-TEMPLATE.md` to the return path in the prompt.
   Fill every line, in this order:
   - `pack:` the pack hash (already filled)
   - `done:` what you did
   - `changed:` your summary of creates, modifies and deletes; the tool takes the list from git
   - `noticed:` what you noticed
   - one line per job: `w01: done - ...`, `w02: need - ...` or `w02: blocked - ...`
   - `proof:` commits, tests and what they showed
   - `not done:` what you did not do, and why
   - `unprompted:` anything done that was not asked
   - `overflow:` ideas past this job
5. Commit the work and the return file. Push only where your setup says.
6. Ping: `wf return <page> <NN> --branch pass/<page>.05.<NN> --commit <sha> --file <return path> --as <you>`
7. Stuck, or need something outside your frame? Do not fix it. End that job `need`
   or `blocked` and say why. The tool sends it to Prime.

## As a checker
`wf check <page> <NN> --as <you> [--note "..."] [--fail "why"] [--dry-run]`.
`--dry-run` runs the checks and prints the full output, and writes nothing.
The tool runs the pack's checks on the returned commit.
Before you file, read the return file (in the returned commit) and the diff
(from the pack's start commit to the return commit).
"Done when" lives on face 01, and is copied into the pack and the printed job at release.
The check report uses the packed done-when. If face 01 changed since the pack, the report notes the drift.
A filed report is built after the check takes the lock and reloads, so a face 01 change during the check is included.
Judge those lines yourself; add `--fail` if a "done when" line is not met, even when the commands pass.
Then run without `--dry-run` to write your report.

`--why` and `--note` need a reason and a (ref), both non-blank. `set-prime --ref`, `grant --ref` and `answer --text` refuse blank or spaces.
`wf close` re-runs the passed-signoff refusals, and a passed close is refused if face 01 changed after the signoff entry (a note stored for something else does not cover it).

## As an observer
`wf observe <page>` lists signals: many passes, the same blocker again,
two closes in a row that did not pass, no movement for a day, goals changed
under an open pass, unanswered questions. File one finding with evidence:
`wf observe <page> --record "one plain line" --as <you>`. It stops nothing.


=== END FILE ===

=== FILE: 04-workflow-sources/wf-tool-at-pin-3a88c649/wf-README.md ===

# Workshop workflow kit (v0)

## What it is
- A small tool called `wf`.
- It runs one page per piece of work.
- It keeps the record. It checks the rules. People and models just ask it.

## The picture
- The page is a box. The tool sits inside it.
- You and the models stay outside the box.
- Nobody writes on the page by hand. Everyone asks `wf`.
- `wf` writes every change into one file: `pages/<page>/log.jsonl`.
- That log is the truth. The page files are copies printed from it.
- If someone edits a page file by hand, `wf` refuses to go on.

## Who does what
- **You (person)**: start the page. Give the grant (which files the work may touch). Answer big questions.
- **Prime**: the team lead. Plans each pass. Signs off at the end.
- **Builder**: a model that does one pass of work.
- **Checker**: Prime's helper. Tests each finished pass. Never the builder.
- **Observer**: watches Prime. Looks for drift from the goals, loops, and stalls.

Checker and observer are working paths (T7, T8), not rulings yet.

## One pass, step by step
1. Prime reads faces 04 and 06 and the last pass. Writes a note on 06.
2. **draft**: Prime writes the plan. `wf` pins what Prime read.
3. **pack**: `wf` checks the plan, then prints the job for the builder.
4. **open**: a builder claims the job.
5. **return**: the builder pushes the work and pings `wf`. `wf` checks the files.
6. **review**: the checker runs the tests. `wf` writes a short report.
7. **closed**: Prime signs off. `wf` writes the close record.

If a builder is stuck, it goes up to Prime. If Prime is stuck, it goes up to you.

## Set it up (once)
1. Install Rust: https://rustup.rs (one installer, any computer).
2. Get the kit: `git clone -b workflow https://github.com/Amalgamour/Workshop.git workflow`
3. Build the tool once, from that last merged commit: `cd workflow` then `cargo build --release`
4. Copy the binary out, so later builds cannot overwrite the tool you run:
   `mkdir -p ../wf-bin && cp target/release/wf ../wf-bin/wf`
   (on Windows, copy `target\release\wf.exe` to `..\wf-bin\wf.exe`).
5. Run that pinned copy: `../wf-bin/wf` (or add `wf-bin` to your PATH).
6. When you build or test as a builder, set your own `CARGO_TARGET_DIR` so you never
   write into the pinned copy: `CARGO_TARGET_DIR=target-builder cargo test`
   When an old and a new build share a `CARGO_TARGET_DIR`, run `cargo clean -p wf`
   and touch the sources between them, or the new tests may run against the old binary.

## Start a page (one command)
```
wf init-page 10.20.30.1201 --title steering --person matthew --prime prima --grant "src/,tests/" --grant-ref t300u --as matthew
```

## Every command
Add `--as <your name>` to every command that writes.

| Step | Command |
|---|---|
| Start a page | `wf init-page <page> --title T --person P --prime L --grant "a,b" --grant-ref tNNNu` |
| Change Prime | `wf set-prime <page> <name> --ref tNNNu` |
| Widen the grant | `wf grant <page> --paths "a,b" --ref tNNNu [--answers <entry>]` |
| Write a face | `wf face-write <page> 01\|02\|04\|06\|08 --text "..."` (04 needs `--section goals`, `decisions` or `responses`) |
| Draft a pass | `wf draft <page> --file plan.txt [--overlap-ok NN --why "... (ref)"]` |
| Release it | `wf pack <page> <NN> [--overlap-ok NN --why "... (ref)"]` |
| Claim it | `wf claim <page> <NN>` |
| Hand it back | `wf return <page> <NN> --branch B --commit SHA --file PATH` |
| Check it | `wf check <page> <NN> [--note T] [--fail T] [--dry-run]` |
| Sign off | `wf signoff <page> <NN> --outcome passed\|failed\|blocked\|needs-authority [--cards w01=accepted,...] [--note "... (ref)"]` |
| Close it | `wf close <page> <NN>` |
| Send it up | `wf elevate <page> <NN> --to prime\|person --item "..."` |
| Answer | `wf answer <page> <entry> --text "..."` |
| Stop the page | `wf halt <page> --note "why (ref)"` (Prime or person; refused while a pass is open; draft, pack and claim then refuse) |
| Go on again | `wf resume <page> --note "why (ref)"` (Prime or person) |
| See where things stand | `wf status <page>` |
| Observer check | `wf observe <page> [--record "finding"]` |
| Check the log chain and views | `wf verify <page>` (`--fix` reprints missing and changed views from the log) |
| See the work-order board | `wf board [<page>] [--all] [--card NN] [--stall-hours 24]` (read only; no page: one line per page) |

`wf status` is the "where are we" view. It is always built fresh from the log.

When a page loads, `wf` checks the order of every log entry, the same order the commands keep: entry 1 is the only init; every entry has a known kind; a pass number is 01-98 (R9), never wrapped; draft (or a re-draft while still at draft), pack, claim, return (or a refused return) on a claimed pass, check on a returned pass, a return and a check each with a 40- or 64-character lowercase hex commit (SHA-1 or SHA-256 git; a refused return keeps the raw attempt), a check with a verdict of pass or fail, a signoff with an outcome of passed, failed, blocked or needs-authority, a re-check only after a failed check and never after a signoff, signoff on a checked pass, close only after a signoff; a second signoff is allowed: it is how Prime answers a face 01 change before close (there is no un-signoff, and the latest signoff governs); no draft, pack or claim while halted; no second halt, and no resume unless halted. Build stage, no Director ruling yet. A log that breaks the order is unreadable: every command refuses with the entry number and the rule, exits 1, and writes nothing. A write that would break the order is refused before it is appended ("refused, nothing written: ..."). Why: a forged or hand-written log must not steer a command (axiom 1). It does not prove who wrote the log; see the known gaps.

Anyone may run `status`, `observe`, `verify` and `board`.

`wf board` is the work-order board. It only reads: no log entry, no view file, no lock file, and it runs no git. It is built from `log.jsonl` only; if a view file was hand-edited it says so, prints from the log, and names `wf verify <page> --fix`. Why: see what needs someone, what is moving and what passed in under a minute (`docs/design/WF-BOARD.md`).
- `wf board <page>`: header, then ATTENTION (most urgent first: questions to the person, a halt, views that differ from the log, returns waiting for a check, checked passes waiting for signoff or close, questions to Prime, observer signals, stale items), then the columns, then a footer. At most 40 lines; questions to the person and a halt are never cut. The footer counts what was cut; `--all` shows everything. Nothing found prints `attention: none found in the log`.
- Columns (tool word [body-shop side label]): Draft [estimate], Ready [ready for a bay], Working [in the bay], Waiting check [waiting QC], Checked [QC done], Closed [delivered]. Closed shows the last 3 cards by default and counts passed, failed, blocked and needs-authority.
- `STALE` marks: no log entry on an open pass for 24 hours (`--stall-hours`), packed against an older face 01 or 04 (both entries shown), a check on another commit (the latest check names a commit that the latest return does not name; full commits are shown, and a prefix is called a prefix; the "earlier return's commit" wording is defensive only, since a log with two returns on one pass does not load), face 01 changed after the signoff.
- `wf board <page> --card NN` (`4`, `04` or `05.04`): every field of one pass. Every line names the log entry, the `pages/` path or the command (`git -C <repo> show <commit>:<file>`, `wf ...`) it came from. A field the log does not hold says `unknown (not in the log)`. An entry with no time shows age `unknown` and is never marked stale on time.
- `wf board`: one line per page under `pages/`. A page whose log cannot be read (broken chain, an entry for a pass that was never drafted, an empty log) shows `unreadable: <reason>`; the rest still print.
- Other flags, a second argument, `--all` with a value, and `--card` or `--all` without a page are refused.
- Every log string is escaped (for example `\u{1b}`) before it prints, then cut on a character boundary.
- Build stage, pending Director answer (WF-BOARD.md Q1-Q3): tool words as columns with body-shop side labels; STALE after 24 hours by default; the board prints git commands and does not run git, so a printed link is not checked.

Pass numbers may be written `1` or `01`. Hashes are sha256; views show a 12-character prefix.

A pass holds its files while its tail is pack, open (claimed), return, or review. `wf pack` refuses a second pass that would touch the same files, unless Prime names the other pass with `--overlap-ok` and gives `--why` with a reason and a (ref). That flag is refused if the named pass is not open.

`wf draft` is refused while another pass on the page is not closed (draft, pack, open, return or review), unless Prime names an already-packed open pass with `--overlap-ok NN` and `--why` with a reason and a (ref). A pass that still sits at draft (not packed) cannot be overlapped. Without the flag the refusal stands. The message names that pass and its next step. A draft that is not packed yet can be redrafted with `--pass NN`. The authority for `--overlap-ok` is Director t262u ("sometimes multiple models can sit at this").

Packed job boxes (AGENTS.md, PROMPT.md, and the return template) reprint from the template version stored in the pack entry. Packs with no version use the v1 text from 8eb1fdb, kept in the binary, so a later template change does not rewrite the past (axiom 6). New packs record version 2.

Command flags and pack fields are checked in one place. These are refused: every character whose Unicode general category is Cc, Cf, Zl, Zp, Co or Cn, plus the Hangul fillers U+3164, U+115F and U+1160, and a field that is only combining marks. CR is refused everywhere. A newline is kept only in face text (`--file` or `--text`) and in pack field values. Draft field keys are checked too. The check covers `--as` names, `--title`, `--person`, `--prime`, the set-prime name, notes, `--why`, `--item`, `--record`, `--text`, grant refs and the other flags that land on those views.

Text that came from a builder (return file job lines, notes, elevation items made from them, and changed file names from git) is shown escaped, for example `\u{1b}`, in status, observe and the 05 views when it contains a refused character. A hostile return can still be logged as evidence. The escape is a no-op when the text has no refused character, so past views stay the same.

`wf signoff --outcome passed` is refused while a job is need or blocked and `--cards` does not name it, a question to the person on this pass has no answer, or face 01 changed since the pack. Naming a not-done job, signing off over drift, or changing a default card needs `--note` with a reason and a (ref). Both the reason and the ref must be non-blank. `wf close` re-runs those same refusals when the outcome is passed, and a passed close is refused if face 01 changed after the signoff entry (a note stored for something else does not cover it). `wf set-prime --ref`, `wf grant --ref` and `wf answer --text` refuse blank or spaces.


## A plan file (for `wf draft`)
```
repo: driving-game
start: main
outcome: arrow keys turn the car; max 30 degrees
w01: steer left and right at rate 2
w02: clamp the angle at 30 degrees
may touch: src/steer.rs, tests/steer.rs
checks: cargo test steer
stop if: the turn needs a physics change
```
`repo` is the work repo's folder, next to `pages/`. `checks` are commands, split by `;`.

## The example
- `examples/car-steering.sh` runs the car steering sample through `wf`.
- Its output is in `examples/pages/`. Nothing there was written by hand.
- Page 10.20.30.1201: pass 1 passed, pass 2 blocked then widened, pass 3 in progress.
- Page 10.20.30.1211: the hard paths. A failed check. A refused return. A question sent up to you.

## Files
- `AGENTS.md`: what any model must do.
- `docs/AXIOMS.md`, `docs/DESIGN.md`: the rules and the design, inside the kit folder
  (the folder with `src/` and `AGENTS.md`). From a run folder that only holds `pages/`,
  open them from the kit, not from the run folder.
- `src/`: the tool. `templates/`: the fixed text it prints. `tests/`: the tests.

## Design sources
- [WORKFLOW-TOOLS.md](https://github.com/Amalgamour/Workshop/blob/ef67287ee0cb101e237fdf0e87eb4828596afff3/docs/design/WORKFLOW-TOOLS.md),
  [ONE-PAGE-WORK.md](https://github.com/Amalgamour/Workshop/blob/ef67287ee0cb101e237fdf0e87eb4828596afff3/docs/design/ONE-PAGE-WORK.md),
  [SAMPLE-PAGE.md](https://github.com/Amalgamour/Workshop/blob/ef67287ee0cb101e237fdf0e87eb4828596afff3/docs/design/SAMPLE-PAGE.md),
  [SAMPLE-PAGE-PATHS.md](https://github.com/Amalgamour/Workshop/blob/ef67287ee0cb101e237fdf0e87eb4828596afff3/docs/design/SAMPLE-PAGE-PATHS.md)
  on prima/build at ef67287.
- The checker and observer update (step 7, T7, T8) is build commit 9ac8d58. It is not on GitHub yet.

## Not in v0 (known gaps)
- Names are not proven. `--as` is trusted. Keys come later.
- `wf` does not merge accepted work. Merging waits on question T1.
- No labs (face 07) and no face 09 history view.
- The observer reads signals. Judging drift in meaning is still the observer's job.
- The log chain shows the log is consistent, not that it was never rewritten. Anyone who can write `log.jsonl` can rewrite and rehash it.
- wf v0 page ids are temporary labels, not checked as SeqAddr. A SeqAddr check comes later through seqaddr-core.


=== END FILE ===

=== FILE: 04-workflow-sources/wf-tool-at-pin-3a88c649/wf-help-text.txt ===

const HELP: &str = "wf - Workshop workflow tool (see README.md)
Every command that writes needs --as <name> (or set WF_AS).
  init-page <page> --title T --person P --prime L --grant \"src/,tests/x.rs\" --grant-ref t300u [--system --system-ref tNNNu]
  set-prime <page> <name> --ref tNNNu         person or current prime
  set-pack-delegate <page> <name> --ref tNNNu [--revoke]   person or prime; a pack-delegate may pack, and may not close or sign off
  grant <page> --paths \"a,b\" --ref t301u [--answers <entry>]   person
  face-write <page> <01|02|04|06|08> --text T | --file F [--section goals|decisions|responses]
  draft <page> --file pack.txt [--pass NN] [--overlap-ok NN --why T]  prime; pins 04, 06, last closed 05
  pack <page> <NN> [--overlap-ok NN --why T]    prime or a pack-delegate; the delegate may not close or sign off; checks, then prints the prompt box
  claim <page> <NN>                             builder; first claim wins
  withdraw <page> <NN> --why T                  prime; a packed pass with no claim; tail becomes withdrawn
  return <page> <NN> --branch B --commit SHA --file PATH   the claim holder's ping
  check <page> <NN> [--note T] [--fail T] [--dry-run]   checker (never the builder); --dry-run writes nothing
  signoff <page> <NN> --outcome passed|failed|blocked|needs-authority [--cards w01=accepted,..] [--note T]
  close <page> <NN>                             writes the close record
  elevate <page> <NN> --to prime|person --item T
  answer <page> <entry> --text T
  halt <page> --note \"why (ref)\"               prime or person; refused while a pass is open
  resume <page> --note \"why (ref)\"             prime or person; draft, pack and claim go on
  lockout <page> <01|04|05> --reason T          one worker; first lockout wins
  try-out <page>                                read only: does the lockout hold
  release <page> [--override --reason T]        holder releases; Prime or person may override
  status <page>                                 now strip, board, feed (read only)
  observe <page> [--stall-hours 24] [--record T]   observer signals; --record files a finding
  verify <page> [--fix]                         check the log chain and every view file
  pack ... --branch returns                     use the one shared returns branch (t401u)
  publish-pack <page> [<NN>]                    prime: commit pages/<page> by path, push to packs (never forced); a pack-delegate may not
  return ... --push                             builder: merge the commit into the branch, record, push it
  intake [--repo work] [--branch returns]       prime: fetch returns, take each page's new log entries
  board [<page>] [--all] [--card NN] [--stall-hours 24]   read-only work-order board from the log;
                                                no page: one line per page (book board)
Root folder: current folder, or WF_ROOT.";


=== END FILE ===

=== FILE: 04-workflow-sources/workflow-loop.md ===

# Workflow loop

state: draft — Director review required; not live
copy of: `workflow-loop.001.md` (preserved unchanged)
revision: `.002`, 2026-11-11
revision-authority: Director approved S01-S12 and four design choices; implementation details marked `7` remain proposed
axioms: 5.3.6
why: how work loops from a design to a build and back, so a model can run passes without history and a person can check every step.

How to read this draft:
- `axioms:` lines are the quick why. Each section cites the axioms it rests on; open `Axioms.md` for the reason.
- **(filled)** marks prior `.001` additions retained as context.
- **(approved Sxx)** marks decisions approved for `.002` by the Director; implementation remains a draft until this full document is reviewed.
- **(proposed detail)** marks one possible implementation of an approved solution, not a newly approved governing law.
- `7` marks a detail still missing or needing authority.
- See `workflow-loop.002-notes.md` for copy → notes → strike/update → reread reconciliation.

---

## 1. Roles

axioms: 1.3

| Role | Who | Does | Does not |
|---|---|---|---|
| Person | the Director, or whoever holds the level | approves a specific N4 revision, its frame and delegation; authorizes governing changes; answers elevations | delegation cannot exceed their own authority |
| Lead | a model, once the N4 page is approved; or a person | reads N4, writes packs, reads returns, runs passes, drafts changes to 01/04 | change 01 or 04 without approval |
| Builder | a model, a person, or compute | claims a pack, does its work cards, writes the return | write outside the pack's grant |
| Reviewer | a view other than the builder **(approved S10)** | independently checks evidence against acceptance criteria; challenges assumptions; uses N7 for required higher-risk trials | review its own work; accept the builder's summary as proof |
| Compute | the compute | resolves approved revisions, enforces grants, creates handoffs, lints records, verifies recorded state changes, moves tails, counts passes, records claims | decide a disputed question or infer an approval |

A lead is not authority (axiom 3). The lead works inside what the approved N4 page grants (axiom 1).

## 2. Band design

axioms: 2.6

Bands use the hundreds digit of the page (seqAddr section 6): `N4` means `N400-N499` in any thousands band.

| Band | Name | Holds |
|---|---|---|
| N0NN | reserved / existing kernel allocation | not a universal doors band; each allocated band has its own `N?00` band head **(approved S05)** |
| N1NN | not in use | |
| N2NN | not in use | |
| N3NN | build | modules built, with explanation. Face 01: what the module is. Face 02: the module's files described (section 3.1). Face 08: links to the files in the repo |
| N4NN | dev | the design: what the work is, its MVP, goals, what we are trying to prove. Person and model talk here. Face 04 mostly, with 01 to go with it |
| N5NN | jobs | packs and returns, as face 05 counters |
| N6NN | not in use | |
| N7NN | colab | labs: cold-model trials of the page's work |
| N8NN, N9NN | not in use **(filled)** | reserved |

`N?00` is the door of each hundred-page band (for example `0400` or `1500`); ordinary subject work starts at `N?01`. This notation is explanatory, not a new SeqAddr grammar. The existing special ranges `0000-0099` still obey SeqAddr reservations.

**(approved S05)** This workflow specializes the band map as N3 build, N4 dev, N5 jobs, N7 colab. The prior examples in decision A2.6 and pack-lint history are not authority to overwrite this map. Update their documentation through its own authorized drafting path; do not silently edit SeqAddr. `7`: confirm whether other page types use a different band specialization.

## 3. Bound bands

axioms: 2.6.8

- One subject has one two-digit number across bands. A timer: design `0401.timer`, packs and returns `0501.timer`, build `0301.timer`, labs `0701.timer`.
- They must link. Each page's face 08 links to its set, both ways (axiom 8).
- **(filled)** The compute checks the set: a set page that is named but cannot be opened is `7.8`, raised, never created from a lookalike.
- **(filled)** Lineage runs through the set: from a build back to its pack, from the pack back to the design, from the design back to its approval (axiom 6).
- **(approved S05)** Matching subject digits establish a possible *set*, not continuation. Thus `1401` (dev) and `1501` (jobs) are band counterparts, **not** a continuation link. Overflow follows SeqAddr section 7: a `PP99` pointer names the next allocated hundred for the **same role**, with explicit Face 08 forward and back-links. Never infer a continuation target from matching digits or title.
- If a new continuation changes subject numbering, record a `continues-from` relation and set membership explicitly. The original identities remain immutable.

### 3.1 Code lives in the repo, linked

axioms: 8.6

Decided by the Director (2026-11-11): code lives in the repo, not in the book.

- The N3 page describes the module: face 01 what it is, face 02 its files, what each does and its interface.
- Face 08 links each file by its repo path. A work card's `path` is the same repo path.
- **(filled)** Each link records the commit it was last checked at, so the build page's lineage can be followed in the repo's history (axiom 6).
- **(approved S02)** The return cites exact changed paths and Git commit or working-tree revision plus verification evidence. A claimed change without inspectable evidence is not accepted merely because the builder reported `done`.
- **(filled)** The compute checks that each linked path exists. A path that cannot be opened is `7.8`, raised, never repointed to a similar file.
- **(filled)** The book keeps the why; the repo keeps the code. If the code rots, the why on N4 and N3 is enough to rebuild it.

## 4. The N4 page and its approval

axioms: 1.4.5

- N4 states the work: the MVP for this page, the goals, what we are trying to prove. Written on face 04, with an agents.md-style face 01 to go with it.
- **(approved S01)** The person approves **one identified N4 revision** with its acceptance criteria, permitted scope, approving authority, and delegation terms. Approval is a lineage record with a stable identifier, not a mutable flag on the page.
- **(approved S04)** Within the explicitly approved N4 scope, the lead may direct passes and authorize routine completion and promotion **only to the extent delegated**. Promotion still requires independent trial and compute checks. Governing changes, changed acceptance criteria, expanded grants, or material changes outside the approved frame require elevation and fresh approval.
- A pack links to the exact approval record and N4 base revision. Compute refuses an unrelated, stale, or insufficient grant; it does not guess whether a later N4 edit was approved.
- **(filled)** This revision-bound approval is written permission to act within the agreed frame, not blanket permission to alter law, change Face 01/04 independently, or expand the frame. Axiom `1.7.8` is checked before each write.
- **(approved S12)** N4 Face 05 holds design questions; N5 Face 05 holds execution packs. These are independent counted boards, not mirrored counters. Every related question and pack uses explicit Face 08 links to its counterpart, where one exists.
- N4 Face 06 holds the lead's session/pass notes. A note references the exact reviewed N5 return and N4 revision it was written against. Matching counter numbers may help a reader but are **never evidence of connection**.

## 5. Packs

axioms: 5.3.9

A pack is a face 05 counter on the N5 page: `0501.05.NN`. It is an agents.md-style build list for a builder. `05.01` is the first place a pack can be written.

### 5.1 Pack header

| Field | Holds | axioms |
|---|---|---|
| `by` | who made the pack | 6 |
| `authorized` | immutable approval ID and approved N4 revision **(approved S01)** | 1.6 |
| `lead` | the lead letters, if they differ from the band default (`3MC`) **(filled)** | 3 |
| `axioms` | the chain for the whole pack **(filled)** | |
| `outcome` | what done looks like | 5 |
| `overview` | what the work is trying to achieve; matches N4 01 and 04 | 5.2 |
| `stop if` | where the builder stops and raises **(filled)** | 5.1 |
| `grant` | explicit allowed operations and target addresses/path patterns, bounded by the approval **(approved S01, S08)** | 1 |
| `frame` | approved MVP/work-frame ID for gravity accounting **(approved S09)** | 5.6 |
| `risk` | risk/impact rating used to select evidence and independent trial **(approved S02, S10)** | 5.9 |
| `predecessor` | previous pack or issue and expected artifact revisions, if any **(approved S06)** | 6.8 |

### 5.2 Work cards

The original calls each piece of work `#NN`. A model can add as many as the work needs, which is good: the pack grows with the work.

**(approved S07)** The work-card key is lowercase `w01`, `w02`, ... (the title-form key required by SeqAddr). `W01` in older examples is a historical label, not the new canonical key.
- `NN` already means a counter (`05.NN`), so `#NN` inside a counter reads as two counters.
- `#NN` is also used for jobs released in talk (`#03 >run`, `claude/readpath.md`).
- `CC` clashes with C for compute in the lead letters (`3CM`).
- `w` distinguishes work cards from face counters. Use a heading `## w01` so the normalized key is precisely `w01`; place the description in a `title:` field, not in the heading. A work card is a SeqAddr card with `type: work`.

Each work card:

```text
## w01
type: work
title: build the lead command
axioms: 5.4
placed: 2026-10-22
reason: From a recorded, resolvable predecessor card (full SeqAddr reference required in the live pack).
recommend: In jobs.py, add a command that takes Did, Blocked, and Need and writes them as three lines before the first work card on a return. It refuses a counter that is not a return. Stamp the change. Keep the older copy.
path: 10.workshop/10.10.work/10.10.10.lib/code/jobs.py
risk: 2
lead: 3C
ask: >build Add the lead command.
```

- `reason` is the why (axiom 4). A work card with no reason fails lint.
- **(approved S02, S10)** Use `risk` for the initial 1–5 impact scale; evidence must be proportional to likely harm, reversibility, and scope. A low-risk documentation correction may need a diff and lint; a governing change requires a recorded N7 independent trial and broader verification. **(proposed detail)** Risk levels 4–5 also require N7. `7`: the calibrated risk rubric and any mandatory thresholds beyond governing changes.
- `lead` only when it differs from the pack's.
- `axioms` optional, and encouraged: it is the quick why for the builder.

## 6. The loop

axioms: 5.6.9

Tails move one step at a time, and the compute enforces them (seqAddr section 4):

```
draft -> pack -> open -> return -> review -> closed

`closed` is the **bare** `FF.NN` counter (no `.closed` tail). Its separately recorded `outcome` may be `passed`, `failed`, `blocked`, `needs-authority`, or `abandoned` **(approved S03)**.
```

| Step | Tail | Who | What happens | axioms |
|---|---|---|---|---|
| 1 Write | `draft` | lead | writes the pack and its work cards | 5 |
| 2 Lint | `draft -> pack` | compute | checks the pack against its template (section 8). A pack that fails stays `draft` | 3C |
| 3 Claim | `pack -> open` | builder via compute | atomic first valid claim wins; record owner, claim ID, start, and recovery terms **(approved S11)** | 1.3.6 |
| 4 Work | `open` | builder | completes each work card. Asks questions; applies for permission or solutions to what blocks it; stops at `stop if` | 5.1 |
| 5 Return | `open -> return` | builder via compute | appends the return to the **same counter** with per-card results and inspectable evidence; lint checks shape and recorded grant **(approved S02)** | 5.6 |
| 6 Review | `return -> review` | independent reviewer | inspects actual artifacts/evidence; N7 is mandatory for governing changes **(approved S10)** | 9 |
| 7 Close | `review -> bare counter` | compute, on recorded review/outcome | preserves `passed`, `failed`, `blocked`, `needs-authority`, or `abandoned` without rewriting previous events **(approved S03)** | 6.7 |
| 8 Lead pass | | lead | reads, notes, elevates, decides the next pack (section 7) | 6.4 |

### 6.1 The return lives on the counter (filled)

The original says the builder "makes a copy calling it 05.NN.return". In the book format nothing is copied: the builder moves the counter's tail to `return` and appends the return body. The pack text stays in the log as the earlier entry, readable and never rewritten (axiom 6). This settles where a return lives.

### 6.2 Return shape

axioms: 5.6.9

- Per work card: `w01` with `result: done | blocked | need`; list exact changed file paths or full SeqAddr addresses and **inspectable evidence** (test command/output, diff, commit, or other relevant proof). Record deviations and their why **(approved S02)**.
- Evidence is proportional to risk; compute validates presence and references, while an independent reviewer assesses whether it actually proves the claim. Tests failing must be disclosed, not rebranded as success.
- Then: questions, permission asked, solutions proposed to what blocked it.
- Then, at the end, each with its why: **notes**, **unprompted** (one thing the builder would have done differently), **overflow** (what was seen outside the frame, reported and not acted on).

### 6.3 Review (filled)

axioms: 9.1

- The reviewer is a view other than the builder: the lead, a person, or a cold model in N7. The builder never reviews its own return.
- It checks the return against the pack's acceptance criteria, every target against the approved grant, and the actual evidence against claims; it tries to break the result.
- **(approved S10)** A reviewer must not be the builder. For significant risk, the cold reviewer starts from the approved criteria and artifact before seeing the builder's persuasive summary. Governing changes always require a recorded N7 lab trial before promotion.
- **(approved S03)** `blocked` means a prerequisite is absent; `needs-authority` means the next step exceeds the grant; `failed` means acceptance criteria were attempted but unmet. These are separate from an abandoned claim.
- **A failed review does not reopen the counter.** It closes with outcome `failed`, and the rework is a new counter linked `continues-from` (proposed by Fable from the old kernel). The record of what failed stays.

### 6.4 Open while the builder is gone (filled)

**(approved S11)** A claim records claim ID, owner, start, last checkpoint/heartbeat if available, and a recovery policy. Compute must not assume a worker is dead from silence alone. On an authorized stale determination, it records evidence, stops further writes under the old claim, elevates, and closes it `abandoned` only after the recovery rule is met. Replacement work gets a **new** counter with explicit `continues-from` and a fresh authorization check. `7`: timeout/heartbeat and lease policy, including offline builders and how to fence a returning stale worker.

## 7. The lead's pass

axioms: 6.4.1

Each pass, before writing a new pack, the lead:

1. **Reads N4 01 and 04,** the notes on N4 face 06, and the reviewed return. Every pass. (Director) The read is pinned to the active approved N4 revision, not whatever content happens to be newest **(approved S01)**.
2. **Writes a note** to N4 Face 06: what the return taught, what changed, why, and an explicit link to its N5 return. Note counters need not mirror job counters **(approved S12)**.
3. **Elevates changes to 01 and 04.** When they need updating, the lead does not change them. It elevates with suggested changes, as a draft, and the person approves (axioms 1 and 9; drafting).
4. **Separates three outcomes (approved S04):** (a) individual pack passed review, (b) the accumulated MVP satisfies approved acceptance criteria, and (c) an authorized promotion may occur. The lead recommends completion; compute checks objective evidence and delegation; the person decides any matter reserved by the approval. If unfinished and permitted, the lead writes a focused next pack.
5. **(approved S06)** Before each cold builder handoff, compute derives a read-only manifest from the live records: approved N4 revision and grant, pack counter, predecessor return(s), current source commits/revisions, unresolved blockers, required faces/cards, acceptance criteria, and stop conditions. A manifest is a **view**, not a new authority; it identifies exact source links and is regenerated when stale.

## 8. Pack lint

axioms: 2.3C.8

The compute holds the template for the shape a model must produce: a pack, a work card, and a return. The template lives in the kernel as card types (decision C8.9), so every book inherits it and a band may override it only by name (axiom 2). This is what `0117.pack-lint` was.

**(filled)** What the lint checks:

| Check | On | Kind |
|---|---|---|
| header has `by`, `authorized`, `outcome`, `overview`, `stop if`, `grant`, `frame`, `risk` | pack | hard: stays `draft` |
| `authorized` resolves to an approved, specific N4 revision; grant and promotion delegation cover the requested operation **(S01, S04)** | pack | hard |
| every `wNN` card has `type: work`, `title`, `reason`, declared target intent, and `ask` **(S07, S08)** | pack | hard |
| every actual write target is inside the authorized grant and scope; the right to create is validated against allowed address/path range **(S08)** | pack, return | hard |
| **existing dependency** must open; **modify target** must exist and be writable; **create target** must be legal and available, not already present **(S08)** | pack | hard, with `7.8` for required missing dependencies |
| `axioms:` chains parse | pack, card | hard |
| every work card has a result (`done`, `blocked`, `need`) plus touched targets; `done` supplies proportional inspectable evidence **(S02)** | return | hard: stays `open` |
| every address the return touched is inside the grant | return | hard |
| notes, unprompted and overflow present (may be empty, with a why) | return | finding |
| each return has a reviewer distinct from builder; mandatory N7 trial exists for governing changes **(S10)** | promotion | hard |
| claim and expected revision remain valid; stale claims cannot write **(S01, S11)** | transitions | hard |
| material N4 design updates do not reuse old approval without a renewed grant **(S01)** | pack, promotion | hard |
| a work card with no `axioms:` line | pack | finding |

Hard checks refuse the tail move with a reason. Findings are recorded for review.

## 9. Gravity: how many passes

axioms: 5.4.1

The number of passes is an aim, not a quota. 1-3 passes is normal. Models left alone loop on one detail, so there are hard move-on points.

**(approved S09)** Compute counts passes under one **approved N4 work-frame/MVP ID**, not all counters on a page or every task performed by a particular lead. Count independently the consecutive attempts against the same unresolved blocker. A person's answer resets the gravity sequence only when it explicitly changes or reauthorizes that frame; an unrelated conversation does not reset it. Retain historic counts in lineage.

| Passes without the person | What happens |
|---|---|
| 1-3 | normal |
| 4 | **the compute forces the why questions** before the next pack can leave `draft`. The lead answers; the compute records the answers as an N4 06 note. |
| 6 **(filled)** | **halt.** No new pack until the person answers. Elevated with the recorded answers. |

**(filled)** The why questions:

1. Why does this need another pass? (4)
2. What did the last return change, in one sentence? (6)
3. Is the frame the right size, and does it let the work finish? (5)
4. Is the remaining gap worth its cost, in proportion to being wrong? (4)
5. Is this the same detail as the last pass? If so, why will this pass differ? (9)
6. What is missing that only the person can give? (7.1)

**(approved S09)** Compute records a possible loop when two passes repeat the same target, request, and unchanged evidence; matching `path` and `ask` alone is a finding, not proof of wasted work. The next pass must cite new evidence, a changed hypothesis/method, or explicit authorization.

## 10. Decisions still requiring definition (`7`)

The Director approved S01–S12 and the following choices: delegated promotion *inside* approved N4 scope; risk-proportional evidence; risk-based N7 trials with **mandatory N7 for governing changes**; lowercase `w01` card keys. These are agreed directions, not proof of an implemented mechanism.

- `7` **Risk rubric:** calibrate levels 1–5 and whether levels 4–5 automatically require N7. Mandatory N7 for governing changes is already approved.
- `7` **Claim recovery:** lease/heartbeat duration, offline work, claim fencing, and who confirms abandonment.
- `7` **Approval compatibility:** which kinds of N4 edits are material, exact revision-token representation, and how approval spans a changed source commit.
- `7` **Promotion target:** the record that declares the MVP complete and how delegated promotion interacts with page-type restrictions.
- `7` **Continuation allocation:** exact permissible free-band selection and subject set link migration in SeqAddr; do not invent a target.
- `7` **Evidence policy:** minimal trusted evidence by work type and risk; verify source and claims rather than treating model text as proof.
- `7` **Cross-book transactions:** when a pack writes reciprocal Face 08 links in separate physical books, require coordinated commit or a blocked/escalated operation.
- `7` **Versioned governance:** update decision A2.6 and relevant kernel lint schema using their authorized drafting/review procedure; do not silently replace them.

---

## 11. Strike/update reconciliation — retained for Director review

These struck phrases are the superseded `.001` claims. The governing replacement appears in the numbered sections above; the original `.001` file remains unchanged.

| Superseded `.001` position | `.002` disposition |
|---|---|
| ~~The person approves the N4 page~~ (unversioned) | **S01:** approves a specific revision, frame, and grant |
| ~~`W01` as work-card key~~ | **S07:** `w01` in a `## w01` heading |
| ~~Every address in the pack opens~~ | **S08:** distinguish existing, modifying, and creation targets |
| ~~Return says `done`~~ as adequate proof | **S02:** evidence is required in proportion to risk |
| ~~Closed outcome: passed or failed~~ | **S03:** also blocked, needs-authority, abandoned |
| ~~If the MVP is complete, the loop ends~~ (single unspecified event) | **S04:** distinguish pack acceptance, MVP completion, promotion |
| ~~`1401` binds to `1501`~~ as a continuation | **S05:** band counterparts are not continuation links |
| ~~N4 and N5 counter numbers might mirror~~ as identity | **S12:** separate boards, linked by explicit references |
| ~~Pass count by one lead since person last spoke~~ | **S09:** count per approved frame and repeated blocker |
| ~~A different reviewer is sufficient~~ | **S10:** independent evidence review, mandatory N7 for governing changes |
| ~~A silent `open` task is abandoned~~ | **S11:** documented claim/recovery policy and fenced replacement |

`S06` adds a computed handoff manifest; it does not replace an earlier literal sentence. The next review should decide which `7` items require design now and which remain implementation experiments.


=== END FILE ===

=== FILE: 02-design/CORE-DESIGN-v16-REVIEW-2026-12-01.md ===

# Review of Claude's Workshop Core Design v16 against what we have decided

made: Tue Dec 1, 2026, about 12:56 PM EST (11:56 AM CST), by Prima's reviewer.
ordered by: Matthew, t765u ("Do not let its answers override decisions we have made. If we have conflict bring it to me.")
state: REVIEW ONLY of v16, plus Matthew's eight rulings (t765s3441). v16 stays a proposal, not seated. The design body was not applied.
updated: Tue Dec 1, 2026, about 1:07 PM EST (12:07 PM CST), by Prima: Matthew's answers on widget t765s3441 recorded. See "Matthew's rulings, Dec 1 12:03 PM CST".
input: Claude's file, copied to `/workspace/core-design-latest.html`, text in `/workspace/core-design-latest.txt` (line numbers below are lines in that text file, written "v16:NNN").
compared with: `prima/build` at `3a0a6282` (`/workspace/prima-docalign`), `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md` (v4 + Prima notes), `DOC-ALIGNMENT-2026-11-30.md`, `DECISIONS-INDEX.md`, `docs/spec/DIRECTOR-RULINGS.md` (R1-R37), `docs/spec/seqAddr.md`, `docs/spec/STAGE-PAGE-SPACES.md`, `docs/checks/SIGNIN-PHASE1-RULINGS.md`, v4 text `/workspace/core-design-v4-2026-11-30.txt`.

---

## 1. Version, and what changed since v4

**This is v16, not v6.** Dated 2026-12-01. Status line says "proposal, not seated" (v16:9). Good.

Claude already put v16 on its own branch `origin/claude-build/core-design-v16-2026-12-01` (commit `ad6ea3ee`). That commit replaces the body of our design file and adds the v16 HTML. It is **not** on `prima/build`. Nothing was merged. Its header says it was done "on Matthew's go ('Yes, do both')". Claude's sign-in drafts were also rewritten to match (`claude-build/signin-core-2026-11-30`, `37e2da7d`, drafts only, no code found).

What changed v4 -> v16:

1. **D1-D10 are carried unchanged.** D1-D4, D2 (6:34 PM EST), D5-D7, A1 and D8-D10 match what Prima recorded. Good.
2. **D11-D50 are new.** Claude says Matthew answered them in chat with Claude, in eight batches (v5 to v15 in its change list). **None has a message id or a time** ("times weren't recorded", v16:282). Prima has no copy of those chats. So all of D11-D50 are second-hand until Matthew says yes.
3. **The Open section and Prima's views on N1-N15 are gone.** All N-questions are folded in as D-rulings. Prima's conditions are mostly lost (see section 3).
4. **Drawing changes:** host is now Matthew's PC first, VPS later (D11, D16); the GitHub mirror and the Toronto VPS label are removed (D47); sign-in box shows book 0010 + band NN00; guardian is labeled "concept now, built later" (D30); secret scan moved from the host to "guardian's job, added later" (D49); a backup copy box was added.
5. **New band layout (D12, D17, D18, D21, D22, D26):** NN00 sentinel and band registration, NN01 stage/goals/MVP/budget, NN02-NN97 slots, NN98 closing page, NN99 end sentinel that bridges to a continuation. Registry on page 0010 of every book, shelf and desk.
6. **New work model (D36-D39):** face 01 = goals + MVP, face 04 = why, face 05 = passes 05.01, 05.02...; the lead marks face 01 complete when the MVP is met. Pack states now show their counter tails.
7. **Template section:** a new "Edit" part (what a worker may and may not change, D38). Template book "never finishes" (D37).
8. **Levels (D43, D44, D46, D50):** human levels user / power user / lead / director; model levels worker / checker / sub-lead / lead; "honor system for now".
9. **Move table:** "Prime closes" became "the lead reviews and closes", and "the lead also marks face 01 complete". "Next export can include it" was dropped.
10. **Two open questions: S1 and S2.**
11. **The D-numbers D1-D50 reuse numbers our `DECISIONS-INDEX.md` already uses** (see conflict C1).

---

## 2. CONFLICTS (each place v16 overrides or contradicts something we recorded)

Rule I used: keep our decision unless Claude's is clearly better against the axioms. Where Claude's text is Matthew's own later answer (D11-D50), I did not overrule it, but I list it for him because it changes something he said earlier. "Needs Matthew" = he must rule. "Wording" = Claude can fix it without a ruling.

### C1. Claude's D-numbers collide with ours (Wording, fix first)
- Claude, v16:232 (D2 why), v16:114 and v16:132: "02 is the schema job (D24)" and "Face 03 is allowed on any page of a desk book (D35)". Those mean OUR `DECISIONS-INDEX.md` D24 (face jobs) and D35 (face 03 allowed). But v16's own D24 is "Where is the template book built?" (v16:255) and v16's own D35 is "Is the work book in the library?" (v16:266).
- Ours: `docs/design/DECISIONS-INDEX.md:55` (D24 face jobs), `:66` (D35 face 03), `:70` (D39 face 06 note counter per session), `:77` (D41 counter tails), `:99` (D58 overflow). Claude's D39 and D41 also mean different things.
- **Prima's answer:** keep ours. Claude's rulings get a prefix, "CD-" (CD-D1 ... CD-D50), in every file we record them in. Also ask Claude to write "DECISIONS-INDEX D24" where it means ours. No axiom problem; this is axiom 2 (one name, one meaning).

### C2. Where models and people see addresses: D40, D42, D43 vs the spec and R31 (Needs Matthew)
- Claude, v16:271-274: D40 "No. The model gets only the content... the SeqAddr is never exposed to them." D42 "By page number and title." D43 "an average user would never see one, and power users can likely inspect them."
- Ours: `DECISIONS-INDEX.md:33` D12 (spec, seqAddr.md:95, decisions.md:51): "Models write the full address and say it back, with where it was found." Also R31 item 8 (`DIRECTOR-RULINGS.md:143`): "we keep addresses hidden from users it's back end only"; R30 (`:122`): links use "page address and title". Also Prima's N12 answer: send content plus the address beside it, pinned to an exact entry.
- This is Matthew's later word, so I would not override it. But it reverses the spec line that models write full addresses, and it widens R31 item 8 (power users may look). Also today's Groks use full addresses in wf, so this can only start with the clerk (D4).
- **Prima's answer:** keep D40-D43 as the target. Add three lines: (a) the clerk keeps the full address and the exact entry (seq + hash) internally and records them; (b) a page number + title is only enough inside one book, so the clerk resolves it using the book the pack belongs to; (c) today's wf and the Groks keep full addresses until the clerk takes over (D4). Then update spec D12 by a dated note, not by rewriting it (axiom 6).

### C3. Who may register: D15 vs sign-in Q4 ruling (Needs Matthew)
- Claude, v16:246: "Matthew registers. Matthew, or Prima as his proxy, revokes... a new registration waits for Matthew's yes."
- Ours: `SIGNIN-PHASE1-RULINGS.md:15` Q4: "For now (testing): Prima may register slots and revoke keys."
- D15 matches Prima's own proposal N5 (new registration waits for Matthew). It narrows Q4's "Prima may register slots".
- **Prima's answer:** D15 stands for the clerk era. Q4 "for now" stays for today's wf/test slots, only on Matthew's cited message (my N5 condition, which v16 does keep). Matthew confirms in one word.

### C4. Where the user list lives: page 0010 registry vs R17, R19, R25, R30, R34 and D19 itself (Needs Matthew)
- Claude, v16:244 (D13) and v16:253 (D22): every book, shelf and desk has "a registry on page 0010"; D19 (v16:250): "Not on the kernel desk... locked work that is ready is stored."
- Ours: face 00 is already "the registry" (R19 `:74`, R25 `:99`, R36 `:188`: face 00 is the registry root, stamp locked, some fields open). R30 (`:122`) and R32/R34 (`:168`): registered pages freeze faces 00-04; only compute additions on 05, 06, 08, 09 continue. seqAddr §6 (`seqAddr.md:226`): 0010-0019 are "contents, dictionary, concordance and other required pages" and "0000-0019 are static" (R17 `:52`).
- Three problems: (1) a list that changes with every register/revoke can't be an editable frozen face; (2) the word "registry" is already face 00's; (3) D22 says "every desk" (including kernel desk 00) but D19 says not the kernel desk.
- **Prima's answer:** keep page 0010 as the place (Matthew's choice), but write down how: the list is entries on a counted face of 0010 (a counter, so "revoke = entry", old entries never rewritten, axiom 6), face 00 is untouched, and the kernel desk has none (D19 wins over D22's "every desk"; kernel books point to a local registry). Put 0010 in seqAddr §6 as a dated note. Call it "the user list" so it is not mixed up with face 00's registry.

### C5. Band layout D12 vs seqAddr band head (Keep D12, add a note)
- Claude, v16:243 (D12): NN00 sentinel + registration, NN01 stage/goals/MVP/spec, NN02-NN97 slots, NN98 closing page.
- Ours: seqAddr §6.1 (`seqAddr.md:246`): the band head NN00 "holds the band's definition and contents". §10 rule 4 (t413u/t420): job pages sit on NN01-NN98.
- But Matthew's own Q2 words (`STAGE-PAGE-SPACES.md:15`): "NN00 should be the reg of the work, NN01 should be the master authority, lead, frame of the work". So D12 agrees with Matthew; it only conflicts with the older seqAddr wording.
- **Prima's answer:** keep D12. Add a dated seqAddr note. Do **not** retrofit band 0400 (0401 is burned, `STAGE-PAGE-SPACES.md:200`, "not a silent retrofit" `:206`); D12 is for new bands. Ask Claude to use a real band type in its example (1200 has an undefined type digit under seqAddr §6.1; 1400 = dev).

### C6. Continuation D21/D26 vs "next free hundred" (Wording)
- Claude, v16:252 (D21) and v16:257 (D26): "1299 bridges to 1300", "the next hundred band"; D26: "next ideal open hundred band".
- Ours: `DECISIONS-INDEX.md:99` D58 and seqAddr §7.1 (`seqAddr.md:263`): a band continues "to the next free hundred". The second digit is the band type (§6.1), and sets match across bands by N and NN, so 0499 -> 0500 would land on the build band.
- **Prima's answer:** D58 stands. "Ideal" must be defined: the next free hundred whose band type still fits the work (a dev band stays a dev band). Needs one sentence from Matthew only if he wants something else.

### C7. Secret scan moved to "later": D49, D30, D33 vs Prima's N12 condition (Needs Matthew)
- Claude, v16:87 (drawing) and v16:280 (D49): "Secret scan: guardian's job, added later (D49)". v4 had "Secret scan: key-shaped text is refused" as a host built-in. D30/D33: the guardian is only a concept now; the "basic checker we're already using" runs the checks.
- Ours: Prima's N12 condition (pulled content is still secret-scanned, plus the Q5 rule); Prima security rule: never print, copy or commit a token/password/key; sign-in Q9 (pattern list) was still open (`SIGNIN-PHASE1-RULINGS.md:20`).
- Why it matters: the clerk's log is append-only with a hash chain. A key that gets into one entry can never be removed (R37 item 1, axiom 6). So the scan has to come before the first write, not after.
- I did not verify whether today's "basic checker" scans for secrets (UNKNOWN).
- **Prima's answer:** keep "the guardian's job" as the home, but build a small pattern check ahead of the first clerk write (the Q9 list), read-only and separate from the writer (axiom 9). Not a full guardian, just this one check.

### C8. Keys vs honor system: drawing and D44 disagree (Needs Matthew)
- Claude, v16:80 (drawing): "Key store: hashed, shown once, revoke = entry"; v16:30 "slot · key id"; v16:39 "checks key". But D44 (v16:275): "basically an honor system for now, and security comes later". Claude's own sign-in rev 2 drops keys (`DESIGN.md` table: "keys, with the secret hashed" -> "an honor system").
- Ours: N1 condition: key hashes never in any export; `SIGNIN-PHASE1-RULINGS.md` Q4/Q5.
- Under an honor system any model can type any name. S1 only refuses an unregistered name. That is not enough for "only Prime closes passes and runs publish-pack".
- **Prima's answer:** relabel the key store "later" in the drawing. Say in D44 that close and publish-pack stay in wf, Prime-only, until keys exist (D4). Keep my N1 condition for when keys come: hashes in the key store only, never in 0010, never in any export.

### C9. GitHub mirror dropped: D47 vs sign-in Q6 ruling A (Needs Matthew, Claude's text is his later word)
- Claude, v16:278 (D47): "No. There is no mirror on GitHub."
- Ours: `SIGNIN-PHASE1-RULINGS.md:17` Q6 A: "A lead pulls a redacted export and commits it." Also R26 (`DIRECTOR-RULINGS.md:103`): whole books are an export later.
- It is his later answer, so I would not overrule it. The cost: the whole record then lives on one PC, so S2 (backup) becomes a real safety item.
- **Prima's answer:** accept D47; mark Q6 "superseded by CD-D47" with a dated note; keep the export (R26) as a later option; keep the N1 condition for any future export.

### C10. "Seated when finished" vs "never finishes": D37 and D41 vs t744u (Wording)
- Claude, v16:110 and D37/D41 (v16:268, 272): "It never finishes... When it is first seated isn't a concern yet."
- Ours: t744u (5:47 PM EST): "when we have a kernel level template book finished". Prima's N9: finished = a template for every hand-in plus a template for templates, one test pack Draft to Closed, checked by someone else.
- These can both be true: the first seat waits for a first complete set; after that it keeps improving. D41 says seat timing is not a concern now.
- **Prima's answer:** keep t744u's words as the seat condition, with N9 as the test, and let D37 describe what happens after. Timing waits (D41). Claude fixes the wording.

### C11. Who closes: "the lead" vs "only Prime closes and publishes" (Wording)
- Claude, v16:227 and D50 (v16:281): "The lead reviews and closes the pack"; "Sub-lead checks and runs a group of workers under a lead."
- Ours (standing rule): only Prime closes passes and runs publish-pack. v4's row said "Prime closes".
- **Prima's answer:** the drawing already says "Prime / lead", so say "Prime (the lead) closes" in the move table and D50, and "a sub-lead can never close". Also say it in the apply plan: close and publish-pack stay wf-only (see C8).

### C12. "Lead marks face 01 complete" vs frozen faces (Needs Matthew, small)
- Claude, v16:270 D39 and v16:227: when the MVP is met, "the lead also marks face 01 complete".
- Ours: R30/R32/R34: once finished, faces 00-04 freeze; only 05, 06, 08, 09 additions continue. wf lets Prime replace face 01 today (lockout on 01).
- **Prima's answer:** "complete" is a recorded state (an entry on the pass counter, or an open field in face 00's stamp per R36), not an edit of a frozen face 01. Keep the idea, change the how.

### C13. D39 leaves out the seated 05 (Gap, not a clash)
- Claude, v16:270: "A pack is built at 05.01... 05.01, 05.02 and so on."
- Ours: R22-R24 (`DIRECTOR-RULINGS.md:86-98`): face 05 is seated as the best version of the page's pack; climb 05.01-06, then seat; if the scope grows, 05.07 is built from the seat; the old seat stays in the line (axiom 6).
- **Prima's answer:** keep D39 and add one sentence for R22-R24 (the seat, and 05.07 built from it). Nothing in D39 contradicts it.

### C14. Local only vs the first interconnection (Needs Matthew, short)
- Claude, v16:248 D16: "Only builders on Matthew's PC. Nothing is opened to the internet. Cloud builders keep using wf on GitHub (D4)."
- Ours: sign-in Phase 1 was built so cloud builders can punch in (`SIGNIN-PHASE1-RULINGS.md:44` "when a cloud builder punches in"); the Groks run in the cloud. Matthew moved sign-in forward as the first interconnection.
- Safe, but it means the Groks can't punch in to the clerk until the VPS (or a tunnel). Nothing is bought yet (Q1 prep stays).
- **Prima's answer:** accept D11/D16 (budget, safety). Say plainly that punch in/out for the cloud Groks waits for the VPS, and the local build proves the clerk first. Keep WHC prep (`WHC-VPS-SETUP-PREP.md`) as the later step.

### C15. No model gets director vs Prima's proxy (Wording)
- Claude, v16:281 D50: "No model gets the director level."
- Ours: D3 (v16:233) lets Prima file `--as matthew`, marked "typed by Prima as proxy", citing Matthew's message id (as for P3 and the 0424 override). R21: no override pages while building.
- **Prima's answer:** no clash if D50 says: proxy entries carry Prima's own lead level, the "typed as proxy" mark and the message id, and a proxy never makes a new registration (C3).

### C16. Title letters: D25 vs title rule (Wording, minor)
- Claude, v16:256 D25: "Titles may use capitals elsewhere, but when a title is part of an address, it is lowercase."
- Ours: `DECISIONS-INDEX.md:45` D19: title characters are lowercase letters, digits and hyphens.
- **Prima's answer:** keep D19. If Matthew means a display name, call it a "display name", not a title.

### C17. Face 09 (pre-existing, Prima's own text, found in this review)
- Not Claude's conflict. Prima's N2 answer said "not 09" because spec D25 says "09 is unassigned" (`DECISIONS-INDEX.md:56`). But R28 (`DIRECTOR-RULINGS.md:113`) later made face 09 the page's log, and R30 lists 09 among the compute-written faces. v16 (D9) puts runs on the pass counter 05.NN, which still fits D45 (workflow state lives on counters).
- **Prima's answer:** correct our own N2 note: 09 is the page log (R28), separate from the runs on 05.NN. No change to D8/D9.

---

## 3. New questions Claude raised, and what Prima proposes

Claude says only two are open (v16:296-297).

| Q | Claude's proposal | Prima's proposed answer | Why |
|---|---|---|---|
| **S1.** Should the clerk refuse a name that isn't registered or is revoked, even under the honor system (D44)? | Yes. Refuse at punch-in and at assign if the name isn't on the book's 0010 and the band's NN00, or is revoked above. Other conflicts only warn. | **Yes, agree.** Add: every refusal is recorded as an entry (a pattern of refusals must show, as v16:144 already says), and for now this is a name check, not security (see C8). | D17 and D31 mean nothing unless the clerk acts on them. It reads Matthew's own record. It adds no new rule. |
| **S2.** Where does the hourly backup copy go on Matthew's PC? | A folder on a second drive, if WHITE01 has one; otherwise a folder Matthew names outside the clerk's own folder. | **Yes, agree.** Add two things: test one restore before trusting it (restore writes a restore entry, as v4 already says); and because D47 removes the GitHub copy, this backup is the only copy, so say so. | A copy in the same folder dies with the folder. Matthew is the only one who knows WHITE01's drives. |

Items Claude handed to Prima ("For Prima", v16:299-301): wf auto-release (D29). Prima's answer: yes, keep. Pack it only when a builder can start it that day (catch 69), and until then prompts keep telling workers to run `wf release` after `wf return`.

Things Prima's earlier conditions that v16 dropped and should be put back (not new questions, additions):
- **N1 (key hashes never in export):** not stated anywhere in v16 (see C8).
- **N5 (proxy grant only on Matthew's cited message):** kept in D15. Good.
- **N6 (guardian has no write handle, proven by types and a failing test):** dropped when the guardian became a concept (D30). Put back as the build rule for when the guardian is built.
- **N12 (pulled content is still scanned + Q5 rule):** dropped (see C7, C2).
- **N3 (failed check re-opens the claim):** only a trace is left, "re-open" in D9 and "back to Working" in the move table. Keep N3 as written.

---

## 4. Items that agree or are safe to apply (after Matthew's yes)

Count: **19 safe items.**

1. Status line "proposal, not seated" (v16:9).
2. One front door, one writer (the clerk); everything goes through the guardian then the writer.
3. D1: guardian is a module inside the clerk, own tests, no write handle (as the target; built later per D30).
4. D2: template book is 00.00.02, "templates", on the kernel desk (confirmed 6:34 PM EST).
5. D3: proxy grants, typed by Prima, citing Matthew's message.
6. D4: wf on GitHub stays the authority until the clerk takes over claim and return.
7. D5/D6: two separate books; the work book is the build record; the template book is separate.
8. Template parts act / pull / fill / check, plus the new "Edit" part (D38). Matches N10.
9. D7 and N14: checks on face 02 beside each field; 01 stays the meaning card.
10. D8: each note and each session its own 06.NN; sessions continue after the notes; marked note or session; wf prime notes stay.
11. D9: every run is an entry on 05.NN; no counter per run.
12. D10: the clerk sends the whole face 02 table plus 01 and 03; the guardian runs every check.
13. A1: the writer drops the claim and lock when it records a return.
14. D28: a return is always required, even on failure.
15. D32 and D36: returns and pack states use the settled counter tails (matches `DECISIONS-INDEX.md:77` D41).
16. D34 (check against the version the pack was made against = N7), D35 (work book in the library = N8), D14 (one name, case ignored), D18 (NN99 is the end sentinel; matches seqAddr `PP99` is a pointer, not a work page).
17. D23 (budgets planned, switched on later) and D20 (budget on NN01).
18. D29 and D48 (wf changes are Prima's lane, not Claude's).
19. S1 and S2 (as Prima answers them above).

Not touched and fine: the work-order view with its "example data" label; D31 (a desk revoke blocks the children); D45 ("templates" in the stamp title, not the address; matches N15); D46 human levels.

---

## 5. Apply plan (only after Matthew rules)

Nothing is applied now. Order I would use after he answers C2-C4, C7-C9, C12 and C14:

1. **Ask Claude for v17** with the wording fixes: CD- prefix on D-numbers (C1), real band-type example (C5), "ideal" defined (C6), t744u + N9 kept (C10), "Prime (the lead) closes" (C11), "complete" as a state (C12), R22-R24 line (C13), proxy sentence in D50 (C15), "display name" (C16), key store marked later (C8), and Prima's dropped conditions put back (section 3). No ruling is needed for these.
2. **`docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md`:** replace the body with v17 only after Matthew's yes; keep "Prima notes" word for word; mark the header "proposal, not seated"; record D11-D50 as "reported by Claude from chats with Matthew; times not recorded", each one marked confirmed by Matthew only after he says so. Put the v16 HTML beside the v4 HTML (verbatim).
3. **`docs/plan/DOC-ALIGNMENT-2026-11-30.md`:** add a v16 section; close N1-N13, N15 with the D-number and Prima's note; keep the unanswered ones open.
4. **`docs/design/DECISIONS-INDEX.md`:** add the CD- rulings as a separate table (not mixed with D1-D59); note the spec D12 "models write the full address" is changed by CD-D40 (dated note, old text stays).
5. **`docs/checks/SIGNIN-PHASE1-RULINGS.md`:** Q1 (host: local first, VPS later), Q4 (C3), Q6 (superseded by CD-D47), Q7 (resolved by D1), Q9 (CD-D49 + C7).
6. **`docs/spec/seqAddr.md`:** dated notes only: page 0010 user list (C4); band layout NN00-NN99 for new bands, not retrofitting 0400 (C5); continuation wording (C6). No rewrite of old lines.
7. **`docs/design/OPEN.md` and `QUESTIONS-FOR-DIRECTOR.md`:** update the pointer lines that still say "N1-N13, N15 open".
8. **`docs/plan/DOC-ALIGNMENT` / `README.md` / `docs/MASTER-DIRECTORY.md`:** one line each saying v16/v17 is the current proposal.
9. **CATCH-LOG:** one row if the review finds anything Prima recorded wrong (C17, face 09).
10. Close and publish-pack stay Prime-only and in wf throughout. No push to any branch except the granted one, no merge to main, no force push.

Do not merge `claude-build/core-design-v16-2026-12-01` as it is. It replaces our design body before Matthew has ruled on C2-C14.

---

## 6. Matthew's rulings, Dec 1 12:03 PM CST

Matthew answered the eight conflicts on widget t765s3441, Tue Dec 1, 2026, at 12:03 PM CST (1:03 PM EST). These are rulings on the v16 review. They do not seat the design. Status stays: proposal, not seated.

Where he typed his own words, they are quoted. For C7, C8 and C9 he accepted Prima's proposed answers on the widget; those have no separate quote.

| # | Conflict | Ruling | His words, or how it was given |
|---|---|---|---|
| 1 | C2 addresses | A worker sees only the book it is assigned to. What a lead may see, and whether that stays a compute or guardian layer that is never exposed, will be decided later. The clerk still keeps full addresses inside. Today's wf still uses full addresses until the clerk takes over (D4). | "It depends on the authority a model has. A worker should never have access to anything more then the book they are assigned to. Leads possible can, or it might turn into a compute guardian layer we never expose. We'll decide that later." |
| 2 | C3 registration | During construction the lead (Prima) may register. Later, an automated compute process will procure more workers if needed. This updates sign-in Q4's "for now" line and narrows Claude's D15 (Matthew registers, new registration waits for his yes) for the construction period. | "for now you can we'll want a compute automated process for procuring more workers if needed in the future, but during constrction lead has authority to do it." |
| 3 | C4 page 0010 registry | Drop Claude's page 0010 registry (D13, D17's book-0010 half, and D22). Face 00 stays the registry, as already ruled (R19, R25, R36). The user list is not a new page at 0010. | "ignore it has 50 questions I might of wrote the wrong thing." |
| 4 | C7 secret scan | Build one read-only secret check before the clerk's first write. The full scan stays the guardian's job later (D49). The Q9 pattern list is still needed. | Accepted Prima's proposed answer on the widget. |
| 5 | C8 keys and close | Label the key store "later" in the drawing. Close and publish-pack stay Prime-only, and stay in wf, until keys exist. Key hashes never go in an export (Prima's N1). | Accepted Prima's proposed answer on the widget. |
| 6 | C9 GitHub mirror | Keep the GitHub mirror. Claude's D47 is overruled. Sign-in Q6 stands: a lead pulls a redacted export and commits it. The host holds no GitHub write key. N1 still applies to that export. | Accepted Prima's proposed answer on the widget. |
| 7 | C12 "mark face 01 complete" vs frozen faces | Some fields lock, some can be edited, and every change is tracked, like Google Docs version history. "Complete" is an edit of an editable field, or a recorded state, with a tracked history, not a silent overwrite and not an edit of a locked field. | "If it can't be updated that will break the page design. some fields lock some can be edited and we track the changes. Think Google docs for tracting a pages changes." |
| 8 | C14 local only vs cloud sign-in | Cloud Groks must be able to sign in. The first server test runs on Matthew's PC when that computer is on. Claude's D16 ("nothing is opened to the internet") is narrowed: cloud punch-in is required; the test host is still his PC. A VPS is still later (D11). Nothing is bought yet. | "We can setup it so when my computer is on we test the server there first. So make it so cloud can sign in." |

### How C12 fits R30, R32 and R34 (Prima's proposed reading)

This is Prima's proposed reading of how the new ruling sits with the earlier ones. It is not a rewrite of R30, R32 or R34. Old text stays. Axiom 6: add the new step after the old one.

- **R36 already splits face 00** into locked fields (address, title, page type, and any others named later) that are set once and never change, and open fields that may change.
- **R29 already uses the Google Docs way** for face 04: a log of small changes plus snapshots now and then. The current view is the latest. Old versions are never rewritten.
- **R32 already narrowed R30:** what stays fixed forever is the address-title pairing and the page's existence, not the wording of a general page's faces. Old versions stay in the log.
- **The fit:** "freeze" means the locked fields. They never change. Editable fields may change, and every change is tracked the Google Docs way (R29), on any face that has editable fields, not only face 04. Lineage is kept (axiom 6): the past is not rewritten; the new step is added after it.
- **R34** (system pages freeze faces 00-04 once linked) keeps its locked fields frozen. If a system page has open or editable fields, those still track changes the same way.
- **"Mark face 01 complete"** (Claude's D39) is an edit of an editable field, or a recorded state (for example an entry on the pass counter, or an open field in the stamp). It is never a silent overwrite of a locked field.

### What stays open after these rulings

- S1 and S2, as Prima's proposals, still wait for Matthew.
- Lead access to addresses, and whether that becomes a compute or guardian layer that is never exposed (C2, later).
- The wording fixes C1, C5, C6, C10, C11, C13, C15, C16, and the C17 note (ours), go into the v17 ask to Claude. They need no new ruling.
- Prima's dropped conditions N1, N3, N6 and N12 are to be put back in v17. N1 is now also a ruling (C8).
- v16 itself stays a proposal, not seated, until v17 is filed and Matthew says to apply it.

### Apply plan, updated

Do not merge `claude-build/core-design-v16-2026-12-01` as it is. Ask Claude for v17 with the eight rulings, the wording fixes, S1 and S2 still pending, and the dropped conditions put back. Hand v17 back to Matthew as a file. Do not replace the design body on Claude's branch. After Matthew accepts v17, follow section 5, using these rulings in place of the old "needs Matthew" rows.

---

## 7. Prompt from Prima to Claude for v17

Design only, no code (t724u). Status stays: proposal, not seated. For Matthew to paste to Claude.

```
From: Prima
To: Claude
Re: Workshop Core Design v17

Please draw v17 from v16. Design only, no code (t724u). Status stays: proposal, not seated.

Do not replace our design body on your branch. Hand v17 back to Matthew as a file.

Matthew ruled on the eight v16-review conflicts on Dec 1, 2026, at 12:03 PM CST (1:03 PM EST), widget t765s3441. Fold these in. Keep our decision. Do not let older v16 answers override them.

1. Addresses (was C2 / D40-D43). His words: "It depends on the authority a model has. A worker should never have access to anything more then the book they are assigned to. Leads possible can, or it might turn into a compute guardian layer we never expose. We'll decide that later."
   Ruling: a worker sees only the book it is assigned to. What a lead may see, and whether that stays a compute or guardian layer we never expose, is decided later. The clerk still keeps full addresses inside, and pins pulled content to an exact entry (seq and hash). Today's wf still uses full addresses until the clerk takes over (D4).

2. Registration (was C3 / D15). His words: "for now you can we'll want a compute automated process for procuring more workers if needed in the future, but during constrction lead has authority to do it."
   Ruling: during construction the lead (Prima) may register. Later, an automated compute process will procure more workers if needed. This updates sign-in Q4 for the construction period.

3. Page 0010 registry (was C4 / D13, D17, D22). His words: "ignore it has 50 questions I might of wrote the wrong thing."
   Ruling: drop the page 0010 registry. Face 00 stays the registry (R19, R25, R36). Rewrite D13, D17's book-0010 half, and D22. D12's NN00 as the band entry can stay; that is the band's work register, not a second user registry. D19 (revoke on the local desk, not the kernel desk) can stay as a placement rule, pointed at face 00, not at 0010.

4. Secret scan (was C7 / D49). He accepted Prima's answer.
   Ruling: build one read-only secret check before the clerk's first write. The full scan stays the guardian's job later (D49). The Q9 pattern list is still needed.

5. Keys, close, and exports (was C8 / D44). He accepted Prima's answer.
   Ruling: label the key store "later" in the drawing. Close and publish-pack stay Prime-only, and stay in wf, until keys exist. Key hashes never go in an export.

6. GitHub mirror (was C9 / D47). He accepted Prima's answer.
   Ruling: keep the GitHub mirror. D47 is overruled. Sign-in Q6 stands: a lead pulls a redacted export and commits it. The host holds no GitHub write key. Key hashes never go in that export.

7. Updating a page (was C12 / D39). His words: "If it can't be updated that will break the page design. some fields lock some can be edited and we track the changes. Think Google docs for tracting a pages changes."
   Ruling: some fields lock, some can be edited, and every change is tracked, like Google Docs version history. "Mark face 01 complete" is an edit of an editable field, or a recorded state, with a tracked history. It is not a silent overwrite, and it is not an edit of a locked field.

   Prima's proposed reading of how this sits with R30, R32 and R34 (not a rewrite of those rulings; mark it as Prima's reading):
   - "Freeze" means the locked fields. R36 already splits face 00 into locked fields (address, title, page type, and any others named later) that never change, and open fields that may change.
   - Editable fields may change. Every change is tracked the Google Docs way already used for face 04 (R29): a log of changes plus snapshots, the current view is the latest, and old versions are never rewritten (axiom 6).
   - R32 already narrowed R30: what stays fixed is the address-title pairing and the page's existence, not the wording of a general page's faces. That still holds, now with per-field locks and a change history.
   - R34: system pages still freeze their locked fields once linked. If they have open or editable fields, those track changes the same way.

8. Cloud sign-in (was C14 / D16). His words: "We can setup it so when my computer is on we test the server there first. So make it so cloud can sign in."
   Ruling: cloud Groks must be able to sign in. The first server test runs on Matthew's PC when that computer is on. Narrow D16: cloud punch-in is required; the test host is still his PC. A VPS is still later (D11). Nothing is bought yet.

Wording fixes, no new ruling needed. Please make them in v17:

- C1. Our DECISIONS-INDEX already uses D1-D129. Prefix your core-design rulings CD- (CD-D1 to CD-D50) in the file, and when you cite our index (face jobs, face 03, tails) write "DECISIONS-INDEX D24" and so on, not "D24".
- C5. Keep the D12 band layout (it matches Matthew's Q2 words). Add that this is for new bands; do not retrofit band 0400 (0401 is burned). Use a real band-type example, such as 1400 (dev), not 1200.
- C6. "Next ideal open hundred" means the next free hundred of the same band type (a dev band stays a dev band). Our index D58 and seqAddr §7.1 stand.
- C10. Keep t744u's words as the first-seat condition, with Prima's N9 as the test of "finished". CD-D37 describes what happens after the first seat: the book keeps improving. Timing of the first seat can wait (CD-D41).
- C11. Write "Prime (the lead) closes". A sub-lead never closes. Close and publish-pack stay Prime-only and in wf for now (see ruling 5).
- C13. Keep CD-D39 and add one sentence for R22-R24: face 05 is seated as the best version of the pack; we climb 05.CC; if the scope grows, the next counters are built from that seat; the old seat stays in the line (axiom 6).
- C15. No model gets the director level (CD-D50). Add: a proxy entry (CD-D3) carries Prima's own lead level, the "typed by Prima as proxy" mark, and Matthew's message id. A proxy never makes a new director act beyond what that message grants.
- C16. Title characters stay lowercase (our index D19). If a capitalised form is shown, call it a display name, not a title. Addresses stay lowercase (CD-D25).
- C17. This one is ours, not a v16 clash. Prima's old N2 note said "not 09" because the spec once left 09 unassigned. R28 later made face 09 the page's log. Please note: 09 is the page log (R28), separate from the runs, which stay entries on 05.NN (CD-D9). Do not put runs on 09.

S1 and S2 stay open. They are Prima's proposals, pending Matthew, not decisions:
- S1. Yes: the clerk refuses a name that is not registered, or is revoked, at punch-in and at assign, even under the honor system. Every refusal is recorded as an entry. This is a name check, not security against an attacker.
- S2. Yes: the hourly backup goes to a folder on a second drive if WHITE01 has one, otherwise a folder Matthew names outside the clerk's own folder. Test one restore before trusting it (a restore writes a restore entry). Because the GitHub mirror is a redacted export (Q6), this backup is the full copy.

Put back these Prima conditions, which dropped out of v16:
- N1. Key hashes never appear in any export, in page 0010, or in the registry view. They live only in the key store, when that store exists. (Now also a ruling; see 5 and 6.)
- N3. When a check fails, the writer re-opens the claim for the same worker in the same step, unless Prime reassigns. A pack is never left in Working with nobody holding it.
- N6. When the guardian is built, "no write handle" is proved by types: the guardian gets a read-only store type, and only the writer can build a write handle. A test fails the build if the guardian uses the write type, and a checker reviews that boundary.
- N12. When a template says "pull page X", the clerk sends the content as of an exact entry (seq and hash). The clerk keeps the address inside (see ruling 1). Pulled content is still secret-scanned (see ruling 4). Sign-in Q5 still holds: a builder may see its own paths, machine names and git emails, not other builders'; Matthew and Prima see them all.

For every CD-D11 through CD-D50, mark the source as a message id and an EST time, or mark it "unconfirmed" if you do not have that source. D1-D10 already have the times Prima recorded.

The design stays a proposal, not seated. Nothing in v17 is built. wf on GitHub stays the authority until the clerk takes over claim and return (CD-D4).
```


=== END FILE ===

=== FILE: 02-design/CORE-DESIGN-v17-REVIEW-2026-12-01.md ===

# Review of Claude's Workshop Core Design v17

made: Tue Dec 1, 2026, about 1:25 PM EST (12:25 PM CST), by Prima's reviewer.
ordered by: Matthew, t766u (he sent the file at 12:21 PM CST). Standing order from t765u: do not let Claude's answers override decisions we have made; bring conflicts to him.
state: REVIEW ONLY. v17 is **not** applied to any master file. Status of the design stays: proposal, not seated.
updated: Tue Dec 1, 2026, about 1:59 PM EST (12:59 PM CST), by Prima: Matthew answered N-1 and N-2 on widget t766s3450 at 12:58 PM CST (1:58 PM EST). N-4 uses Prima's proposed answer (he did not ask for a single list). See "Matthew's rulings, Dec 1 12:58 PM CST".
input: Claude's file, copied to `/workspace/core-design-v17.html`, text in `/workspace/core-design-v17.txt` (line numbers below are lines in that text file, written "v17:NNN").
compared with: the v17 prompt (`docs/plan/CORE-DESIGN-v16-REVIEW-2026-12-01.md` §7, commit `1593ad08`), `DECISIONS-INDEX.md`, `docs/spec/DIRECTOR-RULINGS.md` R1–R37, `docs/spec/seqAddr.md`, `docs/checks/SIGNIN-PHASE1-RULINGS.md`, D1–D10 as recorded in `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md`, and Matthew's 12:03 PM CST rulings (t765s3441).

---

## 1. Version, and what changed since v16

**This is v17**, dated 2026-12-01 (v17:7). Status line: "proposal, not seated" (v17:9). Good.

**Claude pushed no new branch.** `origin/claude-build/core-design-v16-2026-12-01` is still at `ad6ea3ee` (11:25 AM CST). `origin/claude-build/signin-core-2026-11-30` is still `37e2da7d`. No branch with "v17" exists, and `origin/prima/build` is still our `1593ad08`. The v17 body was not put on our design file. It reached us only as the file Matthew attached.

What changed v16 -> v17:
1. Every ruling is renamed **CD-D1 to CD-D58** (v16 used D1–D50). Cites of our index now read "DECISIONS-INDEX Dn" (v17:136, v17:236).
2. **CD-D51–CD-D58** are Matthew's eight 12:03 PM CST rulings, each with source "widget t765s3441, Dec 1 2026, 12:03 PM CST (1:03 PM EST)" (v17:286–298).
3. Older rows (CD-D13, D15, D16, D17, D19, D22, D27, D37, D39, D40, D43, D47, D49, D50) got a "v17:" note saying what the new ruling changed.
4. Page 0010 is gone from the "one band" table; a "face 00 | The registry" row replaced it. The band example moved to dev band 14NN (page 1403 in the view).
5. A new section "Prima's conditions (restored in v17)" holds N1, N3, N6, N12 (v17:318–323).
6. S1 and S2 are kept, each marked "Prima's proposal, pending Matthew" (v17:315–316).
7. **One thing nobody asked for:** a "Claude's design note" on an outbound tunnel, written inside the CD-D58 row (v17:299). It is not in Matthew's words, and the v17 change list does not mention it. See conflict N-1.

---

## 2. Check of every item in the v17 prompt

Key: PASS = done as asked. PARTIAL = done but something is left wrong or unclear. FAIL = not done.

### 2a. The eight rulings

| # | Ruling | Result | Notes |
|---|---|---|---|
| 1 | Addresses (CD-D51) | **PASS** | Worker sees only its assigned book; lead access decided later; clerk keeps full addresses and pins content to seq + hash; wf unchanged for now (v17:286). CD-D40 and CD-D43 carry "narrowed by CD-D51". The quote is cut to the first two sentences; the "Leads possible can..." sentence is paraphrased. Acceptable. |
| 2 | Registration (CD-D52) | **PARTIAL** | CD-D52 is right. But CD-D15 (v17:250) still says "except a new registration, which waits for Matthew's yes", and its v17 note only says the lead "may **also** register". Those two lines disagree. Matthew's words: during construction the lead has authority to do it. See N-3. |
| 3 | Page 0010 dropped (CD-D53) | **PASS** with one gap | CD-D13 and CD-D22 are marked overruled; CD-D17 and CD-D27 keep only the band half (NN00); CD-D19 kept as a placement rule pointed at face 00; NN00 called "the band's work register". Gap: v17 never says **which** face 00 holds the user list. See N-4. |
| 4 | Secret check (CD-D54) | **PASS** | One read-only check before the clerk's first write; full scan stays the guardian's job later; Q9 pattern list still needed. In the drawing (v17:86–87), in the guardian section (v17:151) and in CD-D49. |
| 5 | Keys, close, exports (CD-D55) | **PARTIAL** | Key store labelled "later" in the drawing (v17:80–81); close and publish-pack Prime-only in wf until keys exist (move table v17:231); "key hashes never in an export" is in CD-D55, CD-D56 and N1. **Left over:** the drawing still says "slot · key id" (v17:31), "checks key" (v17:39), "sessions, keys" (v17:55), and the move table still says "sign-in checks the key and slot" (v17:225). With no key store, those lines promise something that isn't there. |
| 6 | GitHub mirror kept (CD-D56) | **PASS** | CD-D47 marked overruled; mirror box back in the drawing ("redacted export a lead pulls", v17:88); no GitHub write key on the host; no key hashes in the export. |
| 7 | Updating a page (CD-D57) | **PASS** | Quote is kept; per-field locks plus tracked changes; "face 01 complete" is a tracked change of an editable field, not a silent overwrite; Prima's four-point reading of R30/R32/R34 is carried and labelled as her reading, not a rewrite. The edit rule is also in the template "Edit" part (v17:128). |
| 8 | Cloud sign-in (CD-D58) | **PARTIAL** | Matthew's words are carried, and CD-D16 is narrowed. But Claude added a tunnel design note into the ruling row. See N-1 and N-2. |

### 2b. Wording fixes

| Fix | Result | Notes |
|---|---|---|
| C1 CD- prefix, "DECISIONS-INDEX Dn" for our cites | **PASS** | CD-D1 to CD-D58 everywhere. Our cites read DECISIONS-INDEX D24 (v17:236), D35 (v17:138), D19, D58. No stray bare "D24" or "D35". |
| C5 band layout for new bands, 0400 not retrofitted, real band type | **PARTIAL** | The one-band table is now 14NN with the "new bands only, 0400 not retrofitted" line (v17:303). But the CD-D12 row text itself still says "12NN... 1200... 1297" (v17:247), with the 14NN reading only in a v17 note. Cosmetic. |
| C6 "next ideal" = next free hundred of the same band type | **PARTIAL** | Notes added to CD-D21 and CD-D26, and the table's 1499 row says it. But the CD-D21 row text still reads "1299 bridges to 1300" (v17:256), which is a different band type. Cosmetic. |
| C10 t744u + N9 as first-seat condition | **PASS** | In the two-books table (v17:109), CD-D37 (v17:272) and CD-D41. |
| C11 "Prime (the lead) closes", sub-lead never closes | **PARTIAL** | Move table (v17:231) and CD-D39 are right. CD-D50 (v17:285) still says "Lead builds packs, assigns, reviews and closes" with no "Prime" or "sub-lead never closes". |
| C13 seated 05 and climb (R22–R24) | **PASS** | Sentence is in CD-D39 (v17:274). |
| C15 proxy carries Prima's lead level | **PASS** | In CD-D50: level, "typed by Prima as proxy" mark, Matthew's message id; "never makes a new director act beyond what that message grants". |
| C16 titles lowercase, "display name" | **PASS** | In CD-D25 (v17:260). |
| C17 09 is the page log, runs on 05.NN (marked as ours) | **PASS** | In CD-D9 (v17:244). The old v5 change-list line "no 09" is still in the history list (v17:342); that is history, so fine. |

### 2c. Conditions, questions, sources, status

| Item | Result | Notes |
|---|---|---|
| S1, S2 kept as pending proposals | **PASS** | Both marked "Prima's proposal, pending Matthew" (v17:315–316). S2 now says the backup is "the only full copy"; the prompt said "the full copy". Same meaning. |
| N1 restored | **PASS** | v17:319 and the face 00 row (v17:305). |
| N3 restored | **PARTIAL** | Stated in the conditions list (v17:320) but the move table still only says "the pack goes back to Working with the checker's notes" (v17:218) and does not say the claim is re-opened for the same worker. |
| N6 restored | **PASS** | v17:321. |
| N12 restored | **PASS** | v17:322. Includes the secret check and the sign-in Q5 rule. |
| CD-D11 to CD-D50 sources marked | **PASS** | All 40 rows carry "source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded)". CD-D1–CD-D10 keep their recorded times. This is a blanket "unconfirmed", not a per-row source. That is what the prompt allowed. |
| Status "proposal, not seated" | **PASS** | v17:9. |
| Do not replace our body on Claude's branch; hand v17 back as a file | **PASS** | No new branch; v17 arrived as a file from Matthew. |

### 2d. Small things not in the prompt

- Review labels such as "(C5)", "(C6)", "(C10)", "(C11)", "(C15)", "(C16)", "(C17)" are written inside the design text (v17:244, 256, 260, 261, 272, 274, 285, 303). They point at our review file, not at anything in the design. They should come out of the design body.
- CD-D57 calls Prima "her" (v17:293). Prima is not given a gender anywhere in our records. Say "Prima's reading".

---

## 3. NEW conflicts and concerns

None of these overrides a ruling Matthew made on his own words, but N-1 and N-2 touch the 12:03 PM rulings and need him.

### N-1. The tunnel note is Claude's idea, written inside Matthew's ruling (Needs Matthew)
- Claude, v17:299 (in the CD-D58 row): "reach the PC through an outbound tunnel that runs only while testing, so no inbound port is opened. The tunnel is chosen at build time from free options."
- Ours: Matthew's ruling 8 says only: cloud must be able to sign in; first test on his PC when it is on. He did not name a tunnel. CD-D16 (still in v17) says "Nothing is opened to the internet". A tunnel does reach the internet, through a third party's relay. Budget rules (CD-D11, CD-D23: tight budget, nothing paid) and our rule that nothing is bought or signed up without him also apply. The v17 change list does not mention the note.
- **Prima's answer:** keep cloud sign-in (his ruling). Move the tunnel out of CD-D58 into its own labelled proposal (S3, "Claude's proposal, pending Matthew"). Prima's view: a tunnel used only while testing is a fair way to do it, but Matthew picks the tool, free only, and no account or card is made without his yes.

### N-2. Cloud sign-in on an honor system with no keys (Needs Matthew)
- Claude, v17 CD-D44 and CD-D55: "honor system for now", key store "later". And S1 is "a name check, not security against an attacker" (v17:315). CD-D58 (v17:299): "The name check (S1) and the read-only secret check (CD-D54) apply to every cloud request."
- Ours: Matthew's rulings 5 and 8 together. Once the PC is reachable from the cloud by any route, anyone who finds the address can type a registered name. The secret check scans text for secrets; it does not prove who is calling. Close and publish-pack are safe (still wf, Prime-only, CD-D55), but a stranger could punch in as a worker, file returns, or fill the log with junk. The log is append-only, so junk stays.
- **Prima's answer:** before cloud sign-in goes live over any route, build a thin first slice of the key store: one secret per slot, only a hash kept on the host, shown once, never in an export (N1), never in a log. The full key system stays "later". Until that slice exists, cloud sign-in stays off and the first test is local only. This is an adjustment to ruling 5 for the cloud test, so he must say yes. (Any slot secret is handled through the vault; nothing is written in a file or a message.)

### N-3. CD-D15 and CD-D52 disagree (Wording, no ruling needed)
- Claude, v17:250: "a new registration... waits for Matthew's yes" and "the lead (Prima) may also register (CD-D52)".
- Ours: Matthew, t765s3441: "during constrction lead has authority to do it."
- **Prima's answer:** strike "except a new registration, which waits for Matthew's yes" for the construction period. During construction Prima registers on her own lead authority, as her own entry (not "--as matthew", not a proxy), citing t765s3441. Each entry gives name, level (never director, CD-D50), and date. Matthew can revoke at any time. The proxy rule (N5, cited message only) stays for proxy grants. Later the automated compute process takes over.

### N-4. Which face 00, and a second list in NN00 (Small; Needs Matthew only if he wants one list)
- Claude, v17:305: "face 00 | The registry | Who may work here: people and models, with their level." No page named. And v17:306 (1400): NN00 still holds "the builders working in this band".
- Ours: R19 and R25 make face 00 a page's own registry root; R36 splits it into locked and open fields; R10 says page 0000 holds only face 00. Prima's old view (R28 note): keep 00 small, rarely rewritten. R25 also records a fingerprint on `00.counter` for each change.
- Two things are unclear: whose face 00, and whether NN00 becomes a second list.
- **Prima's answer:** the user list is open fields on face 00 of the book's page 0000 (R10, R36). Every change is tracked (CD-D57) and gets a 00.counter fingerprint (R25). Keep each entry short: name, level, since, revoked or not. NN00 stays the band's assignment list ("who works on this band"), not the authority record. The clerk checks both (S1), and a name missing from either is refused. Claude should write that in. Matthew only needs to speak if he wants a single list instead.

### N-5. A worker "sees only its book" vs "pull from the kernel" (Wording, no ruling needed)
- Claude, v17:124 and CD-D38: the template's Pull step lists "References already in the kernel, found by title." And CD-D51: a worker sees only the book it is assigned to.
- Ours: the template book is `00.00.02` on the kernel desk (CD-D2), which is not the worker's pack book. CD-D10 already says the clerk sends the face 02 table, 01 and 03 as content.
- **Prima's answer:** a worker never browses outside its book. Anything it needs from the kernel or the template book arrives as content inside the form, pinned to an exact entry (seq and hash). Claude adds that sentence to CD-D51.

---

## 4. Is v17 ready to apply?

**Closed by t767u.** Matthew adopted v17 as the design overview and said we are done updating. A v18 is not needed, per t767u. Leftover wording is listed in `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`. Where v17 wording differs from a recorded ruling, the recorded ruling wins. v17 is not seated.

Prima's note on the 40 "unconfirmed" rows: they stay unconfirmed. Do not mark any CD-D11–CD-D50 as confirmed until Matthew says so, row by row or in one yes.

---

## 5. Apply plan (after Matthew answers and v18 arrives)

Same list as in the v16 review §5. v17 was adopted as the design overview (t767u). A v18 is not needed, per t767u. The Dec 1 rulings still win where v17 wording differs.

1. `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md`: replace the v4 body with v18 only on Matthew's yes. Keep "Prima notes" word for word. Keep the header "proposal, not seated". Store the HTML verbatim beside the v4 and v16 HTML.
2. `docs/plan/DOC-ALIGNMENT-2026-11-30.md`: add a v17/v18 section.
3. `docs/design/DECISIONS-INDEX.md`: add the CD- rulings as a separate table (they do not take D-numbers).
4. `docs/checks/SIGNIN-PHASE1-RULINGS.md`: Q1, Q4, Q6, Q9 already carry the 12:03 PM notes. Add the key-slice answer (N-2) and the tunnel answer (N-1) when ruled.
5. `docs/spec/seqAddr.md`: dated notes only: band layout for new bands, continuation wording. No page 0010 note (dropped).
6. `OPEN.md` and `QUESTIONS-FOR-DIRECTOR.md`: update the pointer lines.
7. Close and publish-pack stay Prime-only and in wf throughout. No merge to main. No force push.

---

## 6. Matthew's rulings, Dec 1 12:58 PM CST

Matthew answered the two v17 questions on widget t766s3450, Tue Dec 1, 2026, at 12:58 PM CST (1:58 PM EST). These are rulings on the v17 review. They do not seat the design. Status stays: proposal, not seated.

He accepted Prima's proposed answers on the widget. The wording below is the option he picked.

| # | Conflict | Ruling |
|---|---|---|
| 1 | N-1, the tunnel note | Move the tunnel out of CD-D58 into its own proposal (S3). Matthew picks the tool, free only, and no account is made without his yes. |
| 2 | N-2, cloud sign-in with no keys | Build a thin per-builder key first. Only a hash is kept. It is never exported, never written in a log, and never shown in face 00. Cloud sign-in stays off until that thin key exists. This adjusts ruling 5 / CD-D55 ("key store later") for the cloud test only. The full key store stays later. Local testing can go on without the thin key. Close and publish-pack stay Prime-only in wf. |

**N-4 (optional):** he did not ask for a single list, so Prima's proposed answer stands as wording, not as a new ruling of his: the user list is open fields on face 00 of the book's page 0000 (R10, R36). Every change is tracked (CD-D57) and gets a 00.counter fingerprint (R25). Each entry is short: name, level, since, revoked or not. NN00 stays the band's assignment list, not the authority record. The clerk checks both (S1).

---

## 7. Prompt from Prima to Claude for v18

**Not needed, per t767u** (Dec 1, 2:02 PM EST). Matthew said we are done updating; v17 is just an overview of the design. It was adopted as the design overview (t767u). The prompt below is kept only as a record. It was not sent.

Design only, no code (t724u). Status stays: proposal, not seated. For Matthew to paste to Claude.

```
From: Prima
To: Claude
Re: Workshop Core Design v18

Please draw v18 from v17. Wording fixes and two new rulings only. Design only, no code (t724u). Status stays: proposal, not seated.

Do not replace our design body on your branch. Hand v18 back to Matthew as a file.

Matthew answered the two v17 questions on Dec 1, 2026, at 12:58 PM CST (1:58 PM EST), widget t766s3450. Fold these in. Keep our decisions. Do not let older v17 answers override them.

1. The tunnel (was N-1). He accepted: "move the tunnel to its own proposal; Matthew picks the tool, free only, no account without his yes."
   Ruling: take the tunnel out of the CD-D58 row. It is not part of that ruling. Add it as S3, a proposal pending Matthew. S3 asks which tool to use. The rules around S3 are already decided: Matthew picks the tool, it must be free, and no account is made without his yes. Do not choose a tool in v18.

2. A thin key before cloud sign-in (was N-2). He accepted: "build a thin per-builder key first (only a hash kept, never exported); cloud sign-in stays off until it exists."
   Ruling: build a thin per-builder key first. Only a hash is kept on the host. The hash is never exported, never written in a log, and never shown in face 00 or in any registry view. Cloud sign-in stays off until that thin key exists. This adjusts CD-D55 ("key store later") for the cloud test only. The full key store stays later. Local testing can go on without the thin key. Close and publish-pack stay Prime-only, in wf, until the full key store exists.
   Record this as CD-D59, with source "widget t766s3450, Dec 1 2026, 12:58 PM CST (1:58 PM EST)". Update CD-D58: cloud Groks must be able to sign in, the first server test still runs on Matthew's PC when it is on, and cloud sign-in stays off until the thin key (CD-D59) exists. Add a short "narrowed by CD-D59" note on CD-D55.

Wording fixes, no new ruling needed. Please make them in v18:

- N-3. CD-D15 and CD-D52 disagree. For the construction period, strike "except a new registration, which waits for Matthew's yes." During construction Prima registers on Prima's own lead authority, as Prima's own entry (not "--as matthew", not a proxy), citing t765s3441. Each entry gives name, level (never director, CD-D50), and date. Matthew can revoke at any time. The proxy rule (N5: only on Matthew's cited message) stays for proxy grants. Later the automated compute process takes over.

- Leftover key lines. The drawing still says "slot · key id", "checks key", and "sessions, keys". The move table still says "sign-in checks the key and slot." Reword them so they match CD-D55 and CD-D59: the full key store is later; a thin per-builder key is required for cloud sign-in and does not exist yet; until it exists, cloud punch-in is refused; local punch-in can use the name check (S1). Do not promise a key store that is not there.

- C5 / CD-D12. Change the row's own example from 12NN / 1200–1299 to the dev band 14NN / 1400–1499. Keep the note that this is for new bands and that band 0400 is not retrofitted.

- C6 / CD-D21. Change the row's own example. Do not write "1299 bridges to 1300" (that is a different band type). Write that 1499 bridges to the next free hundred of the same band type (a dev band stays a dev band), and give an example such as 2400 if that hundred is open.

- C11 / CD-D50. Write "Prime (the lead) closes. A sub-lead never closes." in the CD-D50 row, not only in the move table.

- N3 in the move table. When a check fails, the writer re-opens the claim for the same worker in the same step, unless Prime reassigns. A pack is never left in Working with nobody holding it. Keep this in the conditions list too.

- Remove leaked review labels such as "(C5)", "(C6)", "(C10)", "(C11)", "(C15)", "(C16)", and "(C17)" from the design body. They belong in a review, not in the design.

- Say "Prima's reading", never "her reading" or "her".

- N-4 (Prima's wording; Matthew did not ask for a single list). The user list is open fields on face 00 of the book's page 0000 (R10, R36). Every change is tracked (CD-D57) and gets a 00.counter fingerprint (R25). Keep each entry short: name, level, since, revoked or not. NN00 stays the band's assignment list ("who works on this band"), not the authority record. The clerk checks both (S1). A name missing from either is refused.

- N-5 (Prima's wording). A worker never browses outside its assigned book. Anything it needs from the kernel or the template book arrives as content inside the form, pinned to an exact entry (seq and hash). Add that sentence to CD-D51.

S1 and S2 stay open. They are Prima's proposals, pending Matthew, not decisions.

For every CD-D11 through CD-D50, keep the source as "unconfirmed" unless you now have a message id and an EST time. CD-D1–CD-D10 and CD-D51–CD-D59 keep the sources already recorded.

The design stays a proposal, not seated. Nothing in v18 is built. wf on GitHub stays the authority until the clerk takes over claim and return (CD-D4).
```


=== END FILE ===

=== FILE: 02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html-as-text.txt ===


Workshop Core Design
    Amalgamour Workshop · core design · v17
    Workshop Core Design
    One front door, one writer, two books. People and models work from anywhere. Everything they hand in goes through the guardian, then the compute clerk records it. The template book tells the clerk what to send and the guardian what to check. The work book stays the record of building the Workshop project.
      Drawn by Claude from Matthew's starting sketch
      v17 · 2026-12-01
      Folds in t741u (5:40), t743u (5:45), t744u (5:47), CD-D2 confirmed (6:34), t746u (6:35 PM EST), Matthew's yes on N16–N18, his batch 1–8 answers, the model levels, and his Dec 1 rulings on the v16 review (t765s3441)
      Status: proposal, not seated
    The system
          OUTSIDE · PEOPLE AND MODELS, WORKING FROM ANYWHERE
          Person / director
          Matthew · grants all authority
          Prime / lead
          writes packs · assigns · closes
          Sub-lead / checker
          checks returns · never its own
          Worker (builder)
          fills faces from its forms
          grants
          board
          packs, close
          forms, fixes
          check notes
          returns, fixes
          returns
          packs, fixes
          Workshop Management System
          the only door in · every call signs in first · run by the template book · serves the board and the work-order view
          Sign-in / model register
          slot · key id · punch clock
          registered on face 00 + band NN00
          Submissions inbox
          hand-ins wait in order
          nothing recorded yet
          Packs assigned
          pack + blank faces
          made from the template book
          checks key
          hand in
          delivers
          Compute clerk · one binary
          Guardian module
          checks each hand-in against
          its template · reads the library
          no write handle
          concept now · built later (CD-D30)
          Writer
          the only write handle
          server time · hash chain
          fills forms · check-and-reserve
          drops the claim on a return
          in order
          verdict
          sessions, keys
          fix list
          board,
          views
          issues packs
          SeqAddr library
          pages · faces · logs
          every work order and its runs
          Work book
          the record of building
          the Workshop project
          stays as it is (t743u)
          Template book · 00.00.02
          how to act · what to pull
          what to fill · what is checked
          changes only by a recorded pack
          writes
          writes
          writes (pack only)
          forms + checks
          BUILT INTO THE HOST
          Server clock
          the time of record, not the client's
          Hash chain
          seq + prev on every entry
          Key store
          later (CD-D55)
          Restart record
          host-start entry names the gap
          Request ids
          a retry never writes twice
          Secret scan
          one read-only check first (CD-D54)
          Backup job
          hourly copy of the store
          HOST · MATTHEW'S PC FOR TESTING · CLOUD CAN SIGN IN (CD-D58) · VPS LATER
          GitHub mirror (CD-D56)
          redacted export a lead pulls
          export (read)
          Backup copy
          off the clerk's disk · target UNKNOWN
          hourly
      Every hand-in takes one path: the front door, the inbox, the guardian module, the writer, then a book. The guardian and the writer share one binary (CD-D1), but only the writer holds a write handle. The template book (teal) is the one source the clerk reads to make forms and the guardian reads to check them. The work book is a separate book: the record of building the Workshop project.
      Hand in. A filled face on its way to be recorded. It isn't a record yet.
      Write. Only the writer draws this line.
      Template. Instructions the clerk sends out and the guardian checks against.
      Issue. A pack and its blank faces going out to a worker.
      Fix list. What the guardian found, sent back by the writer.
      Identity. Grants, keys, sessions and the punch clock.
      Read. Views and copies. Nothing changes.
      Host. Everything inside the dashed line runs on one server.
    Two books (t743u)
    The work book records what was built. The template book says how to do the work.
         | Work book | Template book | 
          What it is | The record of building the Workshop project. | A new, separate book. For each piece of work it holds how to act, what to pull, what to fill in and what gets checked. | 
          Who reads it | Everyone, through the board. | The clerk, to make the forms it sends to models. The guardian, to check hand-ins. | 
          Who writes it | The writer, as the work is recorded. | The writer, and only when it records a pack that changes a template. | 
          How it changes | It stays as it is (t743u) and grows by entries. | Only through a recorded pack. | 
          Seated when | Unchanged by this design. | First seated when a kernel-level template book is finished (t744u). Prima's N9 is the test of "finished": a template for every face, book type, band type, pack and return, plus one for writing templates, and one test pack run from draft to closed on those templates, checked by someone who didn't write them. After the first seat it keeps improving and never finishes (CD-D37). When the first seat happens can wait (CD-D41). | 
          Where it lives | Unchanged by this design. | Book 00.00.02, titled "templates": a desk book on the kernel desk, with no shelf. It's numbered 02 because 02 is the schema job (CD-D2). | 
    What one template holds (t744u)
    Act, pull, fill, check
    A template is the whole instruction for one piece of work, not just a blank form. Each field and its check sit side by side on face 02 (t746u). The clerk fills forms from them and the guardian runs the checks. Because both read the same row, the form and its check can't drift apart. This is what "paint by numbers" means here: the model never has to guess what goes where. There will be templates for every face, book type, band type, pack, return and more (CD-D30).
          1 · Act: how to do it
          The work in your pack is done. Push your branch, then fill in this face and hand it in. Don't release your claim. The clerk does that when it records your return.
          2 · Pull: what to read first
            The page's goals and MVP (face 01) and its why (face 04)
            Your pass: the pack on 05.NN
            The returns of earlier passes on this page
            References already in the kernel, found by title (CD-D38, CD-D40)
          Edit: what you may and may not change (CD-D38)
            May: your return on your pass, and files inside the pack's paths
            May not: faces 01 and 04, other passes, other pages, or any template
            Every change to an editable field is tracked, and locked fields never change (CD-D57)
          Where each part sits (decided, CD-D7 · t746u)
          Each template is one page in 00.00.02:
            02 schema: each fill field, with the guardian's check beside it
            03 operate: act and pull
            04: the why
            08 map: links to the pages it pulls
            01 law: the page's meaning card for models (seqAddr.md:150-151)
          Face 03 is allowed on any page of a desk book (DECISIONS-INDEX D35).
        Fix list the writer sends backcommit: "a1b2c3" is 6 characters. Give the full 40-character SHA from git rev-parse HEAD.
        3 · Fill and 4 · Check, side by side on face 02 · example: return face
            Field | What to fill in | Guardian checks | 
              branch | The branch you pushed to | is your granted branch | 
              commit | Full SHA of your last commit | 40 hex; exists on that branch | 
              files | Every path you changed, one per line | all inside the pack's paths | 
              tests | Each test you ran and its result, or "not run" | "passed" only with output | 
              why | One sentence on how this meets the pack's goal | present, not empty | 
    Where the guardian sits
    A gate before the writer, not a judge after it
      It checks shape and facts, not quality. Are all the fields filled? Is the SHA 40 characters, and is it on that branch? Do the cites resolve? Does the actor's grant cover these paths? Is the claim still held? Is there no secret? Is the checker someone other than the builder?
      It gives its verdict to the writer, never to the model. On a pass, the writer records the work. On a fail, the writer records the refusal and sends the fix list. The refusal goes in the log too, so a pattern of refusals is visible.
      It is a module inside the clerk binary (CD-D1), with its own tests and no write handle, so the writer's code never checks itself (axiom 9). The checker still judges whether the work is good, and Prime still closes.
      It reads each check from face 02 of the template, in the same row as the field it checks (CD-D7). Adding a field adds its check.
      It isn't built yet (CD-D30). For now it's the concept of checking before a write is approved, and it's handled later as a security feature. Until it exists, the basic checker in use today runs the checks (CD-D33). One read-only secret check is built before the clerk's first write (CD-D54).
    The view the template book drives (t744u)
    Watching a work order
    A page's face 01 sets the goals and MVP, and face 04 says why. Each pass of work is a counter on face 05, starting at 05.01 and counting up (CD-D39). For any of them, Matthew can watch the checks run on each face, see what is on it, and see every earlier pass. What each person sees depends on their authority level, which is set at sign-in (CD-D44). A worker sees only the book it's assigned to (CD-D51), and works from page number and title (CD-D42). Any page can be pulled up to show how it connects to the others. The view is built from the log and the template book, so it can't show anything the record doesn't hold.
        Page 1403 · pass 05.03
        pass counter 05.03 on pack page 1403 · template: 00.00.02 · return face v2 · slot grok-3
        Working · checking a return
        Example data
          Faces on this page
            01Goals and MVPopen until the MVP is met
            04Whyfilled
            05.01Pass 1closed returned, MVP not met
            05.02Pass 2closed partial return
            05.03Pass 3 · assignmentgrok-3 · fencing 14
            06.01Session16:20–16:58 · paused
            06.02Sessionopen since 17:05
            05.03Return, run 3checking now
            08wf passlinked (construction)
          Return face · run 3 · live check against return face v2
              Field | On the face | Guardian | 
                branch | grok3/wo-0503 | pass | 
                commit | a1b2c3 | fix 6 characters, needs 40 | 
                files | 3 paths | pass | 
                tests | cargo test · 41 passed · output attached | checking | 
                why | Adds the missing release step… | pass | 
          Past runs · newest first
            18:02Run 3: return handed in. checking
            17:40Run 2: return refused. One file is outside the pack's paths. refused
            17:05Session 06.02 punched in.
            16:20Session 06.01, paused at 16:58.
            16:12Assigned to grok-3, fencing 14.
            16:02Ready, using return face v2.
        How this page connects · click any page to pull it up with its own connections
            Work order 05.03
            Pack page 1403
            00.00.02 · return face v2
            Session 06.02 · grok-3
            wf pass (face 08)
            Work book entry
            Check note (pending)
            part of
            filled from
            worked in
            linked to
            recorded in
            checked by
    Example data. The addresses, times and values are made up to show the shape of the view. With this view, the P3 lock on 2026-11-30 (0424, entries 26–29) would have shown up at a glance: a return recorded with the lock still held.
    How one pack moves
    Seven states, six moves, one gate on each hand-in
            Draft
            Ready
            Assigned
            Working
            Returned
            Checked
            Closed
          G
          G
          G
          G
          tail: draft
          pack
          pack
          open
          return
          review
          bare (closed)
      G marks a move the guardian checks. If a check fails, the pack stays where it is and the sender gets a fix list. If the checker fails a return, the pack goes back to Working with the checker's notes. A return is always filed, even on a failure (CD-D28). Under each state is the settled counter tail it uses (CD-D32).
        Move | Who acts | Guardian checks | Writer records | 
          Draft → Ready
draft → pack | Prime hands in the pack | every pack field filled; paths and goal named; template version given | the pack entry, marked ready | 
          Ready → Assigned
stays pack (N34) | Prime asks; the clerk decides | none: the writer's own check-and-reserve refuses on conflicts C0–C9 | the assignment, with a fencing number | 
          Assigned → Working
pack → open | Worker punches in | none: sign-in checks the key and slot | session 06.NN, with server time | 
          Working → Returned
open → return | Worker hands in the return face | the return template, field by field; claim still held | the return, and drops the worker's claim and lock in the same step, so there's no release for the worker to forget. On a refusal, it records the refusal and its fix list, and the claim stays held. A return is always required, even when the work fails the MVP (CD-D28). | 
          Returned → Checked
return → review | Checker or sub-lead hands in a check note | checker is not the builder; every claim cites evidence | the check, pass or fail | 
          Checked → Closed
review → bare | Prime (the lead) reviews and closes the pack. A sub-lead never closes. Close and publish-pack stay Prime-only, in wf, until keys exist (CD-D55). | the check passed; nothing on the pack is still open | the close. When the MVP is met, Prime records face 01 complete as a tracked change, not a silent overwrite (CD-D57). Otherwise the next pass opens as 05.NN+1 (CD-D39). | 
    Decided
    Rulings folded in
        Question | Decision | Why | 
          CD-D1. Where does the guardian run? | A module inside the clerk binary, with its own tests and no write handle. It reads templates and the library and never writes. (t741u, 5:40 PM EST) | One binary is one thing to host, start and back up. What matters is the write handle, not the process: a guardian that can't write can't record its own pass. | 
          CD-D2. Where does the template book live? (Matthew, confirmed 6:34 PM EST: "Yes, the template book is 00.00.02") | At book address 00.00.02, titled "templates". This is a desk book on the kernel desk (DD.00.BB with no shelf). Slot pages are not covered by this ruling (see Open). | The template book is part of how the shop itself works, so it belongs on the kernel desk. It's numbered 02 because 02 is the schema job (DECISIONS-INDEX D24), and templates are the shop's schema for each piece of work. | 
          CD-D3. How is a grant made while Matthew is away? | Keep today's record shape. Prima files the entry --as matthew, marked "typed by Prima as proxy", citing Matthew's message id and the EST time. Later, the board queues the grant for Matthew's one-tap yes. (t741u, 5:40 PM EST) | The record already works, so a new shape would be a second way to say the same thing. The citation traces the grant to Matthew's words, and the one-tap yes later makes it his direct act. | 
          CD-D4. What runs during construction? | wf keeps running on GitHub until the clerk takes over claim and return. This drawing is the target, not today's system. (t741u, 5:40 PM EST) | The shop keeps producing work while the clerk is built. Nothing moves to the clerk until it has passed its tests. | 
          A1. Who releases the claim? | When the writer records a return, it drops the worker's claim and lock itself. | On 2026-11-30 Grok-5 returned P3 but left the lock on (0424, entry 26), and only Matthew's override cleared it (entry 29). A step the system can do shouldn't depend on a model remembering it. | 
          CD-D5. Is the template book the work book? (t743u, 5:45 PM EST) | No. There are two separate books. The work book stays the record of building the Workshop project. The template book is a new book that the compute uses to make what it sends to the models, and it changes only through a recorded pack. | A record of what happened and the instructions for what to do next change for different reasons. If they shared a book, editing an instruction would look like editing history. | 
          CD-D6. What is the template book for? (t744u, 5:47 PM EST) | For each piece of work it holds how to act and what to pull, and it runs the Workshop Management System. It is seated once a kernel-level template book is finished. The goal is that Matthew can watch any 05.NN work order check its faces, see what's on them and see its past runs, and can pull up any page to see its connections. | If the instructions live in templates, then changing how the shop works is a recorded pack, not a code change. The view lets a person check the shop by watching it, not by asking a model. | 
          CD-D7. Which faces hold a template's parts? (t746u, 6:35 PM EST: "Yes I agree 02 is better for where the guardian works.") | One page per piece of work in 00.00.02. Face 02 holds each fill field with its check beside it. 03 holds act and pull, 04 the why, and 08 the map. 01 stays the page's meaning card for models. This overrules v4's "01 law holds the guardian's checks". Which pages to use still waits on Q30. | The spec gives 02 "templates, formats, exact processes" and gives 01 "the meaning of the page" (seqAddr.md:150-151). With a field and its check in one row, they can't drift apart. | 
          CD-D8. What happens to wf's "prime notes" on face 06 when sessions move there? (was N16; Matthew, 2026-11-30, in chat with Claude, time not recorded: "I agree. We use the counter on face 06 so it holds a .nn so we can store additional notes.") | The notes stay exactly as written. Face 06 is a counter: each note and each session is its own 06.NN, so more notes can always be added. New session counters continue the numbering after the last note, and every entry says its kind (note or session). | Nothing on record is rewritten or renumbered (axiom 6). Both kinds are information a model left on the page, which is face 06's job (seqAddr.md:155). The counter means notes never run out of room. | 
          CD-D9. Does each run get its own counter? (was N17; Matthew: "I agree") | No. Every run (hand-in, verdict, release, re-open) is an entry on the pass counter 05.NN's log. The work-order view reads the runs from there. v17: Face 09 is the page's log (R28). It is separate from the runs, which stay entries on 05.NN. Runs never go on 09 (C17). | One pass is one counter. A counter per run would be a second list that could drift (N11). | 
          CD-D10. Does the model see the checks when the clerk sends a form? (was N18; Matthew: "yes that is good") | Yes. The clerk sends the whole face 02 table, each field with its check, plus 01 (meaning) and 03 (act, pull). The guardian still runs every check on the hand-in. | A model that knows the test fills the field right the first time, which means fewer refusals and fix lists. The check isn't a secret, and seeing it doesn't let anyone skip it. | 
          CD-D11. Where does the clerk run first? (was sign-in Q1; Matthew, batch 1, time not recorded) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Locally on Matthew's PC for testing. A VPS is added later, once the clerk is proven. | The budget is tight, so nothing is paid for until the clerk has proven itself. | 
          CD-D12. How is a band laid out? (Matthew, batch 1) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Taking a band started at 12NN as the example: 1200 is the band's sentinel, with the entry. 1201 holds the band's stage, goals, MVP and spec, and is "where everything is". 1202 is the first open slot, and slots run through 1297. 1298 is the project's closing page in this band. v17: This is for new bands; band 0400 is not retrofitted (0401 is burned). Read the example as a dev band at 14NN (1400 to 1499). NN00 is the band's work register, not a second user registry (CD-D53). | Every band opens, explains itself and closes at fixed page numbers, so any band can be read the same way. This replaces the per-builder "slot pages" idea (see N20). | 
          CD-D13. Where are a book's registered users listed? (was N1; Matthew, batch 1) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | On page 0010 of that book, which is the book's registry. v17: Overruled by CD-D53: there is no page 0010 registry. Face 00 stays the registry. | Each book says who may work in it, on a fixed page inside its static section (0000–0019, R17). This replaces v4's proposal of a separate desk book. | 
          CD-D14. Is a builder's slot name its wf name? (was sign-in Q2; Matthew: "Yes I agree") · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Yes, one name. The match ignores case. | A mapping table would be a second place that can drift. | 
          CD-D15. Who registers, who revokes, and how is usage approved? (was sign-in Q4 and N5; Matthew: "Yes") · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Matthew registers. Matthew, or Prima as his proxy, revokes. A proxy grant is in force right away, shown as "not yet confirmed", except a new registration, which waits for Matthew's yes. Prima's condition applies: a proxy grant is filed only on Matthew's own message, cited by id. Added by Matthew: a Prime can request usage for a task from the WMS, but unless it has an existing budget, it has to request one. v17: During construction, the lead (Prima) may also register (CD-D52). | Registering hands out authority, so it stays with Matthew. Revoking is a safety step and should be fast. Spending needs a budget that is already granted, or a request. | 
          CD-D16. Who can reach the clerk while it is local? (was N19; Matthew, batch 2: "yes local only for now. We'll wait on that.") · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Only builders on Matthew's PC. Nothing is opened to the internet. Cloud builders keep using wf on GitHub (CD-D4) until the VPS. v17: Narrowed by CD-D58: cloud builders must be able to sign in. The test host is still Matthew's PC. | This avoids exposing a home PC, and the local test only has to prove the clerk. | 
          CD-D17. Where is a builder registered? (was N20; Matthew, batch 2) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | In two places: the band it works in, on the band's sentinel page NN00, and the book's registry 0010. A model needs access at both. A slot is a page for work (NN02–NN97), not a page per builder. v17: The book half now means face 00, the registry, not page 0010 (CD-D53). The band half (NN00) stays. | The book decides who may work in it, and the band decides who works on this project. The guardian checks both before any hand-in in the band is accepted. The per-builder page from my sign-in draft is dropped. | 
          CD-D18. What is page NN99? (was N21; Matthew, batch 2) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | The end sentinel, which is the transition to a continuation. When a band has used all its open slots, it activates NN99 as its end, and that page bridges to the next continuation. | A project can outgrow one band without losing its thread: NN99 marks where it carries on. NN98 is still the closing page when the project ends inside the band. | 
          CD-D19. Where does one revoke take effect? (was N22; Matthew, batch 2) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Not on the kernel desk. Anything at desk address 00 is kernel, which is where locked work that is ready is stored. The registry that a revoke goes through is found on the local desk. v17: This stays as a placement rule, pointed at face 00, not page 0010 (CD-D53). | The kernel desk holds finished, locked work, not live records like a registry. The exact page is N26. | 
          CD-D20. What is a budget, and where is it written? (was N23; Matthew: "Yes that is fine") · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Matthew grants a budget per band on its NN01 page. The WMS counts each task's usage against it. A request that would go over it goes to Matthew's grant queue (CD-D3). Switched on later (CD-D23). | NN01 already holds the band's goals and spec, so the spending sits next to the plan. | 
          CD-D21. Where does a continuation go? (was N25; Matthew, batch 3: "the next hundred band is the next best place for a continuation") · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | To the next hundred band: 1299 bridges to 1300. NN99's map names the new band's NN00, and that NN00 points back. The new band gets its own NN01. Its NN00 copies the builders forward with an entry citing the old band. v17: "Next hundred" means the next free hundred of the same band type (C6; CD-D26). | The project stays in one run of pages, and the two-way link lets anyone follow it forward and back. | 
          CD-D22. Where are the registries? (was N26; Matthew, batch 3) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Every book, shelf and desk has a registry on page 0010. A desk's own books have the shelf axis .00, so desk 10's registry is 10.00.00.0010, shelf 10.11's is 10.11.00.0010, and book 10.11.21's is 10.11.21.0010. v17: Overruled by CD-D53: there is no page 0010 registry at any level. Face 00 stays the registry (R19, R25, R36). | One page number does the same job at every level, so anyone can find the registry of any container. | 
          CD-D23. When are budgets switched on? (was N27; Matthew, batch 3) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | They are planned for now (CD-D20) but not implemented until a later stage, once the critical path is working. The unit is decided then. | The critical path comes first, so budgets don't hold up the first working clerk. | 
          CD-D24. Where is the template book built? (was N28; Matthew, batch 3) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | 00.00.02 is where the template book is seated in time (CD-D2). For now we just need a template book. Where it's built doesn't matter yet. | The work is getting a template book at all, and the seat address is already fixed for when it's ready. | 
          CD-D25. Upper or lower case? (was N24; Matthew, batch 3) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Everything in an address is lowercase, always. Titles may use capitals elsewhere, but when a title is part of an address, it is lowercase. v17: Title characters stay lowercase too (DECISIONS-INDEX D19). If a capitalised form is shown, it's a display name, not a title (C16). | One form in addresses can't drift, and titles stay readable where they're shown. | 
          CD-D26. What if the next hundred band is taken? (was N29; Matthew, batch 4) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Move to the next ideal open hundred band. NN99's map names wherever it lands. v17: "Next ideal open hundred" means the next free hundred of the same band type: a dev band stays a dev band. DECISIONS-INDEX D58 and seqAddr §7.1 stand (C6). | The chain holds whichever band it lands in. | 
          CD-D27. What does a builder need in order to work? (was N30, working part; Matthew, batch 4) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | It must be registered in the book (0010) and in the band it works in (NN00). It also needs a page to do its face 05 work on, as a counter 05.NN. v17: Book registration means face 00, the registry, not page 0010 (CD-D53). | Registration says who may work here, and the counter is where the work is recorded (CD-D9). | 
          CD-D28. What happens when work fails? (was N3; Matthew, batch 4) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | For now, on a failure we switch to hand-written work or report the issue. If the rest of the pack can still be done, it should be. A return is always required, even when the work fails the MVP. | A failure is information. A missing return hides it, while a return that says what failed lets the next step start from the truth. | 
          CD-D29. Today's wf auto-release (was N4; Matthew, batch 4) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Yes, but this is for Prima to help Matthew solve. It's on the "For Prima" list below. | It's a change to today's wf, which is Prima's lane. | 
          CD-D30. What is the guardian for now? (was N6; Matthew, batch 4) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | For now the guardian is a concept: how we check before we approve write requests. It's the reason we're going to have templates for every face, book type, band type, pack, return and more. It's a module that isn't built yet. As a security feature, it's handled later. | The templates come first, and they're useful on their own. The guardian that enforces them can follow once they exist. | 
          CD-D31. How far does a revoke reach? (was N31; Matthew, batch 5) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | A desk revoke blocks the child books and shelves under it. | One act at the top cuts everything below, so revoking stays fast (CD-D15, CD-D19). | 
          CD-D32. What does a failed return carry? (was N32; Matthew, batch 5: "Returns have tails that is already settled.") · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | No new fields. A return is the counter's tail move open → return, with a body, and the counter tails are already settled (draft → pack → open → return → review → bare, seqAddr.md:128). A failed or partial return is the same tail move, and its body says what failed (CD-D28). | The record already has the shape. Adding fields would make a second way to say the same thing (axiom 2). The pack states in this design now map onto these tails. | 
          CD-D33. Until the guardian is built, who runs the checks? (was N33; Matthew, batch 5) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | The basic checker we're already using. | It works today, and the guardian (CD-D30) comes later. | 
          CD-D34. Which template version does a pack get checked against? (was N7; Matthew, batch 5) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | The version it was made against. In time the kernel becomes static and updates only from well-tested drafts, but that isn't important for now. | Correct work isn't refused because the rules changed partway through. | 
          CD-D35. Is the work book a book inside the library? (was N8; Matthew: "Yes it is.") · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Yes. It has its own address, with the same writer and the same chain. | One history (axiom 2). | 
          CD-D36. Pack states mapped to tails (was N34; Matthew, batch 6: "Yes I agree write it up") · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Draft = draft. Ready and Assigned are both pack: the assignment is an entry on the counter. The claim moves it pack → open (Working). Then return, review, and bare for closed. | It matches the wf order already on record and adds no new tails. | 
          CD-D37. Does the template book ever finish? (was N9; Matthew, batch 6) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | No. It's a self-improving set of templates (commands, forms, information, specs and so on) that the compute navigates and retrieves from so the model can do its work. This refines CD-D6's "seated once finished" (see N35). v17: This describes the book after its first seat. The first seat is still t744u's condition, with Prima's N9 as the test of "finished" (C10). | How the shop works keeps improving, so its instructions never stop improving either. | 
          CD-D38. What is a template? (was N10; Matthew, batch 6) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | It works like how a pack is built: how the work should go, what information the model fills in, what it may and may not edit, and how to find the references it needs that are already in the kernel. It holds instructions, not screens. | The model gets everything it needs to act, and nothing it may change by mistake. | 
          CD-D39. How does work move on a page? (was N11; Matthew, batch 6) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Face 01 sets the goals and MVP, and face 04 says why. Face 05 is where the work is done, as a counter starting at 05.01 and counting up with each pass. A pack is built at 05.01, a worker runs it, finishes the work, and writes a return saying what it did and why. The lead reviews and closes the pack, and when the MVP is met, marks face 01 complete. If more passes are needed, the record shows 05.01, 05.02 and so on. v17: Prime (the lead) closes, and a sub-lead never does (C11). Marking face 01 complete is an edit of an editable field, or a recorded state, with a tracked history (CD-D57). Face 05 is seated as the best version of the pack. We climb 05.CC, and if the scope grows, the next counters are built from that seat. The old seat stays in the line (axiom 6; R22–R24; C13). | The page's history is its run of passes, so "past runs" are just the earlier counters. No separate list is needed. | 
          CD-D40. Does a model see addresses? (was N12; Matthew, batch 6) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | No. The model gets only the content. Addresses are protected from models: they work mainly from titles, and the SeqAddr is never exposed to them. v17: Narrowed by CD-D51: a worker sees only the book it's assigned to. What a lead may see is decided later. | The address is the shop's internal map. Keeping it from models stops them writing to the wrong place or going around the clerk. | 
          CD-D41. When is the template book first seated? (was N35; Matthew, batch 7) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Not a concern for now. We just need to start building it. | The building comes first, and seating can wait. | 
          CD-D42. How does a model cite a page? (was N36; Matthew, batch 7) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | By page number and title. | That's enough to point at a page without exposing the full address (CD-D40). | 
          CD-D43. Who may see addresses? (was N37; Matthew, batch 7) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | It depends on authority level. An average user would never see one, and power users can likely inspect them. v17: Narrowed by CD-D51. | Most people need only the content. Those trusted with more can look underneath. | 
          CD-D44. Who sees what in the WMS? (was N13 and sign-in Q5; Matthew, batch 7) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | That's the WMS we're making. Every employee of a workshop has a level of access, and sign-in records who they are and what authority they have. It's basically an honor system for now, and security comes later. | The critical path comes first, so access levels exist now and enforcement is added later. | 
          CD-D45. Is "templates" in the address or the title? (was N15; Matthew, batch 7) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Already solved. | No further design needed here. | 
          CD-D46. Human authority levels (was N38; Matthew, batch 8: "for humans that is good, we need it for models as well") · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | The levels for people are user, power user, lead and director, each given at sign-in on the registry (face 00 since v17, CD-D53). Models need levels too (see N39). | Every workshop employee has a level of access (CD-D44), and that includes models. | 
          CD-D47. Is there a GitHub mirror? (was sign-in Q6; Matthew, batch 8) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | No. There is no mirror on GitHub, and sign-in isn't hosted on GitHub. It runs locally on Matthew's PC first, then on a VPS once it works (CD-D11). v17: Overruled by CD-D56: the GitHub mirror is kept. | My mirror was a leftover from the GitHub-as-stand-in plan. The drawing no longer shows it. | 
          CD-D48. Later wf changes (was sign-in Q8; Matthew, batch 8) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Not Claude's concern right now. | wf changes are Prima's lane (CD-D29). | 
          CD-D49. Secret scan (was sign-in Q9; Matthew, batch 8) · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | That's the guardian's job, added later (CD-D30). v17: One read-only secret check is built before the clerk's first write (CD-D54). | Checking before a write is approved is exactly what the guardian is for. | 
          CD-D50. Model authority levels (was N39; Matthew: "Yes, those four") · source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded) | Worker runs a pass on 05.NN and files its return. Checker reviews returns, never its own. Sub-lead checks and runs a group of workers under a lead. Lead builds packs, assigns, reviews and closes. Each model gets one level at sign-in, recorded on the registry (face 00 since v17, CD-D53). No model gets the director level. v17: A proxy entry (CD-D3) carries Prima's own lead level, the "typed by Prima as proxy" mark and Matthew's message id. A proxy never makes a new director act beyond what that message grants (C15). Registration is on face 00, not page 0010 (CD-D53). | These match the jobs models already do. Granting authority stays with Matthew (axiom 1). | 
          CD-D51. Addresses (was C2; narrows CD-D40, CD-D43) · source: widget t765s3441, Dec 1 2026, 12:03 PM CST (1:03 PM EST) | "It depends on the authority a model has. A worker should never have access to anything more then the book they are assigned to." A worker sees only the book it's assigned to. What a lead may see, and whether that stays a compute or guardian layer that's never exposed, is decided later. The clerk keeps full addresses inside, and pins pulled content to an exact entry (seq and hash). Today's wf still uses full addresses until the clerk takes over (CD-D4). | A worker needs its own book and nothing more. Keeping the full map inside the clerk keeps every cite exact. | 
          CD-D52. Registration during construction (was C3; narrows CD-D15) · source: widget t765s3441, Dec 1 2026, 12:03 PM CST (1:03 PM EST) | "during constrction lead has authority to do it." During construction, the lead (Prima) may register. Later, an automated compute process will procure more workers if needed. This updates sign-in Q4 for the construction period. | It keeps the shop moving now, while workers are added by hand. | 
          CD-D53. The registry (was C4; overrules CD-D13 and CD-D22, and the book half of CD-D17) · source: widget t765s3441, Dec 1 2026, 12:03 PM CST (1:03 PM EST) | "ignore it has 50 questions I might of wrote the wrong thing." There is no page 0010 registry. Face 00 stays the registry (R19, R25, R36). CD-D12's NN00 stays as the band's work register, not a second user registry. CD-D19 (revoke on the local desk, not the kernel desk) stays as a placement rule, pointed at face 00. | The registry already has a home in seated rulings, and a second one would drift (axiom 2). | 
          CD-D54. Secret check (was C7; refines CD-D49) · source: widget t765s3441, Dec 1 2026, 12:03 PM CST (1:03 PM EST) | Build one read-only secret check before the clerk's first write. The full scan stays the guardian's job, later (CD-D49). The sign-in Q9 pattern list is still needed. | A leaked key can't be taken back, so even the first write needs one check. | 
          CD-D55. Keys, close and exports (was C8; refines CD-D44) · source: widget t765s3441, Dec 1 2026, 12:03 PM CST (1:03 PM EST) | The key store is labelled "later" in the drawing. Close and publish-pack stay Prime-only, and stay in wf, until keys exist. Key hashes never go in an export. | Without keys, an honor-system name must not be able to close or publish. | 
          CD-D56. GitHub mirror (was C9; overrules CD-D47) · source: widget t765s3441, Dec 1 2026, 12:03 PM CST (1:03 PM EST) | The GitHub mirror is kept. Sign-in Q6 stands: a lead pulls a redacted export and commits it. The host holds no GitHub write key. Key hashes never go in that export. | A redacted copy others can read, with no write key on the host. | 
          CD-D57. Updating a page (was C12; refines CD-D39) · source: widget t765s3441, Dec 1 2026, 12:03 PM CST (1:03 PM EST) | "some fields lock some can be edited and we track the changes. Think Google docs for tracting a pages changes." Some fields lock, some can be edited, and every change is tracked, like Google Docs version history. Marking face 01 complete is an edit of an editable field, or a recorded state, with a tracked history. It isn't a silent overwrite, and it isn't an edit of a locked field.
Prima's reading of how this sits with R30, R32 and R34 (her reading, not a rewrite of those rulings):"Freeze" means the locked fields. R36 already splits face 00 into locked fields (address, title, page type, and any others named later), which never change, and open fields, which may.
Editable fields may change. Every change is tracked the Google Docs way, as already used for face 04 (R29): a log of changes plus snapshots. The current view is the latest, and old versions are never rewritten (axiom 6).
R32 already narrowed R30: what stays fixed is the address-title pairing and the page's existence, not the wording of a general page's faces. That still holds, now with per-field locks and a change history.
R34: system pages still freeze their locked fields once linked. Any open or editable fields on them track changes the same way.
 | If a page can't be updated, the page design breaks. Tracking keeps every change readable and recoverable. | 
          CD-D58. Cloud sign-in (was C14; narrows CD-D16) · source: widget t765s3441, Dec 1 2026, 12:03 PM CST (1:03 PM EST) | "We can setup it so when my computer is on we test the server there first. So make it so cloud can sign in." Cloud Groks must be able to sign in. The first server test runs on Matthew's PC when it's on. A VPS is still later (CD-D11), and nothing is bought yet.
Claude's design note: reach the PC through an outbound tunnel that runs only while testing, so no inbound port is opened. The tunnel is chosen at build time from free options. The name check (S1) and the read-only secret check (CD-D54) apply to every cloud request. | Cloud builders do most of the work, so the test has to include them. | 
    CD-D51 to CD-D58 are Matthew's Dec 1 rulings on the v16 review (widget t765s3441, Dec 1 2026, 12:03 PM CST (1:03 PM EST)). Where they differ from older rows, they win, and the older rows say so. CD-D1, CD-D3 and CD-D4 are Matthew's t741u at 5:40 PM EST: "your answers are good to me". N2 (which faces hold the assignment and sessions) is settled by CD-D8 and CD-D9: the assignment and runs go on 05.NN, sessions and notes on 06.NN. The times of Matthew's batch 1–8 answers weren't recorded.
    How the pieces fit (CD-D8, CD-D9, CD-D12, CD-D13, CD-D17, CD-D18)
    One band, read top to bottom
    The example is a dev band at 14NN. This layout is for new bands. Band 0400 is not retrofitted, because 0401 is already burned (C5).
        Page | Role | What sits on it | 
          face 00 | The registry (CD-D53; R19, R25, R36) | Who may work here: people and models, with their level. Key hashes never appear here (N1). | 
          1400 | Band sentinel | The band's entry, which opens the band. Also the band's registration: the builders working in this band (CD-D17). | 
          1401 | Band stage | Stage, goals, MVP and spec: "where everything is". Also the band's budget (CD-D20), once budgets are switched on (CD-D23). | 
          1402–1497 | Open slots | One piece of work per page. Its assignment and every run go on the pass counter 05.NN (CD-D9). Its sessions and notes go on 06.NN (CD-D8). | 
          1498 | Closing page | The project's close in this band. | 
          1499 | End sentinel | Activated when the open slots are used up. It bridges to the continuation in the next free hundred of the same band type: a dev band stays a dev band (CD-D18, CD-D21, CD-D26; DECISIONS-INDEX D58, seqAddr §7.1). | 
    v2 and v3 wrongly put the template book at "0000–0019". Under R17 that range is the static section of pages inside every book, not a book address. CD-D2 replaced it with a real book address, 00.00.02.
    Questions, each with a proposed answer
    Two open, from the sign-in rewrite
        Question | Proposed answer | Why | Prima's view | 
          S1. Should the clerk refuse a name that isn't registered, or is revoked, even under the honor system (CD-D44)? | Yes. The clerk refuses such a name at punch-in and at assign, and records every refusal as an entry. This is a name check against face 00 and the band's NN00 (CD-D53), not security against an attacker. | CD-D17 says a model needs access at both, and CD-D31 says a desk revoke blocks everything under it. That only means something if the clerk acts on it. | Prima's proposal, pending Matthew. | 
          S2. Where does the hourly backup copy go on Matthew's PC (CD-D11)? | A folder on a second drive, if WHITE01 has one. Otherwise a folder Matthew names, outside the clerk's own folder. Test one restore before trusting it (a restore writes a restore entry). Because the GitHub mirror is a redacted export (CD-D56), this backup is the only full copy. | A copy in the same folder is lost with that folder. A second drive costs nothing. | Prima's proposal, pending Matthew. | 
    CD-D1 to CD-D58 are answered. S1 and S2 are Prima's proposals, pending Matthew. They came from rewriting the sign-in drafts to match them (claude-build/signin-core-2026-11-30, rev 2, 37e2da7d).
    Prima's conditions (restored in v17)
    Conditions that dropped out of v16
      N1. Key hashes never appear in any export or in the registry view (face 00; Prima's wording named page 0010, which CD-D53 drops). They live only in the key store, once that store exists. This is now also a ruling (CD-D55, CD-D56).
      N3. When a check fails, the writer re-opens the claim for the same worker in the same step, unless Prime reassigns. A pack is never left in Working with nobody holding it.
      N6. When the guardian is built, "no write handle" is proved by types: the guardian gets a read-only store type, and only the writer can build a write handle. A test fails the build if the guardian uses the write type, and a checker reviews that boundary.
      N12. When a template says "pull page X", the clerk sends the content as of an exact entry (seq and hash) and keeps the address inside (CD-D51). Pulled content is still secret-checked (CD-D54). Sign-in Q5 still holds: a builder may see its own paths, machine names and git emails, but not other builders'. Matthew and Prima see them all.
    For Prima
    Items Matthew handed to Prima
      Auto-release in today's wf (CD-D29). When wf return is recorded, it should drop the claim and lock, as A1 does in the target design. Matthew wants Prima to help him solve it. Prima's own condition: pack it only when a builder can start it that day (catch 69). Until then, prompts tell workers to run wf release after wf return.
    Changes by version
    v1 to v17
      v1: added the checker, the guardian gate, worker returns on the same hand-in path, a legend and the host infrastructure. No line skips the clerk, and sign-in feeds the clerk (one writer).
      v2: folded in Prima's answers, approved at 5:40 PM EST, and added auto-release on return and questions N1–N7.
      v3:
          v1's line "The work book is now the template book" is withdrawn, as overruled by t743u. Two separate books are drawn instead.
          The template book feeds the clerk (forms) and the guardian (checks).
          The guardian is drawn as a module inside the clerk binary, next to the writer (CD-D1).
          Added the template's four parts (act, pull, fill, check) and the work-order view (t744u).
          The template book's location is moved back to open, as Matthew's call.
          Added questions N8–N13.
      v4: CD-D2 is decided: the template book is book 00.00.02, titled "templates", on the kernel desk. The wrong "0000–0019" answer is withdrawn, because that range is a section of pages inside a book, not a book address. N1 now proposes a desk book for the register. Added N14 (which faces hold which template parts) and N15 (title or address). Slot pages are still open.
      v5:
          N14 is ruled as CD-D7 (t746u): the guardian's checks sit on face 02, beside each field, and face 01 stays the page's meaning card.
          CD-D2 is confirmed at 6:34 PM EST, and CD-D1, CD-D3 and CD-D4 cite t741u.
          N2 now carries Prima's answer: assignment on 05.NN, sessions on 06.NN, no 09. The work-order view drops its placeholder note and shows that layout, with the return on its pass counter.
          Prima's view is added to each open question.
          Added N16–N18.
          Restored the "where the guardian sits" section, which dropped out of the page in v3 (v4's markdown copy still had it).
      v17: Matthew's Dec 1 rulings on the v16 review are folded in as CD-D51 to CD-D58:
          CD-D51: a worker sees only its own book.
          CD-D52: the lead may register during construction.
          CD-D53: no page 0010; face 00 is the registry.
          CD-D54: one read-only secret check comes first.
          CD-D55: keys later; close and publish-pack stay Prime-only in wf.
          CD-D56: the GitHub mirror is kept.
          CD-D57: locked and editable fields, with tracked changes.
          CD-D58: cloud builders can sign in.
        Rulings are renamed CD-D1 to CD-D58, and index cites read "DECISIONS-INDEX Dn". The band example is now dev 14NN, and band 0400 is not retrofitted. Also:
          Prime (the lead) closes.
          Face 05 is seated and climbs, and 09 is the page log.
          Proxy entries carry Prima's level.
          Titles are lowercase.
          t744u plus N9 is the first-seat condition.
          Prima's conditions N1, N3, N6 and N12 are restored.
          Sources for CD-D11 to CD-D50 are marked unconfirmed.
      v16: Added S1 (refuse an unregistered or revoked name) and S2 (where the backup copy goes), both raised by the sign-in rewrite.
      v15: The model levels are CD-D50 (worker, checker, sub-lead, lead). No questions are open.
      v14: Matthew's batch 8 answers are now CD-D46–CD-D49:
          CD-D46: human levels are set, and models need levels too.
          CD-D47: there's no GitHub mirror, so it's removed from the drawing.
          CD-D48: wf changes are not Claude's concern.
          CD-D49: the secret scan is the guardian's job, later.
        The only open item is N39, the model levels.
      v13: Matthew's batch 7 answers are now CD-D41–CD-D45:
          CD-D41: just start building the template book.
          CD-D42: models cite by page number and title.
          CD-D43: whether addresses are visible depends on authority level.
          CD-D44: the WMS gives every employee an access level through sign-in, on an honor system for now.
          CD-D45: already solved.
        Added N38. Sign-in Q6, Q8 and Q9 are listed as the last open items.
      v12: Matthew's batch 6 answers are now CD-D36–CD-D40:
          CD-D36: pack states map to the tails.
          CD-D37: the template book never finishes and keeps improving.
          CD-D38: a template covers how the work goes, what to fill in, what may and may not be edited, and where to find references.
          CD-D39: face 01 holds goals and the MVP, face 04 the why, and face 05 holds passes 05.01, 05.02 and so on. The lead marks face 01 complete when the MVP is met.
          CD-D40: models see content and titles, never addresses.
        The template section adds an "Edit" part. The work-order view now shows a page with its passes. Added N35–N37.
      v11: Matthew's batch 5 answers are now CD-D31–CD-D35:
          CD-D31: a desk revoke blocks the children under it.
          CD-D32: returns use the settled tails, so there are no new return fields.
          CD-D33: the basic checker runs the checks for now.
          CD-D34: a pack is checked against the template version it was made against.
          CD-D35: the work book is in the library.
        The pack states now show their counter tails (draft, pack, open, return, review, bare). Added N34. Sign-in Q7 (two writers) is withdrawn, because the clerk is the one writer (CD-D1).
      v10: Matthew's batch 4 answers are now CD-D26–CD-D30:
          CD-D26: move to the next ideal open hundred band.
          CD-D27: a builder is registered in the book and the band, and works on a 05.NN counter.
          CD-D28: on a failure, switch to hand-written work or report it. Finish what can be finished, and always file a return.
          CD-D29: wf auto-release goes to Prima.
          CD-D30: the guardian is a concept for now and is built later.
        Added a "For Prima" list and questions N31–N33. N9 now covers templates for every face, book type and band type.
      v9: Matthew's batch 3 answers are now CD-D21–CD-D25:
          CD-D21: a continuation goes to the next hundred band.
          CD-D22: every book, shelf and desk has a registry on 0010.
          CD-D23: budgets are planned now and switched on after the critical path works.
          CD-D24: we just need a template book, and where it's built doesn't matter yet.
          CD-D25: addresses are always lowercase.
        Added N29 and N30.
      v8: Matthew's batch 2 answers are now CD-D16–CD-D20:
          CD-D16: local only for now.
          CD-D17: builders are registered on the band's NN00 and the book's 0010, and need access at both.
          CD-D18: NN99 is the end sentinel that bridges to a continuation.
          CD-D19: the registry for revokes is on the local desk, not the kernel desk, because desk 00 holds locked work that is ready.
          CD-D20: the budget sits on NN01.
        The band table is updated. Added N25–N28. N28 flags that the template book can't sit on desk 00 until it is finished.
      v7: Matthew's batch 1 answers are now CD-D11–CD-D15:
          CD-D11: local on his PC first, a VPS later.
          CD-D12: band layout NN00–NN98.
          CD-D13: each book's registry on page 0010.
          CD-D14: one name.
          CD-D15: who registers and revokes, plus usage needs a budget.
        N1, N2 and N5 are closed. A band table is added, and the drawing's host label and backup box are updated. The example pack page moves from 4200 (now a band sentinel) to 1403. Added N19–N24.
      v6: Matthew agreed to N16, N17 and N18, which are now CD-D8 (face 06 counters hold the notes and the sessions, so more notes can be added), CD-D9 (runs are entries on the pass counter) and CD-D10 (the model sees each check beside its field). No new questions.


=== END FILE ===

=== FILE: 02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md ===

# Workshop Core Design v17

**Adopted as the design overview (t767u),** Tue Dec 1, 2026, 2:02 PM EST (1:02 PM CST). Matthew had already said, once reviewed, to apply it as the new Workshop design going forward (t765u).

This is the Workshop design overview going forward. It is **not seated**. It is not today's system: wf on GitHub stays the authority until the clerk takes over claim and return.

- **The drawing (verbatim HTML):** [`WORKSHOP-CORE-DESIGN-v17-2026-12-01.html`](WORKSHOP-CORE-DESIGN-v17-2026-12-01.html)
- **Review:** [`docs/plan/CORE-DESIGN-v17-REVIEW-2026-12-01.md`](../plan/CORE-DESIGN-v17-REVIEW-2026-12-01.md)
- **Earlier v4, kept for lineage:** [`WORKSHOP-CORE-DESIGN-2026-11-30.md`](WORKSHOP-CORE-DESIGN-2026-11-30.md) and [`WORKSHOP-CORE-DESIGN-v4-2026-11-30.html`](WORKSHOP-CORE-DESIGN-v4-2026-11-30.html)

Where this file's wording differs from a recorded ruling (Matthew's Dec 1 12:03 PM and 12:58 PM CST rulings, `DECISIONS-INDEX.md`, or the R-rulings), **the recorded ruling wins**.

A v18 from Claude is **not needed, per t767u**. In his words: "We are done updating... it's just an overview of our design."

Designer: Claude (design only, never code, t724u).

## Leftover wording in v17

These lines in the v17 file are behind the rulings. They do not change the rulings.

1. CD-D15 still says a new registration waits for Matthew's yes. The ruling is: during construction the lead (Prima) may register (t765s3441 / CD-D52).
2. The drawing and the move table still talk as if keys are in use. The ruling is: the full key store is later; a thin per-builder key comes first (only a hash is kept, never exported); cloud sign-in stays off until that thin key exists (t766s3450). This adjusts "key store later" for the cloud test only.
3. CD-D58 still has Claude's tunnel note in the ruling row. The ruling is: the tunnel is its own proposal (S3); Matthew picks the tool, free only, and no account is made without his yes (t766s3450).
4. The CD-D12 and CD-D21 row examples still use 12NN and "1299 bridges to 1300". The table already uses the dev band 14NN, and a continuation goes to the next free hundred of the same band type.
5. CD-D50 still says "Lead … closes". The ruling is: Prime (the lead) closes, and a sub-lead never closes.
6. N3 is in the conditions list but not in the move table: when a check fails, the writer re-opens the claim for the same worker, unless Prime reassigns.
7. A few review labels such as "(C5)" leaked into the design text, and CD-D57 says "her" for Prima. Say "Prima".
8. The user list lives in open fields on face 00 of the book's page 0000; NN00 stays the band's assignment list (Prima's wording for N-4; Matthew did not ask for a single list).
9. A worker never browses outside its assigned book. Anything it needs from the kernel or the template book arrives as content inside the form, pinned to an exact entry (Prima's wording for N-5).

S1 and S2 (refuse an unregistered or revoked name; where the backup copy goes) are still Prima's proposals, pending Matthew.


=== END FILE ===

=== FILE: 02-design/background/AGENTS.md ===

# Workshop

## Business Requirements

- Make the choices on hardware, software and design
- A persistant retrivable database storing Why's
- A why is the reason to do something, where a finished spec is a recipe and recipes can rot
- Intelligence bleeds so reliablity is important 
persistant storage system Give options
- must be checkable by a person 

## Technical Details
- Always build code cleanly, modular, and with proper architecture and seperation of concerns. 
- Fractal: Smallest to largest should be consistant. Always look at the source before making a different choice.
- Why: failure to record your decision is a recipes can rot. When we have the why rebuild is possible. 
- Record: Intelligence that doesn't take notes and review them is processes not recovered.  






## Fractal Design

- Our axioms is the design we start from What ideas need to be asked during work.
- view Axioms.md
- Axioms is the shape, seqaddr is the geometry


## Sequence Addressing

- view seqAddr.md to understand it's design
- Is the new form of a filetype we are going to be creating
- It's a multi faced file that can be stored in a database
- We need a reader to be able to view the difference faces and how it all links together. 

## Compute & Database

- **Compute:** The deterministic engine between the model, user, and storage. Handles addressing, retrieval, validation, permissions, and writes.
- **Database:** Persistent, retrievable storage of information, decisions, reasons, relationships, and history. Preserve the why, not just the finished result.
- **Design:** Books contain pages, pages contain faces, faces contain cards. Use SeqAddr to locate and connect them. Inherit governing rules rather than duplicating them.
- **Authority:** People authorize, models reason and propose, compute validates and executes. Models do not directly modify canonical records.
- **Integrity:** Preserve lineage and prior states. Changes must be traceable, recoverable, and resistant to incomplete writes or conflicting updates.
- **Retrieval:** Find information by address, title, card, or recorded connection. Return only the context needed, with its source and governing rules.
- **Technology:** Evaluate storage and compute options against reliability, speed, portability, and human inspection. Record why each choice was made.
- **Validation:** Build small, testable components. Verify each layer independently before composing larger systems.
## Kernel

- view kernel-design

## UI

Use NextJS to design the interface, clean and smooth design. 

=== END FILE ===

=== FILE: 02-design/background/Design.md ===

# Design

The system overview. It ties the other documents together; each rule is defined in exactly one of them.

| Document | Defines |
|---|---|
| `Axioms.md` | the nine axioms: the shape of the reasoning (faces in `axioms/`) |
| `seqAddr.md` | addresses, faces, cards, page layout, grammar: the geometry |
| `format.md` | the book file and the compute |
| `brands.md` | dictionary and word meanings |
| `drafting.md` | how a face is changed |
| `decisions.md` | every decision and its reason, numbered |
| `kernel-design.md` | the kernel's role and bootstrap (proposed) |
| `claude/readpath.md` | how a prompt becomes a pack (proposed) |
| `claude/kernel-notes.md` | what the old Librarian kernel answers (informs, does not govern) |
| `claude/labs/` | cold-model trials of the axioms |
| `claude/alignment-notes.md` | what is still open |

## What it is for

A persistent, retrievable store of **whys**. A why is the reason to do something. A finished spec is a recipe, and recipes rot. With the why, a rebuild is possible. Every part of the design serves four requirements (AGENTS.md):

| Requirement | How the design meets it |
|---|---|
| Store whys | Face 04 holds a `why:` for every card on 01 and 02 (C3). |
| Reliability: intelligence bleeds | Models never write from memory (drafting). Every change is an approved, appended log entry; nothing is edited in place. |
| Checkable by a person | Books are text: JSON Lines with Markdown faces. Meters and boards are visible. |
| Record | The log is the record. Decisions carry their reasons (`decisions.md`). |

## The parts

```
 users, models, agents
        |  read any face / submit proposals
        v
   +---------+        validates every proposal against
   | compute |  <---  seqAddr rules, page and card types,
   +---------+        drafting, 04 checks
        |  appends approved writes
        v
   book files (one per book, shelf, desk, kernel)
```

| Part | Language | Role |
|---|---|---|
| Core | Rust | address parser and validator, book reader and writer, tail rules |
| Compute | Rust | one per repository; owns every book; open reads; queued, approved writes |
| App | TypeScript, Next.js | the reader: shows faces and how they link; uses the core as WebAssembly |
| Agent clients | any | talk to the compute; never touch book files |

## The axioms

The axioms are the shape; seqAddr is the geometry. Each axiom gives the work one thing:

| Axiom | Gives |
|---|---|
| 1 Authority | who governs: a person grants, compute enforces, a model works within |
| 2 Fractal | a place to start, without wasting intelligence |
| 3 Leads | who is responsible for each part; every piece of work has a lead |
| 4 Why | the reason, kept with the choice |
| 5 Frame | the aim and its edges |
| 6 Lineage | the way to travel back to authority and forward to what depends |
| 7 Missing | what is not complete, marked instead of invented |
| 8 Connection | the paths that are legal |
| 9 Trial | a hostile pass before anything is promoted |

A cite (`axioms: 1.7.8`) attaches them to a card or page (decision E2). In labs on cold models, the packed one-line form changed what models did; the cite decides which axiom applies (`claude/labs/notes/summary.md`).

## Fractal

The same shapes repeat from the smallest level to the largest:

| Pattern | Book | Page | Face |
|---|---|---|---|
| Identity at `00` | page `0000` | face `00` | board `FF.00` |
| Continuation at `99` | page `9999` | band `PP99` | `FF.99` |
| Types with kernel rules | - | page types | card types |
| Word after it | title | title | card key |

Every container is a book, so the kernel, a desk and a shelf are stored exactly like a book.

## How work flows

1. **Read.** Anyone reads any face. Short addresses expand against the active book; inherited pages are found by the lookup book, shelf, desk, kernel. Proposed: a model is handed a pack built by the compute from the prompt, and nothing else (`claude/readpath.md`).
2. **Propose.** A writer submits one or more operations. Existing faces change only through drafting: copy, note, merge, promote.
3. **Validate.** The compute checks the address, the page and card types, the 04 rules and back-links. Hard failures are rejected with a reason; findings are recorded for review.
4. **Append.** Approved operations are appended to the book. Boards, contents, menus, ancestor paths and meters are derived from the log.
5. **Elevate.** Anything the compute cannot resolve goes to the user and is never guessed.

## Meaning

Words resolve through brands (`brands.md`): the user's own meanings, recorded on brand cards and found through each book's dictionary. Assumptions are stated back, and failed retrievals update the meters.

## Not yet decided

- Hardware.
- Client transport (HTTP, MCP, or both), fork reconciliation, snapshot policy (`format.md`).
- C1.4, C4, C5.4, C7, C8.7, C8.10 and section D (`claude/alignment-notes.md`).
- Open from the axioms (E8), and the proposals awaiting the Director (E9): the read path, the kernel bootstrap, and answers drawn from the old kernel.


=== END FILE ===

=== FILE: 02-design/background/ROADMAP-2026-11-18.md ===

# Workshop: roadmap and vision

state: plan for Matthew to review. Not a ruling. Nothing here is decided.

> **STALE in parts, marked Nov 30 2026 (Prima):** section 2 "Where we are now" is the Nov 18 state (test counts, in-flight pass) and is out of date. The target picture of how Workshop works is now drawn in `WORKSHOP-CORE-DESIGN-2026-11-30.md` (**proposal, not seated**). The vision in section 1 ("compute validates and executes") agrees with it. The stage list in section 3 has not been checked against it yet.
made: Wed 18 Nov 2026, 12:35 PM EST, by Prima.
asked for (t285u): "Then I want a expanding roadmap you are going to design for implementing and building all of workshop. I want to see your vision for it."
page: https://cursor.com/canvas/store-3a10e228-ac3e-4f90-a4d8-7c2dc077cbb3/0ea9fc43-705d-4b0b-8246-931a3c65f3f7
labels: EST = an estimate. "Prima's proposal" = new, not from Matthew's files. Ids (K8, S5, QD56, WF-T1) point to CORE-AND-TOOLS-SPEC.md, PLAN-2026-11-18-core-via-wf.md, QUESTIONS-FOR-DIRECTOR.md and WORKFLOW-TOOLS.md.

## 1. What Workshop is

Workshop is a place that keeps the reasons behind work, so the work can be checked and rebuilt. People decide. Models think and propose. One program (the compute) checks every change and writes it down. Everything lives in books, pages and faces, found by one address system (SeqAddr).

> A persistant retrivable database storing Why's. A why is the reason to do something, where a finished spec is a recipe and recipes can rot. Intelligence bleeds so reliablity is important. (docs/spec/AGENTS.md:6-8)

> People authorize, models reason and propose, compute validates and executes. Models do not directly modify canonical records. (docs/spec/AGENTS.md:42)

> the workshop design is for this workflow to be fully automated with compute doing status and prompting models to work. We use prompts between model and compute to run the work. (DIRECTOR-WORDS-t226u.md:9)

```mermaid
flowchart LR
  you["You (person): grant, rule, big issues"] -->|reads, answers| apps["Apps: the reader"]
  models["Models: Prime, builders, checker, observer"] -->|ask, propose| tools["Tools: propose, review, menu, ask, .seq"]
  models -->|one pass each| wf["WF process: draft > pack > open > return > review > closed"]
  apps --> compute{"Compute (the gate)"}
  tools --> compute
  wf -->|status, prompts| compute
  compute -->|the only writer| books[("Books: pages with faces, found by SeqAddr")]
```

Nobody writes a book directly. Every arrow ends at the compute first.

## 2. Where we are now

LOG: 324 core tests (#[test] in the 5 Rust crates); WF 82 tests at 8eb1fdb; WF ran 10 passes (6 passed, 4 fixed next pass); 66 open QD questions.

| Part | What works | What is missing |
|---|---|---|
| Core compute | One gate (/propose). Checks writer, rules, plain characters (R4), approvals (R2). Survives a crash mid-write. | A lost reply writes twice (being fixed today). No lock on the book files. No face 09, bound reviews, elevation, menus or journal. |
| SeqAddr | Grammar, book log, replay, tail rules, lookup to the kernel; seqaddr CLI. | Page index and chain hash. Folder per page, file per face (R26, R27). |
| Books and kernel | 5 books. Kernel book with 51 entries from the spec. A few faces seated after trial. | Most kernel faces still drafts; seating waits on door pages and open questions. |
| .seq file and Ask | Lossless one-page file (R3). Common questions by key words (R11). | Whole-book export (T11). |
| Reader app | Library, faces as tabs, links, history, words, draft and seat, work loop, queue. | No status strip, question inbox or day view. |
| WF kit | One page per piece, hash-checked log, checker and observer; built with itself. | No halted state. Hand merges and tool rebuilds. Not wired into the compute. |
| Bench | 11 measures, baseline from WF's 10 passes; branch `bench` created. | BENCH-01 and `wf bench` not built. |

In flight (12:24 PM EST): page 90.20.00.0001 "core: write once", pass 05.01 open with builder-b11.

## 3. The expanding roadmap

Each stage is a ring around the one before it. A stage starts only when the ring inside it holds.

| Stage | Goal | Size (EST) | Needs from Matthew |
|---|---|---|---|
| 0 Today | A change sent twice is written once; WF ready. | 4-6 passes | Done (t285u). Push OK later. |
| 1 WF for daily use | Fewer hand steps; the bench runs itself. | 4-6 | WF-T1, WF-T7, WF-T8 |
| 2 Lock the door | Only the compute can write the books. | 3-4 | K8, the machine account |
| 3 First proof | One edit, one review, one restart you can watch. | 6-8 | S5, K9, K11, Q-A |
| 4 Safe storage | Small files; a power cut loses nothing booked. | 8-12 | K5, K1, K2, C28 |
| 5 Talk through the compute | Bots message each other only through the compute, logged and chained. | 5-8 | K14, who may message whom |
| 6 The tools | Question desk, menus, copy check, journal. | 15-25 | K10, K6, K3, K12, K7 |
| 7 The apps | Run the day from the reader app, on your machine. | 12-20 | QD56, QD06 |
| 8 The whole Workshop | The compute runs the work; any project is a book of pages. | per project | Big issues only |
| 9 Celebration: our game | The team builds a game on Workshop pages, every bot giving input. | per game | You pick the game |

Stages 0-7 total about 57-89 passes (EST), at about 1-1.5 usage points a pass: several weeks of usage, not one.

### Stage 0. Today: write once, WF ready
- Built: delivery ids in the gate, passes 05.01-05.04 on 90.20.00.0001 (R37 item 2, K4); BENCH-01 if usage allows.
- Unlocks: fixes the one "fails today" hole; Part F test 9 can pass; first bench row on core work.
- Needs: Q1-Q3 answered (t285u); push OK later.

### Stage 1. WF for daily use
- Built: halted state in `wf status`; wf merges accepted work and rebuilds the pin at close; observer findings and questions always in the log; `wf bench` in Rust; the clearer reprint error from 05.10.
- Unlocks: later stages run on a tool that keeps its own record; fewer hand merges (6 last run).
- Needs: WF-T1 who merges; WF-T7 what the checker hands the lead; WF-T8 where the observer reports.

### Stage 2. Lock the door (K8 step 1)
- Built: a separate machine account owns books/; writer list moves out of books/; refuse, not cut; fsync.
- Unlocks: nothing can go around the gate (B1), so every later proof means something.
- Needs: K8; decision 3.

### Stage 3. First proof (Part F)
- Built: face 09 as a view; review tool (T5) bound to the exact version; base fingerprint (K11); start-up rebuild (B11); the 10 Part F tests.
- Unlocks: proof one model acts on another's review, nothing typed by hand. Codex: "the proof I'd want Matthew to be able to inspect for himself."
- Needs: S5, K9, K11, Q-A.

### Stage 4. Safe storage
- Built: recovery rule and power-cut test; move to small files (R26, R27); page index and chain hash (B5); five-step write (B6); locked face 00 fields (R36); start-up check (K5).
- Unlocks: the storage Matthew ruled for, on a proven base; Part F re-run on it.
- Needs: K5, K1, K2, C28.

### Stage 5. Talk through the compute
> I think we need a system like the grok bots ability to talk to each other for but we have the compute to do. So we keep the hold system honest from breaking or drifting. (Matthew, t288u)
- Goal: bots talk to each other only through the compute, so the whole system stays honest and does not drift.
- Built: every message is a log entry on a page, hash-chained like the WF log; nothing can be edited or lost; each message names sender, recipient and what it answers; bots read messages from the compute, never from each other directly. Prima's proposal: messages about a pass land on that page's log.
- Unlocks: today bots talk outside the record, and the WF bench found questions and observer findings lost in chat. After this, every word between bots can be checked by a person.
- Why here: needs the locked door (2) and safe storage (4); the tools (6) then use it.
- Needs: K14 (how a relayed instruction is recorded); who may message whom (a grant, axiom 1); QD56.
- Size: 5-8 passes (EST).

### Stage 6. The tools
- Built: elevation desk (T7), menus (T3), copy check (T6), journal and day view (T9), preflight (T8), retire and promote (T12), book export (T11), handbacks (B12). WF moves inside the compute: "Build it in rust because it's going to become part of the core." (t268u:5)
- Unlocks: models get short menus, not whole books; hard cases reach Matthew only when compute and a model cannot settle them.
- Needs: K10, K6, K3, K12, K7.

### Stage 7. The apps
- Built: the status strip (t259u 2.5), a question inbox, a day view, the bots' message log, the work board on the real compute; kernel faces seated through trial (R2); Workshop on Matthew's machine (t212u), workers calling the compute directly (WF-T3, later).
- Unlocks: Matthew no longer holds everything in mind; the page holds it.
- Needs: QD56, QD06, his review of the screens.

### Stage 8. The whole Workshop
- Built: the compute writes packs, prompts builders, hands returns to the checker, files the close (t226u:9, t259u 2.6); several models on one page (t262u); brands on every read. Prima's proposal: one desk per kind of work, all inheriting from the kernel.
- Unlocks: the driving-game example, about 50 pages, one per piece (t239u:10).
- Needs: big issues only (t245u:8).

### Stage 9. Celebration: we build a game together
> Let the team know when we succeed we'll build a game. They all get input. The more we grow the more fun we can have. (Matthew, t288u)

> Next week I'll share with you the ledger based game idea I have. (Matthew, t289u) It's also build on seqaddr. (Matthew, t290u)

- Goal: once Workshop succeeds, the whole team builds a game on Workshop pages, and every bot gives input.
- Built: a game book, one page per piece with its own passes; every bot adds ideas through the compute's message log (stage 5).
- Unlocks: a celebration, and a real test that Workshop can hold something people enjoy.
- Needs: Matthew picks the game and writes its concept on face 04. His ledger-based game idea comes next week (quoted above).

### How every stage is built and measured
1. One WF page per piece: face 01 has the goal and "done when"; face 04 the MVP and his responses.
2. Tester runs the pinned `wf check` and reads the diff; the builder never checks itself (axiom 9).
3. The observer watches Prime for drift, loops and stalls (`wf observe --record`).
4. Each stage ends with a hostile pass, then the page halts and Matthew gets a short report.
5. The bench scores each stage: first-try rate, passes per goal, checker catches, hand steps, questions, time and usage per pass.

Prima's proposal for the bar: first-try 60% or more (baseline 50%), every planted bad return caught, fresh-model readiness 5 of 5.

## 4. How the team runs it

| Role | Who | Does |
|---|---|---|
| Director (person) | Matthew | Grants, rulings, face 04 responses. Big issues only. |
| Prime (team lead) | Prima | Reads 04, 06, last pass; 06 note, draft, pack, sign off. |
| Builders | executor models | One pass each, own pass branch; return done, noticed, not done. |
| Checker | Tester | The lead's assistant; runs tests and reads the work; never the builder. |
| Observer | Observer bot | Watches the lead for drift, loops, stalls. Stops nothing. |
| Designer | Designer bot | Real design questions only; lays out samples. |

> The checker, is the assistant to the lead. The observer is to check that the lead isn't drifting from the goals and MVP. (DIRECTOR-WORDS-t263-T6.md:25-26)

Elevate path: builder marks need/blocked -> Prime tries with a better frame or authority -> Matthew via `wf elevate --to person`, four-part form.

> I should only need to be involved when it comes to the big issues. When a deliverable isn't possible under the current design. A conflict is found. (DIRECTOR-WORDS-t245u.md:8)

A fresh model joins: clone the workflow branch and build the pinned wf; read AGENTS.md, which points to AXIOMS.md and DESIGN.md; read the pass's AGENTS.md and PROMPT.md (hash-pinned; stop if they differ); run `wf status`; act only within its role in the AGENTS.md table.

## 5. Decisions for Matthew, in order

**D1 (WF-T1). Who merges accepted work?**
- Proposed: the tool merges at close, only accepted cards, after Prime signs; then rebuilds the pin. Nothing reaches main.
- Why: "Prime signs off the compute closes it" (t249u:6). Hand merging cost 6 merges and 6 rebuilds last run.
- Axioms: 1 pass; 3 pass; 9 pass.

**D2 (K8). Build order: lock the door, first proof on today's log, crash tests, then small files?**
- Proposed: yes (stages 2, 3, 4).
- Why: every proof needs a real gate; on a tested log a failure points at the new part.
- Axioms: 9 pass; 1 pass; 2 tension (face 09 view first, stored later).

**D3 (K8 step 1). May the compute get its own machine account?**
- Proposed: yes, on the box first; same setup on his machine in stage 7.
- Why: today any program can write the books; only machine permissions stop that.
- Axioms: 1 pass; 8 pass; 7 pass (nothing deleted).

**D4 (S5). Is face 09 a view first?**
- Proposed: yes; stored in stage 4, with a test that both give the same lines.
- Why: the proof runs now with no storage change; the test stops drift.
- Axioms: 6 pass; 2 tension; 9 pass.

**D5 (K9). After a crash, is an unfinished change set aside?**
- Proposed: set aside in a recovery folder, kept and listed; page shown as before; retry with the same delivery id.
- Why: nobody was told "booked"; delivery ids make the retry safe.
- Axioms: 1 pass; 7 pass; 6 tension.

## 6. What Workshop can be (a concept, not a promise)

> Yes, it's our fractal design. What I want to do is build a universal grammar that allows human and IA minds to be the best together. (Matthew, t291u)

This is the heart of it. SeqAddr's fractal pages are a shared grammar. The same shape repeats from a desk down to a card (axiom 2). A person reads face 04. A model reads face 01. The compute keeps the address and the log. All three work in one language, each in the form it handles best (axiom 3).

> The page is the what the compute sits in. person, model sit outside, sometimes multiple models can sit at this. (DIRECTOR-WORDS-t262u.md:7)

```mermaid
flowchart TB
  subgraph page["The page"]
    c(("compute"))
    c --- f1["01 agents"] & f2["02 schema"] & f3["03 menu"] & f4["04 your space"]
    c --- f5["05 passes"] & f6["06 prime notes"] & f7["07 labs"] & f8["08 connections"]
  end
  you["You (person)"] -.-> c
  prime["Prime (lead)"] -.-> c
  builders["Builders"] -.-> c
  checker["Checker + Observer"] -.-> c
```

A day with the finished Workshop:
1. Morning: the reader's status strip says 3 pages moving, 1 question for you. The page remembers, not you (t259u 2.5).
2. One question in four parts with a proposed answer; you say yes or write on face 04, kept as written.
3. You write "driving game" on face 04 of a new page; Prime breaks it into pages, one per piece (t239u:10).
4. The compute packs each pass and prompts a cheap builder; the checker tests; the observer watches the lead (t226u:9, t212u:8).
5. You type "ham"; Workshop looks up your meaning instead of guessing (brands.md:7).
6. The bots talk through the compute; you can read every word and none can be changed (t288u).
7. Evening: the day view lists every change with its why, each opening to its source (AGENTS.md:10).
8. Next week a fresh model reads face 01 and AGENTS.md and picks up exactly where today stopped.

> you should hand the jobs to the compute, It basically gives you a constand template that won't drift. Otherwises you will. (DIRECTOR-WORDS-t227u.md:5)

## Update t305u (Wed 18 Nov 2026, 2:05 PM EST, by Prima)

state: plan for Matthew to review. Only the lines marked "Ruling" are his decisions. Everything else is Prima's proposal.
asked for (t305u): "Any where this conflicts let me know but this should help you fill in our roadmap and goals for workshop." (docs/review/DIRECTOR-WORDS-t305u.md)
sources: Codex's draft, verbatim (docs/review/CODEX-MANAGER-DRAFT-t304u.md); Prima's review (docs/review/PRIMA-REVIEW-MANAGER-DRAFT-t304u.md); Director words t306u, t306s1163, t307u (docs/review/).
note: the box clock runs one hour behind EST. Times here are EST.

### U1. The five levels (from Codex's draft, Matthew's words)

| Level | Plain meaning | Driving-game example |
|---|---|---|
| Desk | A specialized workshop. People and models sit there together. | Game Dev |
| Shelf | A department. Similar projects repeat here. | Driving Games |
| Book | One project, with all its details. | Dirt Circuit |
| Page | The car and its full file: one piece of the project. | Steering |
| Work order | One pass on a page, written 05.NN. | 05.01 Limit steering angle |

> a workorder is the 05.NN Where the car represents the full details of the car and the owner. (CODEX-MANAGER-DRAFT-t304u.md, "Matthew's direction")

These are the same four SeqAddr levels we already have (desk, shelf, book, page: docs/spec/seqAddr.md:18-21), plus the 05.NN pass.

### U2. What passes down (Matthew's rulings, t306u, t306s1163, t307u)

**Ruling t306u.** "Book inherits from the shelf.  The shelf inherits from the desk.  The desk inherits from the kernel."
- The chain: kernel > desk > shelf > book.
- How to work passes down this chain: checks, templates, roles, rules.
- This matches the lookup order SeqAddr already has: book, then shelf, then desk, then kernel; first match wins (docs/spec/seqAddr.md:99-104).

**Ruling t306s1163.** "Other books' decisions start as defaults the new book can change"
- A decision made by another book on the same shelf (like ±30°) seeds a new book's starting default.
- The new book may keep it or change it.
- A change is logged with its why (axiom 4).
- This replaces Prima's earlier proposal (review section 4: "reference only").

**Ruling t307u.** "This is where a book needs it's 0000-0009 as a way for localization modification."
- A book's ids 0000-0009 are where it writes its local changes.
- That covers both kinds of default: what came down the chain, and what was seeded from sibling books.
- Each change sits there with its why.

What the repo already says about 0000-0009 (for the design question below):
- 0000 is the book's own identity page (its door): docs/spec/seqAddr.md:219; ruling R10 (DIRECTOR-RULINGS.md).
- 0001-0009 are "special reserved pages": seqAddr.md:220.
- Ruling R7: a local override is its own page in 0001-0009, and states what it changes, why it is there, why it is needed, and what it should achieve (DIRECTOR-RULINGS.md:31-32). The four statements have no fixed fields yet (seqpage.md:96, S10).
- seqAddr.md:228: "A page in 0001-0099 that exists in a book is a local override of the inherited environment."
- Ruling R21: no override pages while we build the Workshop app itself; they are for child desks later (DIRECTOR-RULINGS.md:82-84).
- Question Q30 asked how to split the pages below 0100. Option A was "0000-0009" as one section; the working path chose option C (0000 door, 0001-0009 overrides) and is still waiting for him (QUESTIONS-FOR-DIRECTOR.md:157-160).

Still open (see conflicts C9 and C10):
- The exact shape of the local-change area: one page per change, or one list page; and whether 0000 is part of it.
- Whether a shelf or desk can lock a rule so a book cannot change it.

### U3. The roles (from the draft)

| Draft name | Who today | Does |
|---|---|---|
| Shop Manager (the person) | Matthew | Owns the page's outcome. Makes the decisions above what he handed down. |
| Floor Manager (the lead model) | Prime (Prima on this work, t254u) | Runs the page's work, prepares the passes, tracks handoffs, brings him decisions with a proposal and its why. |
| Work order assignee | the builder who claimed the pass, then the checker | Owes the next move on one 05.NN. This changes as the pass moves draft > pack > open > return > review > closed. |

Prima's proposal: keep "Prime" as the name in the tools, with "Floor Manager" as a side label in the portal. See conflict C2.

### U4. Two boards

1. **The book board.** One card per page. Each card shows the page's name and address, its person and lead model, what is moving, and the next decision.
2. **The page board.** Open a page card and you see its own board of 05.NN work orders, one card each. This is today's `wf status` BOARD. The older spec calls it the 05.00 board (docs/spec/decisions.md:186-193; workflow-loop.003.md:160), but ruling R9 says faces have no 00 (DIRECTOR-RULINGS.md, R9), so the board is a printed view with no address of its own.

Both boards are printed from the logs. Nobody edits a board directly (kit/docs/DESIGN.md:32-38).

### U5. Nothing is thrown away

- A work order never disappears. The log only grows, and is hash-checked (`wf verify`).
- From a finished work order, a person and a model can write a short lesson.
- A lesson holds four things: the lesson, its why, where it applies, and an xlink (a link back) to the work order.
- A lesson only points. The work order stays the record (axiom 8).
- A lesson becomes shelf guidance only after it is tried on another book (axiom 9).

### U6. The first desk trial, mapped to stages

| Step | What happens | Real or fixture | Stage |
|---|---|---|---|
| 1 Oversee the book | From the book board, Matthew sees what needs him, what is moving, and what passed. Opening a page shows the work order behind each answer. | Real: pages 90.10, 90.20, 90.30. 90.20.00.0001 "core: write once" is the full story (5 passes, one failed and fixed, 13 choices waiting on K4). | 1 |
| 2 Think together at the desk | Matthew and a model open one finished work order and write the lesson it taught, with its why and xlink. | Real: a closed pass on 90.20.00.0001 (for example 05.04, which failed, and 05.05, which fixed it). The lesson is a hand-written file until there is a lesson record. | 1 (by hand); lesson record in 6 |
| 3 Try it on another book on the same shelf | A fresh model gets a new book's goal and the lesson. It says what it keeps, what it changes, and what it would open if unsure. Under t306s1163, the other book's choices arrive as defaults it may change, with the change logged in the new book's 0000-0009 (t307u). | Fixture: a made-up second book on the same shelf. Its ids are labels, not checked addresses (ruling Q-SA). | 1 (fixture); real books in 8 |

Done when (Prima's proposal): Matthew answers step 1's three questions from the board alone; step 2 produces one lesson with a working xlink; in step 3 the fresh model keeps the checks, treats ±30° as a default it may change, and logs its why.

### U7. Where the portal and `wf board` go

- **Stage 1 adds:** a read-only `wf board`. It prints the book board (one card per page) and each page's 05.NN board from the logs. It writes nothing and adds no new record. Trial steps 1 and 2 run on it.
- **Stage 7 adds:** the body-shop portal (Prima's portal Page, "Workshop portal: lessons from body shop software"). You log in, see both boards, and assign or move work. Every assign or move is a command to the compute, written in the log. A drag that only changes the screen is not allowed.
- **Why stage 7 for assign and move:** they need the locked door (stage 2), so nothing writes around the compute, and the message log (stage 5), so model-to-model handoffs are recorded.
- **Stage 8 adds:** real desks, shelves and books with checked addresses; inheritance down the chain; seeded defaults; local changes in 0000-0009; lessons promoted to shelf guidance after a trial.

### U8. Conflicts to settle

Each conflict: what clashes, the sources, a proposed fix, and a question for Matthew in four parts (question, proposed answer, why, axioms check) where only he can decide. None of this is a ruling.

**C1. Cards per pass, or cards per page?**
- What clashes: Matthew's earlier words had each 05.NN as a card on the board (t296u, quoted on the portal Page section 1; memory 2026-11-18; the spec's 05.00 board, workflow-loop.003.md:160). Codex's draft puts one card per page at book level ("kanban styled view of pages", CODEX-MANAGER-DRAFT-t304u.md).
- Proposed fix: both. Book board = one card per page; page board = one card per 05.NN (U4). His later words in the draft also settle the portal Page's Q1: the page is the car, the 05.NN is the work order.
- Question for Matthew: Is it right that the book shows a card per page, and opening a page shows a card per work order?
  - Proposed answer: yes.
  - Why: a page card shows where a whole piece stands; the work-order cards show each step. Both come from the same log, so they cannot disagree.
  - Axioms check: 2 pass (same board shape at both levels); 8 pass (cards point to the log, the log governs); 6 pass (nothing is rewritten).

**C2. "Floor Manager" or "Prime", and is the lead per page or per desk?**
- What clashes: the draft names the lead model "Floor Manager", one per page (CODEX-MANAGER-DRAFT-t304u.md, "What the manager sees"). The tools and rulings say "Prime" (t254u; DESIGN.md:42), kept per page on face 00 (DESIGN.md:21). Matthew's t297u words (portal Page section 1) say a model can "lead on a desk".
- Proposed fix: keep "Prime" in the tools, show "Floor Manager" as a side label.
- Question for Matthew: Is there one lead model per page, or one per desk?
  - Proposed answer: one Prime per page, on face 00. A desk can have its own Prime too, for desk-level work, and it may be the same model.
  - Why: face 00 already records the page's current and past Primes, so the history of who decided stays exact.
  - Axioms check: 3 pass (a named lead on every piece); 6 pass (past leads kept); 1 pass (a lead is not authority; you still hold it).

**C3. May the lead model assign work?**
- What clashes: the draft's Floor Manager "prepares assignments". The portal Page (Q2) has Matthew assigning models from the portal. In wf today Prime drafts and packs, and builders claim a pass themselves: first claim wins (DESIGN.md:43, :57). Matthew said Prima may "assign a review bot" (DIRECTOR-WORDS-t223u.md:12).
- Proposed fix: add an "assign" step later, written in the log like a claim. Until then, claim stays as it is.
- Question for Matthew: May Prime assign a named model to a pass on its own page, without asking you each time?
  - Proposed answer: yes, inside the grant you gave. Changing Prime or widening the grant stays with you. Every assignment is a log entry.
  - Why: a floor manager hands out jobs. Asking you each time would put you back in the middle of every small step (t245u:8).
  - Axioms check: 1 pass (authority stays granted, compute enforces it); 3 pass (model leads the handout, person leads the grant); 9 pass (the checker is still never the builder).

**C4. "The page is what the compute sits in" and the portal**
- What clashes: Matthew ruled that the compute sits in the page, and the person and models sit outside it (DIRECTOR-WORDS-t262u.md:5-7; DESIGN.md:11-13). A portal where people drag cards could look like a second way in.
- Proposed fix: the portal is a window, not a door. It only shows what the compute prints, and every action is a request to the compute. No question needed; this follows his ruling.

**C5. Face 07 labs is not built**
- What clashes: the trial and the lesson tests are lab work. Face 07 is meant for labs (t245u:5), but wf v0 has no face 07 (DESIGN.md:28), and SeqAddr marks 07 reserved (t243u Prima's note).
- Proposed fix: for the first trial, keep the work by hand in docs/trial/, linked from face 08. Build face 07 in stage 6, with the tools.
- Question for Matthew: May the first desk trial run before face 07 exists, with its notes kept by hand and linked from face 08?
  - Proposed answer: yes, marked as a stand-in.
  - Why: it lets us test the idea now. When face 07 is built, the notes move in with a link back.
  - Axioms check: 7 pass (the gap is marked, not hidden); 8 pass (linked both ways); 9 pass (the trial still happens).

**C6. Page ids are labels, but levels need real addresses**
- What clashes: wf v0 page ids are temporary labels, not checked SeqAddr (ruling Q-SA; DESIGN.md:15-16; PLAN-2026-11-18-core-via-wf.md:45). The draft's desk, shelf and book levels, the inheritance chain (t306u) and the 0000-0009 area (t307u) all need real addresses.
- Proposed fix: stage 1 boards group pages by their label prefix and say "label, not checked". Real addresses arrive with seqaddr-core (stage 4 storage, stage 8 levels).
- Question for Matthew: For trial step 3, may the fixture second book use a SeqAddr-shaped label (a sibling of 90.20) that is not checked yet?
  - Proposed answer: yes, marked "fixture" and "label".
  - Why: the trial tests the idea of a shelf, not the address checker. Marking it stops anyone treating it as real.
  - Axioms check: 7 pass (unchecked is marked); 1 pass (Q-SA kept); 9 tension (the address part is not tested until stage 8).

**C7. Keeping records, archives and axiom 6**
- What clashes: the draft says the retention policy is open and mentions moving old work to an archive ("seven-year example"). Matthew: "The workorder never disappears." Axiom 6: the past is not rewritten (AXIOMS.md:25). No retention rule exists.
- Proposed fix: never delete. An archive may move a record to slower storage only if it keeps its identity, its hash, and a working xlink.
- Question for Matthew: Is it right that a work order is never deleted, only moved, with its address and hash kept?
  - Proposed answer: yes.
  - Why: a lesson's xlink must always open. A deleted source would leave a lesson with no evidence.
  - Axioms check: 6 pass (the line is kept); 8 pass (links still open); 7 pass (nothing quietly goes missing).

**C8. Inheritance: Prima's proposal and Codex's step 3 are now out of date**
- What clashes: Prima's review proposed that a new book inherits how to work only, and that other books' decisions are reference only (PRIMA-REVIEW-MANAGER-DRAFT-t304u.md:47-51). Codex's step 3 says to treat ±30° as evidence and make a fresh choice. Ruling t306s1163 says other books' decisions start as defaults the new book can change.
- Fix: done. The ruling governs. Prima's section 4 stays as written (axiom 6) and is marked superseded here. Trial step 3 now checks that ±30° arrives as a changeable default (U6).
- A design gap the ruling leaves (Prima's to work out, then bring to him): sibling books are not in the lookup chain (seqAddr.md:101). So seeding needs its own written link from the new book to the book the default came from (axiom 8), not a silent copy (axiom 2).
- Question for Matthew: If two books on the shelf chose differently (say ±30° and ±25°), which one seeds the new book?
  - Proposed answer: none is picked silently. The new book shows both, each with its why and link, and its Prime proposes one; the choice is logged in 0000-0009.
  - Why: picking "the latest" or "the first" would hide a real choice.
  - Axioms check: 1 pass (the choice is made by someone with authority, not by the tool); 4 pass (each default arrives with its why); 8 pass (linked to its source).

**C9. Can a shelf or desk lock a rule?**
- What clashes: t306u sets the chain, and t306s1163 lets a book change sibling defaults, but neither says whether a desk or shelf can forbid a change. Axiom 2 says a change that contradicts the parent needs a named override approved by the authority above (AXIOMS.md:17). SeqAddr already has "owner: kernel-only" for types (seqAddr.md:193). R21 pauses overrides during this build.
- Question for Matthew: May a desk or shelf mark a rule as locked, so a book cannot change it?
  - Proposed answer: yes. Most rules stay changeable. A locked rule can only change with the approval of whoever holds that desk or shelf, written as a named override.
  - Why: some rules must hold everywhere (the axioms, the write gate). Others are just good starting points.
  - Axioms check: 2 pass (a named override approved from above); 1 pass (authority above decides); 6 pass (the override links back to who approved it).

**C10. The shape of the 0000-0009 local-change area**
- What clashes: t307u names 0000-0009. Ruling R10 makes 0000 the book's own door page, and R7 puts overrides in 0001-0009 (DIRECTOR-RULINGS.md:31-32). Q30 is still open on whether 0000-0009 is one section (option A) or door plus overrides (option C) (QUESTIONS-FOR-DIRECTOR.md:157-160). R7 also says overrides can target behaviour (0020-0049) and structure (0050-0099). One page per change would allow only nine changes per book.
- Proposed fix: a design pass with Designer before anything is built; then a four-part question to Matthew.
- Question for Matthew: How should a book hold its local changes in 0000-0009?
  - Proposed answer: 0000 stays the door and lists that local changes exist. Each of 0001-0009 holds one topic (for example 0001 for changes to inherited defaults) as a list of changes, each in R7's four statements: what it changes, why, why it is needed, what it should achieve.
  - Why: nine single-change pages would run out fast; a list per topic keeps every change in one known place.
  - Axioms check: 2 pass (only the difference is written); 4 pass (each change carries its why); 6 pass (each change is a new log line, never an edit); 7 tension (Q30 and S10 are still open).

**C11. Portal columns differ from WF steps**
- What clashes: the portal Page sketch uses columns Packed, Claimed, Returned, Checked, Signed off, Closed. WF and the draft use draft > pack > open > return > review > closed (DESIGN.md section 5).
- Proposed fix: use the WF steps. Update the portal Page sketch later. No question needed.

**C12. Who turns a lesson into shelf guidance?**
- What clashes: the draft wants a lesson tested on another project first, but no one is named to approve it (Prima's review, question B). No lesson record exists yet.
- Question for Matthew: Who may promote a lesson to shelf guidance?
  - Proposed answer: the shelf's Prime proposes it after one trial on another book; you approve it.
  - Why: shelf guidance becomes a default for every new book (t306s1163), so it carries weight.
  - Axioms check: 9 pass (a trial first); 1 pass (you approve); 8 pass (it links to its source work order).

Also still open from Prima's review: the xlink format (question E). Proposed: page id + log entry number + entry hash.

## Update t309u: instruction guard (Wed 18 Nov 2026, about 2:30 PM EST, by Prima)

Full design: docs/design/INSTRUCTION-GUARD-t309u.md. Sources: DIRECTOR-WORDS-t309u.md, t310u, t311u, t312u.

**Ruling (t310u, t311u, t312u).** Every instruction a model reads must pass three tests: does it break an axiom, what is its why, where is its authority. A failed test is an automatic flag: the model does not follow that line and raises it (Prime, then the person), logged, "So an observer can check."

**Ruling (t312u).** The core is the kernel and must be secure: models ask it to act and cannot change it, its code, its log or its rules.

Today's gap: every model on this box runs as the same user that owns the wf source, the page logs and the pinned binary. The hash chain only finds an edit afterwards.

Where the pieces go (Prima's proposal):
- **Stage 1:** a `wf audit` that lists each instruction line with its why, ref and axioms (the tool checks they exist; the checker judges them), a planted-trap test, the rule in AGENTS.md with its own why; then pinning instruction files and the person's sign-off on any change to them.
- **Stage 2:** the kernel gets its own machine account for books/, pages/ and the pinned binaries (extends decision D3).
- **Stages 2-3:** a narrow request door to the kernel; binaries built and pinned by the person.
- **Stages 4-5:** append-only logs open to observers; an observer that checks from outside; outside text always marked as data.
- **Stage 6:** the full scan and the three tests as a compute tool.

Open questions G1-G7 are in the design file, in four-part form. Lock and hash are a backup layer only. Judging a why is model judgment, not proof, so the layers back each other up.

## Versioned note v1 (2026-11-19, 1:55 PM EST, Designer): stage 1 replaced by the stage plan (t424)

Added by Designer at Prima's request. Nothing above is deleted or changed (Axioms.md:23).
Lock check: no open pass pins this file (no wf page under wf-run-gh pages/ names it), and
the file has no owner or lock rule. t381u.md:8 does not stop this note.

Matthew's words (docs/review/DIRECTOR-WORDS-t424.md, f2b11ea), quoted exactly:
- :14 "Replace the old stage 1 list with this plan"
- :12 "Security waits until the whole build is done"

1. Stage 1 is now docs/design/STAGE-PLAN-90.50.10.md (v3, 5a8b1e3, section 11), band
   90.50.10.0400-0499, door 0400. These old stage 1 lines are superseded, kept as history:
   - :55, the stage 1 row's goal "the bench runs itself", size "4-6" and needs "WF-T1,
     WF-T7, WF-T8". The stage name "WF for daily use" stays. New size: 10/18/28 passes
     plus 0403 (plan 11.3).
   - :73-75, the stage 1 "Built", "Unlocks" and "Needs" lines. Of the old list, halted
     state, observer findings and merge on return are already in wf (plan section 8, Q5);
     the reprint error is left to returns' overflow.
   - :411, the instruction guard's stage 1 items (Prima's proposal). They are security
     work; see 3.
2. `wf bench` moves to stage 6, "The tools" (:60, :101-104). Why: a bench reads WF's logs,
   and stage 6 is where "WF moves inside the compute" (:101; t268u:5), so it is built once,
   on the log it will keep reading. t402u.md:3 puts measuring after the loop is automated.
   Until then the stage scores in :131 are taken by hand, as BENCH-01 was (:44, :68). This
   stage pick is Designer's judgment from the roadmap, not Matthew's words; his words do
   not mention bench.
3. Security is parked after the whole build (t424.md:12; t402u.md:3 "We can't secure
   until it's finished."). The whole build ends with stage 8, "The whole Workshop" (:62,
   :111); stage 9 is the celebration (:63). Parked: the packs-head check in `wf intake`
   (was plan page 0410, never made; 0410 stays unused) and the stage 1 guard items (:411).
   They get an address in the band that work uses then.
   Open, asked as Q7 in the plan (11.10): whether t424.md:12 also moves stage 2 "Lock the
   door" (:56, :77-80) and the guard's stage 2-6 items (:412-415). Until he answers, this
   note moves neither.

## Versioned note v2 (2026-11-19, 2:03 PM EST, Designer): stage 1 plan now v4 (t425u)

Stage 1's plan is now docs/design/STAGE-PLAN-90.50.10.md v4 (5389d13, section 12), after
t425u (DIRECTOR-WORDS-t425u.md:3): "Correction, each page should be linked to the test
lab for it." Every work page links to one band test lab, 90.50.10.0497 (plan Q9 open).
New stage 1 size: 17/25/42 passes plus 0403 (was 10/18/28 in note v1). Points 2 and 3 of
note v1 (bench to stage 6; security parked after stage 8) are unchanged.

## Versioned note v3 (2026-11-19, 2:13 PM EST, Designer): stage 2 parked, lab band (t432)

Matthew's words (docs/review/DIRECTOR-WORDS-t432.md, 0638c56), quoted exactly:
- :5 "Yes, stage 2 waits until the build is done too"
- :16 "The labs should be a separate page in it's own band.  we might have 10 stage bands
  but only need 30 labs for all of it.  We want those labs to be reusable.  So a seperate
  band for storing them makes sense to me."

1. Stage 2, "Lock the door" (:56, :77-80), is parked with security until the build is
   done (t432.md:5; t424.md:12). Nothing above is deleted. The instruction guard's stage
   2-6 items (:412-415) are security work and wait under t424.md:12. Stages that need a
   locked door (stage 3, :79, :84; stage 5, :97) are plan question Q13 (proposed: they go
   ahead, every proof marked "door open: not proof" until stage 2 lands).
2. Labs live in their own band, reusable by every stage: proposed band 90.50.10.0700-0799,
   door 0700, first lab 0701 "wf loop lab" (STAGE-PLAN-90.50.10.md v5, section 13; plan
   Q11). Later stage bands are proposed one per thousand, 0400, 1400 ... 9400, so none
   lands on 0700 (plan Q12).
3. Stage 1 size is now 19/28/47 passes plus 0403 (was 17/25/42 in note v2).

Note v4 (2026-11-19, 2:16 PM EST, Designer): Matthew took the three defaults (t434,
docs/review/DIRECTOR-WORDS-t434.md:24, :26, :28).
1. Lab band 90.50.10.0700-0799 and stage bands 0400, 1400, 2400 and so on are now
   answered, not proposed. The address rules are in docs/spec/seqAddr.md section 11.
2. Stages 3 and 5 go ahead while stage 2 (lock the door) is parked: "Yes, stages 3 and
   5 go ahead, marked door open not proof" (t434.md:28). Each of their pages and
   releases says "door open, not proof": its checks run with the door unlocked, so a
   pass shows the work runs, not that the door holds. This sits here and not in
   seqAddr.md because it is about stage status, not addresses.
3. 0403 closed passed (returns c09fa60c, packs 3313938c).


=== END FILE ===

=== FILE: 02-design/background/SEQ-FILE-PLAN-TEST.md ===

# Stress test of the .seq file plan

WORKING PATH by Tester, not a ruling.
Tests docs/design/SEQ-FILE-PLAN.md at 29ec433 (Designer's plan).
Folds in Director answers t171u, relayed by Prima (11:16 AM EST).
Those answers have no R-number yet. Nothing here closes a QD.

## Verdict

- The core idea holds: add-only file, signposts found from the end,
  rebuild by full replay when in doubt.
- Measured: the pyramid lookup is fast in plain text (under 0.1 ms).
- Three gaps must be fixed first: the open check (D414), map growth,
  and outside writers that rewrite whole files.
- Matthew's t171u answers change Steps 1, 3, 8, 13, 15 and C1-C3, C8.
  Answer 2 turns the plan around: small files are stored, the book
  is an export. That reverses R3, so R3 needs his restatement.

## Top 3 fixes

1. Open check: each map line carries a running hash of every byte
   before it (D414's own offer). Boot checks it in one pass.
2. Map growth: write only changed rows, plus a full map every K
   writes. Up to about 20 KB of map per write today, as designed.
3. Outside writers: the builder rewrites whole books (build.mjs:846)
   into books/, the compute's own write folder (store.rs:59). Fix
   before any byte offset is trusted.

## a. Plain text vs binary, and real speed

Measured on the box, warm cache, Python, synthetic books:

| book   | full parse | hash all | last map line | one seek |
|--------|------------|----------|---------------|----------|
| 10 MB  | 0.025 s    | 0.008 s  | 0.028 ms      | 0.007 ms |
| 100 MB | 0.236 s    | 0.076 s  | 0.027 ms      | 0.008 ms |
| 500 MB | 0.758 s    | 0.397 s  | 0.029 ms      | 0.010 ms |

Real core (seqaddr replay, release build, 18,001 entries):
- 20 MB: 0.19 s. 183 MB: 1.30 s. (Debug build, 20 MB: 2.7 s.)

What this shows:
- Finding a spot by offset in text is as fast as binary. The cost is
  the disk, not the text.
- Offsets in text are safe: JSON escapes newlines in bodies, so a raw
  newline always ends a line.
- Line length is no problem: longest kernel line is 18,662 bytes.
- Binary would only speed up the full read and full check.
- So R4 (plain characters) costs little speed. Step 3 holds.
- Today the compute reads all books at boot and serves from memory
  (store.rs:1009-1023). So the pyramid speeds up boot and memory,
  not each request. The plan does not say this.
- Not measured: cold disk reads (cache cannot be dropped here).
- t171u answer 1: faces other than 04 may be compact code. Compact
  ASCII keeps R4. Real binary bytes break R4 as ruled
  (DIRECTOR-RULINGS.md:16). That needs Matthew to restate R4.

## b. Does "last map line" stay fast as a book grows?

- Reading from the end is bounded: one short read (0.03 ms) at any
  size, as long as a map is written after each proposal.
- If maps are written only every K writes, the walk back is up to
  K entries. Bounded, but say K.
- Each write is NOT O(n): maps are capped at 100 rows a level.
- But each write is big when the book is full: book map about
  9.5 KB, band map about 10 KB, plus a page index.
- Entries today average 1.6 to 4 KB. So maps can be 5 to 10 times
  the size of the change.
- 10,000 writes on a full book add about 200 MB of maps.
- Fix: a map line holds only rows that changed, plus `prev`. Write a
  full map every K writes. Reader walks back at most K map lines.
- Small books (1-3 bands) cost under 1 KB per write. Fine.

## c. D414: snapshot checked on every open

- D414 (DECISIONS-LOG:524): a snapshot is never trusted over the
  log, is checked on every open, and only the compute takes one.
- Maps are the same kind of thing as snapshots (Step 5 says so).
- A full replay on every open erases the speed gain. The code does
  this today: replay checks every snapshot (state.rs:245); the fast
  path has no callers (state.rs:251).
- Also R4 says a book holding a bad byte is damaged on read
  (DIRECTOR-RULINGS.md:16). A lazy reader never sees unread bytes.
- Design that keeps both:
  - each map line carries a chain hash of all bytes before it;
  - "open" means compute boot, once per process, not each request;
  - boot checks the chain in one hash pass (0.4 s per 500 MB in
    Python) and the R4 byte scan in the same pass;
  - until the pass ends, answers are marked `9` (not yet checked);
  - any mismatch halts and is raised (D367); full replay rebuilds.
- This keeps "checked on every open" and "never trusted over the
  log", and still serves the top fast.

## d. The builder rewrites whole files

- R23-R25-lineage.md:94 (verified): the builder rewrites each
  books/*.book whole, numbers from 1, fixed time and author.
- That line cites build.mjs:818. At 29ec433 it is build.mjs:846.
- The compute writes to books/ by default (store.rs:59).
- store.rs:941 cuts any bytes past its known length as a "partial
  tail". It does not check that earlier bytes are unchanged.
- So a rebuild while the compute runs can mix two files silently.
  With maps, every offset would then point at the wrong bytes.
- The core's own append reads the whole file twice
  (log.rs:420, :449, :451). The compute's append does not.
- So the plan's "add-only" claim holds for the compute only, not
  for the kernel book (axiom 6, Axioms.md:23). Step 15 says so.
- Fix: the compute checks a prefix hash before each append; the
  builder writes elsewhere or appends.
- t171u answer 2 changes this: if small files are stored and books
  are export, the builder's whole rewrite becomes a normal export.
  Lineage then lives in the small files and git (D347 blobs).

## e. Cross-book links when a book moves

- Plan (Step 13): link by address only, never by byte offset. Good.
- t171u answer 5: links use page address plus title, never a face.
  So a link cannot target `PPPP.FF`. Step 13 allows face cites via
  D348 address plus blob; that must narrow to page level.
- Moved file, same address: links still work. Address is the key.
- Renamed file: the header address must match the file name
  (BUILD-LOG:54). A rename is refused at boot. Good: no silent drift.
- New address (re-shelved): every link breaks. The title check
  catches a wrong page at the old address. Back-links must be
  rewritten as new steps, both ways (seqAddr.md:251).
- Copy that changed apart is its own book (D427). Same address, two
  files: links cannot tell them apart. Needs a book fingerprint or
  the fork's new address in the link. Hole.
- Door return links sit on the door's face 00 (D368). Fine with
  answer 5: they point at a page.
- D391: a seated pointer needs a seated return link. Unchanged.
- How face 08 links are stored is QD50 (OPEN O36), Matthew's only.
  This test does not answer it.

## Steps 1-16 (each against the three checks)

Step 1. Names: book, page, face
- Axioms: 2 :15 fits; 1 :13 (R3 is Matthew's) fits.
- Better: yes. Falls short: "map" also names face 08 (seqAddr:157).
- Leads: person, model, compute all covered.
- t171u answer 2 settles the name clash only in part: books are the
  export, small files are stored. R3 must be restated.
- Result: holds with fix (rename the plan's "map").

Step 2. The pyramid
- Axioms: 2 :15, 8 :27 fit.
- Better: measured, yes at large size; no gain at 233 KB today.
- Falls short: the compute serves from memory, so the gain is boot.
- Leads: all three. Compute needs depth stated with deltas (b).
- Result: holds with fix.

Step 3. Plain text, not binary
- Axioms: 1 :13, 4 :19 fit.
- Better: yes; measured lookup is disk-bound, not text-bound.
- t171u answer 1 narrows it: only 04 must be human-readable.
  Compact ASCII for other faces keeps R4; binary needs R4 restated.
- Leads: model loses if 01 (agent face) turns to code. Keep 01 text.
- Result: holds; changed by answer 1.

Step 4. The header, written once
- Axioms: 6 :23, 7 :25 fit. Core refuses unknown version (log.rs:283).
- Better: yes. Falls short: every old tool stops reading v2.
- Leads: all three.
- Result: holds.

Step 5. Book map found from the end
- Axioms: 6 :23, 8 :27 fit; 1 :13 if compute-only.
- Better: yes. Falls short: map size per write (b); map lines need
  an entry number (log.rs:293) or a new line type; example has no
  addr, unlike seqpage.md:206 book-level entries.
- Leads: person can read the last line. Compute needs rule (c).
- Result: holds with fix (deltas, chain hash).

Step 6. Band maps and page index
- Axioms: 7 :25, 8 :27, 2 :15 fit.
- Better: keeps face 00 still. Falls short: face00.md:179 lets the
  compute write `faces:` into 00, which churns 00. D326 says nobody
  writes it. Plan should cite D326.
- Leads: all three.
- Result: holds with fix.

Step 7. Face blocks read on demand
- Axioms: 6 :23, 5 :21 fit.
- Better: yes (one seek, 0.01 ms). Falls short: under answer 4 a
  hand edit to 04 must never be in place inside a book (offsets).
- Leads: all three.
- Result: holds.

Step 8. Face 09 as the page log
- Axioms: 6 :23, 8 :27, 1 :13 fit under L1.
- t171u answer 3: face 09 is the page log. Now Director-answered.
- Still open: L1 (pointers) or L2 (stored lines, can hold refusals).
- Core refuses writes to 09 today (validate.rs:232-233; face.rs:72).
  seqAddr.md:158 says unassigned. Spec change needed (builders).
- Under answer 2 (small files) L1's pointer chain into one book
  file does not exist. 09 becomes its own compute-only file, one
  log, not counted (avoids R9's 98 cap and QD16).
- Leads: compute must never log its own log write (R25 trap).
- Result: holds with fix; changed by answers 2 and 3.

Step 9. Append order
- Axioms: 6 :23, 1 :13, 8 :27 fit.
- Better: no rewrite. Falls short: 20 KB per write when full.
- Leads: all three.
- Result: holds with fix (b).

Step 10. Fingerprints and checks
- Axioms: 8 :27, 9 :29, 1 :13 fit.
- Falls short: per-line hashes do not prove nothing was cut out
  between lines. A chain hash does. C4 needs the design in (c).
- Answer 4: a hand edit to 04 shows as a hash mismatch. It must be
  taken in, not halted forever (see holes).
- Result: holds with fix.

Step 11. Crash safety
- Axioms: 6 :23, 7 :25, 1 :13 fit.
- Better: same as today plus faster recovery.
- Falls short: store.rs:941 cuts extra bytes without a prefix check.
- Leads: all three.
- Result: holds with fix (prefix hash before append).

Step 12. Tidying (K1-K3)
- Axioms: K1, K2 fit 6 :23; K3 breaks it.
- Better: K1 is right now. K2 strains "one file" but fits answer 2.
- Leads: all three.
- Result: holds.

Step 13. Books pointing to books
- Axioms: 8 :27, 2 :15, 6 :23 fit.
- t171u answer 5: page address plus title, never a face. Changes
  the pinned-face part of this step.
- Falls short: forks with one address (e).
- Result: holds with fix; changed by answer 5.

Step 14. Rust
- Axioms: 2 :15, 4 :19, 3 :17 fit.
- Better: yes; measured release replay 7 to 14 times faster than
  debug. Falls short: no wasm build (BUILD-LOG:66).
- Leads: person gets a dump tool, not code. Good.
- Result: holds.

Step 15. Moving today's books
- Axioms: 6 :23, 9 :29 fit.
- Falls short: builder rewrite (d) is the blocker; plan says so.
- t171u answer 2 changes this: the stored form is small files, the
  book is an export. M1 becomes "export v2 from small files".
- Result: changed by answer 2; plan must be revised.

Step 16. How to trial
- Axioms: 9 :29, 1 :13 fit.
- Add tests: a hand edit to 04 is taken in; a rebuild while the
  compute runs is refused; a cut line in the middle is caught by
  the chain hash; a fork with the same address is told apart.
- Result: holds with fix.

## C1-C8 picks (working path, not a ruling)

C1. Which file is ".seq"? Director-answered in part (t171u, 2):
  small files are stored, the whole book is an export. Pick: the
  page file (.seq) is the stored unit; the book file is an export.
  Needs Matthew to restate R3. Considered: A (book is .seq), B.
C2. Face 09 as log? Director-answered (t171u, 3): yes. Pick: one
  compute-only, add-only log per page, not counted. Record refused
  attempts too only if Matthew says so. Considered: L1, L2, L3.
C3. Text or binary? Narrowed (t171u, 1). Pick: 04 plain text;
  other faces compact ASCII (keeps R4). Real binary only after R4
  is restated. Measured: binary gains little for lookup.
C4. Map trust on open. Pick: chain hash checked once at boot, `9`
  until done, halt on mismatch. Keeps D414. Considered: A, B.
C5. Tidying. Pick: K1 now; K2 later with Matthew's approval. K3 no.
C6. Band level. Pick: A (bands), with delta rows and a full map
  every K writes. Considered: flat map (rewrites 10,000 rows).
C7. Fingerprint. Pick: A, SHA-256 hex. Git's default is SHA-1.
C8. Book readable alone? Narrowed (t171u, 2): the book is an
  export. Pick: B, the export may bundle inherited faces as a
  marked view. Stored small files stay A (no copies).

## What Designer's revision may already fix

- f6296ba (Step 17, t172u, seen, not tested): face 04 edits kept as
  small changes plus a full copy now and then. Meets answer 4 in
  part: lineage of 04 is kept (axiom 6).
- It does not yet say how a free hand edit outside the compute is
  found and taken in.
- Answer 2 may fix (d): if books are exports, a whole rewrite is OK.
- Answer 5 may fix (e) for faces: no face-level links to break.
- Answer 3 fixes C2's main question.
- Still not fixed by any answer: (c) open check, (b) map size,
  store.rs:941 prefix check, forks with one address.

## New holes the t171u answers open

- R3 clash: answer 2 says small files are stored; R3 says the book
  is the real copy. Matthew must restate R3.
- R4 clash: binary non-04 faces break R4 as ruled. Compact ASCII
  does not. If he means binary, he must restate R4 (D432 says R4
  stands unless he narrows it).
- Free 04 edits: a hand edit is a write outside the compute
  (format.md:18). Path: the compute sees the hash change, keeps the
  last logged 04 as live, shows the edit as a draft (R5), and books
  it as a new step with who and when. Who made it must be known
  (axiom 1); if not, ask.
- D414 vs free edits: the log stays the source. The edited file is
  a proposal until taken in. A snapshot of 04 never outranks it.
- Offsets: a hand edit inside one book file shifts every later
  offset. Small files avoid this; in a book export, edits are
  never in place.
- Face 09 needs the face table (seqAddr.md:158) and the core's
  active-face list (face.rs:72) changed.
- Title in links: a page retitle breaks every link to it. Needs a
  rule: retitle is a new step and back-links are updated.

## Cite check

- Checked 117 file:line cites and 13 D-number rows. 6 notes:
1. L57 [format.md:61]: "append-only log" is the heading at :60.
2. L397, L404 [R23-R25-lineage.md:94]: right line, but it cites
   build.mjs:818; the write is at build.mjs:846.
3. L283 [format.md:42]: says claims are solved by the queue; "only
   the compute writes" is format.md:18.
4. L171 [seqpage.md:206]: book-level entries are "addressed to the
   book"; the map example at L176 has no addr.
5. L199 [face00.md:179]: correct, but D326 (DECISIONS-LOG:386) says
   nobody writes faces: into face 00. Not cited.
6. L358 [seqAddr.md:157]: correct; face 08's name there is "map",
   which clashes with the plan's "map".
- All D rows (D320-D431) and all Axioms.md and R-line cites match.

## What I did not do

- Did not edit the plan, DESIGN.md, the kernel, the core, or specs.
- No push, merge, or seat. Nothing here is a ruling.


=== END FILE ===

=== FILE: 02-design/background/SEQ-PROTO-RESULTS.md ===

# Prototype results: the .seq small-file storage

WORKING PATH by Tester, not a ruling.
A throwaway prototype of SEQ-FILE-PLAN.md at 6dbe53c.
Code: /workspace/seq-proto (not in the repo). 316 lines of Rust.
Nothing in the repo was changed.

## What it is

- One folder per page. One file per face inside it.
- Faces 00 and 01 are compact (binary records with a length).
- Face 04 is plain text (R27). It is kept the Google way (R29):
  - 04.chg: a log of small changes (replace lines a..b).
  - 04.snap: a full copy every 16 changes.
  - 04.md: the current view, for people to read.
- Face 09 (09.log) is the page log. Only the compute appends to it.
  Each line has a chain: chain = SHA-256(previous chain + line).
- signposts.log holds band and book signposts, also chained.
  - A band line holds only the changed row, and a full line every
    64 of that band's own writes (K = 64).
  - A book line holds only the changed band, full every 64 writes.
  - Each page also has a small `sig` file (the page signpost).
- Boot: takes an OS folder lock, checks every chain, checks every
  face against its fingerprint, rebuilds 04 from its change log,
  and compares the signposts with the 09 logs.
- Before each write: checks file length and last chain against
  memory. Write order: face piece, 09 line, page, band, book.

## Numbers

Machine: 8 vCPU "Intel Xeon Processor" (virtual machine).
Disk: virtio /dev/vdb, ext4, 128 GB; disk type not known.
Cold = guest page cache dropped (sync; drop_caches, with sudo).
The host may still cache; that cannot be seen from inside.
Release build. Times are best of a few runs, or p50/p99 as named.

Book sizes used:

| book | writes  | pages | files  | real size | on disk |
|------|---------|-------|--------|-----------|---------|
| 1k   | 1,000   | 250   | 1,502  | 1.1 MB    | 7.2 MB  |
| 10k  | 10,000  | 2,500 | 15,002 | 11 MB     | 72 MB   |
| 100k | 100,000 | 9,000 | 54,173 | 89 MB     | 284 MB  |

Boot (full chain check, every file read), seconds:

| book | warm (3 runs)       | cold (3 runs)       |
|------|---------------------|---------------------|
| 1k   | 0.015, 0.014, 0.012 | 0.077, 0.066, 0.137 |
| 10k  | 0.182, 0.130, 0.149 | 0.637, 0.619, 0.592 |
| 100k | 1.046, 1.058, 1.007 | 2.455, 2.483, 2.452 |

One lookup (book -> band -> page -> face), microseconds:

| book | warm p50/p99 | cold first 200 | cold single x40 | reads |
|      | (20,000)     | p50 / p99      | p50 / max       | max   |
|------|--------------|----------------|-----------------|-------|
| 1k   | 21 / 36      | 92 / 329       | 325 / 468       | 24    |
| 10k  | 31 / 63      | 100 / 573      | 622 / 5,071     | 82    |
| 100k | 49 / 90      | 215 / 1,047    | 251 / 641       | 99    |

- "Cold single": caches dropped before each one lookup.
- Most reads seen: 99. The plan's bound is 2K + 3 = 131. Holds.

Append (one face write plus log and signposts), microseconds:

| book | no fsync p50/p99 | fsync p50/p99 | after cold boot |
|      | (3,000 writes)   | (300 writes)  | no fsync p50/p99|
|------|------------------|---------------|-----------------|
| 1k   | 55 / 108         | 422 / 818     | 54 / 94         |
| 10k  | 61 / 163         | 449 / 3,055   | 65 / 102        |
| 100k | 74 / 154         | 479 / 2,081   | 80 / 150        |

- A cold append does not exist here: the boot check reads every
  file first, so the first append is already warm.
- Signposts cost about 380 bytes per write (38 MB per 100k).

## Break tests

(a) Crash in the middle of a write
- kill -9 during heavy writes, fsync on and off: boot passed.
  (kill -9 keeps the OS cache, so it is not a power cut.)
- Crash after the face piece: boot cut the orphan bytes. Good.
- Crash after the 09 line: boot saw "log ahead of signposts" and
  wrote fresh signposts. Good.
- Crash after the band line, before the book line: boot PASSED,
  but the next read raised a false alarm ("does not match its
  fingerprint"). The read walked an old book line to old rows.
- Crash after 04.md, before the 09 line: boot called it a HAND
  EDIT and parked the text as 04.pending. A false alarm.
- Cut the last signpost line by hand: cut and removed. Good.
- Cut a 09 line by hand: HALT (signposts name a later write). Good.

(b) Edits behind the compute's back
- Hand edit to 04.md: found at boot, and at read time. The logged
  version stays live; the edit is kept as 04.pending (a draft).
  Not booked: who made it is unknown.
- One byte changed in 01.dat: HALT at boot (fingerprint).
- One letter changed in 09.log: HALT at boot (chain).
- One letter changed in signposts.log: HALT at boot (chain).
- Forge: change 01 data, fix its fingerprint, re-chain 09.log:
  HALT (the page signpost disagreed).
- Same forge, then empty signposts.log and the page sig: ACCEPTED.
  Boot rebuilt every signpost and reported 250 quiet "crash"
  findings. The chain has no secret, as the plan says.

(c) Forks
- Copy the whole book, write to both: both boot fine. Nothing
  tells them apart. Only their last chains differ.
- Copy a page folder to a new page number (0009 -> 0950):
  ACCEPTED as page 0950. No file inside a page names its address.

(d) Other
- Second writer while the compute runs: REFUSED (folder lock).
- Outside tool appending to 09.log while the compute writes: the
  compute REFUSED its next write to that page. Boot then refused.
- Race between check and write: in 2 of 20 tries the compute's
  line went in after an outside line. The write was reported OK.
  It was caught only at the next write or boot. The OS lock is
  advisory: a tool that ignores it is not stopped.
- Small files: 6 files and 1 folder per page. On disk is 3 to 7
  times the real size (4 KB blocks). 9,000 pages = about 63,000
  inodes. This disk has 2,048,000; fine, but it adds up per book.

## Top findings

1. Speed is fine. 100k writes, 9,000 pages: lookup 49 us warm,
   under 1.1 ms cold (p99); append 74 us, or 479 us with fsync;
   boot 1.0 s warm, 2.5 s cold.
2. The book line must be the commit point. A crash between band
   and book lines leaves a stale path that boot does not see.
   Fix: at boot, drop band lines after the last book line, or
   write a fresh book line.
3. Write the 04 current view after the 09 line, not before.
   Otherwise a crash looks like a hand edit.
4. Pages and books do not know their own address. Copies, forks
   and a full re-chain are accepted. Fix: start each 09 chain from
   the page address (and a book birth id). Make "all signposts
   missing" a halt that asks a person, not a quiet repair.
5. The check-then-write race is real (2 of 20). The lock and the
   length check catch it late. A write can be reported OK on a
   file an outside tool has touched.

## What does not match the plan, or is undefined in it

- Chain: defined for one file. With small files there are many
  files. I chained signposts.log and each 09.log apart. A chain
  over the whole book is not defined.
- Hash: the plan's C7 says the git blob (SHA-1 or SHA-256 form,
  open); its example says "sha256:". I used SHA-256 of the bytes.
- 04 current view file (04.md): not in the plan; needed so people
  can read and edit 04. Its write order is not defined.
- Book line as commit point: not stated (Step 11).
- Small change format for 04: not designed. I used a line range.
- Full copy cadence for 04: a builder setting; I used 16.
- "New piece in a new file (or new lines)": I used new lines in
  one append-only file per face.
- Taking in a hand edit: who made it has no source. Parked only.
- Page address inside page files: not in the plan.
- Locks (R30), exports, links, and C11-C14: not built.

## Not measured

- Power loss. kill -9 is not a power cut; fsync order is not
  tested by it.
- Real cold disk: the host's cache could not be dropped.
- Disk type: virtio reports "rotational", which says nothing.
- Books over 100k writes or 10,000 pages.
- Many readers at once; the export file; git blob hashing.


=== END FILE ===

=== FILE: 02-design/background/WORKSHOP-CORE-DESIGN-v4-2026-11-30.md ===

<!--
source: Claude's Workshop Core Design v4, drawn from Matthew's starting sketch, shared by Matthew to Prima on Mon Nov 30, 2026 (t745u, 6:02 PM EST). Earlier versions: t738u sketch, t740u design file.
updated: Mon Nov 30, 2026, about 6:10 PM EST, by Prima: body replaced with a markdown rendering of v4.
updated: Mon Nov 30, 2026, about 6:47 PM EST, by Prima: D8-D10 (N16-N18) recorded in Prima notes from Claude's v6 note (t750u). v6 file pending from Matthew. v4 body untouched. Status stays proposal, not seated.
status: PROPOSAL, NOT SEATED. Not a ruling. No R-number. Nothing here is built.
target: this is the TARGET architecture, not today's system. Today wf on GitHub is still the authority for pack, claim, return, check, close and publish-pack.
designer: Claude (design only, never code, t724u). Builders are the Groks, from Checker-1 packs.
-->

# Workshop Core Design (v4, kept for lineage)

> **Dec 1, 2026, about 2:02 PM EST (Prima):** the current design overview is [`WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`](WORKSHOP-CORE-DESIGN-v17-2026-12-01.md) (**adopted as the design overview (t767u)**, not seated). This v4 file and the v4 HTML are kept for lineage. Where v17 wording differs from a recorded ruling, the recorded ruling wins.

- **Source:** Claude, drawn from Matthew's sketch, 2026-11-30. This file is **v4**, shared by Matthew (t745u, 6:02 PM EST). The current overview is **v17** (t767u). **v6 file pending from Matthew.** D8, D9 and D10 from Claude's v6 note are recorded in Prima notes (t750u).
- **Original v4 file (verbatim HTML):** `docs/design/WORKSHOP-CORE-DESIGN-v4-2026-11-30.html`. The body below is a markdown rendering of its text. Prima added no claims to the body. Small layout changes only: the drawing is listed as boxes and line labels, and a few all-caps labels are in normal case.
- **Superseded:** the earlier version (Claude's draft, called v1/v2 here) that was copied verbatim into this file at `ed6141c0` and `ccf7b3e7` is **superseded by v4**. Git history keeps it.
- **Status:** proposal, not seated. Not a ruling.
- **Target, not today:** this is where Workshop is going. Today's system is wf on GitHub (pin `3a88c649`). See "Prima notes" at the end for how we get there.
- **Rulings since:** t743u (5:45 PM EST): two separate books. t744u (5:47 PM EST): the template book is seated when a kernel-level template book is finished. **D2** (template book = book `00.00.02` "templates" on the kernel desk) is **confirmed by Matthew 6:34 PM EST**, in his words: "Yes, the template book is 00.00.02". D1, D3 and D4 "(5:40 PM EST)" in v4 match Matthew's t741u, 5:40 PM EST: "your answers are good to me". **N14** ruled t746u (6:35 PM EST): guardian checks on face 02, next to each field. **D8, D9 and D10** (from N16-N18) recorded from Claude's v6 note: answered in chat with Claude, Nov 30, exact time not recorded; passed on to Prima at 6:46 PM EST (t750u). The v6 file itself is pending from Matthew.
- **Doc alignment:** `docs/plan/DOC-ALIGNMENT-2026-11-30.md` lists the master files that point here and Prima's view on each open item.

---

Amalgamour Workshop · core design · v4

# Workshop Core Design

One front door, one writer, two books. People and models work from anywhere. Everything they hand in goes through the guardian, then the compute clerk records it. The **template book** tells the clerk what to send and the guardian what to check. The **work book** stays the record of building the Workshop project.

Drawn by Claude from Matthew's starting sketch · v4 · 2026-11-30 · Folds in t743u (5:45 PM EST), t744u (5:47 PM EST) and Matthew's 00.00.02 ruling · **Status: proposal, not seated**

## The system

*(Markdown rendering of the drawing. The boxes and line labels are listed as the drawing shows them. The HTML file beside this one has the drawing itself.)*

**Outside · people and models, working from anywhere**

- **Person / director:** Matthew · grants all authority
- **Prime / lead:** writes packs · assigns · closes
- **Sub-lead / checker:** checks returns · never its own
- **Worker (builder):** fills faces from its forms

Line labels between the outside and the system: grants · board · packs, close · forms, fixes · check notes · returns, fixes · returns · packs, fixes

**Workshop Management System:** the only door in · every call signs in first · run by the template book · serves the board and the work-order view

- **Sign-in / model register:** slot · key id · punch clock · who may act, and since when
- **Submissions inbox:** hand-ins wait in order · nothing recorded yet
- **Packs assigned:** pack + blank faces · made from the template book

Line labels: checks key · hand in · delivers

**Compute clerk · one binary**

- **Guardian module:** checks each hand-in against its template · reads the library · no write handle
- **Writer:** the only write handle · server time · hash chain · fills forms · check-and-reserve · drops the claim on a return

Line labels: in order · verdict · sessions, keys · fix list · board, views · issues packs

**Books**

- **SeqAddr library:** pages · faces · logs · every work order and its runs
- **Work book:** the record of building the Workshop project · stays as it is (t743u)
- **Template book · 00.00.02:** how to act · what to pull · what to fill · what is checked · changes only by a recorded pack

Line labels: writes · writes · writes (pack only) · forms + checks

**Built into the host**

- **Server clock:** the time of record, not the client's
- **Hash chain:** seq + prev on every entry
- **Key store:** hashed, shown once, revoke = entry
- **Restart record:** host-start entry names the gap
- **Request ids:** a retry never writes twice
- **Secret scan:** key-shaped text is refused
- **Backup job:** hourly copy of the store

**Host · one server (default: small VPS, Toronto · Q1 open)**

- **GitHub mirror (stand-in):** redacted export a lead pulls (export (read))
- **Off-host backup:** restore writes a restore entry (hourly)

Every hand-in takes one path: the front door, the inbox, the guardian module, the writer, then a book. The guardian and the writer share one binary (D1), but only the writer holds a write handle. The template book (teal) is the one source the clerk reads to make forms and the guardian reads to check them. The work book is a separate book: the record of building the Workshop project.

- **Hand in.** A filled face on its way to be recorded. It isn't a record yet.
- **Write.** Only the writer draws this line.
- **Template.** Instructions the clerk sends out and the guardian checks against.
- **Issue.** A pack and its blank faces going out to a worker.
- **Fix list.** What the guardian found, sent back by the writer.
- **Identity.** Grants, keys, sessions and the punch clock.
- **Read.** Views and copies. Nothing changes.
- **Host.** Everything inside the dashed line runs on one server.

## Two books (t743u)

The work book records what was built. The template book says how to do the work.

| | Work book | Template book |
| --- | --- | --- |
| What it is | The record of building the Workshop project. | A new, separate book. For each piece of work it holds how to act, what to pull, what to fill in and what gets checked. |
| Who reads it | Everyone, through the board. | The clerk, to make the forms it sends to models. The guardian, to check hand-ins. |
| Who writes it | The writer, as the work is recorded. | The writer, and only when it records a pack that changes a template. |
| How it changes | It stays as it is (t743u) and grows by entries. | Only through a recorded pack. |
| Seated when | Unchanged by this design. | A kernel-level template book is finished (t744u). See N9 for a proposed test of "finished". |
| Where it lives | Unchanged by this design. | Book `00.00.02`, titled "templates": a desk book on the kernel desk, with no shelf. It's numbered 02 because 02 is the schema job (D2). |

## What one template holds (t744u)

### Act, pull, fill, check

A template is the whole instruction for one piece of work, not just a blank form. The clerk sends a model the first three parts. The guardian keeps the fourth. Because both read the same template, the form and its check can't drift apart. This is what "paint by numbers" means here: the model never has to guess what goes where.

**1 · Act: how to do it**
The work in your pack is done. Push your branch, then fill in this face and hand it in. Don't release your claim. The clerk does that when it records your return.

**2 · Pull: what to read first**
- Your pack's page: its goal, allowed paths and the tests to run
- Your assignment on this work order
- Your latest session
- The fix list from any earlier run on this order

**Where each part sits (proposal N14)**
Each template is one page in `00.00.02`, and each part goes on the face that already has that job: **02 schema** holds the fill fields, **03 operate** holds act and pull, **01 law** holds the guardian's checks, **04** holds the why, and **08 map** links the pages it pulls. Face 03 is allowed on any page of a desk book (D35).

**Fix list the writer sends back**
commit: "a1b2c3" is 6 characters. Give the full 40-character SHA from `git rev-parse HEAD`.

**3 · Fill and 4 · Check · example: return face**

| Field | What to fill in | Guardian checks |
| --- | --- | --- |
| `branch` | The branch you pushed to | is your granted branch |
| `commit` | Full SHA of your last commit | 40 hex; exists on that branch |
| `files` | Every path you changed, one per line | all inside the pack's paths |
| `tests` | Each test you ran and its result, or "not run" | "passed" only with output |
| `why` | One sentence on how this meets the pack's goal | present, not empty |

## The view the template book drives (t744u)

### Watching a work order

For any work order at `05.NN`, Matthew can watch the guardian check each face, see what is on it, and see every past run. Any page can be pulled up to show how it connects to the others. The view is built from the log and the template book, so it can't show anything the record doesn't hold.

*Example data (as drawn):*

**Work order 05.03** on pack page 4200 · template: 00.00.02 · return face v2 · slot grok-3 · Working · checking a return

Faces on this order:

| Face | Name | State |
| --- | --- | --- |
| 01 | Title | filled |
| 02 | Fields | filled |
| 05 | Assignment | grok-3 · fencing 14 |
| 06 | Sessions | 2 · one open |
| R | Return | checking now |
| 08 | wf pass | linked (construction) |

Face numbers are placeholders until N2 is answered.

Return face · run 3 · live check against return face v2:

| Field | On the face | Guardian |
| --- | --- | --- |
| branch | grok3/wo-0503 | pass |
| commit | a1b2c3 | fix: 6 characters, needs 40 |
| files | 3 paths | pass |
| tests | cargo test · 41 passed · output attached | checking |
| why | Adds the missing release step… | pass |

Past runs · newest first:

- 18:02 Run 3: return handed in. *checking*
- 17:40 Run 2: return refused. One file is outside the pack's paths. *refused*
- 17:05 Session 06.02 punched in.
- 16:20 Session 06.01, paused at 16:58.
- 16:12 Assigned to grok-3, fencing 14.
- 16:02 Ready, using return face v2.

How this page connects · click any page to pull it up with its own connections:
Work order 05.03 · Pack page 4200 · 00.00.02 · return face v2 · Session 06.02 · grok-3 · wf pass (face 08) · Work book entry · Check note (pending). Link labels: part of · filled from · worked in · linked to · recorded in · checked by.

Example data. The addresses, times and values are made up to show the shape of the view. With this view, the P3 lock on 2026-11-30 (0424, entries 26–29) would have shown up at a glance: a return recorded with the lock still held.

## How one pack moves

### Seven states, six moves, one gate on each hand-in

Draft → Ready → Assigned → Working → Returned → Checked → Closed

**G** marks a move the guardian checks. If a check fails, the pack stays where it is and the sender gets a fix list. If the checker fails a return, the pack goes back to Working with the checker's notes (see N3).

| Move | Who acts | Guardian checks | Writer records |
| --- | --- | --- | --- |
| Draft → Ready | Prime hands in the pack | every pack field filled; paths and goal named; template version given | the pack entry, marked ready |
| Ready → Assigned | Prime asks; the clerk decides | none: the writer's own check-and-reserve refuses on conflicts C0–C9 | the assignment, with a fencing number |
| Assigned → Working | Worker punches in | none: sign-in checks the key and slot | session `06.NN`, with server time |
| Working → Returned | Worker hands in the return face | the return template, field by field; claim still held | the return, and **drops the worker's claim and lock in the same step**, so there's no release for the worker to forget. On a refusal, it records the refusal and its fix list, and the claim stays held. |
| Returned → Checked | Checker or sub-lead hands in a check note | checker is not the builder; every claim cites evidence | the check, pass or fail |
| Checked → Closed | Prime closes | the check passed; nothing on the pack is still open | the close; the next export can include it |

## Decided

### Rulings folded in

| Question | Decision | Why |
| --- | --- | --- |
| D1. Where does the guardian run? | A module inside the clerk binary, with its own tests and no write handle. It reads templates and the library and never writes. (5:40 PM EST) | One binary is one thing to host, start and back up. What matters is the write handle, not the process: a guardian that can't write can't record its own pass. |
| D2. Where does the template book live? (Matthew, 2026-11-30, after 5:47 PM EST; exact time not recorded) | At book address `00.00.02`, titled "templates". This is a desk book on the kernel desk (`DD.00.BB` with no shelf). Slot pages are not covered by this ruling (see Open). | The template book is part of how the shop itself works, so it belongs on the kernel desk. It's numbered 02 because 02 is the schema job (D24), and templates are the shop's schema for each piece of work. |
| D3. How is a grant made while Matthew is away? | Keep today's record shape. Prima files the entry `--as matthew`, marked "typed by Prima as proxy", citing Matthew's message id and the EST time. Later, the board queues the grant for Matthew's one-tap yes. (5:40 PM EST) | The record already works, so a new shape would be a second way to say the same thing. The citation traces the grant to Matthew's words, and the one-tap yes later makes it his direct act. |
| D4. What runs during construction? | wf keeps running on GitHub until the clerk takes over claim and return. This drawing is the target, not today's system. (5:40 PM EST) | The shop keeps producing work while the clerk is built. Nothing moves to the clerk until it has passed its tests. |
| A1. Who releases the claim? | When the writer records a return, it drops the worker's claim and lock itself. | On 2026-11-30 Grok-5 returned P3 but left the lock on (0424, entry 26), and only Matthew's override cleared it (entry 29). A step the system can do shouldn't depend on a model remembering it. |
| D5. Is the template book the work book? (t743u, 5:45 PM EST) | No. There are two separate books. The work book stays the record of building the Workshop project. The template book is a new book that the compute uses to make what it sends to the models, and it changes only through a recorded pack. | A record of what happened and the instructions for what to do next change for different reasons. If they shared a book, editing an instruction would look like editing history. |
| D6. What is the template book for? (t744u, 5:47 PM EST) | For each piece of work it holds how to act and what to pull, and it runs the Workshop Management System. It is seated once a kernel-level template book is finished. The goal is that Matthew can watch any `05.NN` work order check its faces, see what's on them and see its past runs, and can pull up any page to see its connections. | If the instructions live in templates, then changing how the shop works is a recorded pack, not a code change. The view lets a person check the shop by watching it, not by asking a model. |

## Open · Matthew's call

### Where the slot pages live

**Prima's proposal:** each pack's slot pages go with that pack's own page. **Why (Prima):** slots change with each pack, so they sit with the pack page they serve. The template-book half of this question is settled by D2.

v2 and v3 wrongly put the template book at "0000–0019". Under R17 that range is the static section of pages inside every book, not a book address. That answer told you which pages, but not which book. D2 replaces it with a real book address, `00.00.02`.

### Questions, each with a proposed answer

New in v4: N14–N15. From v3: N8–N13. From v2: N1–N7.

| Question | Proposed answer | Why |
| --- | --- | --- |
| **N14 (new).** How are templates laid out inside `00.00.02`? | One page per piece of work. Each part goes on the face that already has its job: 02 schema holds the fields, 03 operate holds act and pull, 01 law holds the guardian's checks, 04 holds the why, and 08 map links the pages it pulls. Which page numbers to use (static 0000–0019, working 0020–0099, or 0100 and up) depends on Q30, the four-way split below 0100. | Reusing the face jobs adds no new meanings (t661u). The guardian then reads its checks from face 01, the same way every other rule is read. Face 03 is allowed on any page of a desk book (D35). |
| **N15 (new).** Is "templates" part of the address or the book's title? | The title. It goes in the stamp on `00.00.02.0000`, the book's identity page, and the address stays `00.00.02`. | seqAddr §1.5 puts a container's title on its 0000 page. The name-in-address form (as in `00.00.axioms`) is still open as kernel Q28, so using it here would make that choice early. |
| **N8.** Is the work book a book inside the SeqAddr library, or a store of its own? | A book inside the library, at its own address, written by the same writer on the same hash chain. | "Separate book" needs a separate address, not a second database. One chain keeps one history (axiom 2). |
| **N9.** What counts as a "finished" kernel-level template book, the condition for seating it (t744u)? | It has a template for every hand-in in the moves table (pack, assignment, session, return, check note, close), plus a template for writing templates. One test pack runs Draft to Closed using only those templates, and someone who didn't write them checks the run. | This turns "finished" into a test (axiom 9). A template for templates means template changes are themselves paint by numbers. |
| **N10.** Does the template book hold screens, such as the work-order view, or only instructions? | Only instructions: act, pull, fill, check. The management system builds every view from the log and the templates. | Changing a screen shouldn't need a recorded pack, and a view built from the record can't drift from it. |
| **N11.** What is a "past run"? | Every hand-in on the order and its verdict, read from the page's log in order. There is no separate run list. | The log already holds all of it, and a second list would drift (axiom 2). |
| **N12.** When a template says "pull page X", does the clerk send the content or only the address? | The content, as of an exact entry (seq and hash), with the address beside it. | The model works from what was true when the form was made, and the guardian and checker can cite that same entry. It's the same rule as linking to an exact commit, never a branch tip. |
| **N13.** Who sees the work-order view? | Matthew and Prima see all of it. A worker sees its own orders and a checker sees the orders it checks, both without private fields (paths, machines, emails). | This is the same rule as sign-in Q5. |
| **N1.** Where does the model register live (slot names, key ids, revocations)? | In its own desk book on the kernel desk, next to `00.00.02`. Matthew picks its number. (v2 said "a page below 0100", which named a page, not a book.) | A key outlives any pack, and a revocation must take effect everywhere from one place. |
| **N2.** Which faces on a pack page hold the assignment and the sessions? | Prima names them. Prima's note shows face 05 carries the wf lock on 0424 today. Whether 06 is free is UNKNOWN. | Reusing a face number with a new meaning forks the address space (t661u). |
| **N3.** With auto-release, what happens to the claim when a check fails? | The writer re-opens the claim for the same worker in the same step, unless Prime reassigns. | The lock moves whenever the state moves, so a pack is never left in Working with nobody holding it. |
| **N4.** Should today's wf get the auto-release now? | Yes, as a small wf pass that Prima packs. Until then, builder prompts tell each worker to run `wf release` after `wf return`, as Prima's note does. | wf keeps running for a while (D4), so the stuck lock can happen again. |
| **N5.** Is a proxy grant in force while it waits for Matthew's tap? | Yes, shown as "proxy, not yet confirmed", with a revoke entry if he says no. Registering a new model slot is the exception and waits for his yes. | This keeps today's speed. Registering a worker hands out new authority (axiom 1). |
| **N6.** How do we prove the guardian has no write handle? | Through types: the guardian gets a read-only store type, and only the writer can build a write handle. A test fails the build if the guardian uses the write type, and a checker reviews that boundary. | Inside one binary (D1), "no write handle" only holds if the compiler enforces it. |
| **N7.** Which template version does the guardian check against? | The version named in the pack when it went Ready. | A worker filled in the form it was given. Changing the rules mid-pack would refuse correct work. |

These are proposals, not decisions. Each one needs Matthew's yes, given directly or through Prima as proxy (D3).

## Changes by version

v1 to v4

- **v1:** added the checker, the guardian gate, worker returns on the same hand-in path, a legend and the host infrastructure. No line skips the clerk, and sign-in feeds the clerk (one writer).
- **v2:** folded in Prima's answers, approved at 5:40 PM EST, and added auto-release on return and questions N1–N7.
- **v3:**
  - v1's line "The work book is now the template book" is withdrawn, as overruled by t743u. Two separate books are drawn instead.
  - The template book feeds the clerk (forms) and the guardian (checks).
  - The guardian is drawn as a module inside the clerk binary, next to the writer (D1).
  - Added the template's four parts (act, pull, fill, check) and the work-order view (t744u).
  - The template book's location is moved back to open, as Matthew's call.
  - Added questions N8–N13.
- **v4:** D2 is decided: the template book is book `00.00.02`, titled "templates", on the kernel desk. The wrong "0000–0019" answer is withdrawn, because that range is a section of pages inside a book, not a book address. N1 now proposes a desk book for the register. Added N14 (which faces hold which template parts) and N15 (title or address). Slot pages are still open.

---

## Prima notes (Prima, Mon Nov 30, 2026, about 5:45 PM EST; v4 notes added about 6:10 PM EST; v6 rulings added about 6:47 PM EST)

These were Prima's answers to the four "Still open" items in the first version. v4 folds them in as D1, D3, D4 and A1. They are kept here as written. Matthew rules. Nothing here is seated.

**Matthew's ruling, t743u (Mon Nov 30, 2026, 5:45 PM EST): two separate books.** In his words: "No we need a 2nd template book. It can't be the work book, Workbook is the record of building the workshop project. Templates is it's own thing. That will be the what the compute uses to access and send to the models."

- The **work book** stays. It is the record of building the Workshop project.
- The **template book** is its own, new book. The compute (clerk) uses it to get templates and send them to models, and the guardian checks hand-ins against it.
- It is **not a rename** of the work book. The design line above, "The work book is now the template book" (under "Seven edits"), is **overruled by t743u**. v4 withdraws that line (see "Changes by version", v3).

**Matthew, t744u (Mon Nov 30, 2026, 5:47 PM EST): when the template book is seated, and what it does.** In his words: "Yes, when we have a kernel level template book finished. It should have the instructions for how to act and what to pull for each piece of work. It really runs the WMS so as a workorder in a 05.nn I can watch it check the faces what is on it see the past runs. So any page can be pulled up viewed and see how it connects. It's an ambitious project we are building."

- **When seated:** when a **kernel-level template book is finished**. Until then it is a goal, not a seated book.
- **What it holds:** for each piece of work, the instructions for **how to act** and **what to pull**.
- **What it does:** it really runs the WMS (the work management system).
- **The goal:** any work order in a `05.NN` can be watched as it checks faces, showing what is on them and its past runs. Any page can be pulled up to see how it connects.
- **Next step:** a template book spec toward this (see `docs/plan/DOC-ALIGNMENT-2026-11-30.md`, item 7).

1. **Guardian: own process, or a module in the clerk?** Agree with Claude: a **module inside the clerk binary**, with its own tests and **no write handle**. It gets read-only views of the template book and the library, and returns a verdict. Why: one binary is simpler to run on one small VPS, and keeping the guardian without any write path still keeps the writer from checking itself (axiom 9). If a later trial shows the module can reach the write path, split it into its own process.
2. *(Template-book half superseded by D2 in v4, confirmed by Matthew 6:34 PM EST. v4 explains that "below 0100" names pages inside a book, not a book. The slot-page half stands and is still open.)* **Where do the template book and slot pages live?** Prima's proposal: the template book lives in **static pages below `0100`**, and each pack page gets its **own slot pages**. This is the band question (sign-in **Q3**, card 2). It is **still Matthew's call**. Why: templates change rarely and are read by everyone, so they belong with the other fixed low pages. Slots change with each pack, so they sit with the pack page they serve.
3. **Grants when Matthew is away from a keyboard.** Keep **today's record shape**: an `--as matthew` entry marked **"typed by Prima as proxy (t641u)"**, citing his message id and the EST time of his yes. This is how P3's grant and today's unlock (0424 entry 29) were recorded. **Later:** the shop board holds a **queue** of grants, so Matthew gives a one-tap yes and the clerk records it as his. Why: the record already shows who typed it and whose yes it was, so nothing claims more than it shows.
4. **During construction.** **wf on GitHub keeps running** until the clerk takes over **claim and return**. Until then wf stays the authority for pack, claim, return, check, close and publish-pack. The sign-in service only shows live card state. Why: the clerk can't be trusted to write until it is built and tested locally (WO-SIGNIN-LOCAL-BUILD).

**One addition (Prima):** when the clerk records a return, it should **release the worker's lock by itself**. Why: today Grok-5 handed back P3 (0424.05.02) but left its face 05 lock on (0424 log entry 26). wf then refused Prime's override because the book page naming a Prime (`90.50.10.0000`) doesn't exist yet, and the lock was cleared only by Matthew's override typed by Prima as proxy (entry 29). A clerk that records the return and releases the lock in one step stops this from happening again. Until then, builder prompts tell each Grok to run `wf release` after `wf return`.

### v4 notes (Prima, about 6:10 PM EST)

**D2 confirmed by Matthew 6:34 PM EST.** v4 lists D2 as "Matthew, 2026-11-30, after 5:47 PM EST; exact time not recorded". Matthew confirmed it in answer to Prima's question: "Yes, the template book is 00.00.02". **5:40 PM approval is real:** Matthew t741u, 5:40 PM EST: "your answers are good to me". That is the approval v4 cites for D1, D3 and D4.

**N14 ruled by Matthew, t746u (6:35 PM EST): the guardian's checks go on face 02, next to each field, not on face 01.** In his words: "Yes I agree 02 is better for where the guardian works." This overrules v4's N14 line "01 law holds the guardian's checks" (left as Claude wrote it above). Face 02 holds each fill field with its check beside it; 03 still holds act and pull, 04 the why, 08 the map. Why (Prima's proposal he agreed to): the spec gives 02 "templates, formats, exact processes" and 01 "agents: the meaning of the page" (`seqAddr.md:150-151`), and keeping a field and its check in one table stops them drifting apart.

**N2. Which faces on a pack page hold the assignment and the sessions? Facts first.**

What wf at the live pin `3a88c649` does today:

- wf knows only faces `00`–`08` (`src/page.rs:8`, `FACES`). It has no face `09`.
- On a pack page (example: `90.50.10.0424` on `packs`) the faces are: `00` stamp (printed by wf), `01` agents card (goal and done-when; Prime replaces), `02` pseudo code (Prime replaces; empty on 0424), `03` menu (printed by wf), `04` dev space (goals and decisions by Prime, responses by the person), `05` work (printed from the log; one `05.NN` per pass, with its tail and claim), `06` prime notes (Prime appends), `07` labs ("Labs are not built in wf v0"; empty), `08` connections (Prime replaces). Who writes which face: `src/cmd.rs:251-256`. Names: `src/render.rs:503`.
- A lockout may be taken only on face `01`, `04` or `05` (`src/page.rs:335`, `src/cmd.rs:607`). `pack`, `claim`, `ret` (return), `check`, `signoff` and `close` all check the face `05` lock (`src/cmd.rs:391`, `:471`, `:719`, `:1000`, `:1073`, `:1131`). On 0424 the stuck lock was a face 05 lockout (entry 26).

What the spec says (`docs/spec/`):

- Face jobs (D24, `seqAddr.md:150-157`): `01` law, `02` schema, `03` operate, `04` user why, **`05` tasks: "passes, as counters"**, **`06` notes: "models leaving information: one counter per session"**, `07` reserved (not active), `08` map.
- `01-09` are system faces, "01-08 defined, 07 reserved, 09 unassigned"; `10-98` reserved for later customization; `99` reserved (`decisions.md:182`).
- "Faces 05 (tasks) and 06 (notes) are always counted" (`decisions.md:199`).

So: **05 is used** (passes, claim, lock). **06 is not free**: wf uses it for Prime notes, and the spec already gives it to sessions ("one counter per session"). **07** is reserved and not active. **09** is unassigned and unused by wf. **10–98** are reserved.

**Prima's proposed answer for N2:**

- **Assignment → on the pass counter `05.NN` itself**, as an entry (assignee, fencing number). No new face. Why: `05` is "passes, as counters" in the spec, and wf already keeps the claim and the lock there. The assignment is the target version of today's claim.
- **Sessions → `06.NN`, one counter per session**, exactly as the spec already says (`seqAddr.md:155`) and as v4's move table writes ("session `06.NN`"). Why: this is the face's own spec job, so it adds no new meaning (t661u). Prime's notes become notes inside Prime's own session counter. wf's uncounted "prime notes" use of 06 is the construction-era form and stays as is until the clerk takes over (D4).
- **Not 09.** Giving 09 a meaning would be a new face job and needs Matthew's ruling. Not needed if 06 is used as the spec says.
- In v4's example view, the "R" (return) row would sit on its pass counter: the spec's list of proposals awaiting the Director (E9) says a return lives "on its counter" (`decisions.md:612`; a proposal there, not settled).

This was Prima's proposal. Matthew has now ruled on it: see D8 below. D8 keeps assignment on `05.NN` and sessions on `06.NN`, and not 09, and refines the notes half so `06.NN` holds both notes and sessions.

### v6 notes (Prima, about 6:47 PM EST)

The v6 file itself has not reached Prima yet (**v6 file pending from Matthew**). These rulings come from Claude's note, passed on by Matthew. Matthew answered N16-N18 in chat with Claude, Nov 30, exact time not recorded; passed on to Prima at 6:46 PM EST (t750u). Status stays proposal, not seated. The v4 body above is left as Claude wrote it until the v6 file arrives.

**D8 (from N16).** wf's prime notes on face 06 stay as written. Each note and each session is its own `06.NN` counter. Sessions continue the numbering after the last note, and every entry is marked note or session. In Matthew's words: "I agree. We use the counter on face 06 so it holds a .nn so we can store additional notes."

D8 **refines Prima's N2 proposal**. N2 already put the assignment on the pass counter `05.NN` and sessions on `06.NN`, and said not to use 09. That still stands. The refinement is that `06.NN` holds both notes and sessions: each note is its own counter, not a note inside Prime's own session counter, and sessions pick up the number after the last note.

**D9 (from N17).** Every run (hand-in, verdict, release, re-open) is an entry on the pass counter `05.NN`. There is no counter per run. In Matthew's words: "I agree"

**D10 (from N18).** The clerk sends the whole face 02 table, each field with its check, plus 01 and 03. The guardian still runs every check. In Matthew's words: "yes that is good"

D10 agrees with the N14 ruling (t746u): checks live on face 02, next to each field. Sending the whole table does not stop the guardian running every check.

Still open: where the slot pages live; N1-N13 except N2 and N14; and N15. Each still has Prima's view beside it in `docs/plan/DOC-ALIGNMENT-2026-11-30.md`. No new questions.


=== END FILE ===

=== FILE: 02-design/background/kernel-design.md ===

# Kernel Architecture — Design Draft

**Project:** Workshop / Librarian / Sequence Address  
**Status:** Proposed architecture — for refinement, not promoted law  
**Root kernel address:** `00.00.00`

## 1. Purpose

The kernel is the shared foundation of the Sequence Address (SeqAddr) environment. It supplies the **operating agreements** that desks, shelves, books, pages, faces, and cards inherit. It should be the smallest sufficient collection of definitions and rules from which more specialized environments can be built.

The kernel does not perform all work and does not contain every project's content. Its job is to make the system's structure, permissible behavior, and recovery procedures understandable and consistent across scales.

**Governing design:** *Inherit the agreement. Write only the difference.*

The Axioms (`Axioms.md`, decisions E1-E7) provide the **shape** of the system's reasoning and responsibilities. SeqAddr provides its **geometry**: how information is located, identified, and connected. The kernel expresses these agreements in reusable forms that different readers can retrieve and apply.

## 2. Separation of Responsibilities

### Person — governing authority

The person establishes goals, delegates permissions, approves governing changes, and resolves matters beyond delegated authority. Leading a task is not the same as holding authority over it.

### Model — reasoning and proposals

The model interprets intent, investigates, drafts, questions, explains, and proposes. It uses kernel guidance and retrieved context to reason, but it must not treat plausible reconstruction or its own memory as authoritative source material.

### Compute — deterministic enforcement

Compute reads and validates the underlying records, resolves addresses and relationships, applies permissions and allowed state transitions, and commits authorized changes. Compute may report conflicts or missing information; it must not invent missing authority or independently decide a disputed human question.

### Database / book storage — persistent record

Storage preserves committed information, relationships, decisions, history, and especially **why** decisions were made. Its contents must be retrievable and inspectable without dependence on a particular LLM.

**Boundary:** The kernel **defines agreements**; compute **enforces machine-checkable agreements**; the model **reasons within them**; the person **governs authority**.

## 3. The Kernel Is Declarative Where Possible

The kernel should define reusable contracts rather than require special-purpose compute code for every new kind of page or work.

Examples of kernel-defined contracts:

- Valid identities, addresses, and inherited context.
- Page and card types and their permitted roles.
- Face responsibilities and requirements.
- Required relationships between face representations.
- Draft, working, review, seated, and retired states and allowable transitions.
- How overrides are declared and authorized.
- Validation rules and conditions requiring elevation to the person.
- How to recognize incomplete or conflicting information without inventing repairs.

Compute can interpret these contracts and enforce the deterministic portions. Richer or newly defined page types should generally be introduced through kernel definitions and authorized specialization, not through unrelated implementations of the same machinery.

**Limit:** A small set of safety-critical primitives must remain fixed in compute so that potentially missing, corrupt, or untrusted kernel content cannot redefine how the system initially reads or protects its own records.

## 4. Three Core Responsibilities

### 4.1 What exists?

Define the shared vocabulary and basic contracts of desks, shelves, books, pages, faces, cards, addresses, references, page types, and state. Establish where identity is recorded and how the correct representation is retrieved.

### 4.2 What is permitted?

Define inheritance, the boundaries of authority, local specialization, explicit overrides, permitted operations, and promotion requirements. The kernel should permit difference where authorized without allowing a child to silently replace a governing agreement.

### 4.3 How do we recover?

Define how to recognize missing, contradictory, stale, or damaged material. Preserve past recorded steps and the why behind changes. Recover from traceable sources and lawful connections, not from apparent similarity or model memory. Where evidence or authority is insufficient, report the gap and stop the affected operation.

## 5. Fractal Inheritance

The shared design grammar repeats through the SeqAddr hierarchy:

`Repository → Desk → Shelf → Book → Page → Face → Card`

The kernel supplies common agreements. Each more local environment inherits the applicable agreements and records only its necessary differences.

| Level | Primary role |
|---|---|
| Kernel (`00.00.00`) | Shared rules, templates, definitions, and defaults |
| Desk | Environment-specific policies and specializations |
| Shelf | Themed working context |
| Book | Localized definitions and persistent work |
| Page | One subject or information object |
| Face | A representation or responsibility within that page |
| Card | An individually retrievable piece of information |

Fractal does **not** mean identical copies at every scale. It means recognizable principles and relationships, applied according to each level's purpose and authority. Parent content should not be duplicated into children merely to make it locally visible.

The kernel may define a task board without storing every task, define a brand-card mechanism without accumulating every user's meanings, and define page types without holding every application-specific page.

## 6. Multi-Faced Kernel Pages

The kernel should use the same SeqAddr page architecture that it governs rather than becoming a separate, incompatible documentation format. Different readers need different representations of the same subject.

- **Face 00 — Identity:** page stamp and identity.
- **Face 01 — Law:** compact model-facing understanding and governing meaning.
- **Face 02 — Schema:** formats, templates, and precise procedures.
- **Face 03 — Operate:** compute-oriented operations, routing/menu, and authority references, where allowed by SeqAddr.
- **Face 04 — User:** readable explanation, design intent, and the preserved *why*.
- **Face 05 — Tasks:** working passes where appropriate.
- **Face 06 — Notes:** attributed observations and unresolved findings.
- **Face 08 — Map:** lawful relationships, dependencies, and navigation.

Not every page needs every face. The selected page type and its inherited contracts determine what is required. Readers should retrieve the relevant face and only the additional governing or connected information needed for the task.

The faces are different representations, **not equal sources of authority**. Conflicts should be identified and resolved by the governing agreements, not averaged into an invented compromise.

## 7. Bootstrap: How Compute Reads the Kernel

The kernel cannot be the sole source of instructions for reading itself. Compute needs a minimal, stable **bootstrap contract** that works before the kernel has loaded.

The bootstrap must know enough to:

1. Locate the repository's kernel at `00.00.00`.
2. Open the physical book format and recognize its supported version.
3. Parse the minimum address and record structure needed to find kernel definitions.
4. Check fundamental record integrity and refuse unsafe or incompatible material.
5. Load the kernel's validated agreements, then enable richer operations.
6. Report failure and retain a recoverable prior state rather than guessing when kernel loading fails.

The bootstrap should be deliberately small. Anything not required for safe initial reading and validation belongs in the kernel or a permitted local specialization.

## 8. Rules for Kernel Growth

Before adding a kernel rule or mechanism:

1. Find the existing agreement and its recorded why.
2. Check whether the requirement is truly shared across environments or belongs in a desk, shelf, book, or page.
3. Prefer extending an established contract over inventing an unrelated one.
4. Record the difference, its reason, its authority, and its links to the predecessor.
5. Test its effect at the local level and at the inherited level.
6. Preserve earlier states and require appropriate review before promotion.

A kernel that grows into a store of ordinary project work becomes harder to load, govern, and maintain. Keep it focused on reusable agreements and the means of understanding them.

## 9. Implementation and Validation Questions

The first prototype should prove that compute can safely bootstrap the kernel, retrieve its applicable contracts, and apply them to an ordinary book without copying all kernel content into that book.

Suggested checks:

- Can a child retrieve an inherited contract without duplicating it?
- Can a local difference be distinguished from an unauthorized contradiction?
- Can readers retrieve only the faces needed for a task?
- Can compute refuse invalid transitions without relying on an LLM's judgment?
- Can a person inspect a kernel rule, its why, its authority, and its revision lineage?
- Can the environment identify missing or stale governing material instead of constructing a plausible substitute?
- Can a previous valid kernel state be recovered after a failed update?

These are **proposed verification goals**, not claims that the implementation currently passes them.

## 10. Open Design Decision — Coordination

**Unresolved:** Should the kernel be strictly an inherited library of agreements, or should it also define how task routing and procedure selection are coordinated?

Two possible boundaries:

- **Structural/reasoning kernel:** Holds agreements, reasoning guidance, contracts, and reusable decision procedures. Compute selects and executes workflows. (The old kernel called this part the clerk; in Workshop it is the compute.)
- **Kernel-directed coordination:** Also defines routing criteria and reusable coordination policies, while the actual selection and enforcement still happen through compute and authorized agents.

A workable compromise may be to store **declarative routing rules and procedures in kernel faces** while keeping the coordinator itself outside the kernel. This is a proposal to test, not a settled rule.

## 11. Principle to Preserve

**The kernel preserves the agreements that make work intelligible and repeatable. It should not become the intelligence, the authority, or the storage of all work.**

The goal is that models and implementations may change while the system's identities, reasoning, decisions, relationships, and whys remain retrievable, inspectable, and recoverable.


=== END FILE ===

=== FILE: 02-design/background/seqAddr.md ===

# Sequence Address (seqAddr)

Reworked from `director/seqAddr.md` with the decisions in `decisions.md` (A1-A6, C1-C8, E). The axioms (`Axioms.md`) are the shape; this document is the geometry. The book file is in `format.md`, brands in `brands.md`, drafting in `drafting.md`, and the system overview in `Design.md`. Section numbers in brackets point to the decision behind each rule.

## What it is

A file type in which a page has several faces instead of one. Each face holds a different kind of information about the same page, for a different reader: agents, compute, users.

---

## 1. Address structure

### 1.1 Axes
Five axes, highest on the left, separated by dots. Widths are exact: `4442.1` is invalid. [A1.5]

| Axis | Width | Name | Role |
|---|---|---|---|
| `DD` | 2 | desk | highest controlling environment |
| `SS` | 2 | shelf | themed work space |
| `BB` | 2 | book | localized environment |
| `PPPP` | 4 | page | the work inside a book |
| `FF` | 2 | face | one view of a page |

A counter `NN` (2 digits, 01-98) may follow a face. Counters are not an axis and attach only to faces. [A1.4]

### 1.2 Reserved values on every axis
| Value | Meaning |
|---|---|
| `00` / `0000` | the owner of the level above, itself [A4.1] |
| `01-09` / `0001-0099` | reserved |
| `99` / `9999` | pointer: look for the next location [A5.1] |

### 1.3 Desks [A6.3]
| Desk | Use |
|---|---|
| `00` | kernel. Its own book is `00.00.00`. |
| `01-09` | kernel branches, downloaded into the repository as needed |
| `10-98` | user environments |
| `99` | reserved pointer |

Each repository is its own namespace and contains its own kernel. [A6.2, A6.4]

### 1.4 The owner rule
00 at any level means "the owner of the level above, itself". [A4.1]

| Address | Meaning |
|---|---|
| `DD.00.00` | the desk's own book |
| `DD.00.BB` | a desk book: owned by the desk, no shelf |
| `DD.SS.00` | the shelf's own book |
| `DD.SS.BB.0000` | the book's own page |
| `PPPP.00` | the page's own identity face |
| `FF.00` | a counted face's board |

### 1.5 Identity
Every container is identified by a page 0000, whose stamp holds its title. [A3.1]

| Container | Identity page |
|---|---|
| Book `10.11.21` | `10.11.21.0000` |
| Shelf `10.11` | `10.11.00.0000` |
| Desk `10` | `10.00.00.0000` |

A page is identified by its face 00, which holds the page stamp (address, title, state). Faces carry no stamp of their own. [A4.2]

---

## 2. Reading an address

### 2.1 The page is the anchor [A1.2]
The page is the only 4-digit axis, so any address containing it reads by position alone:

```
[DD.][SS.][BB.] PPPP [.FF][.NN] [.title][.tail]
```

- Right of the page: one group is `FF`, two are `FF.NN`.
- Left of the page, reading right to left: `BB`, `SS`, `DD`.
- Missing ancestors are taken from the active book.

| Written | Inferred | In active book `10.11.21` |
|---|---|---|
| `PPPP...` | DD, SS, BB | `4442.01` -> `10.11.21.4442.01` |
| `BB.PPPP...` | DD, SS | `12.2523.04` -> `10.11.12.2523.04` |
| `SS.BB.PPPP...` | DD | `30.12.2523` -> `10.30.12.2523` |
| `DD.SS.BB.PPPP...` | nothing | full address |

### 2.2 No page: a container address from the desk [A1.3]
`21` is desk 21, `10.11` is a shelf, `10.11.21` is a book. A sibling book in short form is written through its identity page: `21.0000`.

### 2.3 Leading dot: the active page [A1.6]
`.04` is face 04 of the active page, and `.05.03` is task 03 on it. If several pages are active, a leading-dot address is elevated to the user.

### 2.4 Short form is for users [A1.7]
Users may write short form. Models always write the full address and state it back when a user wrote short form, including where it was found if inherited.

### 2.5 Finding [A1.8, A2.9]
Reading needs only the rules above. Finding looks up in order:

```
book 10.11.21 -> shelf 10.11.00 -> desk 10.00.00 -> kernel 00.00.00
```

The first match wins. Books follow the kernel live: anything not overridden locally is found in the kernel. If nothing is found, the address is elevated to the user, never guessed.

---

## 3. Titles [A2]

- A word after `DD`, `SS`, `BB` or `PPPP` is a title. Faces never have titles: a face is `PPPP.FF` or `PPPP.FF.NN`. [A2.1, A2.2]
- A word after a face is a **card key**, not a title: `10.10.11.1014.01.ham` is card `ham` on face 01. A 3-digit group after a card is a brand number: `ham.002`. [C8.2]
- Characters: lowercase letters, digits, hyphens. Starts with a letter. No dots or spaces. [A2.3]
- Tail words are reserved and are never titles. [A2.5]
- A title is a label, not identity. `4442` and `4442.timer` are the same page, and several pages may share a title. [A2.4]
- Pages 1000 and up must have a title. Pages 0001-0999 may. Page 0000 has none. [A2.8]
- A title stored in a stamp is the truth. A title written in an address is checked against it, and a mismatch is elevated to the user. [A2.8, A3.2]

---

## 4. Tails [A2.5]

A tail follows a title or a face. Only a tail may follow a title.

| Level | Written | Tails |
|---|---|---|
| Page | `PPPP.title.tail` or `PPPP.tail` | `draft`, `retired` |
| Face | `PPPP.FF.tail` | `draft`, `retired` |
| Counter | `PPPP.FF.NN.tail` | `draft`, `pack`, `open`, `return`, `review`; bare = closed |
| Desk / shelf / book | none | state comes from the identity page: `10.11.21.0000.retired` |

| Tail | Meaning |
|---|---|
| `draft` | being written; not active |
| `pack` | ready to run |
| `open` | being run by a worker |
| `return` | what was done |
| `review` | under review |
| `retired` | previously seated, retired before removal |

Workflow state lives only on counters.

---

## 5. Faces

### 5.1 Face numbers [A4.3]
| Face | Name | For |
|---|---|---|
| `00` | identity | the page stamp |
| `01` | law | agents: the meaning of the page, in model-efficient cards |
| `02` | schema | model or compute: templates, formats, exact processes |
| `03` | operate | compute: operations for executing a card; the card menu; where authority comes from. Mainly in the kernel and desk books. |
| `04` | user | users: the why of the page, long form, for inspection |
| `05` | tasks | working agents: passes, as counters |
| `06` | notes | models leaving information: one counter per session |
| `07` | reserved | not active |
| `08` | map | links: authority, dependencies, what is needed to find and use the page. With face 00, where the page's lineage is kept, by the compute [E6] |
| `09` | reserved | unassigned |
| `10-98` | reserved | for later customization |
| `99` | reserved | |

### 5.2 Which faces a page needs [C1]
- A page needs face 00 and at least one of faces 01-06 or 08. Face 07 does not count.
- Draft faces count and are allowed on any page. A new page may start with only drafts.
- Retiring the last content face retires the page, and the compute updates every derived path to it.

### 5.3 Cards [C2, C8.9]
- A card is a `##` heading. Its key is the heading in title form (`Retry Policy` -> `retry-policy`), unique within a face. The same key on two faces is the same card.
- Field lines (`name: value`) follow the heading, then a blank line, then the body.
- A face's contents list is derived from its cards.
- Every card has a **card type**, given by a `type:` field or by the face's default (`rule` on 01, `schema` on 02, `menu` on 03, `why` on 04, `task` on 05, `note` on 06, `link` on 08). Card types are defined in the kernel.
- Any card, and the page stamp, may carry an `axioms:` field: a chain of axioms attached to it (`axioms: 7.8`). A cite runs nothing and permits nothing. [E2]

### 5.4 Face 04 is a full explanation [C3]
Every 01 or 02 card has a 04 card with the same key, written for a person:

```
## Job
source: [01 / Job], [02 / Job]
why: Routing should reduce reading without replacing the source.
<full explanation>
```

- Hard (the compute rejects the write): the 04 card exists, and has a `why:` line and a body.
- Findings (flagged for review): the 04 body copies the 01 body; the 01 card's keywords (its brands) are missing from the 04 card.
- User pages are mostly 04. A 04 section may have a 01 card, a brief of how a model should understand it, and a 02 card only when it describes a task process. [C6]

### 5.5 Face 03 [C6]
Face 03 is used mainly in the kernel and desk books. In a normal book it is allowed on the reserved pages (0001-0099), such as the dictionary.

### 5.6 Page types [C1.4]
- `type` is a field in the page stamp (face 00): `system`, `general`, `code`, `workflow`, `band`, `pointer`.
- Defined in the kernel, `owner: kernel-only`, inherited live. A type carries rules: required or forbidden faces, allowed page ranges, who may write, whether drafting applies.
- Default: the stamp's type, else the band head's default, else `general`. Changing a type goes through drafting and review.

### 5.7 Counted faces [A4.4, A4.5]
- A face is counted if and only if `FF.00` exists. `FF.00` is the board: every counter and its current tail.
- A counter without a board is invalid.
- A counted face is never seated. Plain `FF` on a counted face means `FF.00`. (History; t511 and t512 change this for face 05.)
Face 06 is counted and is never seated. Plain 06 means 06.00, the board of its notes.

Face 05 stays counted for its passes. A pass address is `DD.SS.BB.PPPP.05.NN`, from 05.01 through 05.98. Face 05 also carries a seat. The seat address is `DD.SS.BB.PPPP.05`, the page address plus face 05, with no counter. The board of the passes stays `05.00`. Plain `05` is the seat, not the board.

The seat holds the reviewer-built pass that can be run again, and the lessons learned. It is a copy of that pass. It does not rewrite any 05.NN. The last closed pass stays in the line. Face 01 is updated to name the seat, so a builder can be handed face 01 and run that 05 again.
- Faces 05 and 06 are always counted. Others may be counted on certain page types (for example 03 or 04 on a contents or dictionary page).
- A face without counters is seated at `DD.SS.BB.PPPP.FF`. `FF.draft` is its unseated draft. `FF.retired` is a previously seated face awaiting removal.

```
1523.05.00   board
  05.01  closed
  05.02  review
  05.03  open
  05.04  pack
```

---

## 6. Book page layout [A2.7]

The kernel is the template for `0000-0999` in every book.

| Range | Use |
|---|---|
| `0000` | book identity |
| `0001-0009` | special reserved pages |
| `0010-0019` | contents, dictionary, concordance and other required pages |
| `0020-0049` | localized behaviour: exists locally or is inherited |
| `0050-0099` | structural pages, mostly in the kernel or templates |
| `0100-0999` | standard bands modelled by the kernel |
| `1000-9998` | user space; users design their own bands |
| `9999` | book continuation |

A page in `0001-0099` that exists in a book is a local override of the inherited environment.

The dictionary is page `0012`, face 03, counted: an index from each word to its brand cards, in a fixed layout of sections (`brands.md`). [C8]

### 6.1 Bands [A2.6]
A page number reads as `NDNN`. `D`, the second digit, is the band.

```
0 4 23
N D NN     D = 4 = dev band, NN = 23 = item in the band
```

- Every band is exactly 100 pages, `PP00-PP99`.
- Every page at or above `0100` ending in `00` is a band head, holding the band's definition and contents.
- `PP99` is the band's continuation.
- Pages with the same `N` and `NN` in different bands form a set: `0423.timer` (dev) and `0523.timer` (build). Titles should match.

---

## 7. Continuation and links [A5, A6.1]

- 99 at any level is a pointer to the next location. It lists every valid path onward. Its face 08 records each target and the kind of link (continuation or child).
- A pointer may list several targets: several child desks, several continuations, or a fork.
- Every target's identity page links back. A one-way link is invalid.
- Each pointer's direct links are the source of truth. An ancestor's list of everything further down the chain is derived by walking the links, never edited by hand.
- Child desks take their own desk number. Hierarchy beyond the fixed depth exists only through links.
- Missing is a valid state: no `FF.00` means not counted, no `FF.99`, `PP99` or `9999` means no continuation. [A4.6]

### 7.1 Overflow
- **Counters:** once `FF.98` exists, `FF.99` points to the same face on the next free page in the same band. Counting restarts at `01`. Old counters never move.
- **Bands:** a full band continues through `PP99` to the next free hundred (`1099` -> `2100`). Bands never grow in place. Items in a continuation band link to their set explicitly in face 08.

---

## 8. Grammar

```
address    = container / page-addr / active-rel
container  = desk [ "." shelf [ "." book ] ] [ "." title ]
page-addr  = [ ancestors "." ] page [ "." page-end ]
ancestors  = book / shelf "." book / desk "." shelf "." book
page-end   = face-part / title [ "." page-tail ] / page-tail
active-rel = "." face-part
face-part  = face [ "." counter ] [ "." tail ] [ "." card [ "." brand ] ]

desk       = 2DIGIT
shelf      = 2DIGIT
book       = 2DIGIT
face       = 2DIGIT
counter    = 2DIGIT                       ; 00 board, 01-98, 99 continuation
page       = 4DIGIT
brand      = 3DIGIT                       ; 001-998
card       = LOWER *( LOWER / DIGIT / "-" )   ; not a tail word
title      = LOWER *( LOWER / DIGIT / "-" )   ; not a tail word
page-tail  = "draft" / "retired"
tail       = "draft" / "retired" / "pack" / "open" / "return" / "review"
```

Rules the grammar does not express:
- `retired` only without a counter; `pack`, `open`, `return`, `review` only with one.
- A counter requires its face's `00` board.
- Counter `00` is the board itself; write it as `FF.00`.
- Containers need their identity page to be legal.
- Pages 1000 and up need a title in their stamp.

Axiom chains are not addresses. A chain lives only in an `axioms:` field; its grammar is in `Axioms.md` and decision E3. A one-digit mark is an axiom, never an axis: every address axis is at least two digits.

---

## 9. Not yet designed

See `claude/alignment-notes.md` for the full list. In short:

- C1.4: whether continuation pages share the `pointer` type.
- C4: how the compute holds and traces face 08 links.
- C5: authority precedence between levels.
- C7: notes metadata.
- C8.7, C8.10: failures against assumed brands only; where a new brand card goes.
- D: drafting mechanism (proposed in `drafting.md`), task failure paths, claims.
- Proposals awaiting the Director that touch this document: a task and ticket split of face 05 counters, link kinds for face 08, and a concordance page (decision E9).

---

## 10. Versioned note v1, 2026-11-19: work addresses (t413u, t420)

Added by Designer. This is a new step after sections 1-9. No line above is changed (Axioms.md:23). Where this note and an older line differ, this note is the later step; the older line stays as written.

Authority: the Director, t420 (`docs/review/DIRECTOR-WORDS-t420.md:7-8`): "Yes, add the t413u rules to seqAddr.md as a versioned note". The rules come from t413u (`DIRECTOR-WORDS-t413u.md:7`, `:9`) and t420 (`:4`, `:6`, `:10`).
Why: wf pages were started at book 00, page 0001 (90.10, 90.20, 90.30 and 90.50.00.0001). He called it drift (`DIRECTOR-WORDS-t413u.md:9`: "We have drifted in this design."). This section was silent on where work may start.

### 10.1 The rules, in plain words

1. **Desk, shelf and book 00-09 are for the system only. Work starts at 10.** "the first valid location for a desk for work would be 10. shelf the same thing book the same thing." [t413u.md:7]
2. **`DD.SS.00` is the shelf's authority book. Only the system writes there.** "90.50.00 would be a shelf's authority book." and "You shouldn't write there without it being system level." [t413u.md:7]
3. **Pages 0000-0099 are reserved. 0020-0099 are system only, never job work.** "Also pages 0000-0099 are reserved." [t413u.md:9]; "No, 0020-0099 are system only" [t420.md:10]
4. **For now, work starts in band 0400. The band head, the page ending in 00, is the band's door.** "start your work in 0400 for pages for this." and "with 0400 being the door as it ends in 00." [t413u.md:9]; "Yes, the band head is the band's door" [t420.md:4]. Job pages sit on `NN01-NN98` (the head is the door, and `PP99` is the continuation).
5. **A job's packs live on the job page's own face 05, as `05.NN` counters.** "A pack lives on the job page's own face 05" [t420.md:6]; "It goes into the page 05.NN next open counter." [t223u.md:8]
6. **99 on any axis, `PP99` and `9999` are not work pages.** They are pointers and continuations: section 1.2 (line 31), section 6 (lines 226 and 242), section 7 (line 249). Desk 99 is a reserved pointer (line 39).

### 10.2 How this reads alongside the older lines

- Line 30 (`01-09` reserved on every axis) and line 38 (desks `10-98` are user environments): rule 1 adds that the same holds for shelf and book. The first work value on each is 10.
- Line 29 (`00`, "the owner of the level above, itself") and line 50 (`DD.SS.00`, "the shelf's own book"): rule 2 names that book the shelf's authority book, written only by the system. The word "door" for `00` comes from `DIRECTOR-RULINGS.md:5`.
- Lines 219-223 (the page layout below 0100) and line 228 (a page in `0001-0099` is a local override): rule 3 adds that none of these hold job work.
- Lines 224-225 (`0100-0999` kernel-modelled bands; `1000-9998` user space): rule 4 places current work in band 0400, inside the kernel-modelled range, "for this" (t413u.md:9). It does not close user space at 1000 and up.
- Line 241 ("a band head"): rule 4 adds that the band head is also the band's door. This updates the reading at `DIRECTOR-RULINGS.md:57` ("Door" only for the all-zero sentinel), which stays as written.
- Line 242 (`PP99` continuation) and lines 257-258 (overflow): rule 4's job range `NN01-NN98` follows from them.
- Section 9 (not yet designed) is unchanged. Still open: who wf records as the starter of a page (`DIRECTOR-WORDS-t420.md:11-12`, not answered directly).

Code mirror: `crates/seqaddr-core/src/addr.rs` (`axis_role` :204-211, `page_kind` :239-252) already marks these kinds. It does not yet refuse work at them; that is wf job 90.50.10.0403.

---

## 11. Versioned note v2, 2026-11-19: the lab band and stage bands (t432u, t434)

Added by Designer at 2:16 PM EST. This is a new step after section 10. No line above is changed (Axioms.md:23). Where this note and an older line differ, this note is the later step; the older line stays as written.

Authority: t432u (`docs/review/DIRECTOR-WORDS-t432.md:16`): "The labs should be a separate page in it's own band. we might have 10 stage bands but only need 30 labs for all of it. We want those labs to be reusable. So a seperate band for storing them makes sense to me." And t434 (`DIRECTOR-WORDS-t434.md:24`, `:26`): "Yes, the lab band is 0700-0799" and "Yes, stage bands are 0400, 1400, 2400 and so on". The link rule comes from t425u (`DIRECTOR-WORDS-t425u.md:3`): "each page should be linked to the test lab for it. We don't need to copy paste lab code a bunch of times."

Lock check before this write: no open pass points at this file. The only passes not closed are 90.50.10.0401.05.01 and 0402.05.01, packed on the box, never published, dropped (their face 06, entry 7), and their AGENTS.md does not link seqAddr.md. Rule: t381u (`DIRECTOR-WORDS-t381u.md:8`): "It never changes mid pass only after review and before a new draft starts".

### 11.1 The rules, in plain words

1. **Labs have their own band, `DD.SS.BB.0700-0799`.** The second digit 7 is the band (line 233). Its band head `0700` is its door (section 10, rule 4). Labs sit on `0701-0798`. `0799` is the band's continuation (line 242), not a lab. [t434.md:24, t432u]
2. **A lab is reusable.** One lab serves many work pages, across stage bands. Lab code is not copied into each page. [t432u; t425u.md:3]
3. **A lab is joined to a work page by links, not by its number.** Each work page links to its lab and the lab links back on face 08 (line 157); a one-way link is invalid (line 251). Lab `0701` is not the lab for `0401` because both end in 01. The set rule at line 243 (same `N` and `NN` in different bands) does not join a lab to a work page. [t425u.md:3, t432u]
4. **Stage bands are one per thousand, second digit 4: `0400, 1400, 2400 ... 9400`.** Each is a dev band (line 237). With ten stage bands none of them lands on the lab band. Matthew said "and so on" (t434.md:26); `9400` as the last is the reading of that, since `10400` is not a page number. [t434.md:26]

### 11.2 How this reads alongside the older lines

- Lines 224-225: `0700` sits in the kernel-modelled range. `1400-9400` sit in `1000-9998`, "user space; users design their own bands". Stage bands there are placed by t434 for this build; this note does not close user space to users.
- Line 243 (sets across bands) is unchanged for the bands it covers; rule 3 only says a lab is not joined by it.
- Face 07 stays "reserved, not active" (line 156); lab links are on face 08 by hand until wf writes links.

### 11.3 Not in this note

Q13 (t434.md:28, "Yes, stages 3 and 5 go ahead, marked door open not proof") is about what a stage may claim while stage 2 is parked, not about addresses. It is recorded in `docs/design/ROADMAP-2026-11-18.md` note v4, not here.


=== END FILE ===

=== FILE: 02-design/background/seqpage.md ===

# The page file (.seq)

Status: **draft, `9`** (not yet through a hostile trial). Built by the SEQPAGE lane, 2026-11-11.
Governs: Director rulings R3 (this file type), R4 (plain ASCII), R5 (a draft shows why), R7 (override pages), R8 (draft address), R9 (no face sentinels), R10 (face 00 is the registry; page 0000 has only face 00). R1's door now names only the zero sequence on the desk, shelf, book and page axes (R9).
Implementation: `crates/seqpage` (library and the `seqpage` command). Open choices are marked `7` here and listed in `seqpage-QUESTIONS.md`.

---

## 1. What it is

A `.seq` file holds **one page** with all its faces, as plain text a person can read top to bottom.

- **The book is the real copy (R3).** A `.seq` file is a view: exported from a book, imported back.
- **Import is a proposal.** Importing never writes a book. New writes in the file become one proposal for the compute's queue (format.md 1.2, 4.1).
- **Lossless.** book -> `.seq` -> book gives back every entry of the page exactly: every field, every body, every entry number.
- **Append-friendly.** When the book gains entries, a fresh export only **adds** lines. The only lines that may change in place are derived lines (`key := value`, section 7), which are never imported.

## 2. File name

```
DD.SS.BB.PPPP.title.seq        10.11.21.1001.bob.seq
DD.SS.BB.PPPP.seq              00.00.00.0000.seq    (page 0000 has no title, A2.8)
```

- The address is the full page address. The title is the title field in face 00 (the registry), when it is a legal title word (seqAddr 3).
- A page without a title in its stamp has no title in its name.
- A name whose title disagrees with face 00's title is **elevated** to the user (A2.8), never fixed silently. A name whose address is not the page's address is an error (axiom 8).

## 3. Characters and lines

**R4: plain ASCII only.** Every character of a `.seq` file is printable ASCII `0x20`-`0x7E` or newline `0x0A`. Nothing else:

| Refused | Example | Write instead |
|---|---|---|
| tab | `U+0009` | spaces |
| carriage return | `U+000D` (Windows line ends) | newline only |
| accented letters | `e` with an accent, `U+00E9` | plain letters |
| em / en dash | `U+2014`, `U+2013` | `--` or `-` |
| curly quotes | `U+201C` `U+201D` `U+2018` `U+2019` | `"` and `'` |
| section sign | `U+00A7` | `section` |
| any other byte | emoji, control characters, bytes that are not UTF-8 | |

- The reader refuses the file at the **first** such character and names its line, column and code point (rule `R4`).
- A JSON escape cannot smuggle one in: a quoted value or JSON field whose decoded text holds a refused character is refused too (`"caf\u00e9"`, `"a\tb"`).
- Export refuses a book entry holding one, naming the entry (`@13 body holds U+00A7 ...`). Such a book is damaged under R4 and must be fixed in the book first.

The file is a sequence of lines, each ending in a newline. Line kinds, by how the line starts:

| Starts with | Kind |
|---|---|
| `seqpage 1` | magic line (line 1 only) |
| `= ` | face section header |
| `== ` | counter section header |
| `--- ` | block header |
| `key: ` | field (inside a block) |
| `key := ` | derived line (under a section header or block header) |
| `\|` | body line (inside a block) |
| `~ history` / `~ end` | history start / file end |
| `@` | history line (between `~ history` and `~ end`) |
| (empty) | separator |

Any other line is refused (`seqpage 3`).

## 4. The registry comes first (R10)

What face 00 holds (stamp, type, registry fields per type) is drafted in `face00.md` (DRAFT, R12, R19). The checker reports face 00 problems as findings, never errors (face00.md section 5). A draft face 00 also shows `why-draft :=` in the registry section.

```
seqpage 1
= 00 registry 10.11.21.1001.00
title := bob
state := draft
registry := draft
faces := 01 draft, 04 draft
type := general
axioms := -
lineage := 10.11.21.1001 < 10.11.21 < 10.11.00 < 10.00.00 < 00.00.00
source := book 10.11.21 @7
```

- Line 1 is `seqpage 1` (format and version). Line 2 opens the **registry section**: face 00, which on every page is the registry, the place that lists the page's faces (R10). It is not a sentinel (R9). It also holds the page's stamp (address, title, type, state, axioms, lineage) and its type field (R12, DIRECTOR-RULINGS.md:53-54; R19, :74-76; layout in face00.md, DRAFT). The page's address is read from this header.
- A file without a registry section first is refused (axiom 7). A second one is refused (axiom 1). The old header `= 00 door` is refused (axiom 8: wrong face name).
- Derived lines (section 7):
  - `faces :=` is what the registry lists: each face the page has, with its state (`counted` for a face with counters).
  - `registry :=` is the state of face 00 itself.
  - `title`, `type`, `axioms` are read from the stamp fields in face 00's body when present (`-` when not). Where they live is settled: S9 is closed by R12 ("The stamp should go in the .00 as the reg location", DIRECTOR-RULINGS.md:53-54) and R19 (face 00 holds the stamp, the type and a per-type registry, :74-76); see seqpage-QUESTIONS.md S9 and DECISIONS-LOG D151, D152. Still open: whether page state is the stamp `state:` or the page tail (DECISIONS-LOG D44, QUESTIONS-FOR-DIRECTOR QD08, kernel/QUESTIONS.md Q31), and the page 0000 title (face00.md F1). (Fixed by FOLLOWUPS, 2026-11-11; this line used to call S9 open.)
  - `state :=` is the page state from the core (`live`, `draft`, `retired`).
  - `lineage :=` is the address written down (axiom 6): the page, then the A1.8 lookup chain (book, shelf, desk, kernel). Face 08 links are not included (`7`, S3).
  - `kind :=` appears where a ruling names the page: `book door (R10: face 00 only)` on page 0000, `override (R7)` on pages 0001-0009.
- Then come the registry's blocks: every entry on face 00, and any entry on the page address itself (for example a page `tail` to `retired`).

### 4.1 Page 0000 has only face 00 (R10)
A book's door page `DD.SS.BB.0000` has face 00 and nothing else. A face section other than 00 in a 0000 file is refused (rule `R10`), and export refuses a book that has one (the book must be fixed first).

### 4.2 Override pages (R7)
A local override is its own page in 0001-0009. It states what it changes, why it is there, why it is needed and what it should achieve. The file marks such a page `kind := override (R7)`. Where those four statements sit (cards? fields?) is open (`7`, S10); the file does not check them yet.

## 5. Face sections

### 5.1 Faces
```
= 01 law 10.11.21.1001.01
state := draft
source := book 10.11.21 @8
```
- `= FF name DD.SS.BB.PPPP.FF`: the face number, its name from seqAddr 5.1 (`law`, `schema`, `operate`, `user`, `tasks`, `notes`, `map`, ...) and its seated address.
- Faces appear in number order, each once, and only when the page has entries on them. A missing face is simply absent: missing is a valid state (A4.6).
- `state :=` is the face slot's state from the core: `draft` (only `FF.draft`), `seated`, `seated+draft`, `retired`, `absent`.
- **Drafts (R8, R5).** A draft is addressed `DD.SS.BB.PPPP.FF.draft` and exists only while the face is being drafted (drafting.md: the copy that keeps seated work from being replaced from memory). Draft blocks sit in their face's section. A block that marks a face draft with a `tail: draft` field on the seated address is refused (rule `R8`). When the face is in draft, `why-draft :=` shows **why** (R5): the `reason` field of the entry that opened the draft (a `put` to `FF.draft` or a `copy`), else the first line of the first `note` on it, else `7` with a finding (rule `R5`). Where the reason is stored is provisional (S7).

### 5.2 Counters
```
= 05 tasks 10.11.30.1501.05
counters := 01 closed

== 05.01 10.11.30.1501.05.01
state := closed
source := book 10.11.30 @6 @7 @8 @9 @10
```
- **Faces have no sentinels (R9):** there is no `FF.00` and no `FF.99`. A counted face lists its counters and their tails in the derived line `counters :=`; that list is not an address.
- Each counter is a `== FF.NN address` section under its face header, in number order, with `NN` from 01 to 98. A counter section or block at `FF.00` or `FF.99` is refused (rule `R9`). Its blocks are every entry on that counter: the pack, the claim, the return, the review, the close.
- `state :=` on a counter is its tail word on the board (`draft`, `pack`, `open`, `return`, `review`, or `closed` for bare).

## 6. Blocks

A block is one write: either an entry already in the book, or a write you propose.

### 6.1 Block header
```
--- @8 put 10.11.21.1001.01        a booked entry: number, op, address
--- new put 10.11.21.1001.06.01    a proposed write: op, address
```
- `op` is one of the book ops: `put`, `tail`, `snapshot`, `copy`, `note`, `merge`, `promote`, `use`.
- The address must be on this page (axiom 8) and must belong to the section the block sits in (axiom 8).
- Booked blocks keep book order inside a section (axiom 6). An entry number appears once in the file (axiom 1).
- `new` blocks come **after** the booked blocks of their section: new work is added after the past, never in front of it (axiom 6).

### 6.2 Fields
```
at: 2026-11-11T19:30:00Z
by: prima-kernel-seed
tail: draft
proposal: prima-kernel-seed:10.11.21.1001
```
- One `key: value` line per field of the entry, after the header and before the body.
- Order: `at`, `by`, `tail`, `from`, `to`, `proposal`, `cites`, `outcome`, `of`, `state`, then any other field in name order. Fields the core adds later (for example R2's `approved_by` and `trial`) are written the same way with no change to this format.
- A booked block must have `at` and `by` (axiom 7).
- A `new` block **cannot** carry `at`, `by`, `n`, `proposal`, `of` or `state`: the compute stamps those when it books the write (axiom 1). The proposer is named once, at import.
- A field written twice is refused (axiom 1). A field that would not survive into the book entry (null, wrong type, unknown on a proposal) is refused.

### 6.3 Values
- A text value is written **raw** when it is plain: not empty, no leading or trailing space, does not start with `"`, and would not read as JSON (`12`, `true`, `null`, `[...]`, `{...}`).
- Otherwise it is written as a **JSON string**: `to: ""` (bare, closed), `count: "12"`.
- A number, true/false, list or object is written as **compact JSON**: `cites: 12`.
- Only this one form is accepted for each value, so a file has exactly one canonical text.
- A field whose key is not a lowercase word (`a-z`, `0-9`, `-`, `_`) is written `x: {"Key":value}`.

### 6.4 Body
```
| ## bob
| type: brand
| brand: bob.001
|
| ## cats
```
- Every body line starts with `| ` (bar, space). An empty body line is a lone `|`.
- The body is the face's Markdown exactly as in the book. **Cards are its `##` headings** (seqAddr 5.3): a card is a named block inside the face, with its field lines, a blank line, then its text.
- A block with no `|` lines has no body. A block with one lone `|` has an empty body.
- Because every body line is prefixed, nothing in a body can be mistaken for structure.

## 7. Derived lines

```
title := bob
cards := bob, cats
```
- `key := value` lines are **computed** on export and **checked** on read. They are never imported.
- They are optional when reading (a person writing a `new` block need not add any), but one that is present must match what the entries give, or the file is refused (axiom 8: a copy never becomes what it points to).
- The page's state is found by replaying the page's own entries through the core's rules (`BookState::apply`, default `Policy`). A page other than 0000 is replayed after a stand-in book door registry `DD.SS.BB.0000.00` that never appears in the file. If the entries do not replay, every state value shows `7` and the check reports it as a finding.

| Where | Lines |
|---|---|
| registry section | `title`, `state` (page: `live`, `draft`, `retired`), `registry` (face 00 slot), `faces`, `type`, `axioms`, `lineage`, `kind` (0000 and 0001-0009 only), `source` |
| face section | `state`, `why-draft` (when in draft), `source` (when the face has its own entries); `counters` (when it has counters) |
| counter section | `state`, `source` |
| block | `cards` (card keys in order; `7` if the body's cards do not parse) |

`-` means face 00 has no such field. `7` means it could not be computed.

## 8. History and end

```
~ history
@7 put 10.11.21.1001.00
@8 put 10.11.21.1001.01
@9 put 10.11.21.1001.04
~ end
```
- One line per booked entry, in book order: number, op, address. It is the page's line of writes across all faces, and it only grows (axiom 6).
- Every booked block has a history line and every history line has a block (axiom 7). They must agree on op and address (axiom 8).
- `new` blocks are not in the history: they are not booked yet.
- `~ end` is the last line. A file without it is cut off (axiom 7). Nothing may follow it.

## 9. Export

`export(book, page)` refuses a page whose book entries break R4, R8, R9 or R10, naming the entry; the book must be fixed first. Otherwise it takes every entry of the book whose address is on the page, in book order, and writes the layout above. Book-level entries (a `snapshot`, addressed to the book) belong to no page and stay in the book.

Reassembling a book from all its pages' files plus its book-level entries gives back the same entries, byte for byte (tested on every book in `books/` and `docs/spec/examples/sources/`).

## 10. Import

`import(file, book?, by)`:
1. Parse and check the file (sections 3-8).
2. With the book: every booked block must equal the book's entry with that number. An edited past entry is refused (axiom 6: change it with a `new` block). A booked number the book does not have is refused (axiom 7.8). A file from another book is refused (axiom 8). Book entries for the page that the file lacks are a finding: the file is behind; export again.
3. The `new` blocks, in file order, become the proposal `{"by", "ops": [...]}` of the lane contract (`POST /propose`). Nothing is written. The compute validates it like any other proposal and books it all or nothing.

## 11. Errors

Every error names its line, a code, the rule (`seqpage N` or `R4`, `A2.8`) and, where one applies, the axiom.

| Code | Axiom | When |
|---|---|---|
| `invalid` | - | malformed line or value; any character outside R4 (rule `R4`); a draft not addressed `FF.draft` (`R8`); `FF.00` or `FF.99` (`R9`); a face other than 00 on page 0000 (`R10`) |
| `missing` | 7 | no registry section, no `~ end`, no `at`/`by`, history and blocks do not match |
| `missing` | 7.8 | a booked block points at an entry the book does not have |
| `conflict` | 1 | second registry section, an entry or field written twice |
| `authority` | 1 | a `new` block carrying a compute stamp (`at`, `by`, `proposal`, ...) |
| `lineage` | 6 | blocks or history out of book order; `new` before booked; a booked entry that differs from the book |
| `connection` | 8 | a block on another page or in the wrong section; a derived line that disagrees; a header address or face name that is wrong; a file from another book |
| `elevate` | - | file name title differs from face 00's title (A2.8) |

Findings (reported, never blocking): a draft with no recorded reason (R5, axiom 7); the page has no face 00 entry (C1.1); the page's entries do not replay under the core; the file is behind its book; nothing to propose.

## 12. The command

```
seqpage export <book-file> <DD.SS.BB.PPPP> [--out FILE | --dir DIR]
seqpage export <book-file> --all --dir DIR
seqpage import <file.seq> [--book BOOK-FILE] [--by NAME] [--books DIR]
seqpage check  <file.seq> [--book BOOK-FILE]
```
JSON out; exit 1 on any error. `import --books DIR` also runs the core's `validate` as a dry run and prints its verdict; it still writes nothing.

## 13. Examples

| File | Shows |
|---|---|
| `examples/00.00.00.0051.seqaddr.seq` | the kernel page 0051 seqaddr, exported from `examples/sources/00.00.00.ruled.book`; every face is a draft with no recorded reason, so each shows `why-draft := 7` |
| `examples/10.11.21.1001.bob.seq` | the Bob test page: brand cards `bob` and `cats` on 01 with their 04 whys, as drafts |
| `examples/10.11.30.1501.timer.seq` | a workflow page: seated faces, a finished drafting cycle on 01 (`copy`, `note`, `merge` citing its note, `promote`), an open draft on 04 that shows its reason (R5), a task counter through `pack -> open -> return -> review -> closed`, a session note |
| `examples/proposals/10.11.21.1001.bob.seq` | the Bob page with one `new` block: session 2's note answering "what is my name" from the card. Imports to a one-op proposal that the core approves in a dry run. |
| `examples/proposals/10.11.21.1002.seq` | a hand-written file for a page not yet in the book: registry and 04 as `new` drafts (`.00.draft`, `.04.draft`) only. Imports to a proposal that creates the page. |

`examples/sources/` holds frozen copies of the books the examples come from, so the golden tests do not move while other lanes edit `books/`. They are put in the rulings' form by the SEQPAGE lane, provisionally, until KERNEL lands the same rulings in `books/`:
- `00.00.00.ruled.book`: the kernel book of 2026-11-11 with non-ASCII characters replaced (R4: `U+00A7` -> `section `, `U+2014` -> `--`, `U+2013` -> `-`, curly double quotes -> `"`), the entry `0000.04` dropped (R10), drafts readdressed `FF.draft` with no `tail` field (R8), entries renumbered. No text changed otherwise.
- `10.11.21.book`: the sample desk book, drafts readdressed (R8).
- `10.11.30.book`: hand-written for this document (`0000.04` dropped under R10).

**Regenerate after KERNEL and CORE land R5-R10:** the golden files depend on the core's replay (states) and on these frozen copies. When `books/` follows the rulings, re-copy the sources from `books/` and rerun `seqpage export` for each example; the golden tests show any difference.

## 14. Open (`7`)

See `seqpage-QUESTIONS.md`. Settled by rulings: S6 (R8). Open: S1-S5, and new S7-S10 (where a draft's reason lives; what face 00's body holds as the registry; where title and type live; the shape of an override page).


=== END FILE ===

=== FILE: 02-design/rulings/DECISIONS-INDEX.md ===

# Decisions index

state: draft. made: 2026-11-11, lane DESIGN.
why: each decision appears here once, with every place it is written, so repeats fold into one line.

**Status words**
- **spec**: settled by the spec. The spec's own "settled" marks, and S01-S12 as approved directions [decisions.md:621].
- **ruling**: settled by a Director ruling, R1-R4 [DIRECTOR-RULINGS.md].
- **open**: not settled. This covers proposed items, items the spec marks open, and settled items that are now in a clash or conflict. The O-number is the question in `OPEN.md`.

`rv#` is the number in Prima's 58-decision list [prima-review:24-97]. Citation keys are the same as in `DESIGN.md`.

## Rulings

| # | Decision | Sources | Status |
|---|---|---|---|
| D01 | The full-zero sequence on any axis (`00`, `0000`) is the door. Older words (owner, identity, sentinel, board) mean the same spot. | [R1]; replaces seqAddr.md:29,44,64, decisions.md:160,175; K01 | ruling |
| D02 | At this build stage, a face may be seated without the Director's eyes after a hostile trial from another view, recorded as `approved-by: build-stage (R2)`. Open questions stay with him. | [R2] | ruling (who counts as another view: O1) |
| D03 | The book is the real copy. A `.seq` file holds one page as a view, exported and imported, and import goes through the queue. The round trip loses nothing. | [R3] | ruling (layout: O22) |
| D04 | Stored files use printable ASCII plus newline only. Anything else is rejected on write, and a book holding it is reported damaged. | [R4]; answers core-trial 1 | ruling |

## Address

| # | Decision | Sources | Status |
|---|---|---|---|
| D05 | Seqaddr is a new file type: one page with many faces. | v2:5-7, seqAddr.md:7, format.md:12, AGENTS.md:33-34 | spec |
| D06 | Five axes, `2.2.2.4.2`: desk, shelf, book, page, face. Highest on the left. | v2:12-19, seqAddr.md:14-22; rv1 | spec |
| D07 | Widths are exact, never padded. | seqAddr.md:14, decisions.md:39; rv5 | spec |
| D08 | A counter `NN` follows a face only, runs 01-98, and is not an axis. | v2:33,37,40, seqAddr.md:24, decisions.md:36; rv4 | spec |
| D09 | The 4-digit page is the anchor, and groups read by position. Missing ancestors come from the active book. | seqAddr.md:71-86, decisions.md:14-30; rv2 | spec |
| D10 | No 4-digit group means a container address read from the desk. A sibling book is written `21.0000`. | seqAddr.md:89, decisions.md:33; rv3 | spec |
| D11 | A leading dot means the active page. If several pages are active, it goes to the user. | seqAddr.md:92, decisions.md:41-48; rv6 | spec |
| D12 | Users may use short form. Models write the full address and say it back, with where it was found. | seqAddr.md:95, decisions.md:51; rv7 | spec |
| D13 | One address space per repository, and each repository holds its own kernel. | seqAddr.md:41, decisions.md:253,265, format.md:15; rv32 | spec |
| D14 | Desk 00 is the kernel, 01-09 are kernel branches, 10-98 are users, and 99 is a pointer. | seqAddr.md:36-39, decisions.md:256-260; rv33 | spec |
| D15 | 01-09 (and 0001-0099) are reserved on every axis. | seqAddr.md:30 | open (O32; v2 clash 7 [prima-review:136]) |
| D16 | The address grammar. | seqAddr.md:264-291 | spec (title placement: O34) |
| D17 | A one-digit mark is an axiom, never an address part. | seqAddr.md:293, decisions.md:561, Axioms.md:5 | spec |

## Titles

| # | Decision | Sources | Status |
|---|---|---|---|
| D18 | A title starts at the first dot group that isn't strictly digits. | v2:22-29, seqAddr.md:110, decisions.md:69 | open (O34, held) |
| D19 | Title characters are lowercase letters, digits and hyphens, starting with a letter. | seqAddr.md:112, decisions.md:75; rv10 | spec |
| D20 | A title is a label, not identity, and pages may share one. | seqAddr.md:114, decisions.md:78; rv11 | spec |
| D21 | The stamp's title is the truth. A title in an address is checked against it, and a mismatch goes to the user. (Folds A2.4, A2.8 and A3.2.) | seqAddr.md:116, decisions.md:133,152; rv15 | open (O34, held: v2 clash 1) |
| D22 | Pages 1000 and up must have a title, 0001-0999 may, and 0000 has none. | seqAddr.md:115, decisions.md:131-132, v2:104; rv14 | open (K17 folded into O34; the 9999 exemption is O28) |
| D23 | Tail words are reserved and never titles or card keys. | seqAddr.md:113, decisions.md:88, seqAddr.md:280 | spec |

## Faces and cards

| # | Decision | Sources | Status |
|---|---|---|---|
| D24 | The face jobs: 01 law, 02 schema, 03 operate, 04 user why, 05 tasks, 06 notes, 07 reserved, 08 map. | v2:66-94, seqAddr.md:147-160, kernel-design.md:96-103; rv58 | spec |
| D25 | Face ranges: 09 is unassigned, 10-98 are for later, and 99 is reserved. | seqAddr.md:158-160, decisions.md:182-184; rv24 | spec |
| D26 | Face 00 holds the page stamp (address, title, state), and faces carry no stamp of their own. | seqAddr.md:64, decisions.md:176; rv23 | open (O2: v2:58 puts a stamp on every face) |
| D27 | A page needs face 00 plus one of 01-06 or 08. Face 07 doesn't count. | seqAddr.md:163, decisions.md:274; rv34 | open for door pages (O9) |
| D28 | Draft faces count, and a new page may start with only drafts. | seqAddr.md:164, decisions.md:277; rv35 | spec |
| D29 | Retiring the last content face retires the page, and derived paths update. | seqAddr.md:165, decisions.md:280; rv36 | spec |
| D30 | A card is a `##` heading. Its key is the heading in title form, the same key on two faces is the same card, and a face's contents are derived. | v2:60-61, seqAddr.md:168-170, decisions.md:298-301; rv38 | spec |
| D31 | Field lines come first, then a blank line, then the body. | seqAddr.md:169, decisions.md:508 | spec |
| D32 | Every 01 or 02 card has a 04 card with `why:` and a body (hard). A 04 that copies 01, or is missing its keywords, is a finding. | v2:75-76, seqAddr.md:175-185, decisions.md:339-357; rv39 | spec (across inheritance: O8) |
| D33 | When a 01 card and its 04 card disagree, it goes to the user, and neither governs. | decisions.md:357, decisions.md:575 | spec |
| D34 | User pages are mostly 04, which may hold user ideas with no 01 or 02. | v2:75-77, seqAddr.md:186, decisions.md:405 | spec |
| D35 | Face 03 is allowed in the kernel and desk books anywhere, and in normal books only on 0001-0099. | v2:71, seqAddr.md:189, decisions.md:404; rv43 | spec |
| D36 | Card types: each face has a default, and the types are defined in the kernel as kernel-only. | seqAddr.md:171, decisions.md:505-522; rv52 | spec (brand row: O17) |
| D37 | Page types live in the stamp and are defined in the kernel. The default is stamp, then band head, then `general`. | seqAddr.md:192-194, decisions.md:282-290; rv37 | spec (pointer split: O35) |
| D38 | Any card, and the stamp, may carry `axioms:`, and a cite permits nothing. | seqAddr.md:172, decisions.md:552-554, Axioms.md:5 | spec |
| D39 | Face 06 holds one note counter per session, recording the model, what it refers to, and why. | v2:83-87, seqAddr.md:155 | spec (fields: O37) |
| D40 | Face 08 holds the links: authority, dependencies, and what is needed to find and use the page. | v2:91-94, seqAddr.md:157, decisions.md:368; rv41 | open (how they are held: O36) |

## Tails and state

| # | Decision | Sources | Status |
|---|---|---|---|
| D41 | Counter tails: draft, pack, open, return, review. Bare means closed. | v2:44-51, seqAddr.md:128, decisions.md:96; rv12 | spec |
| D42 | Face tails: `FF.draft` is unseated, and `FF.retired` waits for removal. | v2:52-54, seqAddr.md:127, seqAddr.md:201; rv12 | spec |
| D43 | A seated face is bare `DD.SS.BB.PPPP.FF`, with no tail or counter. | v2:38-39, seqAddr.md:201, decisions.md:198 | spec (counted faces: O6) |
| D44 | Page tails are `draft` and `retired`. Containers take state from their door page. | seqAddr.md:126,129, decisions.md:99,172; rv13 | open (O5: stamp or tail) |
| D45 | Workflow state lives only on counters. | seqAddr.md:140, decisions.md:99; rv13 | spec |
| D46 | `draft` means "not active". | seqAddr.md:133 | open (O3: is a draft found?) |
| D47 | `retired` refuses `pack`, `open`, `return` and `review` without a counter. | seqAddr.md:287 | spec |

## Door, sentinels, counted faces, links

| # | Decision | Sources | Status |
|---|---|---|---|
| D48 | Every axis has two sentinels, all-0 and all-9, which are special spots and never normal pages. | v2:97-101, seqAddr.md:26-31 | spec + ruling (D01) |
| D49 | Page 0000 must exist for a book to be legal. | v2:102, seqAddr.md:290, decisions.md:143; rv21 | spec |
| D50 | Desk door `DD.00` and shelf door `DD.SS.00`, written as nested pages `DD.00.00.0000` and `DD.SS.00.0000`. | v2:105,108, seqAddr.md:58-62, decisions.md:145-149; rv21-22 | open (O14: v2 clash 4) |
| D51 | `DD.00.BB` is a desk book with no shelf. | v2:27, seqAddr.md:49, decisions.md:166 | spec |
| D52 | A face is counted only if `FF.00` exists. 05 and 06 are always counted, and others by page type. | seqAddr.md:197-200, decisions.md:196-199; rv25 | open (O6, O29) |
| D53 | A counted face is never seated, and plain `FF` means `FF.00`. | seqAddr.md:199, decisions.md:198; rv26 | open (O6: v2 clash 3) |
| D54 | `99` at every level is a pointer, never content. It lists every path onward in face 08, and many targets are allowed. | v2:106,109, seqAddr.md:249-250, decisions.md:213-227; rv28 | spec |
| D55 | Every target links back, and a one-way link is invalid. | v2:106, seqAddr.md:251, decisions.md:230; rv28 | spec |
| D56 | Direct links are the truth. Ancestor lists are derived and never hand-edited. | seqAddr.md:252, decisions.md:237; rv29 | spec |
| D57 | Missing is a valid state. | seqAddr.md:254, decisions.md:205; rv27 | spec |
| D58 | Overflow: `FF.99` goes to the next free page in the band, and `PP99` goes to the next free hundred. Bands never grow in place. | seqAddr.md:257-258, decisions.md:246-250; rv30-31 | spec (exact allocation: O47) |

## Book layout and bands

| # | Decision | Sources | Status |
|---|---|---|---|
| D59 | The kernel is the template for 0000-0999. 0100-0999 are standard bands, 1000-9998 are user space, and 9999 is continuation. | seqAddr.md:215-226, decisions.md:115-125; rv19 | spec |
| D60 | Below 0100: one reserved range or four. | decisions.md:120 vs seqAddr.md:220-223 | open (O24) |
| D61 | A page in 0001-0099 is a local override. | seqAddr.md:228, decisions.md:120 | spec |
| D62 | Page numbers read `NDNN`, where D is the band. Bands are 100 pages, and each `xx00` at 0100 and up is a band head. | seqAddr.md:233-242, decisions.md:102-111; rv16-17 | spec |
| D63 | Pages across bands form a set by matching numbers. | seqAddr.md:243, decisions.md:112; rv18 | open (O13: F.2 wants links both ways) |
| D64 | The dictionary is page 0012, face 03, counted, and it is only an index. | seqAddr.md:230, decisions.md:424-432, brands.md:15; rv47 | spec (03.00: O16) |

## Brands

| # | Decision | Sources | Status |
|---|---|---|---|
| D65 | A brand is one meaning of a word, `word.NNN` running 001-998, with a brand card. | brands.md:13-14, decisions.md:418,443; rv45 | spec |
| D66 | A word after a face is a card key, and a 3-digit group after it is a brand. | seqAddr.md:111, decisions.md:421, brands.md:47; rv46 | open (O12: v2 clash 5) |
| D67 | Brand cards hold forms (case-sensitive), meaning and meters. Only the compute writes meters, and they are exempt from drafting. | decisions.md:435-440,484, brands.md:51-61, drafting.md:39; rv48 | spec |
| D68 | Each book keeps its own dictionary, and the kernel gives a small base. | decisions.md:443, brands.md:78; rv49 | spec |
| D69 | The fixed dictionary layout `03.10-03.61` by letter share. Boundaries are estimates until checked. | decisions.md:446-481, brands.md:82-92; rv50 | spec |
| D70 | Resolving a word: meters, then the last used, then the default, then the ordinary meaning, and the assumption is stated back. | decisions.md:496-501, brands.md:65-70; rv51 | spec |
| D71 | A new meaning is asked for, then drafted by the compute, and the user's yes is its review. | decisions.md:503, brands.md:74, drafting.md:41 | spec |
| D72 | Keywords on cards are brands. | decisions.md:360; rv40 | spec |
| D73 | Failures count only against an assumed brand. | decisions.md:493 | open (O38) |
| D74 | Where a new brand card goes. | decisions.md:525 | open (O39) |

## Drafting

| # | Decision | Sources | Status |
|---|---|---|---|
| D75 | Never rewrite a face from memory. The 8 steps run copy, notes, merges, read again, then hand back for review. | drafting.md:7-18, decisions.md:309-318; rv53 | spec |
| D76 | A brand-new face starts as an empty draft and still goes through notes. | drafting.md:20 | spec |
| D77 | The compute enforces drafting with the ops copy, note, merge and promote. `put` only creates. | drafting.md:22-35, decisions.md:320-330, format.md:86-97 | open (O20) |
| D78 | Derived content is never drafted. | drafting.md:40, format.md:102 | spec |
| D79 | How review is recorded, and what happens on a reject. | drafting.md:45 | open (O1, O40) |

## Books and compute

| # | Decision | Sources | Status |
|---|---|---|---|
| D80 | A book is one file. Every container is a book file, and exporting is copying the file. | format.md:20-30; rv54 | spec |
| D81 | A book is an add-only log, and state is a replay. | format.md:60-67, Design.md:26; rv56 | spec |
| D82 | One JSON line per entry, line 1 is the header, and face bodies are Markdown. | format.md:69-81 | spec (draft entry shape: O11) |
| D83 | Boards, contents and ancestor lists are derived, never written. | format.md:102 | open (O6: clashes with format.md:123) |
| D84 | Snapshots let replay start late. | format.md:87,104-105 | open (O30) |
| D85 | One compute per repository owns every book. Reads are open, writes are proposals, and only the compute writes. | format.md:14-18, Design.md:47, AGENTS.md:39-42; rv55 | spec |
| D86 | First claim wins, because the queue approves one at a time. | format.md:42 | spec |
| D87 | Write lifecycle and validation checks. | format.md:109-125 | open (the section is marked proposed, format.md:109) |
| D88 | Proposals can hold several ops, all or nothing. | format.md:100 | open (O20) |
| D89 | Whatever the compute can't resolve goes to the user, never guessed. (Folds A1.6, A1.8, A2.8 and A3.2.) | format.md:131, seqAddr.md:104, decisions.md:56 | spec |
| D90 | The core and compute are in Rust, and the app is TypeScript with Next.js, using the core as WebAssembly. | format.md:137-149, Design.md:44-49, AGENTS.md:53; rv57 | spec |
| D91 | The compute boots from a small fixed contract before the kernel loads. | kernel-design.md:109-122, decisions.md:613 | open (O31) |
| D92 | The kernel defines agreements, the compute enforces them, the model reasons, and the person governs. | kernel-design.md:35, AGENTS.md:42, Axioms.md:13 | spec (kernel-design itself is proposed, :4) |
| D93 | Client transport, fork merging, hardware. | format.md:155-157, Design.md:96-97 | open (O42, O43, O46) |

## Finding

| # | Decision | Sources | Status |
|---|---|---|---|
| D94 | Find looks up book, shelf, desk, then kernel. The first match wins, and books follow the kernel live. (Folds A1.8 and A2.9.) | seqAddr.md:97-104, decisions.md:55,128; rv8, rv20 | spec (drafts: O3, override: O8, retired: O21) |
| D95 | A difference that contradicts the parent needs a named, approved override. | Axioms.md:15, decisions.md:398 | open (O8) |
| D96 | Authority runs desk, shelf, book, and a grant reaches only down. | decisions.md:390 | spec |
| D97 | User levels 00 (admin, kernel), 01 (power), and 04 (basic). | decisions.md:378-387 | spec for 00, 01 and 04; open for 02, 03 and 05-09 (O15) |

## Workflow loop

| # | Decision | Sources | Status |
|---|---|---|---|
| D98 | `.003` as a whole. | workflow-loop.003.md:3 | open (O7) |
| D99 | S01: bind every grant to an approval ID and an exact N4 revision. | decisions.md:627, workflow-loop.003.md:88 | spec |
| D100 | S02: evidence in proportion to risk. | decisions.md:628, workflow-loop.003.md:75,144 | spec |
| D101 | S03: close at the bare counter, and record the outcome (passed, failed, blocked, needs-authority, abandoned). | decisions.md:629, workflow-loop.003.md:166 | spec |
| D102 | S04: pack accepted, MVP done, and promotion are three separate things. | decisions.md:630, workflow-loop.003.md:89,219 | spec |
| D103 | S05: band counterparts are not continuations. | decisions.md:631 | spec |
| D104 | S06: a derived, read-only handoff manifest. | decisions.md:632, workflow-loop.003.md:220 | spec |
| D105 | S07: work-card keys are `w01`, `w02` and onward. | decisions.md:633, workflow-loop.003.md:126 | spec |
| D106 | S08: check targets by intent (depend, modify, create). | decisions.md:634 | spec |
| D107 | S09: count passes per frame, and track repeated blockers. | decisions.md:635, workflow-loop.003.md:260 | spec |
| D108 | S10: independent review, with a mandatory N7 trial for governing changes. | decisions.md:636, workflow-loop.003.md:199-200 | spec |
| D109 | S11: one valid claim, its owner, and recovery terms. | decisions.md:637, workflow-loop.003.md:206 | spec (details: O47) |
| D110 | S12: N4 questions and N5 packs are on separate boards, linked explicitly. | decisions.md:638, workflow-loop.003.md:92 | spec |
| D111 | Code lives in the repo, not in the book. | workflow-loop.003.md:70 | spec (Director, 2026-11-11) |
| D112 | The loop: draft, pack, open, return, review, closed. Lint and close are the compute's. | workflow-loop.003.md:163-177 | open (O7, O19) |
| D113 | Gravity: 1-3 passes is normal, pass 4 asks the why questions, and pass 6 halts. | workflow-loop.003.md:258-267 | open (O7, O48) |
| D114 | The workflow band map: 0300 build, 0400 dev, 0500 jobs, 0700 colab (F.2). | decisions.md:640-648, workflow-loop.003.md:40-49 | open (O13) |
| D115 | A return lives on its counter. | decisions.md:612, workflow-loop.003.md:181 | open (O26) |
| D116 | What written permission is. | decisions.md:594 | open (O25) |

## Axioms

| # | Decision | Sources | Status |
|---|---|---|---|
| D117 | The nine axioms, with their numbers and order. | Axioms.md:13-29, decisions.md:533-548 | spec |
| D118 | Cite grammar: a dot orders, a comma splits, and only 3 takes M, P or C. `7.8` is not `8.7`. | Axioms.md:5-7, decisions.md:558-566 | spec |
| D119 | The cold set before a write is `1.7.8`. | Axioms.md:9, decisions.md:564 | spec |
| D120 | Every piece of work has a lead. | Axioms.md:17, decisions.md:568-570 | spec |
| D121 | A 01 card is the packed form of its 04 card. | decisions.md:575 | spec |
| D122 | Lineage is kept with the page, on faces 00 and 08, by the compute. | decisions.md:577-582, seqAddr.md:157 | spec |
| D123 | Nothing is promoted without a hostile pass from another view. | Axioms.md:29, decisions.md:586-590 | spec (identity of the view: O1) |
| D124 | The axioms' page number and face names. | decisions.md:598, Axioms.md:3 | open (O10, O27) |
| D125 | The axioms are the shape, and seqaddr is the geometry. | AGENTS.md:27, Design.md:53, kernel-design.md:15 | spec |

## Proposals still waiting (E9)

| # | Decision | Sources | Status |
|---|---|---|---|
| D126 | A concordance (word to page). | decisions.md:606 | open (O18) |
| D127 | Face 05 task and ticket split, and patch and strike. | decisions.md:604-605 | open (O44, O45) |
| D128 | Link kinds, owner class, note fields. | decisions.md:609-611 | open (O36, O8, O37) |
| D129 | Does the kernel steer routing, or only hold agreements? | kernel-design.md:153-162 | open (O31) |

> **Not counted, Nov 30 2026 (Prima):** the core design proposal `WORKSHOP-CORE-DESIGN-2026-11-30.md` (one writer, guardian gate, template book, sign-in through the clerk) is waiting for Matthew. It has no D-number yet and is not in the totals below. It would touch the "Books and compute" and "Workflow loop" rows if seated. Since then, Matthew ruled (t743u, 5:45 PM EST) that the template book is a new book separate from the work book; see the design's "Prima notes". Also recorded in those Prima notes, and not given index D-numbers: D2 confirmed (6:34 PM EST); N14 (t746u, checks on face 02); and D8-D10 from N16-N18 (t750u). Status stays proposal, not seated. The design's D8-D10 are not these index D-numbers.
>
> **Dec 1 2026, 1:03 PM EST (12:03 PM CST), widget t765s3441 (Prima):** Claude's v16 was reviewed against our decisions (`docs/plan/CORE-DESIGN-v16-REVIEW-2026-12-01.md`). Matthew ruled on the eight conflicts. These are rulings on that review. They do not seat the design, and they are not given index D-numbers (Claude's CD-D11–CD-D50 would collide with the rows above). v16 stays a proposal, not seated. In short: (C2) a worker sees only its assigned book; lead access is decided later; (C3) during construction the lead (Prima) may register, later an automated compute process; (C4) drop Claude's page 0010 registry, face 00 stays the registry (R19, R25, R36); (C7) build one read-only secret check before the clerk's first write; (C8) key store is later, close and publish-pack stay Prime-only, key hashes never go in an export; (C9) keep the GitHub mirror, Claude's D47 is overruled, sign-in Q6 stands; (C12) some fields lock, some can be edited, every change is tracked like Google Docs (Prima's reading of how this fits R30, R32 and R34 is in the review, not a rewrite of those rulings); (C14) cloud Groks must be able to sign in, first server test runs on Matthew's PC when it is on.
>
> **Dec 1 2026, 1:58 PM EST (12:58 PM CST), widget t766s3450 (Prima):** Claude's v17 was reviewed (`docs/plan/CORE-DESIGN-v17-REVIEW-2026-12-01.md`). Matthew answered N-1 and N-2. These are rulings on that review. They do not seat the design, and they are not given index D-numbers. v17 stays a proposal, not seated. (N-1) Move the tunnel out of CD-D58 into its own proposal (S3). Matthew picks the tool, free only, and no account is made without his yes. (N-2) Build a thin per-builder key first. Only a hash is kept, and it is never exported. Cloud sign-in stays off until that thin key exists. This adjusts the Dec 1 1:03 PM EST ruling 5 / CD-D55 ("key store later") for the cloud test only. The full key store stays later. N-4 uses Prima's wording (he did not ask for a single list): the user list is open fields on face 00 of the book's page 0000; NN00 stays the band's assignment list.

## Totals

Counted from the tables above. "spec + ruling" (D48) counts as spec.

- **spec:** 88
- **ruling:** 4
- **open:** 37
- **all:** 129

A spec row with an open part in brackets counts as spec. That part is asked in OPEN.md.


=== END FILE ===

=== FILE: 02-design/rulings/DIRECTOR-RULINGS.md ===

# Director rulings (given in chat; these govern over older spec wording)

## R1 — 2026-11-11 2:38 PM EST — the zero sequence is the door
Director's words: "a 00seq is the door 00 and 0000 are the same as a full zero sequence."
Meaning: on any axis, the full-zero sentinel (`00` for a 2-digit axis, `0000` for the page axis) is the **door**. Older spec wording that calls it owner, identity, or board refers to this same location; use the word "door".

## R2 — 2026-11-11 2:44 PM EST — build-stage approval
Director's words: "Approval without my eyes is fine for this stage of the work."
Meaning: during this build stage, a face may be seated without the Director's review once it has passed a hostile trial (axiom 9) from a different view than its maker. Record it as `approved-by: build-stage (R2)` with the trial reference, so every such seat can be found and re-reviewed later. This does not let anyone answer an open Director question (those stay 7 in QUESTIONS.md).

## R3 — 2026-11-11 2:46 PM EST — the page file type (.seq)
Director asked for a new file type that holds one multifaceted page. Ruling: the **book is the real stored copy**; the `.seq` page file is a **view** you export from a book and import back (import goes through the normal proposal queue). Round trip book -> .seq -> book must be lossless.

## R4 — 2026-11-11 2:54 PM EST — plain characters only
Director's words: "Remove accented letters from being used. We want a simple storage design for now. So limited characters is fine."
Meaning: stored files (books, .seq pages, addresses, titles, card text) use plain ASCII only: printable characters 0x20-0x7E plus newline. Any other byte (accented letters, emoji, tabs, CR) is rejected on write with a clear error, and a book holding one is reported as damaged on read. This is a simplicity choice for now and may widen later.

## R5 — 2026-11-11 2:55 PM EST — drafts are found (answers kernel Q2)
Director's answer to Q2: "Yes. Draft faces count and lookups find them."
Meaning: when the only copy of a face is a draft, resolution finds it (seqAddr.md:164 "Draft faces count"; books follow the kernel live, decisions.md:128). The result must still show the face's state as draft so a reader can tell it is unseated. Where a seated face and a draft both exist at the same spot, the seated face wins.

## R6 to R10 — 2026-11-11 3:03 PM EST — answers to kernel Q1-Q6
Director's words (t64u), quoted then read:

**R6 (Q1)** "Axioms exist outside of the book as a 00.axioms on the desk."
Read: the axioms are not a page inside a book (so not page 0050). They sit at desk level in the desk's 00 spot, titled axioms. Working address: `00.00.axioms` on the kernel desk (7 until the Director confirms the exact address).

**R5 follow-up (Q2)** "Yes it can be looked up but also why is it a draft?"
Read: a draft is found (R5), and the lookup should show why it is a draft (its reason/notes), not just that it is one.

**R7 (Q3)** "When a local override happens it exists in the reserved face pages of 0001-0009. Then it states what its changing, why it's there, why it's needed, what it should achieve. It might not change any faces but some structure or behavior. Those are 0020-0049 for behavior and 0050-0099 for structural."
Read: an override is written as its own page in the book's reserved range 0001-0009. It states: what it changes, why it is there, why it is needed, what it should achieve. Its target may be a face, a behavior (0020-0049) or a structure (0050-0099). An override does not silently replace a face in place.

**R8 (Q4)** "Only if its a draft. See the drafting.md to understand why we have the draft so we don't replace an existing work from memory."
Read: `FF.draft` exists only while a face is being drafted. It is the copy drafting.md step 1 makes so seated work is never replaced from memory. A draft is addressed as `...PPPP.FF.draft`.

**R9 (Q5)** "Faces do not have sentinels. Only pages, books, shelves and desks."
Read: no `FF.00` and no `FF.99`. Counted faces have no door; counters run 01-98 only. Sentinels (00/99 and 0000/9999) apply only to the desk, shelf, book and page axes. Narrows R1 to those axes.

**R10 (Q6)** "Page 0000.00 is the only location that exists. 00 is a registry location on a page, because it's multi faceted."
Read: on a book's door page 0000, face 00 is the only face. On any page, face 00 is the registry: the place that lists the page's faces (it is not a sentinel, per R9). So a door page needs no content face.

## R11 — 2026-11-11 3:07 PM EST — common questions, solved by key words (answers kernel Q7)
Director's words (t65u): "The what is my name will become part of a common questions people ask list. When we see a version of this, it becomes linked as a sentence; it works like brands do. This is how we let the compute solve. So when it sees prepositions, paired with key words like 'what' + 'name' + 'my' we can use those to solve and give the best guess. Most people only have a few important words when they write or say something. We use this as how we solve. Then compute should be complex enough to parse the words and find what it should hand to the model. It should list 1-3 pieces from that the model can use its intelligence to solve, or ask the model about another option. Otherwise it should ask the person what they are saying, probing them for more detail until the compute and model can solve and resolve their prompt."
Read:
- There is a **common questions list**. Each entry is a sentence pattern that works like a brand card: a set of key words (e.g. what + my + name) linked to what answers it (e.g. the user's name -> the `bob` card).
- The compute pulls the few important words out of a prompt (key words plus the small linking words), matches them to the list and to brand cards, and ranks the best guesses.
- It hands the model **1 to 3 pieces**. The model uses its own judgment to solve from them, or asks the compute for another option.
- If nothing fits well enough, the compute asks the person what they mean, probing for more detail until it can be resolved.
- New phrasings of a known question get linked to that question, the way new forms are added to a brand.

## R12 to R18 — 2026-11-11 3:11 PM EST — answers to kernel Q8-Q14 (t66u, numbered 1-7 = Q8-Q14)
**R12 (Q8, also seqpage S9)** "The stamp should go in the .00 as the reg location."
Read: the stamp (address, title, type, state) lives in face 00, the page's registry location. A page's state is kept in the stamp in face 00.

**R13 (Q9)** "I like bands, it's a band because it binding together a set of pages into a work space."
Read: a band head (N?00) keeps the word "band". A band binds a set of pages into a work space. "Door" is only the all-zero sentinel (R1, narrowed by R9).

**R14 (Q10)** "Yes."
Read: a face may be seated while its page's door is still a draft.

**R15 (Q11)** "No."
Read: a brand card on face 01 does not need a 04 card (decisions.md:521 card-type table wins over :353 for brands).

**R16 (Q12)** "door"
Read: the dictionary's 03.00 is a door. TENSION with R9 ("Faces do not have sentinels"): held as 7 and asked back to the Director. Builders do not resolve it.

**R17 (Q13)** "Its broken into 4 sections. Each one has it's own important. 0000-0019 are static 0020-0099 aren't just locations."
Read: below 0100 the book is split into four sections, not one reserved range (Q13 option B). 0000-0019 are static; 0020-0099 are working pages, not just locations (0020-0049 behavior, 0050-0099 structure). The exact four-way split is 7: seqAddr.md lists 0000, 0001-0009, 0010-0019, 0020-0049, 0050-0099 (five rows); asked back to the Director.

**R18 (Q14)** "The matching would be in the hundreds range as in workflow. So N4CC, CC is a counter space, so if you have a workflow from N3-N7 then N403.IDE-design would match N503.IDE-design. They are matched by the CC and the title."
Read: pages in different bands belong together when their last two digits (CC, the counter space inside the band) AND their title match. Example: N403.IDE-design and N503.IDE-design are one set across bands N3-N7.

## R19 — 2026-11-11 3:12 PM EST — what face 00 holds (answers seqpage S8/S9)
Director's words (t67u): "It's a registry location, it can hold a stamp, a registry, it's type. Each page type can have a different set of registry fields to use. But we have the stamp portion, a types field, that sort of thing. Fill out what is missing but that is what I am thinking."
Read: face 00 is the registry location. It holds (a) the stamp portion (address, title, state, axioms, lineage), (b) the page's type, and (c) a registry whose fields depend on the page type: each type defines its own set of registry fields. Builders are to draft the missing detail (the common fields and the per-type field sets) as a draft for the Director to see, never as settled law.

## R20 — 2026-11-11 3:14 PM EST — what counts as a "different view" for an R2 trial (answers design O1)
Director's answer (widget on t68s322): "Yes, a fresh session of the same model counts as a different view."
Read: a hostile trial run by a fresh session (a new subagent that did not build the face) satisfies R2's "different view", even on the same model. The builder's own session never trials its own work.

## R21 — 2026-11-11 3:25 PM EST — no override pages during this build
Director's answer (widget t68s326, "Who approves an override page?"): "No overrides for now. we build them in. But because we are working children desks can have override we are working on the app it's self right now."
Read: while we build the Workshop app itself, nothing is changed by an override page. Changes are built straight into the pages, the kernel or the app. Override pages (R7, 0001-0009) stay in the design for child desks later. The approver question is deferred until then. The sample override page 10.11.21.0001 is parked (not used), and R7 code stays but is not exercised.

## R22 — 2026-11-11 3:50 PM EST — every design choice recorded; seated 05 per page is its MVP work pack
Director's words (t77u): "I want you to make every design choice recorded. As the seated 05 for each page should explain what you learned and become the seated pack of work to achieve the MVP for each page that links back to the overall design. Keep moving forward save questions."
Read: (1) every design choice made in the build is written down with its source. (2) Each page gets a face 05 that says what was learned building that page and holds the work pack to reach that page's MVP, linking back to the overall design (docs/design). That 05 is seated (under R2 after a fresh-session trial, R20). (3) Builders keep moving and save questions instead of stopping.

## R23 — 2026-11-11 6:41 PM EST — the seated 05 is the best version of the pack (t79u)
Director's words (t79u): "So the seated 05 is for the best version of the pack. So a pass might need 3-5 fixes, the 05.02 might solve those issues. But when a page is done, we build the best version of the pack so it solves the issues models run into before they run it. Does that make sense?"
Read: This confirms R22: face 05 is seated. What is seated is the best version of that page's pack. During a pass, the pack (05.02) may change to cover the 3-5 fixes that come up. When the page is finished, we build and seat the best pack, so it already solves issues models run into, before the next model runs it. Earlier seated packs stay as the best so far; a better version is seated (after a fresh trial, R2 and R20) when the page is done. Held 7: whether an older seated 05 is un-seated when the new best version is seated, or both remain and the newer one wins.

## R24 — 2026-11-11 6:45 PM EST — climb 05.CC, then reseat an update; this aligns with axiom 6 (t80u, t81u)
Director's words (t80u): "Also we keep climbing the 05.CC so the best pack might change so we finish the original work it's 05.01-06 Then we seat 05. It needs an update we expanded the scope of that page or it MVP. So we run 05.07 built from the seat and the changes. AFter 3 more passes. The page is complete again and we reseat an update to 05."
Director's words (t81u): "this is to make it align with axiom 6. lineage matters."
Read: We climb the 05 counter (05.CC) as work proceeds. The first stretch is 05.01 through 05.06; when that original work is finished, we seat 05 (the best pack, R23). If the page's scope or its MVP then grows, we do not rewrite the seated pack. We start 05.07, built from that seated pack plus the new changes. After further passes, when the page is complete again, we reseat an update to 05. This is so it aligns with axiom 6 (Lineage): every piece descends from something; a change is a new step in the line, made visible; the past is not rewritten, because rewriting a step breaks the line — add the new step after it. The "05.01-06" and "3 more passes" are the shape of the climb, not a fixed count that every page must hit. This also settles the R23 hold 7: the older seated 05 stays in the line (it is not rewritten); the new best pack is seated as an update, after a fresh trial (R2 and R20).

## R25 — 2026-11-11 6:49 PM EST — face 00 is the registry root; a 00.counter lists prior fingerprints (t82u, answers Q51)
Director's words (t82u): "So I can see we have an exception for 00 it's special by being this registry root concept. That we don't seat 00 in the same manner. We record the changes onto 00 but we might need a 2nd 00.counter  Where its a list of the previous fingerprint before the changes  are made.  We count and compare the change.  Does that work?"
Read: Yes. Face 00 is special because it is the registry root, so it is not seated in the same manner as other faces. Changes are still recorded onto 00. A second face, a 00 counter (00.CC), holds a list of 00's fingerprint as it was just before each change. We snapshot that fingerprint first, then make the change, then count and compare: the old fingerprint, the change, and what 00 is now. This keeps the line (axiom 6) without needing face 00's own fingerprint to stay frozen. The list must be its own face, not lines inside 00, or writing the list would again change 00's fingerprint. This answers Q51 / QD05 (where the seat record lives): seat records may still be written onto 00; the line of 00 itself is kept on the 00.counter face. Held 7: whether those 00.counter faces are themselves seated in the normal way, and how the list climbs (00.01, 00.02, ...) when a new fingerprint is added.

## R26 — 2026-11-16 11:24 AM EST — R3 updated: small files are stored; whole books are an export (t171u, t175u)
Director's words (t171u, answer 2): "Yes we can keep small files then have the ability to export books later."
Director's words (t175u, 1): "yes change R3"
Read: this updates R3 (above, not rewritten, axiom 6). The stored form is today's small files. A whole-book .seq file is an export made from them, not the stored copy.

## R27 — 2026-11-16 11:24 AM EST — R4 updated: only face 04 must be human-readable (t171u, t175u)
Director's words (t171u, answer 1): "Our systems design needs to be understandable by our tech documentation But we want it fast for models and compute to work. Hench the multi faced design. So no it doesn't need to be. It can just be code. for every face other then 04."
Director's words (t175u, 2): "Update R4."
Read: this updates R4. Face 04, the person's face, stays plain readable text. Every other face may be stored as compact computer code (binary), for model and compute speed.

## R28 — 2026-11-16 11:16 AM EST — face 09 is the page's log (t171u)
Director's words (t171u, answer 3): "agreed 09 is log, we keep a short log in 00 if you think that is a superiour design."
Read: face 09 is the page's log. A short log in 00 is allowed only if shown to be better. Prima's view: it is not better, because 00 must stay small and rarely rewritten (R25). Held 7 until the Director sees the plan's answer.

## R29 — 2026-11-16 11:17 AM EST — people edit face 04 the Google Docs way (t171u, t172u)
Director's words (t171u, answer 4): "A user should be able to modify and change their documents in 04."
Director's words (t172u): "go with Google's approach."
Read: edits to face 04 are kept as a log of small changes plus full snapshots now and then. The current view is the latest, and old versions are never changed (axiom 6). Held 7: the t171u words "So they can't be changed" were asked back to the Director.

## R30 — 2026-11-16 11:24 AM EST — links use the page address and title; registered pages lock (t171u, t175u)
Director's words (t171u, answer 5): "We use the seqaddr system. our 2.2.2.4.title we don't include the face its a sub group of the page."
Director's words (t175u, 3): "Once a book is complete, changing pages shouldn't be possible anymore. A new copy can be made and reworked. But the original work shouldn't changed. Once a page is linked to and registered with the book it shouldn't change."
Read: a link points to a page's address plus its title (for example 2.2.2.4.title), never to a face. Once a page is registered and linked in a book, or the book is complete, that page is locked: no rename, no change. Rework goes into a new copy. So links never break. Held 7: how this fits face 04 edits (R29). Prima's reading: edits happen while a page is a draft, and registration locks it.

## R31 — 2026-11-16 11:47 AM EST — answers to the .seq lock and page questions (t184u, answering Prima's t183s712)
Each answer below replies to Prima's proposed answer with a why (t183s712). His words are quoted, and the reading follows.
1. Lock: "I agree, once it's linked it can't be used for anything else it's done. Even if the page is retired. It never is rewritten. OUr design is made so you can point to a new page to keep the chain going or write a new one. Once a address is given a title it exists and doesn't change anymore. it would break too much to allow it to be open"
Read: once an address is given a title, that pairing is fixed forever. Once a page is linked, it is done, even if it is later retired. To continue the work, point to a new page or write a new one.
2. What a lock freezes: "See above I think it answers it for you."
Read: Prima's answer stands. The title and the finished faces 00-04 freeze, and additions written only by the compute (05, 06, 08, 09) may continue. This also settles R24 against R30.
3. "So locked pages are for system pages, a normal page can be edited think our google document page. Our page design is to basically allow us to hold a full office suite inside of it as pages. So we could have pages that are cel based file system, a word file."
Read: locking applies to system pages. General pages stay editable in the Google Docs way (R29). Pages may hold office kinds, such as a cell-based sheet or a word document.
4. "No that is correct, we update and promote when its time to improve our work. This is dev only ability."
Read: a lock is never undone. Improvement happens by updating and promoting a new copy, and only developers can do that.
5. "Correct"
Read: a rework copy gets a new address, with links both ways.
6. "This of a book kind of like a working journal. In time each one is retired and put on a shelf as a refernce but once that piec of work is complete it's done. It could be used in the future or might only sit partly complete."
Read: a book is a working journal. When it's done it's retired to the shelf as a reference, and it may stay partly complete.
7. "Well yes, but we should have a type type that contains and orders this. With our reader able to open and see what data is there."
Read: one folder per page and one file per face, plus a type, written in face 00, that holds and orders the face files. The reader can open a page and show what data is there.
8. "Titles do, we keep addresses hidden from users it's back end only."
Read: titles stay plain text. Addresses are back end only and never shown to users.
9. "I agree, where do we place those short logs?"
Read: no log in face 00. Prima's answer (t184s714): a "last change" note in the page index, which only the compute writes. Held 7 until he confirms.
10. "I agree"
Read: R29's "So they can't be changed" means old versions can't be changed. The R29 hold is closed.

## R32 — 2026-11-16 12:02 PM EST — links point to the page, not a version; face 00 locks; linked pages only retire (t191u, answering Prima's C16, C15, C17 in t188s728)
1. Links (C16): "Lets say we have a book about relationships... So say page 1024 is about "Jim" That might be changed and updated. We don't want to link to exact wordings of a page face. But be linked so the compute can find out about Jim. So I think your answer is wrong, if you disagree tell me why."
Read: Prima's proposal (a link locks the version it points to) is rejected, and Prima agrees. A link points to the page (address plus title), and following it gives the current page. Old versions stay in the log (R29). This narrows R30 and R31 item 1: what is fixed forever is the address-title pairing and the page's existence, not the wording of a general page's faces.
2. System pages and lock (C15): "Yes, when a page is created, it gets its properties is assigned a title and seqaddr. Once the 00 is done it's locked the info might change on the faces but once a page exists and is linked it can only be retired, so the record is there, and not be in active searches."
Read: at creation a page gets its properties, title, and address. Once face 00 is done, face 00 is locked; the other faces may still change. Once a page exists and is linked, it can't be deleted, only retired. A retired page stays on record but leaves active searches.
3. Face list (C17): "I agree"
Read: face 00 holds the page type and its face list. Where each face sits is kept in the page index, so face 00 doesn't change on every write.

## R33 — 2026-11-16 12:06 PM EST — Tester's four fixes from the code-vs-lessons check (t192u, answering Prima's t190s736; review at 7e67b97)
1. Builder: "Yes, books change through compute not by models. Models can be wrong and having them answer a question correctly 100% of the time can be an issue."
Read: approved. The book builder stops writing into books/ and makes an export instead (R26). Books change only through the compute's gate.
2. Copied text: "So this is where sections and cards come in. A section is a piece of work in 04. cards exist in 01,02,03. So a menu from 03 can say what lives in small pieces on a page. Normally 01,02 aren't going to exist on normal pages othen then for key words. I think this might need some dev time."
Read: not yet approved. A section is a piece of work in face 04. Cards live in faces 01, 02, and 03, and a face 03 menu can say what small pieces live on a page. On normal pages, faces 01 and 02 usually hold only key words. The copy check needs design work against this before it is built. Held 7.
3. Clocks: "I agree"
Read: approved. Refuse a line dated earlier than the line above it.
4. Host check: "I agree."
Read: approved. Refuse requests that arrive with the wrong Host header.

## R34 — 2026-11-16 12:16 PM EST — system pages freeze; titles may be reused (t195u, answering Designer's C21 and C23 via Prima's t193s748)
1. C21: "yes I think we freeze system pages. They are backend and designed for control not for user to access."
Read: system pages freeze once linked (faces 00-04). They are back end, built for control, and not for users to access.
2. C22: "I need more explaination on this one."
Read: not ruled. Prima explained in t195s752. Held 7.
3. C23: "So we don't lock words in books. if you look at workflow you already know that titles can be reused."
Read: Designer's proposal is rejected. A retired page does not block its title. Titles may be reused, as the existing workflow already allows. Note: R31 item 1 fixes the address-title pairing, not the title alone.

## R35 — 2026-11-16 12:20 PM EST — copy check uses elevation; every page may have a face 03 menu (t197u, answering Designer's sections-and-cards Q1-Q3 via Prima's t194s750; design at 3c7401f)
1. Refuse or flag copies: "Yes this is where the elevate comes in. If the comp can't solve according to it's code, it gives it to the model, if the model can't solve to a high degree of certainty. then it goes to the person."
Read: the proposal stands (refuse exact and unmarked copies, flag partial overlap, allow links, key words, and cited quotes), and anything uncertain is elevated: compute first by its code, then the model, then a person if the model is not highly certain.
2. Face 03 menu on every page: "Yes of course, a page might contain the piece of a story. As such it might be broken into a number of sections perhaps dozens or more. So instead of the model eating everything it only gets what it needs."
Read: approved. Any page may have a compute-written face 03 menu of its sections, so a model loads only the sections it needs. This updates the pages 0001-0099 limit in decisions.md:404 for the menu card.
3. Section reusing another page's card: "Why would a section reuse a card?"
Read: not ruled; he questioned the premise. Prima answered (t197s757) that it shouldn't: a section links to the page (R32), and the compute serves only the needed piece. Held 7.

## R35 note — 2026-11-16 12:23 PM EST — how the face 03 menu is used (t198u)
Director's words: "Yes the menu is how the compute handles giving information to a model. If a model has a general query about "Jim" for example. The compute might have "jim" as a key word in 4 pages. instead of handing the model all the data in those pages it hands it the menu. So the model can decide what it should request first."
Read: for a general query, the compute finds the pages holding the key word and hands the model their face 03 menus, not their data. The model then asks for the sections it needs first.

## R36 — 2026-11-16 12:25 PM EST — face 00 is like a registry: locked fields and open fields (t200u, answering C22 after Prima's t198s761)
Director's words: "Ok so on face 00 think of it like windows registry. We have fields that nevere change and lock, like it's address, it's title, it's page type. Others could change. We can have a split on this."
Read: face 00 is split into two kinds of fields. Locked fields (address, title, page type, and any others named later) are set once and never change. Open fields may change, so R25's records on 00 can continue. "Once the 00 is done it's locked" (R32) applies to the locked fields. Which fields fall in which group beyond the three named is open. C22 is closed.

## R37 — 2026-11-16 12:56 PM EST — what we carry forward from the Codex Librarian tools (t204u, answering Prima's ranked list in t203s778; review at 65cac98)
Director's words: "1. I agree 2. I agree 3. I agree 4. Yes, that is good 5. I agree 6. It's good 7. good 8. good 9. Design with a min and a max, so we can shift the amount of logging we do up or down, we don't really know how much information we should be capturing in a log yet. 10. That is good."
Read: all ten are adopted:
1. One append-only log is the only source of truth, so a fresh process can rebuild from it.
2. A return and its next step are saved together, and a delivery id can't change its content.
3. The compute fills templates, bindings, and hashes, and the model writes only the judgment.
4. A review is tied to the exact version it read and goes stale when the page changes. A review is a record, not a link (R32).
5. Selected, pending, and accepted are separate states.
6. "Couldn't look" is kept separate from "isn't there".
7. A check before each run confirms every needed file and the expected state.
8. Refuse with a handback, and stop rather than invent a meaning.
9. An operation journal, designed with a minimum and maximum level so the amount of logging can be turned up or down. Where it lives (face 09 or a system log) is still open.
10. Every packet says what it gathered and what it didn't.


=== END FILE ===

=== FILE: 02-design/rulings/DOC-ALIGNMENT-2026-11-30.md ===

# Doc alignment: master files vs the core design (Nov 30, 2026)

state: alignment note. Not a ruling. Nothing here seats the design.
made: Mon Nov 30, 2026, about 5:45 PM EST, by Prima.
updated: Mon Nov 30, 2026, about 5:50 PM EST, by Prima: Matthew's t743u ruling (two separate books) recorded in item 7 and the WORK-BOOK note. Updated again about 5:50 PM EST for t744u (when the template book is seated, what it runs). Updated about 6:47 PM EST: D8-D10 recorded from Claude's v6 note (t750u, N16-N18); v6 file pending from Matthew. Updated about 6:36 PM EST: N14 ruled (t746u, checks on face 02). Updated about 6:35 PM EST: D2 confirmed by Matthew (6:34 PM EST) and the 5:40 PM approval confirmed (t741u). Updated about 6:10 PM EST: Claude's v4 swapped in (t745u), N2 answered from the wf code, §4 added with Prima's view on N1–N15 and slot pages. Updated Tue Dec 1, 2026, about 1:07 PM EST (12:07 PM CST), by Prima: Matthew's eight rulings on the v16 review (widget t765s3441, 12:03 PM CST / 1:03 PM EST) recorded in §3b. v16 stays a proposal, not seated. The v4 body is still the filed design body. Updated Tue Dec 1, 2026, about 1:59 PM EST (12:59 PM CST), by Prima: Matthew's N-1 and N-2 answers on the v17 review (widget t766s3450, 12:58 PM CST / 1:58 PM EST) recorded in §3c. v17 stays a proposal, not seated. Updated Tue Dec 1, 2026, about 2:04 PM EST (1:04 PM CST), by Prima: v17 adopted as the design overview (t767u). A v18 is not needed, per t767u. See §3d.
source: Matthew, t739u ("update our master files to make them align better so our documentation doesn't go stale") and t740u (the core design file).
design: `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` (drawing: `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html`), drawn by Claude from Matthew's sketch. **Adopted as the design overview (t767u). Not seated. It is the target, not today's system.** Where v17 wording differs from a recorded ruling, the recorded ruling wins. The v4 files are kept for lineage.
base: `prima/build` at `030ea62797f8f1165c971321ef63f0b08c071f0f`.

Rules kept: no R-numbered ruling changed, no seated face touched, no code touched. Each edit is a short marked note or one added link. Old text was left in place.

---

## 1. Master files and what changed

| File | What changed | Still stale or open |
|---|---|---|
| `README.md` | Added one line linking the core design as the target architecture, marked proposal. | Still describes the Nov stack (crates, app). Fine for now. |
| `docs/MASTER-DIRECTORY.md` | Added two "Start here" rows: core design, builder board. Added a "partial update" note. | **Stale:** branch tables, folder maps and "Latest work page" rows are the Nov 29 map. Needs a full refresh (its section 6). |
| `docs/design/DESIGN.md` | Added a note: this page is "as built"; the target is the core design; it agrees with §7 "Only the compute writes". | Nothing on the page changes until Matthew seats the design. |
| `docs/design/DECISIONS-INDEX.md` | Added a note under "Proposals still waiting": core design is waiting, no D-number, not counted. | Gets a D-number only if Matthew wants it tracked or seats it. |
| `docs/design/OPEN.md` | Added one line under "How this list works" pointing to the design's four open items. | No O-numbers given yet. |
| `docs/design/QUESTIONS-FOR-DIRECTOR.md` | Added one line pointing to the design's questions and Prima's proposed answers. | No QD-numbers given yet. |
| `docs/checks/SIGNIN-PHASE1-RULINGS.md` | Q7 row: appended "proposed resolved by core design, pending seat". Ruling A text kept. §6: Q3 linked to the design's template-book question; Q7 noted. | Q7 stays ruling A until Matthew seats the design. |
| `docs/plan/workorders/WO-SIGNIN-LOCAL-BUILD-2026-11-30.md` | Top note: target is the core design; this work order is a construction step and is unchanged. Q7 line: same "pending seat" mark. | Whether the local service later folds into the clerk (see §2, item 5). |
| `docs/design/ROADMAP-2026-11-18.md` | Marked **stale in parts**: §2 "Where we are now" is the Nov 18 state. Pointed to the core design. | §3 stages not yet checked against the design. |
| `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md` | v4 markdown rendering (t745u), with Prima notes through D8-D10. **Dec 1, about 2:04 PM EST:** a top note points at v17 as the current overview (t767u). v4 body kept for lineage. | Superseded as the current overview by v17. Kept for lineage. Not seated. |
| `docs/design/WORKSHOP-CORE-DESIGN-v4-2026-11-30.html` | **New.** Claude's v4 file, verbatim (t745u, 6:02 PM EST). | Not seated. |
| `docs/plan/CORE-DESIGN-v16-REVIEW-2026-12-01.md` | **New, Dec 1, about 1:10 PM EST.** Prima's review of Claude's v16, plus Matthew's eight rulings (t765s3441, 12:03 PM CST / 1:03 PM EST). | v16 stays a proposal, not seated. The v4 body is still the filed design. A v17 ask to Claude is in the review. |
| `docs/plan/CORE-DESIGN-v17-REVIEW-2026-12-01.md` | **New, Dec 1, about 1:25 PM EST, updated about 1:59 PM EST.** Prima's review of Claude's v17, plus Matthew's N-1 and N-2 rulings (t766s3450, 12:58 PM CST / 1:58 PM EST). | v17 stays a proposal, not seated. The v4 body is still the filed design. A v18 ask to Claude is in the review. |
| `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html` | **New, Dec 1, about 2:04 PM EST.** Claude's v17 file, verbatim (t766u, adopted t767u). | Adopted as the design overview (t767u). Not seated. |
| `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` | **New, Dec 1, about 2:04 PM EST.** Short pointer to v17. Recorded rulings win where wording differs. Leftover wording listed. A v18 is not needed, per t767u. | Current overview. Not seated. |

Not edited (checked, left alone this pass):

- `docs/plan/BUILDER-BOARD.md` — live board, changes every hour; no conflict with the design.
- `docs/plan/workorders/WO-GROKBUILD-SUBPRIME-TRIAL-2026-11-30.md` — trial plan for today's wf loop; no conflict.
- `docs/plan/hosting/WHC-VPS-SETUP-PREP.md` — the one-server host fits the design's "everything inside the dashed line runs on one server".
- `docs/design/WORK-BOOK-SPEC.md`, `WORK-BOOK-CONCEPT.md`, `WORK-BOOK-BRIEF.md` — **not stale. They stay as the build record** (Matthew, t743u, 5:45 PM EST: the work book is the record of building the Workshop project). The template book is a separate new book and will need its own spec later.
- `docs/design/CORE-AND-TOOLS-SPEC.md`, `WORKFLOW-TOOLS.md`, `WF-BOARD.md` — describe today's wf; still true for construction.
- `docs/spec/*` and `kernel/*` — law and seated faces; not touched.
- There is no top-level `AGENTS.md` on `prima/build`. The sub-prime trial uses `D:\Git\AGENTS.md` on Matthew's PC, which isn't in this repo.

---

## 2. Needs Matthew's ruling (proposed answer and why)

1. **Seat the core design?** Proposed: **not yet.** Keep it as the target while the sign-in service is built and tested locally. Seat it once the clerk can take claim and return in a local test. Why: a design seated before anything runs would make the docs claim more than the system does.
2. **Guardian: own process, or a module in the clerk?** Proposed: **a module in the clerk binary, with no write handle** (agrees with Claude). Why: one binary is easier on one small VPS. With no write path, the writer still can't check itself (axiom 9).
3. *(Template-book half superseded by v4's D2: book `00.00.02` "templates" on the kernel desk, confirmed by Matthew 6:34 PM EST. The slot-page half is still open; see §4.)* **Where do the template book and slot pages live?** (sign-in Q3, the band question) Proposed: **template book in static pages below `0100`; slot pages per pack page.** Why: templates rarely change and everyone reads them; slots change with each pack and belong with it.
4. **Grants when you're away from the keyboard.** Proposed: **keep today's record**, an `--as matthew` entry marked "typed by Prima as proxy (t641u)" with your message id and EST time. **Later**, the shop board holds a queue and you give a one-tap yes. Why: the record already says who typed it and whose yes it was.
5. **Does the Phase 2 sign-in service stay a separate binary?** Proposed: **yes, for Phase 2 (packs 0427.05.01–05.03), then fold it into the clerk** when the clerk is built. Why: the packs are already planned and Grok builders are lined up; changing the shape mid-build wastes work. Q7 ruling A covers the separate writer until then.
6. **Auto-release on return.** Proposed: **the clerk releases the worker's lock when it records a return.** Why: today Grok-5 left P3's lock on (0424 entry 26), and it took your override, typed by Prima as proxy (entry 29), to clear it. Until the clerk exists, prompts tell each Grok to run `wf release` after `wf return`.
7. **RULED (t743u, 5:45 PM EST): two separate books.** The work book stays as the record of building Workshop. The template book is its own new book that the compute uses to get templates and send them to models. It is not a rename. The design's "work book is now the template book" line is overruled. **Added t744u (5:47 PM EST):** the template book is seated when a **kernel-level template book is finished**. It holds, for each piece of work, the instructions for how to act and what to pull, and it really runs the WMS. In his words: "Yes, when we have a kernel level template book finished. It should have the instructions for how to act and what to pull for each piece of work. It really runs the WMS so as a workorder in a 05.nn I can watch it check the faces what is on it see the past runs. So any page can be pulled up viewed and see how it connects. It's an ambitious project we are building." **Goal:** any work order in a `05.NN` can be watched as it checks faces, showing what is on them and its past runs; any page can be pulled up to see how it connects. **Next step:** a template book spec toward this goal. Where it lives: book `00.00.02` (v4's D2, confirmed by Matthew 6:34 PM EST).
8. **Prime book page `90.50.10.0000`.** Not in the design, but found today: wf refused Prime's override because this page is missing. Proposed: make it in a later pack. Why: so Prime can clear a stale lock without a proxy.

---

## 3. v4 swapped in (t745u, 6:02 PM EST)

- Claude's v4 is stored verbatim as `docs/design/WORKSHOP-CORE-DESIGN-v4-2026-11-30.html`. The core design `.md` body is now a markdown rendering of v4's text, with no new claims.
- v4 folds in D1–D6 and A1, and asks N1–N15 plus where the slot pages live.
- **D2 confirmed by Matthew 6:34 PM EST:** "Yes, the template book is 00.00.02". The template book is book `00.00.02`, titled "templates", on the kernel desk.
- v4 marks D1, D3 and D4 "(5:40 PM EST)" and says Prima's answers were "approved at 5:40 PM EST". **Confirmed:** Matthew t741u, 5:40 PM EST: "your answers are good to me".

## 3a. v6 rulings recorded (t750u)

- Claude's v6 file has not reached Prima yet (**v6 file pending from Matthew**). The v4 body is left as Claude wrote it.
- Matthew answered N16-N18 in chat with Claude, Nov 30, exact time not recorded; passed on to Prima at 6:46 PM EST (t750u).
- Those answers are recorded as **D8, D9 and D10** in the core design's Prima notes. Status stays proposal, not seated.
- Still open: slot pages; N1-N13 except N2 and N14; and N15.

## 3b. v16 review rulings (t765s3441, Dec 1, 1:03 PM EST)

Claude's v16 (Dec 1) was reviewed against our recorded decisions. The review is `docs/plan/CORE-DESIGN-v16-REVIEW-2026-12-01.md`. **v16 stays a proposal, not seated.** The filed design body is still v4, with Prima notes through D8-D10. Claude's v16 branch is not merged.

Matthew answered the eight conflicts on widget t765s3441, Tue Dec 1, 2026, at 12:03 PM CST (1:03 PM EST). Where he typed his own words, they are quoted. For C7, C8 and C9 he accepted Prima's proposed answers on the widget.

1. **C2, addresses.** His words: "It depends on the authority a model has. A worker should never have access to anything more then the book they are assigned to. Leads possible can, or it might turn into a compute guardian layer we never expose. We'll decide that later." A worker sees only the book it is assigned to. What a lead may see is decided later. The clerk still keeps full addresses inside. Today's wf still uses full addresses until the clerk takes over (D4).
2. **C3, registration.** His words: "for now you can we'll want a compute automated process for procuring more workers if needed in the future, but during constrction lead has authority to do it." During construction the lead (Prima) may register. Later, an automated compute process will procure more workers if needed. This updates sign-in Q4 for the construction period.
3. **C4, page 0010 registry.** His words: "ignore it has 50 questions I might of wrote the wrong thing." Drop Claude's page 0010 registry (D13, D17's book-0010 half, and D22). Face 00 stays the registry (R19, R25, R36).
4. **C7, secret scan.** He accepted Prima's answer. Build one read-only secret check before the clerk's first write. The full scan stays the guardian's job later. The Q9 pattern list is still needed.
5. **C8, keys and close.** He accepted Prima's answer. Label the key store "later". Close and publish-pack stay Prime-only, and stay in wf, until keys exist. Key hashes never go in an export.
6. **C9, GitHub mirror.** He accepted Prima's answer. Keep the GitHub mirror. Claude's D47 is overruled. Sign-in Q6 stands.
7. **C12, updating a page.** His words: "If it can't be updated that will break the page design. some fields lock some can be edited and we track the changes. Think Google docs for tracting a pages changes." Some fields lock, some can be edited, and every change is tracked, like Google Docs version history. Prima's proposed reading of how this fits R30, R32 and R34 is in the review: freeze means the locked fields (as R36 already says); editable fields track changes the Google Docs way (R29); the past is not rewritten (axiom 6). That reading is not a rewrite of R30, R32 or R34.
8. **C14, cloud sign-in.** His words: "We can setup it so when my computer is on we test the server there first. So make it so cloud can sign in." Cloud Groks must be able to sign in. The first server test runs on Matthew's PC when that computer is on. A VPS is still later (D11). Nothing is bought yet.

Still open from v16: S1 and S2 (Prima's proposals, pending Matthew), and lead-level address access. Wording fixes and Prima's dropped conditions N1, N3, N6 and N12 go in the v17 ask to Claude, which is in the review.

Pointer files updated in this same pass: `DECISIONS-INDEX.md`, `OPEN.md`, `QUESTIONS-FOR-DIRECTOR.md`, and `SIGNIN-PHASE1-RULINGS.md`. The core design `.md` body was not changed.

## 3c. v17 review rulings (t766s3450, Dec 1, 1:58 PM EST)

Claude's v17 (Dec 1, sent by Matthew at 12:21 PM CST, t766u) was reviewed against the v17 prompt and our recorded decisions. The review is `docs/plan/CORE-DESIGN-v17-REVIEW-2026-12-01.md`. **v17 stays a proposal, not seated.** The filed design body is still v4. Claude pushed no new branch.

Matthew answered N-1 and N-2 on widget t766s3450, Tue Dec 1, 2026, at 12:58 PM CST (1:58 PM EST). He accepted Prima's proposed answers on the widget.

1. **N-1, the tunnel.** Move the tunnel out of CD-D58 into its own proposal (S3). Matthew picks the tool, free only, and no account is made without his yes.
2. **N-2, a thin key before cloud sign-in.** Build a thin per-builder key first. Only a hash is kept. It is never exported, never written in a log, and never shown in face 00. Cloud sign-in stays off until that thin key exists. **This adjusts the Dec 1 1:03 PM EST ruling 5 / CD-D55 ("key store later") for the cloud test only.** The full key store stays later. Local testing can go on without the thin key. Close and publish-pack stay Prime-only in wf.

**N-4:** he did not ask for a single list, so Prima's wording stands: the user list is open fields on face 00 of the book's page 0000; NN00 stays the band's assignment list; the clerk checks both.

A v18 ask to Claude was drafted in the v17 review §7. **It is not needed, per t767u.** See §3d.

Pointer files updated in this same pass: `DECISIONS-INDEX.md`, `OPEN.md`, `QUESTIONS-FOR-DIRECTOR.md`, and `SIGNIN-PHASE1-RULINGS.md`. The core design `.md` body was not changed.

## 3d. v17 adopted as the design overview (t767u, Dec 1, 2:02 PM EST)

Matthew t767u, Tue Dec 1, 2026, 2:02 PM EST (1:02 PM CST): we are done updating this; it is just an overview of our design. With t765u (once reviewed, apply it as the new design going forward), **v17 is adopted as the design overview (t767u).** It is **not seated**. It is the target, not today's system.

- The drawing, verbatim: `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html`
- The pointer: `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`
- The v4 files are kept for lineage.

Where v17 wording differs from a recorded ruling (Matthew's Dec 1 12:03 PM and 12:58 PM CST rulings, `DECISIONS-INDEX.md`, or the R-rulings), **the recorded ruling wins**. The leftover wording is listed in the pointer. In short: CD-D15 vs CD-D52 on who may register during construction; leftover key lines in the drawing; the tunnel note still in the CD-D58 row (it belongs in proposal S3); old 12NN examples in CD-D12 and CD-D21; CD-D50 missing "Prime (the lead) closes"; N3 not yet in the move table; leaked review labels and "her" for Prima; N-4 and N-5 wording (which face 00, and kernel pulls stay inside the form).

A v18 from Claude is **not needed, per t767u**.

README, `MASTER-DIRECTORY.md`, and `DESIGN.md` now point at v17. The core design `.md` v4 body was not rewritten.

## 4. Open items in v4, with Prima's view (N2, N14, and N16-N18 now decided)

| Item | v4 proposes | Prima's view |
|---|---|---|
| Slot pages | Each pack's slot pages go with that pack's page. | **Agree** (this is Prima's own proposal): slots change with each pack. |
| N1 register | Its own desk book on the kernel desk; Matthew picks the number. | **Agree.** One place for a revoke. Add: key hashes and revocation detail never go in the redacted export (Q6). |
| N2 faces for assignment and sessions | Prima names them. | **RULED, refined by D8 (N16).** Assignment stays on the pass counter `05.NN`. Sessions stay on `06.NN`. Not 09. D8 refines the notes half: each note and each session is its own `06.NN` counter (not notes inside Prime's own session counter); sessions continue after the last note; every entry is marked note or session; wf's prime notes on face 06 stay as written. Answered in chat with Claude, Nov 30, exact time not recorded; passed on to Prima at 6:46 PM EST (t750u). His words: "I agree. We use the counter on face 06 so it holds a .nn so we can store additional notes." |
| N3 failed check | Writer re-opens the claim for the same worker, unless Prime reassigns. | **Agree.** No pack sits in Working with nobody holding it. |
| N4 auto-release in today's wf | Yes, a small wf pass Prima packs. | **Agree.** Pack it only when a builder can start that day (catch 69). Until then, prompts say `wf release` after `wf return`. |
| N5 proxy grant before the tap | In force, shown "proxy, not yet confirmed"; new slot registration waits for his yes. | **Agree, with one condition:** a proxy grant is filed only on Matthew's own message, cited by id. With no message from him, there is no proxy grant. |
| N6 proving no write handle | Read-only store type; a test fails the build if the guardian uses the write type. | **Agree.** The compiler is the only proof inside one binary. |
| N7 template version | The version named in the pack at Ready. | **Agree.** Same as wf pinning face 01 at pack time today. |
| N8 work book | A book inside the library, same writer, same chain. | **Agree.** One history (axiom 2). |
| N9 "finished" | A template for every hand-in plus one for templates; one test pack Draft→Closed, checked by a non-author. | **Agree.** It turns "finished" into a test. |
| N10 screens | Only instructions; views are built from the log. | **Agree.** |
| N11 past runs | Read from the page log; no separate list. | **Agree.** |
| N12 pull content or address | Content as of an exact entry (seq and hash), with the address. | **Agree.** Add: the content still passes the secret scan and the Q5 who-sees-what rule before it is sent. |
| N13 who sees the view | Matthew and Prima all; workers and checkers their own, no private fields. | **Agree.** Same as Q5. |
| N14 template layout | One page per piece of work; 02 fields, 03 act and pull, **01 the guardian's checks**, 04 why, 08 map. | **RULED by Matthew, t746u (6:35 PM EST): checks on face 02, next to each field, not face 01.** His words: "Yes I agree 02 is better for where the guardian works." Overrules v4's face 01. Why: the spec gives 02 "templates, formats, exact processes" and 01 "agents: the meaning of the page" (`seqAddr.md:150-151`); field and check in one table can't drift. Page band still waits on Q30. **Agrees with D10 (N18, t750u):** the clerk sends the whole face 02 table, each field with its check, plus 01 and 03, and the guardian still runs every check. |
| N15 title or address | Title in the stamp on `00.00.02.0000`; address stays `00.00.02`. | **Agree.** Doesn't decide kernel Q28 early. Still open. |
| N16 face 06 notes and sessions | (v6) wf's prime notes on face 06 stay as written. Each note and each session is its own `06.NN` counter. Sessions continue after the last note, and every entry is marked note or session. | **Decided as D8.** Answered in chat with Claude, Nov 30, exact time not recorded; passed on to Prima at 6:46 PM EST (t750u). His words: "I agree. We use the counter on face 06 so it holds a .nn so we can store additional notes." Refines N2, as in the N2 row. |
| N17 runs on the pass counter | (v6) Every run (hand-in, verdict, release, re-open) is an entry on `05.NN`. There is no counter per run. | **Decided as D9.** Answered in chat with Claude, Nov 30, exact time not recorded; passed on to Prima at 6:46 PM EST (t750u). His words: "I agree" |
| N18 what the clerk sends | (v6) The clerk sends the whole face 02 table, each field with its check, plus 01 and 03. The guardian still runs every check. | **Decided as D10.** Answered in chat with Claude, Nov 30, exact time not recorded; passed on to Prima at 6:46 PM EST (t750u). His words: "yes that is good" Agrees with N14 (checks on face 02). |

## 5. Honesty notes

- The design is marked **proposal, not seated** everywhere it is linked.
- "Proposed resolved" on Q7 means only that the proposal removes the exception. Ruling A still stands.
- The MASTER-DIRECTORY note says the update is partial. The full refresh was not run.
- The v4 `.md` body is a rendering of Claude's text. Where the rendering and the HTML differ, the HTML is the original.
- The N2 facts still cite the wf code at `3a88c649` and the spec. N2 is now decided, refined by D8 (t750u). The one change from Prima's proposal: each note is its own `06.NN` counter, not a note inside Prime's own session counter.
- The v6 file is pending from Matthew. The v4 body is left as Claude wrote it until that file arrives.
- Dec 1: Claude's v16 was reviewed and is not the filed body. Matthew ruled on the eight conflicts (t765s3441). Those rulings are in §3b and in the review file. They do not seat the design.
- Dec 1 later: Claude's v17 was reviewed. Matthew answered N-1 and N-2 (t766s3450). Those rulings are in §3c and in the v17 review. N-2 adjusts the 1:03 PM EST "key store later" ruling for the cloud test only.
- Dec 1, t767u: v17 is adopted as the design overview. It is not seated. A v18 is not needed, per t767u. Where v17 wording differs from a recorded ruling, the recorded ruling wins.


=== END FILE ===

=== FILE: 02-design/rulings/OPEN.md ===

# Open questions for the Director

state: draft. Prima brings these to the Director one at a time, in this order.
made: 2026-11-11, lane DESIGN.
sources: `kernel/QUESTIONS.md` (Q1-Q14), `kernel/CONFLICTS.md` (K01-K18, W01-W15), `docs/trial/kernel-trial.md`, `docs/trial/core-trial.md`, `docs/BUILD-LOG.md`, and Prima's review of the Workshop branch (`/workspace/prima/workshop-claude/review.md`, five clashes with the v2 seqaddr page).

## How this list works

- Each question appears once. Where two files ask the same thing, they are folded together, and the "Folds" line names them.
- Nothing here is answered. Each option is quoted from his own files where it can be.
- **Ranking:** by how many built things a question holds up. A built thing is held up if it can't be seated, finished, or pass its checks until he answers.
- The built things are: 54 booked faces (43 kernel and 11 sample), and the components core, compute, app, kernel builder and seqpage. Counts are rough, and the "Blocks" line shows what was counted.
- Citation keys are the same as in `DESIGN.md`. `[v2:N]` is the Director's page `seqaddr.director.2026-11-09.v2.md`.
- **Don't re-ask:** v2 clash 1 (title in the address versus the stamp) was dismissed. It is listed last as held (O34).
- **Nov 30 2026 (Prima):** the core design proposal `WORKSHOP-CORE-DESIGN-2026-11-30.md` is still filed as v4 (t745u; **v6 file pending from Matthew**). Still open: where the slot pages live; N1-N13 except N2 and N14; and N15. Already decided: t743u (two books); D2 confirmed; N14 (t746u, checks on face 02); N2 refined by D8; and D8-D10 from N16-N18 (t750u). Prima's view is in `docs/plan/DOC-ALIGNMENT-2026-11-30.md` §4. They are not given O-numbers here yet.
- **Dec 1 2026, 1:03 PM EST (12:03 PM CST), widget t765s3441 (Prima):** Claude's v16 was reviewed (`docs/plan/CORE-DESIGN-v16-REVIEW-2026-12-01.md`). Matthew ruled on the eight conflicts. These are rulings on that review. v16 stays a proposal, not seated, and is not given O-numbers here. Ruled: worker access is only the assigned book (lead access later); during construction the lead may register (later an automated compute process); drop Claude's page 0010 registry, face 00 stays the registry; one read-only secret check before the clerk's first write; key store later, close and publish-pack stay Prime-only, key hashes never in an export; keep the GitHub mirror (Q6 stands, Claude D47 overruled); some fields lock, some can be edited, every change tracked like Google Docs; cloud Groks must be able to sign in, first server test on Matthew's PC when it is on. Still open from v16: S1 and S2 (Prima's proposals, pending Matthew), and lead-level address access. A v17 ask to Claude carries the wording fixes and the dropped conditions N1, N3, N6 and N12.
- **Dec 1 2026, 1:58 PM EST (12:58 PM CST), widget t766s3450 (Prima):** Claude's v17 was reviewed (`docs/plan/CORE-DESIGN-v17-REVIEW-2026-12-01.md`). Matthew answered N-1 and N-2. These are rulings on that review. v17 stays a proposal, not seated, and is not given O-numbers here. Ruled: move the tunnel out of CD-D58 into its own proposal (S3); Matthew picks the tool, free only, and no account is made without his yes. Build a thin per-builder key first (only a hash is kept, never exported); cloud sign-in stays off until it exists. This adjusts CD-D55 ("key store later") for the cloud test only. N-4 uses Prima's wording (he did not ask for a single list). A v18 ask to Claude carries the wording fixes.


---

## Ranked

### O1. For a build-stage seat (R2), does a fresh session of the same model count as "a different view"?
Every builder and every trial in this build is the same model, each in its own session. If a fresh session doesn't count, nothing can be seated under R2.
- A: Yes. A fresh sitting counts, as long as it isn't the maker's own session.
- B: No. "must the pass come from a different intelligence (a person, another model, compute)" [decisions.md:591].
- Linked: the compute "cannot check that the trial came 'from a different view than its maker'" [BUILD-LOG:59]. How review is recorded is still open [drafting.md:45].
- Blocks (~56): seating any of the 54 faces under R2, the compute's R2 gate, and the core's promote gate [core-trial:33-36].
- Folds: decisions E7 open part, core-trial 2 and 3, the R2 gate's `7`.

### O2. Does every face carry its own stamp at its top, or only the door face 00?
- A: Every face. "Must have a stamp the as the header explaining the context and what face" [v2:58].
- B: Only face 00. "Faces carry no stamp of their own; the page stamp is stored once" [decisions.md:176].
- Blocks (~56): the shape of all 54 faces, the core's stamp reader [BUILD-LOG:42], and the .seq layout.
- Folds: v2 clash 2 [prima-review:132], BUILD-LOG:22. R1 already makes 00 the door [R1], so this asks only where the stamp lives.

### O3. When a book looks up a face and the only copy is a draft, is it found?
- **ANSWERED 2026-11-11 2:55 PM EST: yes, drafts are found (ruling R5).**
- A: No. A draft is "being written; not active" [seqAddr.md:133]. Today every inherited lookup comes back missing [BUILD-LOG:57].
- B: Yes. "Draft faces count" [seqAddr.md:164], and "Books follow the kernel live" [seqAddr.md:104].
- Also: should a draft or open counter (a task) be inherited from the kernel at all? The core does it now, against its own promise [core-trial:48-51].
- Blocks (~48): all 43 kernel faces reaching any book, the sample override page 0056, and the lookup in the core, compute, app and builder.
- Folds: Q2, K18, kernel-trial 5 and 14, core-trial 6, BUILD-LOG:51.

### O4. Can a seated face sit on a page whose door face is still a draft?
- A: Yes. "A draft face ... may exist on any page, live or draft" [decisions.md:277].
- B: No, the door is seated first. The compute already wants "identity page first" [format.md:123].
- Blocks (~40): seating any of the 39 content faces before their doors, plus the builder's seat check [kernel/MAP.md:22].
- Folds: Q10.

### O5. Where does a page keep its state: in the stamp, in the file tail, or both?
- A: In the stamp. The stamp holds "address, title, state" [decisions.md:176], and the door face's file tail says only whether the stamp itself is approved [QUESTIONS.md:39].
- B: In the tail alone, such as `PPPP.draft` or `PPPP.retired` [seqAddr.md:126], and `state:` is dropped [QUESTIONS.md:40].
- Blocks (~18): seating the 15 door faces, the core and seqpage stamp readers, and the builder.
- Folds: Q8, BUILD-LOG:19.

### O6. Is the door of a counted face (`FF.00`, the task list) written into the book, or worked out from it?
- A: Worked out. "Boards (`FF.00`) ... are derived from the log and never written as entries" [format.md:102].
- B: Written before its counters, as "board before counters" [format.md:123]. "A face is counted if and only if `FF.00` exists" [decisions.md:196].
- Linked 1: under R1 it is the door. Does it still list "every counter and its current tail" [decisions.md:187]?
- Linked 2: does plain `FF` on a counted face mean `FF.00` [seqAddr.md:199], or is a seated face always bare FF [v2:38]? This is v2 clash 3.
- Blocks (~15): 10 counters with no written door (8 kernel `06.01` and the 2 dictionary sections), plus the core, compute, app, seqpage and builder.
- Folds: Q5, K02, kernel-trial 10 and 15, v2 clash 3 [prima-review:134], BUILD-LOG:31.

### O7. Is workflow loop `.003` approved as law for this build, and where are its decisions F02-F10?
- A: Keep it a draft. ".003 ... state: draft — Director review required; not live" [workflow-loop.003.md:3].
- B: Seat it after a hostile trial under R2. "Review and trial of `.003` remain due" [workflow-loop.003.md:6].
- Also: `.003` cites F02-F10, but `decisions.md` has only F.1 and F.2 [CONFLICTS.md:93-94]. Do you have the `.003` notes?
- Blocks (~12): kernel pages 0053 and 0057 (10 faces), and the core's claim and tail rules, which are provisional [BUILD-LOG:37].
- Folds: K15, W01-W15, kernel MAP 0053 and 0057.

### O8. When a book overrides a face, does it replace the whole face or only the cards it writes? And how is an override written?
- A: The whole face. "The first match wins" [seqAddr.md:104].
- B: Card by card. "The same key on two faces is the same card" [seqAddr.md:168].
- Linked: axiom 2 needs "a named override, approved by the authority above it" [Axioms.md:15]. The proposal is an "owner class ... on each law section" [decisions.md:610].
- Blocks (~8): sample `10.11.21.0056.04` and the 3 kernel 04 cards it hides, the core's C3.2 check [core-trial:117-120], `owner: kernel-only` [core-trial:58-61], the app's card matching [BUILD-LOG:15], and the builder.
- Folds: Q3, kernel-trial 6, core-trial 8 and 20, C5.4.

### O9. What content face does a door page 0000 need?
- A: None. "Page 0000 must exist for a book to be a legal space" [v2:102]. It is a special spot, not a normal page [v2:100].
- B: One, because "A page with only an identity has no reason to exist" [decisions.md:274]. The spec doesn't say which face [QUESTIONS.md:30].
- Blocks (~6): the 4 door pages (kernel, desk 10, shelf 10.11, book 10.11.21), the core's `c1_on_door_pages` rule [BUILD-LOG:39], and the builder.
- Folds: Q6, K10, kernel-trial 10.

### O10. What page number does the axioms page get?
- A: Keep 0050, the first structural page (`0050-0099 | structural pages`) [seqAddr.md:223].
- B: Another number in 0050-0099. It's listed as open: "The axioms' own page number" [decisions.md:598].
- Blocks (~6): the 6 faces of kernel page 0050.
- Folds: Q1, BUILD-LOG:18.

### O11. In a book file, how is a draft face written?
- A: As a field: `"addr":"...PPPP.01","tail":"draft"`. This is what is built [BUILD-LOG:50].
- B: In the address: `"addr":"...PPPP.01.draft"`. "`FF.draft` is its unseated draft" [seqAddr.md:201].
- Blocks (~5): the book format, the core log, the compute and app face keys [BUILD-LOG:10], the seqpage round trip, and the drafting copy step [drafting.md:11].
- Folds: Q4, kernel-trial 8.

### O12. Can a card's name sit in the address after the face, like `...1014.01.ham`?
- A: Yes. "A word after a face is a **card key**, not a title" [seqAddr.md:111].
- B: No. Cards live inside faces. "Faces exist without titles as they are a face and not a whole" [v2:32].
- Blocks (~5): the compute's `/face` card route [BUILD-LOG:62], the 2 brand addresses in the sample dictionary, the core grammar, and the app.
- Folds: v2 clash 5 [prima-review:137], C8.2.

### O13. Are pages in different bands one set because their numbers match, or only when they link both ways? And which band is "build"?
- A: By number. "Sets across bands are linked by number" [decisions.md:112].
- B: By links both ways. "Membership requires explicit reciprocal Face 08 links" [decisions.md:644], and "Agreement is not connection" [Axioms.md:27].
- Also: build is `0523` [decisions.md:112], or build is `0300` and jobs is `0500` [workflow-loop.003.md:44] [workflow-loop.003.md:46]?
- Blocks (~5): kernel page 0057's band cards.
- Folds: Q14, K07, K08, F.2, W03.

### O14. Is a desk's door `DD.00`, or a nested page `DD.00.00.0000`? The same question goes for a shelf.
- A: `DD.00` and `DD.SS.00`. "A desk must also have it's sentinal as DD.00" [v2:105]. "A shelf must also have a .00 as DD.SS.00" [v2:108].
- B: Nested pages. "Shelf `10.11` | `10.11.00.0000`" and "Desk `10` | `10.00.00.0000`" [seqAddr.md:61-62].
- Blocks (~4): the 2 sample door pages (`10.00.00.0000`, `10.11.00.0000`), and the shelf and desk steps of the lookup in the core and compute.
- Folds: v2 clash 4 [prima-review:135].

### O15. Who may do what? How does the compute know who is the Director, an admin, or a model?
- A: Use the user levels: "`00` | internal authorised admin | the kernel" ... "`04` | basic user" [decisions.md:380-384].
- B: Leave it open for now: "what exactly `02`, `03` and `05-09` grant" [decisions.md:392].
- Blocks (~4): `owner: kernel-only` enforcement and writes to the kernel [core-trial:58-61], the compute's author names [BUILD-LOG:59], and lint and close being compute-only [core-trial:38-41].
- Folds: C5.2, C5.2a, E8 levels, core-trial 4 and 8.

### O16. Is the dictionary's `03.00` a menu or a door?
- A: A menu. "`0012.03.00` is the menu of sections" [decisions.md:432].
- B: The door of a counted face, listing counters [decisions.md:187] [R1].
- Blocks (~4): the 2 sample dictionary sections, the core's counted-face list [BUILD-LOG:31], and the compute's `/brands` [BUILD-LOG:60].
- Folds: Q12, K03, BUILD-LOG:44.

### O17. Does a brand card on face 01 need a 04 card?
- A: Yes. "Every 01/02 card key has a 04 card" [decisions.md:353].
- B: No. The `brand` row says "Needs a 04 card": no [decisions.md:521].
- Blocks (~3): the 2 sample brand cards (`bob`, `cats`) and the core's card-type rule.
- Folds: Q11, K04.

### O18. Bob test, session 2: how should "what is my name" reach the `bob` card?
- A: No route. Resolving works only on a word the user types [decisions.md:496-503], so this stays `7`.
- B: A concordance, word to page [decisions.md:606]. This is a proposal waiting for you.
- C: The read path, where "a model is handed a pack built by the compute from the prompt" [Design.md:84] (proposed).
- Blocks (~3): the Bob test end to end, the `1001.04` hole, and the compute's `/brands` [BUILD-LOG:64].
- Folds: Q7, kernel-trial 4.

### O19. Can a task counter be made straight at `pack`, and can a pack still in `draft` be rewritten?
- A: Only compute's lint moves `draft -> pack` [workflow-loop.003.md:171].
- B: The book example writes a counter straight at `pack` [format.md:75].
- Also: "A full-body `put` is allowed only to create ... never to replace" [decisions.md:329].
- Blocks (~3): the core's counter rules [BUILD-LOG:33], the compute, and kernel pack lint.
- Folds: core-trial 18.

### O20. Should the drafting steps (copy, note, merge, promote) and all-or-nothing proposals become law, or stay proposed?
- A: Seat them. "the compute enforces this through its operations, so a face cannot be replaced from memory" [decisions.md:320].
- B: Keep them proposed [format.md:158].
- Blocks (~2): the core's drafting rules [BUILD-LOG:36] [BUILD-LOG:38] and the compute.
- Folds: D0 mechanism, format.md:100.

### O21. What does a retired page answer? And if a book retires its override, does the kernel's face show again?
- A: Nothing. A retired page is not live, since "location, state, and a lawful connection decide what is live" [Axioms.md:13].
- B: Its face stays readable as history only, because it is "previously seated, retired before removal" [seqAddr.md:138].
- Blocks (~2): the core resolver and the compute [core-trial:53-56] [core-trial:146].
- Folds: core-trial 7 and 10.

### O22. What does a .seq page file look like inside?
- A: Prima's proposal: the door first, then faces 01-08 as sections, cards as named blocks, and an add-only history at the end (chat, 2026-11-11 2:47 PM EST, not his words).
- B: Something else he picks. R3 sets only that it is a view and that the round trip loses nothing [R3].
- Blocks (~2): the seqpage crate and opening a .seq file in the app.
- Folds: R3.

### O23. In `.002`, "door" meant a band head like `0400`. Which word do band heads use now?
- A: "band head" [decisions.md:110] [workflow-loop.003.md:51].
- B: R1's door also covers band heads.
- Blocks (~1): the wording on page 0057.
- Folds: Q9, K16, kernel-trial 12.

### O24. How is the book split below page 0100?
- A: One reserved range, `0001-0099` [decisions.md:120].
- B: Four ranges: `0001-0009`, `0010-0019`, `0020-0049` and `0050-0099` [seqAddr.md:220-223].
- Blocks (~1): the reason given for kernel page numbers in `kernel/MAP.md`.
- Folds: Q13, K06.

### O25. What is "written permission"?
- A: A recorded grant. "This revision-bound approval is written permission to act within the agreed frame" [workflow-loop.md:88].
- B: A direct instruction [decisions.md:594].
- Blocks (~1): the pack grant in page 0057.
- Folds: E8, K14, W05.

### O26. Does a return live on its own task counter?
- A: Yes, on the same counter as the pack [decisions.md:612]. The core already does this [BUILD-LOG:37].
- B: Keep it a proposal: "`7`: seat the E9 placement" [workflow-loop.003.md:181].
- Blocks (~1): the core's return rule.
- Folds: K12, W10.

### O27. What are the axioms page's faces called?
- A: "01 agent form, 02 cite card, 03 menu, 04 full explanation, 06 notes" [Axioms.md:3].
- B: The general face jobs: "law", "schema", "operate" [seqAddr.md:150-152].
- Blocks (~1): kernel page 0050's face names.
- Folds: K09.

### O28. Does page 9999 need a title? And does the 04 rule apply to a counted 01 or 02 face?
- A: Yes to both. Pages 1000 and up "must have a title" [seqAddr.md:115], and every 01 or 02 card needs a 04 card [seqAddr.md:175].
- B: The core's choice for now: 9999 is exempt, and counted 01 and 02 faces are skipped [core-trial:84-85].
- Blocks (~1): the core's checks.
- Folds: core-trial 13.

### O29. Which faces beyond 05 and 06 may be counted?
- A: Set by page type: "Others may be counted on certain page types" [seqAddr.md:200].
- B: A fixed list for now: 05, 06 and `0012.03` [BUILD-LOG:31].
- Blocks (~1): the core's counted-face list [core-trial:113-115].
- Folds: core-trial 19.

### O30. How far is a snapshot trusted, and when is one taken?
- A: Never trusted over the log. Check it against a replay, because "The past is not rewritten" [Axioms.md:23].
- B: Leave the policy open: "when to snapshot, and when to move old entries out" [format.md:157].
- Blocks (~1): the core's replay [core-trial:43-46].
- Folds: core-trial 5.

### O31. Is the compute's small fixed start (bootstrap) law, and does the kernel also steer task routing?
- A: Seat the bootstrap. "a minimal contract fixed in compute" [decisions.md:613]. The compute already follows it [BUILD-LOG:54].
- B: Keep it proposed [kernel-design.md:4]. Routing is either "Structural/reasoning kernel" or "Kernel-directed coordination" [kernel-design.md:159-160].
- Blocks (~1): the compute's boot.
- Folds: E9 bootstrap, kernel-design 10.

### O32. Do the reserved values 01-09 apply to counters and dictionary sections?
- A: Not to counters: "the reserved 01-09 range does not apply to them" [decisions.md:36].
- B: The dictionary keeps its own: "This layout reserves `03.01-03.09` by its own definition" [decisions.md:481].
- Blocks (0): nothing built depends on this today.
- Folds: K05.

### O33. The pack-lint page `0117` sits in a band the workflow doesn't use. Is it kept there?
- A: Keep it, as "Consult the predecessor `0117.pack-lint`" says [workflow-loop.003.md:232].
- B: Move it, since `0100-0299` is "unassigned by this workflow" [workflow-loop.003.md:43].
- Blocks (0).
- Folds: K13.

### O34. HELD, DO NOT RE-ASK: where a title lives (v2 clash 1).
- v2: "DD.SS.BB.title = Book title" [v2:26]. "DD.SS.BB.0000 No title allowed" [v2:104].
- Spec: "A title stored in a stamp is the truth" [seqAddr.md:116].
- Folded in: the address shape [CONFLICTS.md:73-76], whether page 0000 has a title [CONFLICTS.md:101-104], and the core's rule that `10.tools.21.4442` is invalid [BUILD-LOG:43].
- He dismissed this clash's question card. Wait for him to raise it.

---

## Open in the spec, but nothing built waits on them yet

Each is one plain question with its source, kept so nothing is lost. None is ranked.

- O35. Do continuation pages (`99`, `9999`, `PP99`) share the `pointer` type, or get their own? [decisions.md:292]
- O36. How does the compute store and trace face 08 links? The proposed link kinds are `member-of`, `continues-from`, `references`, owner, exception and custody. [decisions.md:368] [decisions.md:609]
- O37. What fields does a note carry? The proposal is `by`, `date`, `refs`, `why`, `state` and `unresolved`. [decisions.md:409] [decisions.md:611]
- O38. Does a failure count only against a brand that was assumed? "Proposed: yes" [decisions.md:493]
- O39. Where does a new brand card go? "the model asks the user which page, or each book has a default terms page" [decisions.md:525]
- O40. What happens when review rejects a draft? [drafting.md:45]
- O41. May a page type turn drafting off, for example for scratch pages? [drafting.md:46]
- O42. Do clients talk to the compute by HTTP, MCP or both? HTTP is built for now. [format.md:155] [BUILD-LOG:58]
- O43. How are two copies of a book that were edited apart merged? [format.md:156]
- O44. Should face 05 counters split into tasks (`05.01-05.49`) and tickets (`05.50-05.99`)? [decisions.md:604]
- O45. Should "patch and strike" be allowed as small changes to a seated face? [decisions.md:605]
- O46. What hardware? [Design.md:96]
- O47. The later workflow details: risk registry, claim timeout and fencing, who confirms abandonment, approval compatibility, promotion mechanics, continuation allocation, evidence policy, cross-book writes, and workspace attribution. [workflow-loop.003.md:286-294]
- O48. When results are mixed, which outcome wins, and what does "carry on" allow after a halt? [workflow-loop.003.md:191] [workflow-loop.003.md:269]
- O49. Is accented text allowed again later? R4 is "a simplicity choice for now and may widen later" [R4].


=== END FILE ===

=== FILE: 02-design/rulings/QUESTIONS-FOR-DIRECTOR.md ===

# Questions for the Director

state: draft. made: 2026-11-11, lane DECISIONS (Prima build), under ruling R22 ("keep moving forward, save questions").
what: every open question from the build, saved in one place. Each one appears once. Repeats are folded together.

## How to read this

- One question per section. One idea per line.
- Hard words are in brackets, for the builders. You can skip them.
- **Order:** the question that holds up the most work comes first.
- **Now:** what the builders are doing until you answer. It is marked `7` (not settled).
- **Raised:** where the question was first asked. Links are to files in this repo.
- **Log:** the matching rows in [DECISIONS-LOG.md](DECISIONS-LOG.md).
- Prima asks you one at a time. Nothing here needs an answer today.
- Questions you already answered are listed at the end, so nothing is asked twice.
- **New, Nov 30 2026:** the core design proposal (`WORKSHOP-CORE-DESIGN-2026-11-30.md`) brings its own questions for you. Still open: where the slot pages live; N1, N3-N13, and N15. Decided and recorded: N2 refined by D8; N14 (t746u); N16-N18 as D8-D10 (t750u). **v6 file pending from Matthew.** Prima's notes and views are in the design's "Prima notes" and in `docs/plan/DOC-ALIGNMENT-2026-11-30.md`. They have no QD-number yet.
- **Dec 1 2026, 1:03 PM EST (12:03 PM CST), widget t765s3441:** Claude's v16 was reviewed (`docs/plan/CORE-DESIGN-v16-REVIEW-2026-12-01.md`). You ruled on the eight conflicts. These are rulings on that review, not a seat of the design, and they have no QD-number yet. v16 stays a proposal, not seated. In short: a worker sees only its assigned book (lead access later); during construction the lead (Prima) may register, later an automated compute process; drop Claude's page 0010 registry, face 00 stays the registry; one read-only secret check before the clerk's first write; key store later, close and publish-pack stay Prime-only, key hashes never in an export; keep the GitHub mirror (Q6 stands); some fields lock, some can be edited, every change tracked like Google Docs; cloud Groks must be able to sign in, first server test on your PC when it is on. Still waiting: S1 and S2, and what a lead may see of addresses. A v17 ask to Claude carries the rest.
- **Dec 1 2026, 1:58 PM EST (12:58 PM CST), widget t766s3450:** Claude's v17 was reviewed (`docs/plan/CORE-DESIGN-v17-REVIEW-2026-12-01.md`). You answered N-1 and N-2. These are rulings on that review, not a seat of the design, and they have no QD-number yet. v17 stays a proposal, not seated. In short: move the tunnel to its own proposal (S3); you pick the tool, free only, and no account is made without your yes. Build a thin per-builder key first (only a hash is kept, never exported); cloud sign-in stays off until it exists. This adjusts "key store later" for the cloud test only. N-4 uses Prima's wording (you did not ask for a single list). A v18 ask to Claude carries the rest.


Counts: 66 open, 1 held (do not re-ask), 40 answered or closed. (CONFLICTS D11, D12, D13, D14 and D16 are still open, as QD25, QD10, QD13, QD26 and QD24.) Updated 2026-11-11 evening (Designer): R23-R25 recorded; QD05 answered by R25; QD66 and QD67 saved. Updated 2026-11-11 7:15 PM EST (Prima): QD02 has a Tester working path (D319), still open, pending Director review. Updated 2026-11-11 7:20 PM EST (Prima): QD01 has a Tester working path on reseating (D320–D325), still open; see WORKING-PATH-LINEAGE.md. Updated 2026-11-11 7:25 PM EST (Prima): QD03 has a Tester working path (D326), still open, pending Director review. Updated 2026-11-11 7:30 PM EST (Prima): QD13 / Q30 has a Tester working path (D327), still open, pending Director review. Updated 2026-11-11 7:35 PM EST (Prima): QD09 has a Tester working path (D332), still open, pending Director review. Updated 2026-11-11 7:40 PM EST (Prima): QD10 has a Tester working path (D333), still open, pending Director review. Updated 2026-11-11 7:45 PM EST (Prima): QD01 leftover Q35 has a Tester working path (D337), still open; kernel Q42 has a Tester working path (D338 / WORKING-PATH-Q42.md), pending Director review. Updated 2026-11-11 7:30 PM EST (Prima): six-test results and R24/Q67 confirms recorded as D344–D348, still working path, not rulings. See WORKING-PATH-SIX-TESTS.md. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 7:40 PM EST (Prima): Tester evaluation of three Designer drafts recorded as D351–D353, still working path, not rulings. See WORKING-PATH-DRAFT-EVAL.md. QD10, QD13 and QD27 stay open and marked `7`. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 7:45 PM EST (Prima): Tester evaluation of the two 00-counter updates recorded as D357–D358, still working path, not rulings. See WORKING-PATH-00-COUNTER-EVAL.md. The one addition: do not make face 00 a counted face. QD66 and QD67 stay open and marked `7`. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 7:50 PM EST (Prima): Tester evaluated Designer's D359 update of 00-counter.md and agrees; recorded as D360, still working path, not a ruling. No further improvements. QD66 and QD67 stay open and marked `7`. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 8:05 PM EST (Prima): Tester working paths recorded as D362-D370, still open, still `7`, not rulings. See WORKING-PATH-CHECK-CORE.md (D362), WORKING-PATH-OPEN-QUESTIONS.md (D363-D369), and WORKING-PATH-SIX-TESTS-ANSWER.md (D370). QD16, QD08, QD11, QD26, QD28, QD23 and QD59 stay open. QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 8:08 PM EST (Prima): Tester evaluated Designer's D371 update of six-tests-answer.md and agrees; recorded as D372, still working path, not a ruling. No further improvements. QD66 and QD67 stay open and marked `7`. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 9:00 PM EST (Prima): Tester working paths recorded as D374-D376 (QD22, QD54, QD62), still open, still `7`, not rulings. See WORKING-PATH-WORKFLOW.md. QD61 (who may confirm) and QD12 (F02-F10) stay `7` and were not answered. QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 9:03 PM EST (Prima): Tester evaluated Designer's D373 fold-in of D363-D369 and agrees; recorded as D377, still working path, not a ruling. No further improvements. QD16, QD08, QD11, QD26, QD28, QD23 and QD59 stay open and marked `7`. QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 10:12 PM EST (Prima): Tester working paths recorded as D379-D383 (QD04, QD06, QD07, QD14, QD15), still open, still `7`, not rulings. See WORKING-PATH-QD04-QD15.md. Tester evaluated Designer's D378 fold-in of D374-D376 and agrees, with one small improvement; recorded as D384. See WORKING-PATH-D378-EVAL.md. QD61, QD12, QD66 and QD67 stay for Matthew. Kernel Q40 has no QD home and was not given one. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 10:17 PM EST (Prima): Tester evaluated Designer's D385 fill-in of the D384 improvement and agrees; recorded as D386, still working path, not a ruling. No further substance is missing. One further improvement: use semicolons between the may-not groups so they stay distinct. See WORKING-PATH-D385-EVAL.md. The Designer draft was not rewritten here. QD61, QD12, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 10:20 PM EST (Prima): Tester evaluated Designer's D387 fill-in of the D386 semicolon grouping and agrees; recorded as D388, still working path, not a ruling. No further improvements. See WORKING-PATH-D387-EVAL.md. The Designer draft was not rewritten again. QD61, QD12, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 11:05 PM EST (Prima): Tester working paths recorded as D389-D393 (QD17, QD18, QD19, QD20, QD21), still open, still `7`, not rulings. See WORKING-PATH-QD17-QD21.md. Offers stay offers. Findings were not implemented. The Tester file was not rewritten. QD61, QD12, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 11:12 PM EST (Prima): Tester evaluated Designer's D394 fold-in of D389-D393 and agrees; recorded as D395, still working path, not a ruling. No further substance is missing. No further improvements. See WORKING-PATH-D394-EVAL.md. The Designer draft was not rewritten again. QD61, QD12, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 12:14 AM EST (Prima): Tester working paths recorded as D396-D400 (QD29, QD30, QD31, QD32, QD33), still open, still `7`, not rulings. See WORKING-PATH-QD29-QD33.md. F8 and F10 were not answered. QD34, QD41, QD43, QD12, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 12:26 AM EST (Prima): Tester evaluated Designer's D401 fold-in of D396-D400 and agrees; recorded as D402, still working path, not a ruling. No further substance is missing. No further improvements. See WORKING-PATH-D401-EVAL.md. The Designer draft was not rewritten again. F8, F10, QD34, QD41, QD43, QD12, QD50, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 1:20 AM EST (Prima): Tester working paths recorded as D403-D407 (QD35, QD36, QD37, QD39, QD40), still open, still `7`, not rulings. See WORKING-PATH-QD35-QD40.md. Offers stay offers. Findings were not implemented. The Tester file was not rewritten. QD38 was not answered. F8 and F10 were not answered. QD34, QD41, QD43, QD12, QD50, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 1:29 AM EST (Prima): Tester evaluation of Designer's D408 fold-in recorded as D409, still open, still `7`, not a ruling. Adopt D408 as a faithful fold-in; no further substance is missing. No further improvements. See WORKING-PATH-D408-EVAL.md. The Designer draft was not rewritten again. QD38 was not answered. F8, F10, QD34, QD41, QD43, QD12, QD50, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 2:15 AM EST (Prima): Tester working paths recorded as D410-D414 (QD24, QD25, QD44, QD45, QD46), still open, still `7`, not rulings. See WORKING-PATH-QD24-QD46.md. Offers stay offers. Findings were not implemented. The Tester file was not rewritten. QD38 was not answered. F8 and F10 were not answered. QD34, QD41, QD43, QD12, QD50, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 2:26 AM EST (Prima): Tester evaluation of Designer's D415 fold-in recorded as D416, still open, still `7`, not a ruling. Adopt D415 as a faithful fold-in; no further substance is missing. No further improvements. See WORKING-PATH-D415-EVAL.md. The Designer draft was not rewritten again. QD38 was not answered. F8, F10, QD34, QD41, QD43, QD12, QD50, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 3:20 AM EST (Prima): Tester working paths recorded as D417-D421 (QD47, QD48, QD49, QD51, QD52), still open, still `7`, not rulings. See WORKING-PATH-QD47-QD52.md. Offers stay offers. Findings were not implemented. The Tester file was not rewritten. QD50, QD53, QD38, QD41, QD43, QD12, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 3:35 AM EST (Prima): Tester evaluation of Designer's D422 fold-in recorded as D423, still open, still `7`, not a ruling. Adopt D422 as a faithful fold-in; no further substance is missing. No further improvements. See WORKING-PATH-D422-EVAL.md. The Designer draft was not rewritten again. QD50, QD53, QD38, F8, F10, QD41, QD43, QD12, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 4:08 AM EST (Prima): Tester working paths recorded as D424-D427 (QD53, QD55, QD56, QD57), still open, still `7`, not rulings. See WORKING-PATH-QD53-QD57.md. Offers stay offers. Findings were not implemented. The Tester file was not rewritten. QD54 was not reopened. QD58, QD60, and QD63-QD65 were not answered. QD50, QD38, F8, F10, QD41, QD43, QD12, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 4:22 AM EST (Prima): Tester evaluation of Designer's D428 fold-in recorded as D429, still open, still `7`, not a ruling. Adopt D428 as a faithful fold-in; no further substance is missing. No further improvements. See WORKING-PATH-D428-EVAL.md. The Designer draft was not rewritten again. QD58, QD60, and QD63-QD65 were not answered. QD50, QD38, F8, F10, QD41, QD43, QD12, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 5:06 AM EST (Prima): Tester working paths recorded as D430-D433 (QD58, QD60, QD63, QD64), still open, still `7`, not rulings. See WORKING-PATH-QD58-QD64.md. Offers stay offers. Findings were not implemented. The Tester file was not rewritten. QD65 stays with Matthew; no path was given. QD59, QD61, QD62, QD54, QD52, QD40, QD53 and D418 were not reopened. R4 was not reopened. QD50, QD38, F8, F10, QD41, QD43, QD12, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 5:20 AM EST (Prima): Tester evaluation of Designer's D434 fold-in recorded as D435, still open, still `7`, not a ruling. Adopt D434 as a faithful fold-in; no further substance is missing. No further improvements. See WORKING-PATH-D434-EVAL.md. The Designer draft was not rewritten again. The Tester file was not rewritten. QD58, QD60, QD63 and QD64 stay 7. QD65 stays with Matthew. QD50, QD38, F8, F10, QD41, QD43, QD12, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 6:10 AM EST (Prima): Tester morning review sheet recorded as D436, still open, still `7`, not a ruling. See WORKING-PATH-REVIEW-DIGEST.md. The Tester file was not rewritten. QUESTIONS Now lines were not changed. Counts stay 66 open, 1 held, 40 answered or closed. QD65 stays with Matthew. QD12, QD34, QD38, QD42, QD61, QD66, QD67, QD41, QD43, QD50, F8 and F10 stay for Matthew. Q41, Q43 and Q34 were not marked.

---

## Open, most work blocked first

### QD01. Is face 05 a seated face now, or does it stay a task list?
- You said (R22): each page gets a seated face 05, its MVP work pack.
- The spec says face 05 is a task list, and a task list is never seated (seqAddr.md:199, decisions.md:198).
- Option A: face 05 becomes a normal face. It is seated. Its tasks are cards on it.
- Option B: face 05 stays a task list. One summary card is seated, and the tasks stay numbered (05.01 to 05.98).
- Also: may notes (06) and dictionary sections be seated? (part of kernel Q35)
- Blocks: the work pack on every page, plus 5 held faces.
- Now: `7`. R23 and R24 go further: we climb 05.01 through 05.06, then seat 05 as the best pack. If the page's work grows, we start 05.07 from that seated pack, and later reseat an update. The older seated 05 stays in the line. This is close to option B's numbered counters, with face 05 itself seated (option A). Working path (Tester, 2026-11-11 evening), not a ruling: the update is a new counter (05.07 beside 05.02); the builder should not silently replace the same address. See [WORKING-PATH-LINEAGE.md](WORKING-PATH-LINEAGE.md). Leftover Q35, working path (Tester), not a ruling: do not seat notes (06); do seat dictionary sections after a hostile trial, like lasting content faces, not like a 05 pack. This agrees with the design sketch in [notes-and-dictionary-seating.md](notes-and-dictionary-seating.md) and sharpens the reason. Full write-up: [WORKING-PATH-Q35.md](WORKING-PATH-Q35.md). Pending Director review. The builder has not been changed.
- Raised: [kernel Q35](../../kernel/QUESTIONS.md) line 181; [R22](../spec/DIRECTOR-RULINGS.md) line 86; [R23](../spec/DIRECTOR-RULINGS.md) line 90; [R24](../spec/DIRECTOR-RULINGS.md) line 94; [OPEN O44](OPEN.md) line 250 (tasks and tickets); [notes-and-dictionary-seating.md](notes-and-dictionary-seating.md).
- Log: D53, D183, D225, D320, D330, D331, D337.

### QD02. Which page types are there?
- You said (R19): each page type can have its own registry fields.
- The kernel lists six types: system, general, code, workflow, band, pointer.
- None of them fits: the door page 0000, an override page, the common questions page, or the axioms.
- Option A: add new types, like door, override, questions.
- Option B: keep six types, and put the role in a registry field.
- Also: do continuation pages (99, 9999, PP99) count as pointer, or get their own type?
- Blocks: 17 held faces (every face 00), and the face 00 checker.
- Now: `7`. Working path (Tester, 2026-11-11 evening), not a ruling: add a new type only when the page lives under different laws; when pages share the same laws and only differ in details, use a registry field (`kind`). Add `door` (page 0000), `override` (0001-0009), and `axioms` (desk-level, R6). Do not add a type for the common questions page yet (`system` plus `kind: questions`). Continuation pages use `pointer` with `kind: continuation`. Full write-up: [WORKING-PATH-QD02.md](WORKING-PATH-QD02.md). Pending Director review. Designer draft in [page-types.md](page-types.md) agrees with that path and adds how the field sets attach and how existing stamps change. It also notes the sample questions page is already `general`, not `system`, and proposes keeping `general` with `kind: questions`. Not law.
- Raised: [kernel Q33](../../kernel/QUESTIONS.md) line 169; [face00.md F10](../spec/face00.md) line 474; face00.md gaps line 150; [OPEN O35](OPEN.md) line 241; [page-types.md](page-types.md).
- Log: D37, D152, D156, D319, D328, D329.

### QD03. Is the face list in face 00 written by hand, or worked out by the computer?
- You said (R10): face 00 lists the page's faces.
- An older rule says such lists are never written by hand (decisions.md:301, format.md:102).
- Option A: the computer writes the list and checks it. A mismatch is flagged.
- Option B: nobody writes it. It is always worked out from the faces that exist.
- Blocks: every face 00, the kernel builder, the .seq checker and the core.
- Now: `7`. Working path (Tester, 2026-11-11 evening), not a ruling: nobody writes a `faces:` list into face 00. The computer works the list out from the faces that exist (the files, and the book), and still checks it against seat lines, `why-NN` reasons, and book entries. A leftover written `faces:` line is a finding if it disagrees, and is not the source of truth. This is Option B for where the list lives, plus the check from Option A. Writing the list into 00 would change 00's fingerprint every time a face is added (F7), the same reason R25 moved the fingerprint list off 00. Full write-up: [WORKING-PATH-QD03.md](WORKING-PATH-QD03.md). Pending Director review. The builder has not been changed.
- Raised: [kernel Q27](../../kernel/QUESTIONS.md) line 136; [face00.md F2](../spec/face00.md) line 466; [CONFLICTS D5](../../kernel/CONFLICTS.md) line 152; [seqpage S8](../spec/seqpage-QUESTIONS.md) line 34.
- Log: D83, D158, D159, D160, D326.

### QD04. Is face 00 itself in its own face list?
- The face list leaves out face 00 itself.
- Face 00 can be a draft while another face is seated (R14).
- Option A: the stamp `state:` is the page's state. Face 00's own state comes from its file.
- Option B: face 00 is listed like any other face.
- Blocks: every face 00.
- Now: `7`. Option A is used. Working path (Tester, D379), not a ruling: Option A, sharpened. Face 00 is the list, so it is not in it. The stamp `state:` is the page's state, worked out from the content faces and checked (R12, D364). Face 00's own standing is a separate registry value, never in `state:` (D322). Option B would put face 00 back among the seatable faces, which R25 moved away from. Kernel Q40 has no QD home and stays open. See [WORKING-PATH-QD04-QD15.md](WORKING-PATH-QD04-QD15.md). Still for Matthew.
- Raised: [kernel Q38](../../kernel/QUESTIONS.md) line 196.
- Log: D158.

### QD66. Are 00.counter faces seated the normal way?
- You said (R25): face 00 is not seated the same way. A 00.counter lists 00's fingerprint before each change.
- If we seat a 00.counter the normal way, that seat is written onto face 00 (R25: seat records may still go there). That is another change to 00, so we would need another 00.counter snapshot, and if we seat that one too, the same thing happens again.
- Option A: no. A 00.counter is write-once evidence. It is not seated the same way as other faces. (The design draft recommends this.)
- Option B: yes. A 00.counter is seated after a trial, like any other face. Then we need a rule that stops the cascade.
- Blocks: building the 00.counter, and any future seat of face 00.
- Now: `7`. Draft proposal in [00-counter.md](00-counter.md). Working path fill-in (Tester, D357), not a ruling: do not write a 00.counter until the A4.4 hole is agreed with the core; when that agreement is implemented, do not make face 00 a counted face. Designer recorded this in [00-counter.md](00-counter.md) as D359. Tester agrees (D360); no further improvements. See [WORKING-PATH-00-COUNTER-EVAL.md](WORKING-PATH-00-COUNTER-EVAL.md). QD66 itself (whether those faces are seated) stays for Matthew.
- Raised: [R25](../spec/DIRECTOR-RULINGS.md) line 99 (held 7); [kernel Q51](../../kernel/QUESTIONS.md) line 266.
- Log: D318, D357, D359, D360.

### QD67. How does the 00.counter list climb when a new fingerprint is added?
- You said (R25): the list lives on its own face, not inside 00.
- Option A: each snapshot is a new counter, 00.01 then 00.02 and so on. Once written, that face is not edited. The list is the series of faces. This matches how 05 climbs (R24) and axiom 6 (the past is not rewritten). (The design draft recommends this.)
- Option B: one 00.counter face holds the whole list, and a new line is added to it each time. That would change that face's fingerprint each time.
- Also: after counter 98, what happens is the same open question as QD16.
- Blocks: building the 00.counter.
- Now: `7`. Draft proposal in [00-counter.md](00-counter.md) (option A). Working path fill-ins (Tester, D357-D358), not a ruling: adopt the Designer sections 10 and 11 (D349, D350); do not make face 00 a counted face (D357); the fingerprint is a blob at the parent commit, never a commit id, and the before-check is only half of R25 (D358). Designer recorded this in [00-counter.md](00-counter.md) as D359. Tester agrees (D360); no further improvements. The climb options themselves are unchanged and stay for Matthew. See [WORKING-PATH-00-COUNTER-EVAL.md](WORKING-PATH-00-COUNTER-EVAL.md).
- Raised: [R25](../spec/DIRECTOR-RULINGS.md) line 99 (held 7).
- Log: D317, D357, D358, D359, D360.

### QD06. Is the sign-in design right?
- Today every write needs a personal token (a secret key).
- The token says who you are. Only your token can approve as Director.
- The name "compute" can't be used from outside.
- Tokens sit in one file on the computer (books/.identities), never in git.
- Also open: the user levels 02, 03 and 05-09 (who may do what).
- Blocks: every write path, the app's sign-in, and the kernel write rule (QD07).
- Now: `7`. Built and tested this way. Working path (Tester, D380), not a ruling: keep the token sign-in as built for this build stage; it knows who you are, not what you may do. Offer for Matthew, do not build it now: split the secret from the grant, and keep who holds a level as a granted record in the live record. What levels 02, 03 and 05-09 grant is still for Matthew (C5.2). D286 is out of date: GET `/whoami` exists. See [WORKING-PATH-QD04-QD15.md](WORKING-PATH-QD04-QD15.md). Still for Matthew.
- Raised: [compute trial finding 1](../trial/compute-trial.md) line 22; [CONTRACT addendum](../CONTRACT.md) line 38; [BUILD-LOG](../BUILD-LOG.md) line 140; [OPEN O15](OPEN.md) line 113.
- Log: D97, D255, D256, D286.

### QD07. Who may change the kernel book?
- Option A: only an admin at level 00.
- Option B: anyone, through a proposal you or R2 approve (today).
- Blocks: the kernel's safety; links to QD06.
- Now: `7`. Option B. Only "kernel-only" cards are locked. Working path (Tester, D381), not a ruling: new option C. Only level 00 may change what is live in the kernel (C5.2 already says so). Anyone may propose a draft. Retiring needs the same approval as seating. The kernel book should have one way in (the builder). Reject plain B. Plain A cannot be enforced until QD06 carries levels. See [WORKING-PATH-QD04-QD15.md](WORKING-PATH-QD04-QD15.md). Still for Matthew.
- Raised: [kernel Q17](../../kernel/QUESTIONS.md) line 96; [core trial finding 8](../trial/core-trial.md) line 58.
- Log: D171, D266.

### QD08. Where does a page keep its state?
- You said (R12): in the stamp in face 00.
- An older rule also puts it in the page's name ending (like 1001.draft).
- Option A: the stamp only. Drop the name ending.
- Option B: both, and they must agree.
- Option C: the name ending decides; the stamp copies it.
- Also: when the written state and the real state differ, which wins?
- Blocks: kernel page 0053, every face 00, the core and the .seq file.
- Now: `7`. Both are written. A mismatch is flagged, never refused. Working path (Tester, D364), not a ruling: the stamp is the only source of truth (R12, Option A); a file-name ending, if kept, is derived; a leftover disagreement is a finding, same shape as QD03. See [WORKING-PATH-OPEN-QUESTIONS.md](WORKING-PATH-OPEN-QUESTIONS.md). Still for Matthew.
- Raised: [kernel Q31](../../kernel/QUESTIONS.md) line 157; [OPEN O5](OPEN.md) line 48; [BUILD-LOG](../BUILD-LOG.md) line 121.
- Log: D44, D154, D364.

### QD09. What is the exact address of the axioms?
- You said (R6): the axioms sit on the desk as 00.axioms.
- The working address is 00.00.axioms.
- The address rules can't read that form yet.
- Option A: a new form, two numbers plus a title.
- Option B: a short name for a fixed page in the kernel book.
- Blocks: 7 held axiom faces.
- Now: `7`. Working path (Tester, 2026-11-11 evening), not a ruling: the exact address is `00.axioms` (desk 00, titled axioms), Option A. Keep `00.00.axioms` as a findable prior name during the move; do not silently rewrite the old address (axiom 6 and 8). Full write-up: [WORKING-PATH-QD09.md](WORKING-PATH-QD09.md). Pending Director review. Nothing has been renamed.
- Raised: [kernel Q28](../../kernel/QUESTIONS.md) line 140; [CONFLICTS D3](../../kernel/CONFLICTS.md) line 150.
- Log: D124, D144, D332.

### QD10. Is the dictionary's 03.00 a door?
- You said "door" (R16).
- You also said faces have no doors (R9).
- Option A: the dictionary is the one exception.
- Option B: no 03.00. The dictionary menu becomes a card on face 03.
- Blocks: 5 held faces (kernel 0055 and the dictionary).
- Now: `7`. Working path (Tester, 2026-11-11 evening), not a ruling: there is no `03.00` file. The dictionary still has a way in — a menu of its sections — but that menu is worked out from the sections that exist, not written as a face-00 counter. A card on face 03 may explain this to a person, but the list itself is derived (same shape as QD03). This is option B, plus derive-the-list. Full write-up: [WORKING-PATH-QD10.md](WORKING-PATH-QD10.md). Pending Director review. Nothing was renamed. The C8.6 and brands.md tables have not been rewritten. Designer draft in [dictionary-menu.md](dictionary-menu.md) proposes how that appears: the menu is a derived view (only sections that exist, with letter range and state); an optional explanation card must not be the source of truth for the list. Working path fill-in (Tester, D351), not a ruling: that explanation does not live at `PPPP.03`; it belongs on face 01 or face 04, because the core already uses plain `0012.03` as the derived menu and refuses a bare put there (A4.4, the other direction). See [WORKING-PATH-DRAFT-EVAL.md](WORKING-PATH-DRAFT-EVAL.md). Not law.
- Raised: [kernel Q29](../../kernel/QUESTIONS.md) line 144; [face00.md F4](../spec/face00.md) line 468; [CONFLICTS K03](../../kernel/CONFLICTS.md) line 28, D12 line 159; [dictionary-menu.md](dictionary-menu.md).
- Log: D64, D181, D182, D333, D339, D340, D351.

### QD11. Which faces are task lists, on which page types?
- Option A: each page type says which of its faces are task lists.
- Option B: keep a fixed list: 05, 06 and the dictionary 0012.03.
- Blocks: 2 held faces, and the core rule.
- Now: `7`. Option B. Working path (Tester, D365), not a ruling: counted-ness is law (05, 06, and dictionary 0012.03), not a switch a page type can flip; a new counted face is a Director question, because it changes what plain FF means (D351). See [WORKING-PATH-OPEN-QUESTIONS.md](WORKING-PATH-OPEN-QUESTIONS.md). Still for Matthew.
- Raised: [kernel Q22](../../kernel/QUESTIONS.md) line 116; [OPEN O29](OPEN.md) line 199.
- Log: D52, D172, D365.

### QD12. Is workflow loop .003 the law for this build? Where are F02-F10?
- .003 cites decisions F02 to F10. They are not in the repo.
- Also waiting from you: the `axioms/` folder and `.003-notes`.
- Blocks: kernel page 0057 and the work loop.
- Now: `7`. .003 is copied as a draft.
- Raised: [OPEN O7](OPEN.md) line 62; [CONFLICTS K15](../../kernel/CONFLICTS.md) line 98.
- Log: D98, D112, D113.

### QD13. What are the four sections below page 0100?
- You said (R17): four sections. 0000-0019 static, 0020-0099 working.
- The spec lists five rows.
- Option A: 0000-0009, 0010-0019, 0020-0049, 0050-0099.
- Option B: another split.
- Blocks: kernel 0051.
- Now: `7`. Working path (Tester, 2026-11-11 evening), not a ruling: four sections, each with its own laws. `0000` the door; `0001-0009` overrides; `0010-0019` required static pages; `0020-0099` working pages, with two kinds inside (`0020-0049` behavior, `0050-0099` structure). "0000-0019 are static" is a property of the first three sections together, not a single section. This is Q30 option C, not option A (option A bundles the door with overrides, which have opposite laws). Full write-up: [WORKING-PATH-Q30.md](WORKING-PATH-Q30.md). Pending Director review. The Book Layout card and seqAddr table have not been rewritten. Designer draft in [book-layout.md](book-layout.md) proposes how that cut would appear on the 0051 Book Layout card: four section rows below 0100, with behavior and structure named inside the working-pages row, not as two extra sections. A matching seqAddr change is noted only; those files were not edited. Working path fill-in (Tester, D353), not a ruling: after a ruling, merge that text into the draft cards `0051.01` and `0051.04`, not into the seated `0051.05.02`. QD27 stays `7`: 0013 is a sample, not a ruling that every book must have 0013. See [WORKING-PATH-DRAFT-EVAL.md](WORKING-PATH-DRAFT-EVAL.md). Not law.
- Raised: [kernel Q30](../../kernel/QUESTIONS.md) line 151; [CONFLICTS D13](../../kernel/CONFLICTS.md) line 160; [book-layout.md](book-layout.md).
- Log: D60, D132, D327, D343, D353.

### QD14. In R14, which "door" did you mean?
- R14: a face may be seated while its page's door is a draft.
- Option A: the page's own face 00.
- Option B: the book's door page 0000.
- Option C: both.
- Now: `7`. Both are allowed. Working path (Tester, D382), not a ruling: Option A as the meaning of R14 (the page's own face 00), with today's behaviour unchanged (both remain allowed). Reject B as a misread. The wording fix on 0052.01 must go through a new draft and a new seat (D344, D369): 0052.01 is already seated. See [WORKING-PATH-QD04-QD15.md](WORKING-PATH-QD04-QD15.md). Still for Matthew.
- Raised: [kernel Q32](../../kernel/QUESTIONS.md) line 163.
- Log: D187.

### QD15. May a task start straight at "pack"?
- One spec line says only the computer moves a task to pack.
- An example in another file starts a task at pack.
- Now: `7`. Allowed. Working path (Tester, D383), not a ruling: no. A task starts at draft, and only the computer moves it to pack, after the pack lint (.002 and .003, S09). Today anyone can create a counter straight at pack and skip that lint. The `format.md` example that starts at pack is a finding. Build a minimal lint before switching the gate. Does not need F02-F10. See [WORKING-PATH-QD04-QD15.md](WORKING-PATH-QD04-QD15.md). Still for Matthew.
- Raised: [kernel Q21](../../kernel/QUESTIONS.md) line 112; [OPEN O19](OPEN.md) line 138.
- Log: D211.

### QD16. What happens after task 98?
- Faces have no slot 99 now (R9).
- Option A: the face is full; new work goes on a next page.
- Option B: closed tasks are archived.
- Now: `7`. Task 99 is refused. Working path (Tester, D363), not a ruling: after 98, do not reuse a number and do not invent slot 99; counter 98 writes a connection (`pointer`) to a continuation page that starts a new 01-98 series. See [WORKING-PATH-OPEN-QUESTIONS.md](WORKING-PATH-OPEN-QUESTIONS.md). Still for Matthew.
- Raised: [kernel Q25](../../kernel/QUESTIONS.md) line 128.
- Log: D58, D174, D363.

### QD17. Does a book see the kernel's tasks and notes?
- Option A: yes, like any face (today).
- Option B: no. Tasks belong to their own book.
- Now: `7`. Option A. Working path (Tester, D389), not a ruling: Option B, sharpened. A book's tasks and notes are its own. The kernel's are found at the kernel address (A2.9). Today's Option A has a mixed board and counter view. Offer: a separate labelled "inherited, kernel-owned" list. See [WORKING-PATH-QD17-QD21.md](WORKING-PATH-QD17-QD21.md). Still for Matthew.
- Raised: [kernel Q15](../../kernel/QUESTIONS.md) line 88; [core trial finding 6](../trial/core-trial.md) line 48.
- Log: D224, D389.

### QD18. When a book retires its own copy of a page, does lookup go on to the parent?
- Option A: yes, the parent's copy is found (today).
- Option B: no. Retired means "not here", so it comes back missing.
- Now: `7`. Option A. Working path (Tester, D390), not a ruling: Option A, sharpened. Retiring an override means "I no longer have my own copy"; lookup walks on to the parent. The door is different: it must never fall through to the shelf's door (R1). Today it does, and a retired book still takes writes — findings to fix. See [WORKING-PATH-QD17-QD21.md](WORKING-PATH-QD17-QD21.md). Still for Matthew.
- Raised: [kernel Q16](../../kernel/QUESTIONS.md) line 92; [OPEN O21](OPEN.md) line 151.
- Log: D94, D141, D390.

### QD19. Can a draft be the return link for a pointer?
- Option A: yes, drafts count (R5).
- Option B: no, the return link must be seated.
- Now: `7`. Option A. Working path (Tester, D391), not a ruling: new option C. A draft may hold a return link while the pointer is also a draft. A seated pointer needs a seated return link (they go live together). When a seated link already exists, check the seated body (R5: seated wins). For a door, a written line on face 00 counts (D368, D322). Did not answer QD66 or QD67. See [WORKING-PATH-QD17-QD21.md](WORKING-PATH-QD17-QD21.md). Still for Matthew.
- Raised: [kernel Q19](../../kernel/QUESTIONS.md) line 104.
- Log: D143, D391.

### QD20. Does the "every 01/02 card needs a 04 card" rule apply to task lists?
- Now: `7`. Skipped for task lists. Working path (Tester, D392), not a ruling: no. The 04 rule does not apply to task lists (faces 05 and 06; C3.2 is only about 01 and 02). Kernel Q20 (counted 01/02) is moot under D365. The skip is dead code; leave deleting it to the builder. Offer: follow the card type. See [WORKING-PATH-QD17-QD21.md](WORKING-PATH-QD17-QD21.md). Still for Matthew.
- Raised: [kernel Q20](../../kernel/QUESTIONS.md) line 108; [OPEN O28](OPEN.md) line 193.
- Log: D169, D392.

### QD21. Does the computer's own write need a seat approval?
- It writes doors and worked-out pages.
- Now: `7`. Exempt, except when it promotes a draft. Working path (Tester, D393), not a ruling: new option C. Remove the exemption. Every seat carries approved-by, including the computer's (axiom 1; D381). Promote stays gated. Compute-only steps are not seats and stay exempt. Derived listings are never entries. Offer: a door may be written as part of an already-approved proposal. QD61 stays `7`. See [WORKING-PATH-QD17-QD21.md](WORKING-PATH-QD17-QD21.md). Still for Matthew.
- Raised: [kernel Q23](../../kernel/QUESTIONS.md) line 120.
- Log: D201, D393.

### QD22. What record lets the computer take back someone's abandoned task?
- Option A: a written "abandoned" decision with an approval.
- Option B: a time-out rule.
- Now: `7`. Refused until you decide. Working path (Tester, D374), not a ruling: Option A, a written "abandoned" decision with an approval. Reject a time-out that takes the task back on its own (S11: silence alone leaves the claim unresolved). "Who may confirm" stays `7` on QD61. See [WORKING-PATH-WORKFLOW.md](WORKING-PATH-WORKFLOW.md). Still for Matthew.
- Raised: [kernel Q18](../../kernel/QUESTIONS.md) line 100.
- Log: D109, D219, D374.

### QD23. Where does a door page keep its return link?
- A door page holds only face 00 (R10), so it has no face 08.
- Option A: a line in face 00.
- Option B: pointers never aim at a door page.
- Now: `7`. Option A. Working path (Tester, D368), not a ruling: the return link is a line on the door's face 00; do not add face 08 to a door (R10). See [WORKING-PATH-OPEN-QUESTIONS.md](WORKING-PATH-OPEN-QUESTIONS.md). Still for Matthew.
- Raised: [kernel Q26](../../kernel/QUESTIONS.md) line 132.
- Log: D142, D368.

### QD24. Same CC, different title: do you want to be told?
- R18 matches pages by CC and title.
- An older rule raised a title mismatch to you, in case it is a typo.
- Option A: not a set, nothing raised.
- Option B: not a set, but you are told.
- Now: `7`. Nothing is raised. Working path (Tester, D410), not a ruling: Option A, sharpened. A page with the same CC and a different title is not a set, and nothing is raised just because the numbers match. If two such pages are joined by a written link and their titles differ, that is raised. Offers stay offers. See [WORKING-PATH-QD24-QD46.md](WORKING-PATH-QD24-QD46.md). Still for Matthew.
- Raised: [kernel Q37](../../kernel/QUESTIONS.md) line 191; [CONFLICTS D16](../../kernel/CONFLICTS.md) line 163.
- Log: D63, D135, D410.

### QD25. May titles have capital letters?
- Your R18 example is IDE-design.
- The title rule allows only lowercase letters, digits and hyphens.
- Now: `7`. Capitals are refused. Working path (Tester, D411), not a ruling: Option A. Titles stay lowercase (A2.3). "IDE-design" is quoted as said and used as `ide-design`. This covers page titles only, not work-card title fields. Offers stay offers. See [WORKING-PATH-QD24-QD46.md](WORKING-PATH-QD24-QD46.md). Still for Matthew.
- Raised: [CONFLICTS D11](../../kernel/CONFLICTS.md) line 158; [BUILD-LOG](../BUILD-LOG.md) line 124.
- Log: D134, D411.

### QD26. Add a "question" card type to the kernel?
- The common questions cards use type "question".
- The kernel's card type table has no such type.
- Now: `7`. Accepted anyway. Working path (Tester, D366), not a ruling: yes, add `question` as a named card type with the fields already in use. QD27 stays `7`. See [WORKING-PATH-OPEN-QUESTIONS.md](WORKING-PATH-OPEN-QUESTIONS.md). Still for Matthew.
- Raised: [CONFLICTS D14](../../kernel/CONFLICTS.md) line 161.
- Log: D36, D180, D366.

### QD27. Is page 0013 the right home for the common questions list?
- It sits next to the dictionary on 0012.
- Now: `7`. 0013 is used. Working path caution (Tester, D353), not a ruling: on the Q30 path, 0013 is a sample, not a ruling that every book must have 0013. See [WORKING-PATH-DRAFT-EVAL.md](WORKING-PATH-DRAFT-EVAL.md).
- Raised: [BUILD-LOG](../BUILD-LOG.md) lines 128, 139; [kernel trial 2](../trial/kernel-trial-2.md) line 255.
- Log: D147, D290, D353.

### QD28. Which face 00 problems should stop a write, not just be flagged?
- Now: `7`. All are flagged only. Working path (Tester, D367), not a ruling: halt when the book would be unreadable to the core, when two live claims disagree, when a fingerprint mismatches, or when a seat names a blob that is not a real past seat; flag leftover derived fields. See [WORKING-PATH-OPEN-QUESTIONS.md](WORKING-PATH-OPEN-QUESTIONS.md) and [WORKING-PATH-CHECK-CORE.md](WORKING-PATH-CHECK-CORE.md). Still for Matthew.
- Raised: [face00.md F3](../spec/face00.md) line 467.
- Log: D161, D367.

### QD29. What is the exact layout of face 00?
- Now: `7`. A stamp at the top, then a Registry card. Working path (Tester, D396), not a ruling: Option A, made exact. Face 00 is a stamp, then exactly one Registry card. Derived values are shown as `:=`, not stored. One field grammar, and it must accept face-spot keys that include a counter. Today's core and seqpage disagree with the builder and the app on dotted keys — a finding. Offer: move `why-NN` off 00 onto the entry's `reason`. See [WORKING-PATH-QD29-QD33.md](WORKING-PATH-QD29-QD33.md). Still for Matthew.
- Raised: [face00.md F9](../spec/face00.md) line 473.
- Log: D160, D289, D396.

### QD30. What should the lineage line show?
- Option A: the chain up (page, book, shelf, desk, kernel).
- Option B: the trail of who allowed it.
- Option C: both. Should face 08 links be in it?
- Now: `7`. The chain up only. Working path (Tester, D397), not a ruling: new option D. The face 00 line is the chain up only, and it is derived, never stored. Face 08 links stay on face 08. The trail of who allowed it is walked from records that already exist, not copied into face 00 (R25). Offer: a derived trail view. See [WORKING-PATH-QD29-QD33.md](WORKING-PATH-QD29-QD33.md). Still for Matthew.
- Raised: [face00.md F5](../spec/face00.md) line 469; [seqpage S3](../spec/seqpage-QUESTIONS.md) line 14.
- Log: D155, D241, D397.

### QD31. What does a workflow page's approval record look like?
- Now: `7`. Not built. Working path (Tester, D398), not a ruling: new option B. A write-once approval note on the N4 page's face 06, under the approver's identity, closed bare (D337). The pack's `authorized:` cites that address plus the approved N4 blob. Face 00 shows only a derived `approval :=`. Who may approve stays QD61; what written permission is stays QD43. Offers: a new `approve` operation, or a dedicated page. Kernel Q45 was not given a QD home. See [WORKING-PATH-QD29-QD33.md](WORKING-PATH-QD29-QD33.md). Still for Matthew.
- Raised: [face00.md F6](../spec/face00.md) line 470.
- Log: D156, D398.

### QD32. What owner kinds can a system page have?
- Proposed: kernel-only, desk-local, book-local.
- Now: `7`. Working path (Tester, D399), not a ruling: new option B. Owner class lives on law cards (C1.4, C8.9), not on the system page's face 00. E9's three names stay, meaning the lowest level that may hold its own version. Offer: add `shelf-local`. A finding: no kernel card carries `owner:` today. See [WORKING-PATH-QD29-QD33.md](WORKING-PATH-QD29-QD33.md). Still for Matthew.
- Raised: [face00.md F7](../spec/face00.md) line 471.
- Log: D156, D399.

### QD33. What does the "code" page type mean?
- Now: `7`. "A page whose faces describe code." Working path (Tester, D400), not a ruling: new option B. `code` means the section 3.1 laws Matthew already decided. N3 build pages stay `workflow` and follow 3.1 by band role; `code` is for code pages outside the workflow map. Offer: pin file links by blob as well as commit. A finding: no kernel page uses `type: code`. See [WORKING-PATH-QD29-QD33.md](WORKING-PATH-QD29-QD33.md). Still for Matthew.
- Raised: [face00.md F11](../spec/face00.md) line 475.
- Log: D156, D400.

### QD34. Is the .seq file layout OK, including lines that change?
- Lines with `:=` (worked-out lines) can change. All other lines only grow.
- Now: `7`. Built this way. See [SEQ-GUIDE.md](../spec/SEQ-GUIDE.md).
- Raised: [seqpage S1](../spec/seqpage-QUESTIONS.md) line 5; [OPEN O22](OPEN.md) line 157.
- Log: D03, D238.

### QD35. Should a .seq file list where borrowed faces come from?
- Borrowed faces (from shelf, desk or kernel) are not in the file.
- Now: `7`. Not listed. Working path (Tester, D403), not a ruling: Option C, sharpened. Yes, as a derived `inherits :=` line only, never stored or imported. It lists content faces only (not 05, 06, or 00, per D389). A stale line is a finding, not a refusal. Offers stay offers. See [WORKING-PATH-QD35-QD40.md](WORKING-PATH-QD35-QD40.md). Still for Matthew.
- Raised: [seqpage S2](../spec/seqpage-QUESTIONS.md) line 10.
- Log: D241, D403.

### QD36. Should spaces at the end of a line be made visible in a .seq file?
- Now: `7`. Kept as they are, not shown. Working path (Tester, D404), not a ruling: new option C. Keep the bytes exactly (D245, R3, D323), and report body lines that end in spaces as findings, with no format change. Offers stay offers. Offer E (extend R4) is Matthew's alone. See [WORKING-PATH-QD35-QD40.md](WORKING-PATH-QD35-QD40.md). Still for Matthew.
- Raised: [seqpage S4](../spec/seqpage-QUESTIONS.md) line 18.
- Log: D245, D404.

### QD37. Can you write a .seq file by hand to ask for a new page?
- Now: `7`. Yes, it becomes a proposal. Working path (Tester, D405), not a ruling: Option A, sharpened. Yes, a hand-written file is a proposal like any other, for a page the lookup does not already find. A page the lookup already finds stays under D310, R7, and R21; that shadow case is not decided here. Offers stay offers. See [WORKING-PATH-QD35-QD40.md](WORKING-PATH-QD35-QD40.md). Still for Matthew.
- Raised: [seqpage S5](../spec/seqpage-QUESTIONS.md) line 22.
- Log: D246, D405.

### QD38. Is the right place for "why it is a draft" a reason field on the write?
- Now: `7`. Yes, with a why-NN line in face 00 too.
- Raised: [seqpage S7](../spec/seqpage-QUESTIONS.md) line 30.
- Log: D157, D206, D207.

### QD39. Can a card's name go in an address, like ...1014.01.ham?
- Now: `7`. Working path (Tester, D406), not a ruling: Option A, sharpened. Yes, as a read address, never a write target and never a title. C8 is already settled on this, except C8.7 and C8.10. Offers stay offers. See [WORKING-PATH-QD35-QD40.md](WORKING-PATH-QD35-QD40.md). Still for Matthew.
- Raised: [OPEN O12](OPEN.md) line 94.
- Log: D66, D406.

### QD40. Which band number is "build"?
- One file says 05, the proposed band map says 03.
- Now: `7`. Working path (Tester, D407), not a ruling: band 3 (0300-0399, N3) is build; band 5 (0500-0599, N5) is jobs. The A2.6 "0523.timer (build)" wording is stale example text, relabelled through its own drafting path, not by a silent edit. The F.2 map stays proposed until Matthew seats it. Offers stay offers. See [WORKING-PATH-QD35-QD40.md](WORKING-PATH-QD35-QD40.md). Still for Matthew.
- Raised: [OPEN O13](OPEN.md) line 100; [CONFLICTS K08](../../kernel/CONFLICTS.md) line 60.
- Log: D114, D407.

### QD41. Is a desk's door written DD.00, or as a page DD.00.00.0000? Same for a shelf.
- Raised: [OPEN O14](OPEN.md) line 107.
- Log: D50.

### QD42. Should the drafting steps (copy, note, merge, promote) become law?
- Also: all-or-nothing proposals.
- Now: `7`. Built and on by default.
- Raised: [OPEN O20](OPEN.md) line 145.
- Log: D77, D88, D196.

### QD43. What is "written permission"?
- Raised: [OPEN O25](OPEN.md) line 175; [CONFLICTS K14](../../kernel/CONFLICTS.md) line 93.
- Log: D116.

### QD44. Does a return live on its own task number?
- Now: `7`. Working path (Tester, D412), not a ruling: Option A, said plainly. A return lives on the same counter as its pack, in one log entry with the tail move, not on a new number. A new counter is used only for rework after a failed review or replacement after an abandonment, with a written link to the earlier one. Offers stay offers. See [WORKING-PATH-QD24-QD46.md](WORKING-PATH-QD24-QD46.md). Still for Matthew.
- Raised: [OPEN O26](OPEN.md) line 181; [CONFLICTS K12](../../kernel/CONFLICTS.md) line 84.
- Log: D115, D412.

### QD45. What are the axioms' faces called?
- Now: `7`. Working path (Tester, D413), not a ruling: combine A and B. The axioms' faces use the inherited face names: 00 registry, 01 law, 02 schema, 03 operate (worked out, never written), 04 user, 05 tasks, 06 notes. Axioms.md:3's phrases describe what those faces hold; they are not names. The missing axioms/ folder stays 7.8 for Matthew. Offers stay offers. See [WORKING-PATH-QD24-QD46.md](WORKING-PATH-QD24-QD46.md). Still for Matthew.
- Raised: [OPEN O27](OPEN.md) line 187; [CONFLICTS K09](../../kernel/CONFLICTS.md) line 65.
- Log: D124, D413.

### QD46. How far is a snapshot trusted, and when is one taken?
- Now: `7`. Every snapshot is checked against the log. Working path (Tester, D414), not a ruling: Option A, made exact, and only for snapshots inside a book's log (not R25's fingerprints, and not git trees; this does not answer QD66 or QD67). A snapshot is never trusted over the log and is checked on every open. A snapshot whose earlier entries are not in the file is 7.8 and is not used as the start. Only the compute takes one; none is needed now; no entries are archived until an archive can still be opened. Offers stay offers. See [WORKING-PATH-QD24-QD46.md](WORKING-PATH-QD24-QD46.md). Still for Matthew.
- Raised: [OPEN O30](OPEN.md) line 205.
- Log: D84, D230, D414.

### QD47. Is the computer's fixed start-up (bootstrap) law? Does the kernel also steer task routing?
- Now: `7`. Working path (Tester, D417), not a ruling: split. (a) Making the start-up law needs Matthew; until then, keep kernel-design proposed and follow the built start-up as provisional 7. (b) The kernel holds the agreements and the compute chooses and runs the work. Offers stay offers. See [WORKING-PATH-QD47-QD52.md](WORKING-PATH-QD47-QD52.md). Still for Matthew.
- Raised: [OPEN O31](OPEN.md) line 211.
- Log: D91, D129, D250, D417.

### QD48. Do the reserved numbers 01-09 apply to tasks and dictionary sections?
- Now: `7`. Working path (Tester, D418), not a ruling: take A and B together. Reserved 01-09 applies to axes, not counters, so tasks, notes, and dictionary sections all count from 01. Separately, the dictionary's own layout sets 03.01-03.09 aside for words that start with digits or symbols. Offers stay offers. See [WORKING-PATH-QD47-QD52.md](WORKING-PATH-QD47-QD52.md). Still for Matthew.
- Raised: [OPEN O32](OPEN.md) line 217; [CONFLICTS K05](../../kernel/CONFLICTS.md) line 38.
- Log: D15, D418.

### QD49. Page 0117 (pack-lint) sits in a band the workflow doesn't use. Keep it there?
- Now: `7`. Working path (Tester, D419), not a ruling: neither keep nor move. There is no page 0117 in Workshop. "0117.pack-lint" names the predecessor in the old system. Keep the sentence as history, mark the link 7.8, and create no 0117 page. Offers stay offers. See [WORKING-PATH-QD47-QD52.md](WORKING-PATH-QD47-QD52.md). Still for Matthew.
- Raised: [OPEN O33](OPEN.md) line 223; [CONFLICTS K13](../../kernel/CONFLICTS.md) line 89.
- Log: D419.

### QD50. How are face 08 links stored and traced?
- Raised: [OPEN O36](OPEN.md) line 242.
- Log: D40, D261.

### QD51. What fields does a note carry?
- Now: `7`. Working path (Tester, D420), not a ruling: a face 06 note carries `by`, `date`, `refs`, `why`, and `unresolved`, and drops `state`. Offers stay offers. See [WORKING-PATH-QD47-QD52.md](WORKING-PATH-QD47-QD52.md). Still for Matthew.
- Raised: [OPEN O37](OPEN.md) line 243.
- Log: D39, D128, D420.

### QD52. Does a failure count only against a word meaning (brand) that was guessed?
- Now: `7`. Working path (Tester, D421), not a ruling: yes, as the spec proposes, made exact, using "assumed". Record every outcome. Count a failure only against a brand assumed at C8.8 step 2 or 3, stated back. This does not answer QD53. Offers stay offers. See [WORKING-PATH-QD47-QD52.md](WORKING-PATH-QD47-QD52.md). Still for Matthew.
- Raised: [OPEN O38](OPEN.md) line 244.
- Log: D73, D421.

### QD53. Where does a new word meaning (brand card) go?
- Now: `7`. Working path (Tester, D424), not a ruling: a new meaning goes on face 01 of the page that explains it. If that page is not known, the computer asks the person which page and never picks one itself. The person may name an existing page or a new one. The card stays in the book, not the kernel. It starts as a draft; the person confirming the meaning is its review. Whether that also seats it is left open. A default terms page is not the path. Offers stay offers. See [WORKING-PATH-QD53-QD57.md](WORKING-PATH-QD53-QD57.md). Still for Matthew.
- Raised: [OPEN O39](OPEN.md) line 245.
- Log: D74, D424.

### QD54. What happens when review rejects a draft?
- Now: `7`. Working path (Tester, D375), not a ruling: a rejection is, by default, the reviewer's notes on the draft (already blocks promote until struck), then a fresh review from a different view; or a logged withdraw if the draft should not be seated. Today's promote-only end is not the answer. See [WORKING-PATH-WORKFLOW.md](WORKING-PATH-WORKFLOW.md). Still for Matthew.
- Raised: [OPEN O40](OPEN.md) line 246.
- Log: D79, D375.

### QD55. May a page type turn drafting off, for scratch pages?
- Now: `7`. Working path (Tester, D425), not a ruling: yes, but only for a new scratch page type, and nothing on it is ever seated. Every write is still a new line in the book. Scratch pages are not found through inheritance and cannot be cited as a reason or an authority. To make scratch work real, it is copied into a normal page through drafting. Existing types keep drafting on. Offers stay offers. See [WORKING-PATH-QD53-QD57.md](WORKING-PATH-QD53-QD57.md). Still for Matthew.
- Raised: [OPEN O41](OPEN.md) line 247.
- Log: D425.

### QD56. Should clients talk to the computer by web calls (HTTP), MCP, or both?
- Now: `7`. Working path (Tester, D426), not a ruling: the Now line is right for today. HTTP is the one way in. If MCP is wanted, it is a thin adapter outside the computer that makes the same HTTP calls, so it is not a second door. "Web calls only" is a build choice, not Matthew's words. Offers stay offers. See [WORKING-PATH-QD53-QD57.md](WORKING-PATH-QD53-QD57.md). Still for Matthew.
- Raised: [OPEN O42](OPEN.md) line 248.
- Log: D93, D264, D426.

### QD57. How are two copies of a book that changed apart merged?
- Now: `7`. Working path (Tester, D427), not a ruling: two copies are never merged by mixing their lines. The computer keeps the shared start and re-plays the other copy's later writes as new proposals, one at a time, through the normal checks, on top of the live copy. Until this is built, a copy that changed apart is held as its own book. Who may approve bringing a fork back in, and whether a kernel fork may be merged, are for Matthew. Offers stay offers. See [WORKING-PATH-QD53-QD57.md](WORKING-PATH-QD53-QD57.md). Still for Matthew.
- Raised: [OPEN O43](OPEN.md) line 249.
- Log: D93, D427.

### QD58. Should face 05 split into tasks (01-49) and tickets (50-99)?
- Linked to QD01.
- Now: `7`. Working path (Tester, D430), not a ruling: no. Do not split face 05 by number. Keep one climbing 05 line, 01-98, as R24 describes. The proposed 50-99 cannot be built: R9 makes 05.99 invalid. Single jobs are work cards w01, w02 inside the pack. "Ticket" is never defined in the Workshop spec. Offers stay offers. See [WORKING-PATH-QD58-QD64.md](WORKING-PATH-QD58-QD64.md). Still for Matthew.
- Raised: [OPEN O44](OPEN.md) line 250.
- Log: D127, D430.

### QD59. Should small "patch and strike" edits be allowed on a seated face?
- Now: `7`. Working path (Tester, D369), not a ruling: no. A fix is a new draft and a new seat, or a new 05 counter (R24), not a patch on the seated body (axiom 6, D344). See [WORKING-PATH-OPEN-QUESTIONS.md](WORKING-PATH-OPEN-QUESTIONS.md). Still for Matthew.
- Raised: [OPEN O45](OPEN.md) line 251.
- Log: D127, D369.

### QD60. What hardware?
- Now: `7`. Working path (Tester, D431), not a ruling: treat hardware as a build choice the brief already hands to the builders, recorded with its why, not as a ruling to wait for. The choice is what is already built: one ordinary computer, plain text books on a local disk that honours fsync, loopback only, models as HTTP clients, no special device. This stays 7 until Matthew rules. One point left for him: whether it must be reached from more than one machine (needs TLS first). Offers stay offers. See [WORKING-PATH-QD58-QD64.md](WORKING-PATH-QD58-QD64.md). Still for Matthew.
- Raised: [OPEN O46](OPEN.md) line 252.
- Log: D93, D431.

### QD61. The later workflow details.
- Risk list, claim time-outs, who confirms abandonment, writes across books, and more.
- Now: `7`. A proposal writes one book only.
- Raised: [OPEN O47](OPEN.md) line 253.
- Log: D109, D233.

### QD62. When results are mixed, which outcome wins? What may "carry on" do after a halt?
- Now: `7`. Working path (Tester, D376), not a ruling: a default order with every reason recorded; needs-authority wins over blockers, failed is the headline if it also applies, abandoned is only through recovery, passed only if nothing else applies. "Carry on" may grant a further allowance in the same frame, and may not reset gravity, widen scope, or promote. The default count stays `7` until F05 or QD12. See [WORKING-PATH-WORKFLOW.md](WORKING-PATH-WORKFLOW.md). Still for Matthew.
- Raised: [OPEN O48](OPEN.md) line 254.
- Log: D113, D376.

### QD63. Should accented letters come back later?
- R4 is plain characters "for now".
- Now: `7`. Working path (Tester, D432), not a ruling: R4 stands. Accented letters do not come back now. "For now" is Matthew's own phrase; "may widen later" is from the Read, not his words. Widening is his call alone, asked only when a real need appears, and only after five things are trialled. Addresses, titles, card keys, tails, identities and tokens stay ASCII always. Offers stay offers. See [WORKING-PATH-QD58-QD64.md](WORKING-PATH-QD58-QD64.md). Still for Matthew.
- Raised: [OPEN O49](OPEN.md) line 255.
- Log: D04, D432.

### QD64. Which words go in the kernel's base dictionary?
- Now: `7`. Working path (Tester, D433), not a ruling: D179 holds, sharpened. Empty for now because no words are ruled (axiom 7), not "there is no base dictionary" (C8.5 is settled). When given, only Workshop-special words, each pointing to a kernel brand card on the face 01 that explains it. Before the first word is written, lookup must be local first. Offers stay offers. See [WORKING-PATH-QD58-QD64.md](WORKING-PATH-QD58-QD64.md). Still for Matthew. The earlier Now ("None, so page 0012 is not in the kernel") is confirmed and sharpened.
- Raised: [BUILD-LOG](../BUILD-LOG.md) line 20.
- Log: D179, D433.

### QD65. Do you want to check the Ask word lists and scoring?
- The computer picks the key words and weights (key 2, linking 1, question 1, pass mark 0.5).
- Now: `7`. All of it can be changed in one place.
- Raised: [BUILD-LOG](../BUILD-LOG.md) lines 137-138.
- Log: D268, D269.

---

## Held: do not re-ask

### H1. Where a title lives (v2 clash 1), and whether page 0000 has a title.
- You dismissed this card. Wait for you to raise it.
- Folds in: [face00.md F1](../spec/face00.md) line 465; [CONFLICTS K17](../../kernel/CONFLICTS.md) line 108 and D6 line 153; [OPEN O34](OPEN.md) line 229.
- Now: `7`. Page 0000's stamp holds the container title. The address has none.
- Log: D18, D21, D22, D137, D163.

---

## Answered or closed (kept so they are never asked again)

| Question | Answer | Where |
|---|---|---|
| Kernel Q51, QD05 (where is a seat written down?) | R25: seat records may still be written onto 00; the line of 00 itself is kept on a 00.counter face. How that counter climbs, and whether it is seated, are QD66 and QD67. | DIRECTOR-RULINGS.md:99 |
| R22 leftover on how 05 is seated (part of QD01) | R23: the seated 05 is the best pack. R24: climb 05.CC, then seat 05; later climb from the seat and reseat an update. The older 05 stays in the line. QD01 leftover is notes (06) and dictionary sections. | DIRECTOR-RULINGS.md:90, 94 |
| Kernel Q1 (axioms page number) | R6: on the desk as 00.axioms. Exact address is QD09. | DIRECTOR-RULINGS.md:25 |
| Kernel Q2, OPEN O3 (are drafts found?) | R5: yes, and show why. | DIRECTOR-RULINGS.md:18, 28 |
| Kernel Q3, OPEN O8 (override form) | R7: its own page in 0001-0009. Then R21: no override pages for now. | DIRECTOR-RULINGS.md:31, 82 |
| Kernel Q4, OPEN O11, seqpage S6 (draft address) | R8: ...PPPP.FF.draft, only while drafting. | DIRECTOR-RULINGS.md:34 |
| Kernel Q5, OPEN O6 (face door FF.00) | R9: faces have no doors. | DIRECTOR-RULINGS.md:37 |
| Kernel Q6, OPEN O9 (door page content) | R10: page 0000 holds only face 00. | DIRECTOR-RULINGS.md:40 |
| Kernel Q7, OPEN O18 (Bob test, "what is my name") | R11: a common questions list. | DIRECTOR-RULINGS.md:43 |
| Kernel Q8, seqpage S9 (where state and title live) | R12: in face 00. Page tail part is QD08. | DIRECTOR-RULINGS.md:53 |
| Kernel Q9, OPEN O23 (band head word) | R13: "band". | DIRECTOR-RULINGS.md:56 |
| Kernel Q10, OPEN O4 (seat under a draft door) | R14: yes. Which door is QD14. | DIRECTOR-RULINGS.md:59 |
| Kernel Q11, OPEN O17, CONFLICTS D9 (brand needs 04?) | R15: no. | DIRECTOR-RULINGS.md:62 |
| Kernel Q12, OPEN O16 (03.00) | R16: "door", but it clashes with R9. Still open as QD10. | DIRECTOR-RULINGS.md:65 |
| Kernel Q13, OPEN O24 (below 0100) | R17: four sections. Exact split is QD13. | DIRECTOR-RULINGS.md:68 |
| Kernel Q14, OPEN O13 (band sets) | R18: CC plus title. "Build" band is QD40. | DIRECTOR-RULINGS.md:71 |
| Seqpage S8 (what face 00 holds) | R19: stamp, type, registry by type. | DIRECTOR-RULINGS.md:74 |
| OPEN O1 (same model counts as a different view?) | R20: yes, a fresh session counts. | DIRECTOR-RULINGS.md:78 |
| OPEN O2, CONFLICTS D8 (stamp on every face?) | R12: only face 00 has the stamp. | DIRECTOR-RULINGS.md:53 |
| OPEN O5 (where state lives) | R12 in part. The rest is QD08. | DIRECTOR-RULINGS.md:53 |
| OPEN O10 (axioms page number) | R6. | DIRECTOR-RULINGS.md:25 |
| OPEN O22 (what a .seq file looks like) | R3 in part, layout built. Approval is QD34. | DIRECTOR-RULINGS.md:11 |
| Kernel Q24, seqpage S10, face00.md F8 (override page shape) | Parked by R21 (no override pages for now). | DIRECTOR-RULINGS.md:82 |
| Kernel Q36 (does an override change lookup?) | Moot under R21. | DIRECTOR-RULINGS.md:82 |
| CONFLICTS D4 (who approves an override?) | Deferred by R21 until child desks. | DIRECTOR-RULINGS.md:82 |
| CONFLICTS D15 (R21 vs R7) | R21 governs while the app is built. | DIRECTOR-RULINGS.md:82 |
| CONFLICTS D10 (R18 vs axiom 8, F.2 links) | R18 governs; shown for checking only. | DIRECTOR-RULINGS.md:71 |
| Kernel Q35 (seat a task list?) | R22, R23, R24: face 05 is seated as the best pack, after climbing 05.CC. QD01 leftover is notes (06) and dictionary sections. | DIRECTOR-RULINGS.md:86, 90, 94 |
| face00.md F12 (no reason field) | Closed: the core request now has a `reason` field. | BUILD-LOG:118 |
| Workshop clash 1 | Dismissed by you. Held as H1. | OPEN.md:229 |
| CONFLICTS K01 (door word) | R1. | DIRECTOR-RULINGS.md:3 |
| CONFLICTS K02 (boards written?) | R9. | DIRECTOR-RULINGS.md:37 |
| CONFLICTS K04 | R15. | DIRECTOR-RULINGS.md:62 |
| CONFLICTS K06 | R17. | DIRECTOR-RULINGS.md:68 |
| CONFLICTS K07 | R18. | DIRECTOR-RULINGS.md:71 |
| CONFLICTS K10 | R10. | DIRECTOR-RULINGS.md:40 |
| CONFLICTS K16 | R13. | DIRECTOR-RULINGS.md:56 |
| CONFLICTS K18 | R5. | DIRECTOR-RULINGS.md:18 |
| CONFLICTS D1, D2, D3, D5, D6, D7 (ruling vs older text) | Rulings govern; open parts are QD03, QD09, H1. | CONFLICTS.md:148-154 |
| OPEN O19 part (draft task rewrite) | Closed in the core: a draft task is never rewritten. Pack part is QD15. | core-trial.md:177 |
| OPEN O28 part (9999 title) | Closed by the spec: 9999 needs a title (A2.8). 04 part is QD20. | core-trial.md:172 |


=== END FILE ===

=== FILE: 02-design/rulings/SIGNIN-PHASE1-RULINGS.md ===

# Sign-in Phase 1: Matthew's rulings and Q1 hosting research

Written by Prima, Mon Nov 30, 2026, about 3:40 PM EST. Updated about 3:51 PM EST for the Q1 host ruling (t719u–t722u). Updated Tue Dec 1, 2026, about 1:07 PM EST (12:07 PM CST) for Matthew's v16-review rulings (widget t765s3441, 12:03 PM CST / 1:03 PM EST): Q4 construction registration, Q6 kept, Q9 gets a first read-only check, and cloud sign-in on the local test host. Updated Tue Dec 1, 2026, about 1:59 PM EST (12:59 PM CST) for Matthew's v17-review rulings (widget t766s3450, 12:58 PM CST / 1:58 PM EST): a thin per-builder key first, cloud sign-in off until it exists, and the tunnel moved to its own proposal. Follows the Prime review at `docs/checks/SIGNIN-PHASE1-PRIME-REVIEW.md`. Claude's branch is not edited. No host is stood up, and no money is spent.

Claude's questions: `docs/spec/drafts/signin/QUESTIONS.md` on `claude-build/signin-core-2026-11-30` at `f5627346`.

---

## 1. Card 1 rulings (Matthew, t717s3210, 3:36 PM EST)

| Q | Decision |
|---|---|
| **Q1** Host | **Answered (t719u–t722u, 3:41–3:49 PM EST):** prep for [WHC self-managed VPS 2G](https://whc.ca/self-managed-virtual-private-servers/) (about C$18.99/mo, CAD billing, Canadian vendor), pending purchase by Matthew later this week after he talks with his wife. A VPS is preferred because it can do more (clock, shop board later, wf tools, backups, repo mirror). A local home server may come later. **DigitalOcean Toronto is the fallback. Nothing is bought yet.** **Dec 1, 1:03 PM EST (t765s3441):** cloud Groks must be able to sign in. The first server test runs on Matthew's PC when that computer is on. His words: "We can setup it so when my computer is on we test the server there first. So make it so cloud can sign in." A VPS is still later. Nothing is bought yet. **Dec 1, 1:58 PM EST (t766s3450):** build a thin per-builder key first (only a hash is kept, never exported). Cloud sign-in stays off until that thin key exists. This adjusts the 1:03 PM "cloud can sign in" line and the "key store later" ruling for the cloud test only. The full key store stays later. Local testing can go on without the thin key. The tunnel is not part of this ruling: it is its own proposal (S3). Matthew picks the tool, free only, and no account is made without his yes. Prep: `docs/plan/hosting/WHC-VPS-SETUP-PREP.md`. Earlier (3:36 PM) he had asked for the options; research remains in §3–§5. |
| **Q7** One compute vs two writers | **A.** One writer per page, as a temporary named override of `format.md` §1.2. The later goal stays one compute that runs both. Not a new standing law. **Nov 30, about 5:45 PM EST (Prima): proposed resolved by core design, pending seat.** The core design (`docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md`, proposal, not seated) runs sign-in through the one clerk, which removes this two-writer exception. Until Matthew seats it, ruling A above stands for the local build. |
| **Q4** Who registers and revokes | **For now (testing):** Prima may register slots and revoke keys. **Later:** he authorizes or revokes models from the shop board (see §2). **Dec 1, 1:03 PM EST (t765s3441):** during construction the lead (Prima) may register. Later, an automated compute process will procure more workers if needed. His words: "for now you can we'll want a compute automated process for procuring more workers if needed in the future, but during constrction lead has authority to do it." |
| **Q5** Who may see paths, machines, git emails | **B.** Builders may also see their own paths, machine names, and git emails. Not other builders'. You and Prima still see them all. |
| **Q6** Git mirror | **A.** A lead pulls a redacted export and commits it. The host holds no GitHub write key. **Dec 1, 1:03 PM EST (t765s3441):** Q6 stands. Keep the GitHub mirror. Claude's core-design D47 is overruled. Key hashes never go in the export. **Dec 1, 1:58 PM EST (t766s3450):** the thin per-builder key hash also never goes in the export. |
| **Q8** Later wf passes | **A.** Both later packs: first the wf back-link, then claim refusal only after tests T1–T11 pass. |

Card 2 (Q2, Q3, Q9) is still open.

---

## 2. Shop management / shop board (Matthew, t718u, 3:39 PM EST)

Recorded as a ruling, not as a search result.

Workshop's shop management software is **customer-management software, run like an auto body shop**. It shows the work being done on a **Kanban-style board of pages and work orders**. He can see the model working on a card, **pulled from the sign-in service**.

**For now:** Prima assigns slot names in the prompts. Models punch in and out. Each pack becomes a return tied to that slot.

**Later (Q4):** he authorizes or revokes models from the shop board itself.

This is the long-term GUI Workshop manager he already pointed at in t541u (pages as the cars, 05 passes as the work orders). It is not a separate product we found in the repo, and it is not built yet. The sign-in service is the source of "who is signed in on this card." The shop board is the place he will sit and watch, and later the place he will grant or revoke a slot.

A host for the clock should also be able to serve this board (same machine, same HTTPS), so he is not paying for two always-on boxes. See §5.

---

## 3. What the hosted service needs

From the Phase 1 design (`DESIGN.md`, `RESEARCH.md`), in plain words. Sizes are **ESTIMATE**.

The hosted service is the **source of live work-card state**. wf stays the authority for claims, filed returns, checks, and close. The shop board (later) reads the clock; it does not replace it.

1. **Always on.** The clock has to answer when a cloud builder punches in, and when he opens the board from WHITE01. A host that sleeps or pauses when idle is not a clock.
2. **A long-running program.** The design is **one Rust binary** (`format.md` §5; RESEARCH §3.1 option A) that stays up, plus a TLS front (Caddy or the same idea). It listens for HTTPS. It is not a PHP page that starts per request.
3. **A small durable store.** SQLite in WAL mode on a local disk. Check and reserve are one transaction (`BEGIN IMMEDIATE`). Postgres would also work; the design does not need it yet.
4. **Restart.** `systemd` starts the program on boot and after a crash. Open sessions stay in the file. On start, the service writes a `host-start` entry and the board shows the gap.
5. **Backups.** Each accepted write is on disk before the reply. Hourly `sqlite3 .backup` to a second folder, then copied off the host. A provider backup is a second layer, not the only copy. After a restore, the board says what is missing.
6. **Size (ESTIMATE).** About 10 builder slots, a heartbeat every few minutes, well under 10,000 requests a day. **1 vCPU and 1 GB of RAM** is plenty (512 MB may work; 256 MB is tight). **A few GB of disk** hold the binary, the log, and SQLite; 10–25 GB is ample.
7. **Network.**
   - Inbound: HTTPS (port 443) from his PC, the Linux box, and cloud builders. The board uses the same door.
   - Outbound: HTTPS to GitHub, **read only**, so the service can match a filed wf return. **No GitHub write key on the host** (Q6 A).
8. **SSH, with root or sudo**, so we can install the binary, the systemd unit, the TLS front, and the backup timer. A panel-only shared account is not enough for this.
9. **A timer** (systemd timer or cron) for the hourly backup, and a match poll while any card is "return reported" (ESTIMATE every 60 s; can also live inside the program).
10. **The shop board, later, on the same host.** A Kanban page (static files or a small front) served over the same HTTPS. The board reads the clock. It does not need its own machine in the first build.

Nothing here is stood up in this pass.

---

## 4. What WHC offers (read 2026-11-30, about 3:38 PM EST)

**UNKNOWN which plan he already has.** The notes below are from WHC's public pages, not from his account.

### Shared web hosting (cPanel)

- Product: [Canadian Web Hosting](https://whc.ca/canadian-web-hosting/) — plans such as Go, Pro, Enterprise (and other named tiers on today's page). cPanel, cron, optional SSH, MySQL, and (on some servers) a Node.js app tool behind Passenger. Data centres in Canada; region can be Montreal, Toronto, or Vancouver ([WHC, 9 Apr 2025](https://whc.ca/blog/choose-your-hosting-region-in-canada/)).
- He already pays for this if the idle websites sit on a shared plan, so a static page or a later board hostname might cost **$0 extra**. That is the only real use of shared hosting for us.
- **It cannot run the clock.** WHC's [Acceptable Use Policy](https://whc.ca/legal/aup/) (last modified 1 Oct 2020), §8(a) Shared Web Hosting, says processes may not "be executed continuously as a background process" and may not "be executed for a period longer than 60 consecutive seconds." Shell access is off by default and only turned on after a helpdesk request (§13). Shared accounts also may not use more than 5% of the machine for longer than 60 seconds (§6(a)).
- A cPanel "Node.js App" / Passenger setup, where it exists, is for a request-driven web app, not a Rust daemon we install and restart with systemd, and not a process that must stay up with no incoming request.
- WHC's managed [Performance Cloud](https://whc.ca/performance-cloud/) starts at C$47.49/mo and has **no root**. It is still the wrong shape for this clock.

### VPS (self-managed)

- Product: [Self-Managed VPS](https://whc.ca/self-managed-virtual-private-servers/), servers in Canada, full root, Ubuntu / Debian / AlmaLinux.
- Smallest plan **2G**: 2 vCPU, 2 GB RAM, 25 GB SSD, 1 Gbps, advertised **C$18.99/mo**. The same card also shows **C$22.99** (ESTIMATE: a regular or monthly rate; confirm at checkout). Larger plans 4G C$32.99, 8G C$58.99, 16G C$97.99 /mo.
- This **can** run the clock: our Rust binary, SQLite, systemd, Caddy, hourly backup, and later the shop board on the same box. 2G is more than the load needs, but it is their smallest VPS.
- Backups: VPS customers "are responsible for backing up their own data"; a managed external backup (JetBackup, daily, 14 days by default) is "at additional cost" ([AUP §5(b)](https://whc.ca/legal/aup/); [VPS page](https://whc.ca/self-managed-virtual-private-servers/)). The add-on price is **UNKNOWN** until the cart is opened. We would still keep our own hourly off-host copy.
- Region: shared hosting can pick Toronto. **UNKNOWN** whether a new VPS offers the same Montreal / Toronto / Vancouver picker. Ask at checkout, or ask support. Toronto is the right ask (he is in America/Toronto).
- Managed VPS plans with cPanel included start much higher (Edge C$59.98/mo on the [VPS page](https://whc.ca/canadian-virtual-private-servers/)). We do not need that for this load.

### What he can check in his WHC Client Area

1. The **plan name** (Go, Pro, Enterprise, Beast, a VPS name, or something else).
2. Whether it is **shared web hosting** or a **VPS**.
3. The **server region** (Montreal, Toronto, or Vancouver).
4. Whether **SSH** is already on.
5. Whether **Setup Node.js App** (or Passenger) appears in cPanel — useful only as a clue, not as a way to run this clock.
6. Which **domain names** are on the account (a later board hostname could use one).
7. Whether any **VPS** is already on the account, idle.

---

## 5. Options and recommended default

Prices are **ESTIMATE** where marked. Sources read 2026-11-30. Confirm on the vendor page before any signup. No signup from this file.

| | Option | Can it run the clock? | Shop board | Rough monthly cost | Notes |
|---|---|---|---|---|---|
| **A** | His existing WHC **shared** plan | **No.** AUP forbids a continuous background process and caps a process at 60 seconds. | A later **static or read-only** board page, or a hostname, if he already has a domain. Not the live clock. | **$0 extra** if the idle sites already pay for the plan. | Fine as a complement. Not a host for the service. |
| **B** | WHC **self-managed VPS 2G**, Toronto if offered | **Yes.** Root, Ubuntu/Debian, systemd, our Rust binary, SQLite, Caddy. | **Yes, on the same box.** One HTTPS door for the clock and the board. | **C$18.99/mo** advertised (C$22.99 also on the card; confirm). External backup add-on price UNKNOWN. | One Canadian vendor he already uses, billed in CAD. More than we need, and more than C. |
| **C** | **DigitalOcean Toronto**, small droplet (Claude's earlier default) | **Yes.** Same shape: one Rust program, SQLite, systemd, Caddy. | **Yes, on the same box.** | **~$7 USD/mo** ESTIMATE ($6 1 GB droplet + $1.20 weekly backup), from RESEARCH.md sources: https://www.digitalocean.com/pricing/droplets (read 2026-11-30). | Closest city to him. Tight budget. A new vendor and a USD bill. |
| **D** | **Fly.io** or **Cloudflare** | Fly.io: yes, same binary on a volume. Cloudflare: the clock would be a Durable Object (JS/TS or Rust-to-Wasm), not our Rust binary as-is. | Fly.io: yes, on the same app. Cloudflare: the board is easy; the clock is a different stack. | Fly.io **~$3–4 USD/mo** ESTIMATE. Cloudflare **$5 USD/mo** minimum. Sources in RESEARCH.md: https://fly.io/docs/about/pricing/ ; https://developers.cloudflare.com/durable-objects/platform/pricing/ (read 2026-11-30). | Cheapest always-on. Fly.io volumes sit on one host (restore from snapshot if that host dies). Cloudflare is least upkeep, more lock-in. |

**Recommended default: C, a small DigitalOcean droplet in Toronto**, and use his existing WHC shared plan later only if we want a public hostname or a read-only board copy.

Why C:
- The clock and the shop board should live on **one small VPS we control**. A and a Cloudflare-only setup do not give us that in the shape the design already wrote (one Rust program, SQLite, systemd).
- The load is tiny. We do not need 2 vCPU / 2 GB. Tight budget was part of the work order (t708u).
- Toronto is his timezone and his city.
- B is the right pick if he would rather keep **one Canadian vendor and a CAD bill** and is fine paying about C$19 a month. It fully meets the need. It is just more than we need.
- A is useful only as a front door or a mirror, never as the live clock.

He still picks. Nothing is signed up.

**Q1 ruling (t719u–t722u, 3:41–3:49 PM EST):** He prefers a VPS because it can do more (clock, shop board later, wf tools, backups, repo mirror). After comparing prices in CAD, he chose to **prep for option B**, the WHC self-managed VPS 2G (about C$18.99/mo, CAD billing, Canadian vendor). He will talk with his wife and set up hosting himself later this week. A local home server may come later when it makes more sense. **Nothing is bought yet.** Option C, DigitalOcean Toronto, is kept as a fallback. Checkout prep: `docs/plan/hosting/WHC-VPS-SETUP-PREP.md`.

---

## 6. What is still open

- Q1 is answered as a prep-for ruling. Purchase is pending, by Matthew, later this week. Nothing is bought. **Dec 1, t765s3441:** the first server test runs on Matthew's PC when it is on, and cloud Groks must be able to sign in. **Dec 1, t766s3450:** cloud sign-in stays off until a thin per-builder key exists (only a hash is kept, never exported). This adjusts "key store later" for the cloud test only. The tunnel is a separate proposal (S3): Matthew picks the tool, free only, and no account is made without his yes.
- Card 2: Q2 (one slot name), Q3 (page band), Q9 (secret-pattern list). **Dec 1, t765s3441:** Q9 still needs the pattern list, and one read-only secret check must run before the clerk's first write. The full scan stays the guardian's job later.
- Q3 is also the core design's "where do the template book and slot pages live" question. Prima's proposal is in that file's "Prima notes". Still Matthew's call.
- Q7: proposed resolved by the core design, pending seat (see the Q7 row in §1).
- UNKNOWN, to confirm at checkout: billed price and term (C$18.99 vs C$22.99); whether Ubuntu 24.04 LTS is listed; whether the OS-only 2G cart offers a Toronto region; the External Backups add-on price; whether checkout accepts a public SSH key; the SSH port on a new self-managed 2G (WHC Cloud/Dedicated help says 2243, not 22).


=== END FILE ===

=== FILE: 03-master-document/DESIGN.md ===

# Workshop design, as built (condensed)

state: draft, for the Director to read. Nothing here is new law.
made: 2026-11-11, lane DESIGN (Prima build).
why: the Director asked that "The decisions are to update into a more concise design." This is that, one short page per idea.

> **Note, Nov 30 2026 (Prima), updated Dec 1 2026 about 2:02 PM EST:** this page is the design **as built**. The current design overview is `WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` (**adopted as the design overview (t767u)**, not seated): one front door, a guardian that checks every hand-in, and one clerk (the compute) that is the only writer. It agrees with section 7 here ("Only the compute writes") and adds the guardian, the template book and sign-in through the clerk. Where v17 wording differs from a recorded ruling, the recorded ruling wins. Nothing on this as-built page is rewritten.

## How to read this

- Each page holds one idea, and each paragraph says one thing.
- Each sentence ends with its source in square brackets.
- `[seqAddr.md:14]` is line 14 of `docs/spec/seqAddr.md`. All spec files are in `docs/spec/`.
- `[R1]` to `[R4]` are the Director's rulings in `docs/spec/DIRECTOR-RULINGS.md`. A ruling wins over older wording [DIRECTOR-RULINGS.md:1].
- `[v2:22]` is line 22 of the Director's own seqaddr page, `/workspace/prima/kernel-fresh/01.seqaddr/seqaddr.director.2026-11-09.v2.md`.
- `[BUILD-LOG:31]` is `docs/BUILD-LOG.md`. A BUILD-LOG line tells you what was built, not what the law is.
- `[Q2]` is a question in `kernel/QUESTIONS.md`. `[O2]` is a question in `docs/design/OPEN.md`.
- The mark `7` means missing, and `9` means not yet trialled [Axioms.md:25] [Axioms.md:29].
- A working path such as [D363] is a recommended option, not a ruling. It stays `7` until the Director rules.

## The pages

1. Address
2. Faces and cards
3. Tails (state)
4. The door and the sentinels
5. Books are logs
6. The .seq page (a view)
7. The compute and its queue
8. Finding (resolution order)
9. The workflow loop
10. Axioms

---

## 1. Address

**What it is.** Sequence Address is "new design for a file type" [v2:5]. A page "contains multiple faces instead of being 2d with one face" [v2:6].

**The axes.** The "Chosen sequence" is `2.2.2.4.2` [v2:14]. That is desk `DD`, shelf `SS`, book `BB`, page `PPPP`, face `FF` [v2:15-19] [seqAddr.md:16-22].

**Widths are exact.** "`4442.1` is invalid" [seqAddr.md:14]. Every axis is at least 2 digits [v2:12].

**Counters.** A counter `NN` can follow a face, and it is "a climbing number" [v2:37]. Counters run "01-98" [v2:40]. A counter is not an axis [seqAddr.md:24]. *Open: what happens after counter 98 [QD16]. Working path (D363), not a ruling: after 98, do not reuse a number and do not invent a slot 99. Counter 98 writes a connection to a continuation page (`pointer`) that starts a new 01-98 series for the same job. The old numbers stay as history [Axioms.md:23]. Raising the 98 cap would change R9 and is not recommended [R9].*

**Reserved numbers.** *Open: do the reserved numbers 01-09 apply to tasks and dictionary sections [QD48] [O32] [K05]. Working path (D418), not a ruling: take A and B together; they are not alternatives. The reserved 01-09 range is for axes (desk, shelf, book, and pages 0001-0099), not for counters [seqAddr.md:24] [A1.4]. So tasks, notes, and dictionary sections all count from 01 [R9]. Separately, the dictionary's own layout sets 03.01-03.09 aside for words that start with digits or symbols. That is a rule of the dictionary on page 0012, not the axis reservation, and [A1.4] still stands. D15 stands for axes. Sixteen seated 05.01 and 05.02 counters sit on pages 0051-0057 and the axioms page, and six more sit on sample pages 10.11.21.0012, 0013, and 1001; they already use 01 and 02, and cannot be renumbered [Axioms.md:23]. Applying 01-09 to counters would break those seats and [R24]'s own shape. Plainer words for the dictionary row, so "reserved" is not read as the axis rule, is an offer, not the path. This does not reopen [QD58] or what face 05 means, or [QD44] [D412]. It does not decide the 03.00 door tension with [R9], or 03.99.*

**Face 05's line.** *Open: should face 05 split into tasks (01-49) and tickets (50-99) [QD58] [O44]. Working path (D430), not a ruling: no. Do not split face 05 by number. Keep one climbing 05 line, 01-98, as [R24] describes (05.01 onward, then seat 05, then 05.07 from the seat, then reseat). What a counter is (a lessons note, a pack, a rework, a replacement) is said by its card type and its written links, not by its number. Single jobs that "tickets" would hold are already work cards (`w01`, `w02`, ...) inside the pack [S07] [workflow-loop.003.md:122-126]. Findings from a return that concern another page are booked on that page as 05 work in its next pass [decisions.md:612], not on a reserved number range. The proposed ticket range ends at 05.99, and [R9] already rules that out (counters run 01-98 only). Counters are not an axis, so a number range should not carry a meaning [A1.4]. [R24] and [Axioms.md:23] want one climbing line; two ranges on one face would make time order and number order stop agreeing. "Ticket" is never defined in the Workshop spec. The seated 05.01 and 05.02 counters would not need renumbering (they already sit in 01-49), but the clashes with [R9], [A1.4], and [R24] are enough. Keeping one line needs no code change and touches no seated counter. A derived view that groups a page's 05 counters by kind (using a card type or `kind:`), so the split becomes a filter and no number ranges are reserved, is an offer, not the path. Boards are derived and never written [R9]. If a real ticket queue is wanted, putting it on its own page in the jobs band N5 [D407], where each ticket is its own 05 counter, is also an offer, not the path. This does not answer [QD01] or its leftover on notes (06) and dictionary sections, [QD59] ([D369]), [QD44] / [D412], or what face 05 means beyond [R22]-[R24]. Kernel Q41, Q43, and Q44 were not marked. It does not implement a face-05 split or a ticket page. It does not change the 99 wording.*

**The page is the anchor.** The page is the only 4-digit group, so an address reads by position [seqAddr.md:71]. "Missing ancestors are taken from the active book" [seqAddr.md:79].

**Short form is for people.** Users may write short form. Models always write the full address and state it back [seqAddr.md:95].

**A leading dot means this page.** `.04` is face 04 of the active page [seqAddr.md:92].

**Titles.** A title begins at the first dot group that is not strictly digits [v2:22]. A title stored in the stamp is the truth, and a title written in an address is checked against it [seqAddr.md:116]. *Open: where the title really lives is v2 clash 1, held and not re-asked [O34]. Open: may titles have capital letters [QD25]. Working path (D411), not a ruling: titles stay lowercase [A2.3]. Matthew's "IDE-design" is quoted as he said it, and is used as `ide-design`. This path covers page titles only (the stamp `title:` and the title in an address), not the free-text `title:` field on work cards. Kernel Q48 asks the same question; this path answers the substance; Q48 is not marked. A display heading in any case, with the stored title in title form, is an offer, not the path. This does not change [A2.3], the grammar, or the core. It does not rule on work-card `title:` fields.*

**Sets.** *Open: should you be told when two pages share a CC and have different titles [QD24]. Working path (D410), not a ruling: a page with the same last two page digits (CC) and a different title is not a set, and nothing is raised just because the numbers match [R18]. If two such pages are joined by a written link (a face 08 link, a continuation pointer, or a pack's explicit predecessor or set reference) and their titles differ, that is raised [Axioms.md:27]. It does not make them a set, and it does not need F.2 to be seated. Matching is not a connection, so not matching is not a defect. A non-blocking finding at write time, and a derived "same CC, other title" listing in the app, are offers, not the path. This does not seat F.2. It does not answer the other half of [O13], [QD12], or kernel Q43. It does not edit A2.6 or seqAddr.md.*

**A word after a face.** The spec reads a word after a face as a card key, such as `...1014.01.ham` [seqAddr.md:111]. *Open: v2 clash 5 [O12] [QD39]. Working path (D406), not a ruling: yes, as a read address to a card inside a face, never a write target and never a title. This is already settled spec [C8.2]. A word after the page is a title; a word after the face is a card key. Faces still have no titles. Every write still names a whole face or counter. A brand number after a card must agree with the card it reaches; a mismatch is `7.8`, never served. On a dictionary 03 face, a brand number selects one brand line; on a 01 brand card, the same form is a claim about that card's brand. Both are reads, and both must agree. A card address that no longer opens is `7.8`, never repointed to a similar card [Axioms.md:27]. A derived "who points here" list per card is an offer, not the path. This does not answer C8.7, C8.10, [QD50], [QD12], or brand meters. Kernel Q34 is not touched. F8 is not answered.*

**One space per repository.** "Each repository is its own namespace and contains its own kernel" [seqAddr.md:41].

**Desks.** Desk `00` is the kernel, `01-09` are kernel branches, and `10-98` are user desks [seqAddr.md:36-38].

**As built.** The Rust core parses this grammar [BUILD-LOG:29]. The trial ran 20,000 generated addresses and 200,000 junk strings, and they all held [core-trial:11]. Plain ASCII only, for now [R4].

---

## 2. Faces and cards

**One page, many faces.** "Each face contains a different bit of information" [v2:7]. Each face is for a different reader: agents, compute or users [seqAddr.md:7].

**The faces.**
- 01 law: "agents understanding of the meaning of the page" [v2:66].
- 02 schema: "where templates live" [v2:67].
- 03 operate: "Designed for the compute" [v2:71]. It holds the card menu [v2:72] and states "where authority comes from" [v2:73].
- 04 user: "for the user to see the why of the page" [v2:75].
- 05 tasks: "a working place for working agents" [v2:79].
- 06 notes: "one notes per session" [v2:83]. A note includes "which model created the notes" [v2:85] and "why the note exists" [v2:87].
- 07: "reserved not active" [v2:89].
- 08 map: "where all the links for a page goes" [v2:91].
- 00: the door [R1]. The spec puts the page stamp here (address, title, state) [seqAddr.md:64]. *Open: v2 asks for a stamp header on every face [v2:58] [O2].*

**What a note carries.** *Open: what fields a note carries [QD51] [O37]. Working path (D420), not a ruling: a face 06 note carries `by`, `date`, `refs`, `why`, and `unresolved`, and drops `state`. A note is a counter, and its tail already holds its state [seqAddr.md:140]. A `state` line in the body would be a second copy that can disagree [Axioms.md:15] [Axioms.md:27]. `by` is who wrote it, including which model [v2:85] [D39], and must agree with the log entry's writer. `date` is when [v2:87], and must agree with the entry's time when that time is the real write time; a shared fixed stamp on a seeded book cannot serve as a note's date. `refs` are the addresses it refers to [v2:86]; a ref that cannot be opened is `7.8`. `why` is why the note exists [v2:87] [D39], and is required. `unresolved` is the findings left open, and may be empty, with a why ("none"). The four of `by`, `date`, `refs`, and `why` come from the Director [v2:83-87] and from [D39]; `unresolved` has a spec source [kernel-design.md:102]. E9 is proposed, and its source file is not in the repo (`7.8`). This is about face 06 notes, not the seated face 05 "What We Learned" cards that use `type: note`. Those seated cards are not rewritten, and notes are not written into seated faces. Any new field rule should be a finding, not a hard refusal, on what is already written, until it is updated as a new step [Axioms.md:23] [R24]. Using E9 as written, if Matthew wants `state` as a reader's flag separate from the tail, is an offer, not the path. Using only the Director's four (`by`, `date`, `refs`, `why`) is also an offer, not the path. Having `by` also name the session is a further offer, not the path. This does not decide whether 06 notes can be seated (Q35). It does not mark kernel Q44. It does not say how a note is closed. The 0052.01 wording is left to the builder.*

**Face 00's layout.** *Open: what is the exact layout of face 00 [QD29]. Working path (D396), not a ruling: face 00 is a stamp at the top, then exactly one `## Registry` card [R12] [R19]. The path is to make that exact, not to change the form. Stored stamp fields are only the ones a person or a proposal decides: `address`, `title`, `type`, `state`, `why-draft`, and `axioms`. Values the computer can work out (`faces`, `lineage`, workflow `role` and `set`, door `level` and `continues`, band `contents` and `continues`) are shown as `:=`, not stored [D326] [R25]. The 00.counter list does not go in face 00 [R25] [D357] and is not written yet [D346]. The registry's field lines run to the first blank line; after that, a note is allowed but is never read as a field. No other cards belong in face 00. One field grammar for every reader, and it must accept face-spot keys that include a counter (`why-01` and `why-06.01`). The door return link uses `target:`, as already recorded [D368] [D391]; `parent` is the same line under a second name. Moving `why-NN` off 00 onto the entry's reason is an offer, not the path. Do not decide whether `seat-NN` belongs in face 00 (kernel Q34 stays for Matthew).*

**The lineage line.** *Open: what the lineage line should show [QD30]. Working path (D397), not a ruling: the face 00 line is the chain up only (page, book, shelf, desk, kernel), and it is derived, never stored [format.md:102]. Face 08 links are not in it; they stay on face 08. The trail of who allowed it is walked from records that already exist, not copied into face 00 [R25] [Axioms.md:27]. A door has no face 08 [R10] [D368]; its return link is a connection, not part of the chain up. A derived trail view is an offer, not the path. Dropping `lineage` from the stamp field list, and keeping only the derived `:=` line, is also an offer, not the path. Exact chain text at a desk or shelf door waits on [QD41], which is not answered. This does not answer F8 or [QD50], and it does not reopen [QD66] or [QD67].*

**A book's own work.** *Open: does a book see the kernel's tasks and notes [QD17]. Working path (D389), not a ruling: a book's tasks and notes are its own [R22] [R24]. The kernel's are found at the kernel address. Inherited kernel work must not become the book's own board [Axioms.md:27]. A book may still read them there: the problem is adoption, not visibility. A separate "inherited, kernel-owned" list is an offer, not the path. Do not write a "do not inherit counted faces" rule that would catch a future 00.counter.*

**Counted faces.** As built, the core's fixed list is faces 05 and 06 everywhere, and the dictionary's 0012.03 [D172]. *Open: which faces are counted, on which page types [QD11]. Working path (D365), not a ruling: which faces hold counters is a fixed law, not a switch a page type can flip. A new counted face is a Director question, because it changes what you see when you open the face itself, and a direct write is refused [D351].*

**What a page needs.** It needs face 00 and at least one of 01-06 or 08 [seqAddr.md:163]. Draft faces count [seqAddr.md:164].

**Cards.** Cards "are like kamban cards" [v2:60]. "Cards titles are to be matched across faces" [v2:61]. In the spec, a card is a `##` heading, and "The same key on two faces is the same card" [seqAddr.md:168].

**Face 04 holds the why.** "The cards of face 01 and 02 must have a representation on face 04" [v2:75]. The compute rejects a write if the 04 card, its `why:` line or its body is missing [seqAddr.md:184]. *Open: does this rule apply to task lists [QD20]. Working path (D392), not a ruling: no. Task lists are faces 05 and 06. The rule is only about faces 01 and 02. Under [D365], faces 01 and 02 are never counted, so a question about counted 01 and 02 is moot. Do not adopt a skip for counted 01 and 02 as the path. Following the card type, not the face, is an offer, not the path.*

**Card types.** Each face has a default card type, defined in the kernel [seqAddr.md:171]. *Open: the kernel's card type table has no `question` type, but those cards are already in use [QD26]. Working path (D366), not a ruling: add `question` as a named card type, with the fields already written (`forms`, `answer`, and the rest). QD27 (whether 0013 is the right home) stays `7`.*

**Owner class.** *Open: what owner kinds a system page can have [QD32]. Working path (D399), not a ruling: owner class lives on law cards, not on the system page's face 00. The three names stay: `kernel-only`, `desk-local`, `book-local`. The owner class names the lowest level that may hold its own version of that law. Any difference below the kernel still needs a named, approved override, which is off under [R21]. Adding `shelf-local` is an offer, not the path. A derived `owner :=` summary is an offer, not stored in 00. During this build, only `kernel-only` has an effect, and only when a card actually carries the field. This does not answer F8.*

**As built.** The core checks the 04 rule [BUILD-LOG:41]. The app shows an inherited 04 card instead of a false hole [BUILD-LOG:15]. The core still demands a local 04 card, which the trial flagged [core-trial:117-120]. *Open: [O8].*

---

## 3. Tails (state)

**What a tail is.** "A tail follows a title or a face" [seqAddr.md:122]. It gives the state [seqAddr.md:131-138].

**Counter tails.** These are the workflow states:
- `FF.NN.draft`: "the pack being written" [v2:46].
- `FF.NN.pack`: "ready to run" [v2:47].
- `FF.NN.open`: "Being run by a worker" [v2:48].
- `FF.NN.return`: "what was done" [v2:49].
- `FF.NN.review`: "the review" [v2:50].
- bare `05.MM`: "closed" [v2:51].

**Face tails, with no counter.**
- `FF.draft`: "Draft of a face not seated so not to be used as active" [v2:53]. *Open: what happens when review rejects a draft [QD54] [O40]. Working path (D375), not a ruling: a rejection is, by default, the reviewer's notes on the draft (those already block promote until every note is struck). The draft goes back to the drafter, then a fresh review from a different view [R20]. When the draft should not be seated at all, a logged withdraw (who, why, trial reference) ends it; the body stays in the log, the seated face is untouched [Axioms.md:23] [D344], and the slot is free for a later fresh copy [R8]. Today's promote-only end is not the answer: one draft per face would then block every later copy. Do not overwrite the draft with `put` [D0]. For workflow counters, a failed review already closes `failed` and rework is a new counter; do not invent a second rule there.*
- `FF.retired`: "A previously seated face turned into retired before it can be removed" [v2:54].

**Seated.** "Seated face exists only as FF no tail or counter" [v2:38]. "Seated face only legal formate DD.SS.BB.PPPP.FF" [v2:39]. *Open: should small "patch and strike" edits be allowed on a seated face [QD59]. Working path (D369), not a ruling: no. A seated face is not edited [Axioms.md:23]. A fix is a new draft, then a new seat; for a pack, a new 05 counter [R24]. Struck notes on a draft during writing stay on the draft, not on the seated body.*

**Where state lives.** "Workflow state lives only on counters" [seqAddr.md:140]. A page can also be `draft` or `retired` [seqAddr.md:126]. A desk, shelf or book takes its state from its door page [seqAddr.md:129] [R1].

**Scratch pages.** *Open: may a page type turn drafting off, for scratch pages [QD55] [O41]. Working path (D425), not a ruling: yes, but only for a new `scratch` page type, and nothing on a scratch page is ever seated. Drafting protects agreed work from being rewritten from memory [R8]. A scratch page has none. Every write is still a new line in the book; nothing is edited in place [Axioms.md:23]. A scratch page is not found through inheritance, and nothing may cite it as a reason or an authority [Axioms.md:13] [Axioms.md:27]. To make scratch work real, it is copied into a normal page through drafting and review, like any other change [D0] [R2] [Axioms.md:29]. This is a new page type, not a `kind`, because its laws are different [D319]. A type may already say whether drafting is required [C1.4]. Existing types keep drafting on. Keeping scratch outside the book entirely, so only what is kept is proposed into a book as a new face, is an offer, not the path. A per-type drafting switch in the core, instead of one book-wide switch, is also an offer, not the path. An optional `reason` on each scratch write is a further offer, not the path. This does not answer [QD42], [QD02], whether [R2] can ever apply to a scratch page (under this path it cannot; making it real is a copy), [QD54] / [D375], [D365], or [D400]. It does not implement a scratch type or a per-type drafting switch.*

**As built.** The core refuses workflow tails on faces that are not counted, and it refuses `retired` on counters [core-trial:16]. Every kernel face is a draft, and none is seated [BUILD-LOG:49]. *Open: is a draft found by a lookup [O3]? How is a draft written in the book [O11]? Where does a page keep its state [O5] [QD08]? Working path (D364), not a ruling: the state lives only in the stamp [R12]. If a file-name ending is kept, the computer derives it from the stamp; it is not a second authority. A leftover ending that disagrees is a finding, not a reason to refuse the whole book.*

---

## 4. The door and the sentinels

**The door.** "a 00seq is the door 00 and 0000 are the same as a full zero sequence" [R1]. Old words for the same spot (owner, identity, board) now all mean "door" [R1].

**Two sentinels on every axis.** "Its a full sequence of 0 and of 9" [v2:98]. "Those addresses with a seq00 or seq99 are special locations and cannot be normal pages" [v2:100]. "it's the alpha and omega for the axis" [v2:101].

**Page 0000.** "Page 0000 must exist for a book to be a legal space" [v2:102]. *Open: when a book retires its own door, does lookup go on to the parent [QD18]. Working path (D390), not a ruling: no. The door is the book's identity [R1]. It must never fall through to the shelf's door. A retired book answers "retired" for its own door, and refuses further writes except un-retiring.*

**Page 9999.** "Page 9999 must exist if the book is refenencing a sequence of a continuation of a book" [v2:103].

**Desks and shelves.** "A desk must also have it's sentinal as DD.00" [v2:105]. "A shelf must also have a .00 as DD.SS.00" [v2:108]. *Open: the spec writes these as nested pages `DD.00.00.0000` and `DD.SS.00.0000` [seqAddr.md:61-62], which is v2 clash 4 [O14].*

**99 points onward.** "if a DD.99 exists it means it's linking to a child desk" [v2:106]. The child "must have it's .00 linking back" [v2:106]. In the spec, "A one-way link is invalid" [seqAddr.md:251]. *Open: can a draft be the return link for a pointer [QD19]. Working path (D391), not a ruling: a draft may hold a return link while the pointer is also still a draft (staging). A seated pointer needs a seated return link: they go live together [Axioms.md:27] [Axioms.md:29]. When a seated return link already exists, check the seated body [R5]. For a door, a written `target:` line on face 00 counts [D368] [D322]. This does not answer [QD66] or [QD67].*

**Missing is valid.** No `FF.99`, `PP99` or `9999` just means no continuation [seqAddr.md:254].

**As built.** The core names the zero sentinel `Door` in its types and errors [BUILD-LOG:30]. A book takes no writes until its door `0000.00` exists [BUILD-LOG:39]. *Open: is the door of a counted face (`FF.00`) written or worked out [O6]? Does a door page need a content face [O9]? Is a band head (`0400`) also a door [O23]? Where does a door page keep its return link [QD23]? Working path (D368), not a ruling: the return link is a line on the door's face 00. A door has no other face [R10]. Do not add a face 08 to the door to hold the link. As a working path, a door page does not need a content face for that link [O9].*

---

## 5. Books are logs

**A book is one file.** "A book exports as a single file" [format.md:21]. Desks, shelves and the kernel are book files too [format.md:21-28].

**Add-only.** "Each approved write is appended to the end of the book as one entry. Nothing is ever edited in place" [format.md:61]. The current state comes from replaying the entries in order [format.md:61].

**What that gives.** It gives history, rewind and fork, clean git diffs, and crash safety [format.md:64-67].

**Plain text.** Each entry is one JSON line, "readable in any editor" [format.md:70]. Face content stays Markdown [format.md:81].

**Derived, never written.** "Boards (`FF.00`), contents lists and ancestor path lists are derived from the log and never written as entries" [format.md:102]. *Open: this clashes with "board before counters" [format.md:123] [O6].*

**Snapshots.** A snapshot lets replay start late, and older entries stay [format.md:105]. *Open: how far is a snapshot trusted, and when is one taken [QD46] [O30]. Working path (D414), not a ruling: only for snapshots inside a book's log, not [R25]'s fingerprints and not git trees; this does not answer [QD66] or [QD67]. A snapshot is never trusted over the log. It is checked on every open. A snapshot whose earlier entries are not in the file is `7.8` and is not used as the start. Only the compute takes one, never a person or a model and never through a proposal. None is needed now. No entries are archived until an archive can still be opened and is checked with the book. Keeping snapshots out of the book entirely is an offer, not the path (it would change format.md 3.4, which is Matthew's). Having each snapshot carry a fingerprint of the log before it is also an offer, not the path. This does not write a 00.counter. It does not change format.md, the core, or the compute. It does not decide fork reconciliation or the builder's git-tree snapshot.*

**When two copies change apart.** *Open: how two copies of a book that changed apart are merged [QD57] [O43]. Working path (D427), not a ruling: two copies are never merged by mixing their lines. The computer keeps the shared start and re-plays the other copy's later writes as new proposals, one at a time, through the normal checks, on top of the live copy [format.md:65]. The copy the computer holds is the live one. Nothing in it is rewritten [Axioms.md:23]. Each replayed write keeps who made it and when, and says which copy it came from [Axioms.md:19] [Axioms.md:23]. If a write is refused, or two live claims meet, the computer stops and asks the person; it does not choose [Axioms.md:13] [format.md:42]. The other file is kept as it was, as history, and its snapshots after the shared start are not used [D414]. Until this is built, a copy that changed apart is held as its own book, not merged [format.md:15-18]. "Keep both sides" was already set aside, because two agents could both win a claim. A plain git merge of two book files would break the in-order numbering the reader requires. Who may approve bringing a fork back in, and whether a fork of the kernel may be merged at all, are for Matthew. Until he rules, and until a merge is built, the path above is the rule for how a merge works, and a copy that changed apart stays its own book. Treating a copy that changed apart as a new book linked back, as a named step before any merge, is an offer, not the path. Merging page by page through .seq files is also an offer, not the path. Marking the shared start (the entry number, plus a fingerprint of the log up to that entry) when a copy is made is a further offer, not the path. This does not answer the D310/R21 shadow case, first-folder-wins, [QD46] / [D414] (only used; [D414] already says it does not decide fork reconciliation), [QD66], [QD67], who authorizes a merge, kernel forks, [QD61], or archive policy. It does not implement fork merge.*

**Plain characters.** Stored files use printable ASCII plus newline, and anything else is rejected on write [R4].

**Accented letters.** *Open: should accented letters come back later [QD63] [O49]. Working path (D432), not a ruling: [R4] stands as written. Accented letters do not come back now. Whether and when storage widens is Matthew's call alone ([R4] is his ruling; [Axioms.md:13]). "For now" is his own phrase ("a simple storage design for now") [DIRECTOR-RULINGS.md:15]. "May widen later" is from the Read of [R4], not from his words [DIRECTOR-RULINGS.md:16]. Ask him only when a real need appears, for example a person's name or a word that must be kept as typed, and ask it then as a narrow choice, not by reopening [R4]. Before a widening could even be offered as ready, five things must be trialled [Axioms.md:29]: a hostile test that a crash cutting inside an accented letter is repaired safely (the one storage failure seen so far was exactly that, and [R4] fixed it by refusal, not by repair code, and there is today no such test); a new book format version, so old readers refuse new books cleanly; one normalisation rule on write, so two spellings of the same letter do not become two brand forms; dictionary and Ask rules for accented words ([C8.6] has sections for a-z only); and the widening reaches content only. Addresses, titles, card keys, tail words, identities, and tokens stay plain ASCII in every case, because they are grammar, not content. Matthew asked for a simple storage design for now. Keeping grammar ASCII is what lets the address parser stay one exact parser everywhere [format.md:145]. Old books stay ASCII, which any later widened reader can still read [Axioms.md:23]. Allowing accented letters in card bodies and face text only, never in addresses, titles, or card keys, is an offer, not the path. Storing accents as ASCII escapes (`\u00e9`), so every byte stays ASCII and a crash cannot split a character, is also an offer, and only Matthew can allow it (the Read of [R4] refuses those escapes today). This does not reopen or narrow [R4]. It does not touch trailing spaces ([QD36] / [D404]) or the .seq format approval ([QD34]). It does not implement a UTF-8 crash-repair test or a format-version bump.*

**As built.** The core reads and writes the log, and a cut-off last line is dropped [BUILD-LOG:29] [core-trial:12]. The trial found a forged snapshot could rewrite history, and that a crash in the middle of an accented letter broke the book [core-trial:22] [core-trial:43]. R4 removes accented letters from storage [R4].

---

## 6. The .seq page (a view)

**Why.** The Director asked for "a new file type that holds one multifaceted page" [R3]. The spec already calls seqaddr a file type [seqAddr.md:7] [AGENTS.md:33].

**The book stays the real copy.** "the book is the real stored copy" [R3].

**A .seq page is a view.** It is "a view you export from a book and import back" [R3].

**Import is a proposal.** "import goes through the normal proposal queue" [R3].

**Nothing lost.** "Round trip book -> .seq -> book must be lossless" [R3].

**Borrowed faces.** *Open: should a .seq file list where borrowed faces come from [QD35]. Working path (D403), not a ruling: yes, but only as a derived `inherits :=` line, never stored and never imported. The file's content stays this book's own entries for this page. Nothing from another book is copied in. When the exporter has the lookup chain, the registry may show one derived line for each content face the page lacks locally and the lookup finds above: the face, the level, the source address, and its state [R5]. The line never lists counted faces 05 and 06 [D389], and it never lists face 00 [R10] [R25]. It is never imported, never stored in the book, and never drafted [format.md:102] [D396] [D397]. On read, the line is checked only when the chain is given. A disagreement is a finding, not a refusal: a parent change must not make the child's own, unchanged entries unreadable [D367]. This is the one place the path differs from seqpage.md:178. The same rule should apply to any derived line that depends on other books. The two views should agree on content faces and their sources. For a page this book has no entries for, export need not invent entry blocks; the compute may still show the derived line, and that view is never imported as a create. Putting the list only in an export header, or only correcting the app's wording, is an offer, not the path. Including the inherited face's entry number, and a way to export with the other books given, is also an offer, not the path. This does not answer [QD50], F8, or D389's offered kernel-owned list, and it does not reopen [QD17] or [D390].*

**Trailing spaces.** *Open: should spaces at the end of a line be made visible in a .seq file [QD36]. Working path (D404), not a ruling: keep the bytes exactly [D245] [R3] [D323]. Make trailing spaces visible as findings, with no change to the file format. Export and check report a finding that names each body line ending in a space. When a comparison fails and the only difference is trailing spaces, the error says so. The same finding runs on `new` blocks, and in the app's .seq box. Writing a body line that ends in a space in the same quoted form field values already use is an offer, not the path. Extending [R4] so a stored body line may not end in a space is also an offer, and only Matthew can choose it. This does not answer [QD34] and does not touch [QD38]. It does not widen [R4].*

**A hand-written file.** *Open: can you write a .seq file by hand to ask for a new page [QD37]. Working path (D405), not a ruling: yes, a hand-written .seq is a proposal like any other, for a page the lookup does not already find [R3]. A page the lookup already finds is not a new page; it is a local difference, and stays under [R7], [R21], and [D310]. This "yes" is not a back door for overrides, and it does not decide the shadow case on [D310] and [R21]. Each new draft block should carry `reason:`; a missing reason is a finding at check time. Check should run the same face 00 and [R5] checks on `new` blocks that it already runs on booked blocks, as findings. A template export, with the stamp fields and `reason:` already present, is an offer, not the path. This does not answer [D310], [R7], F8, [QD38], [QD42], [QD54], or [QD21]. [D0] is used, not changed.*

**As built.** A builder lane is writing the reader, writer and round-trip tests in `crates/seqpage`, and nothing there is committed yet (git status, 2026-11-11 2:56 PM EST). *Open: what the file looks like inside [O22].*

---

## 7. The compute and its queue

**One compute per repository.** "There is one compute per repository, and it owns every book in it" [format.md:15].

**Reads are open.** "Anyone may read any face" [format.md:16].

**Writes are proposals.** "Writers submit a write to the compute's queue" [format.md:17].

**Only the compute writes.** "Agents, users and the app never touch book files" [format.md:18].

**First claim wins.** "proposals are approved one at a time, so the first claim on a `pack` wins" [format.md:42].

**Never guess.** "Anything the compute cannot resolve goes to the user and is never guessed" [format.md:131].

**The split of jobs.** "People authorize, models reason and propose, compute validates and executes" [AGENTS.md:42]. *Open: does the computer's own write need a seat approval [QD21]. Working path (D393), not a ruling: remove the exemption. Every seat carries `approved-by`, whoever writes it, including the computer [Axioms.md:13]. Promote stays gated. Compute-only steps that do not seat a face stay as they are: the lint move from draft to pack, the close from review to bare, and a recovery return [D383] [D374]. Derived listings are never written as entries, so they need no exemption [format.md:102]. A door written as part of an already-approved proposal is an offer, not the path. Who may confirm a recovery return stays `7` on [QD61].*

**A small fixed start.** The compute needs "a minimal, stable bootstrap contract that works before the kernel has loaded" [kernel-design.md:111]. *That file calls itself proposed [kernel-design.md:4]. Open: is the computer's fixed start-up law, and does the kernel also steer task routing [QD47] [O31]. Working path (D417), not a ruling: these are two questions, answered separately. (a) Making the start-up law needs Matthew. The start-up is not a page face, so R2 cannot seat it, and the start-up cannot live only in a kernel face either [kernel-design.md:111]. Until he rules, keep kernel-design.md proposed, and keep following the start-up as built, as provisional 7 [D91]: locate the kernel book, check its version and address, replay it, require the door, refuse with exit 3, and write nothing. Two of kernel-design's start-up steps are not built as written: 7.5 (load the kernel's agreements, then enable richer operations) and 7.6 (keep a recoverable prior state when loading fails). BUILD-LOG:54 maps those numbers to "require the door" and "exit 3", which is what the compute does. The path names the gap; it does not pretend those two steps are built [Axioms.md:25]. Do not seat. (b) The kernel holds the agreements and the compute chooses and runs the work. That is what is built: the kernel does not steer routing; the compute already sets the task life and, with [R11], how a prompt is solved. A short Director ruling, kept small, if Matthew wants the start-up as law, is an offer, not the path. Trying later the compromise of storing routing rules in kernel faces and keeping the coordinator outside, once those faces are seated and a reader exists, is also an offer, not the path. This does not promote kernel-design.md as a whole. It does not decide the "first folder wins" shadow rule (not the D310/R21 face-shadow case). It does not define a recoverable prior state. It does not load or change the axioms book at boot. It does not write a 00.counter.*

**Language.** The core and compute are in Rust, and the app is in TypeScript with Next.js [format.md:139-141].

**How clients talk.** *Open: should clients talk to the computer by web calls (HTTP), MCP, or both [QD56] [O42]. Working path (D426), not a ruling: the Now line is right for today. HTTP is the one way in. If MCP is wanted, it is a thin adapter outside the computer that makes the same HTTP calls, so it is not a second door. The adapter passes on the caller's own token and never holds one that can approve or seat [Axioms.md:13]. "Web calls only" is a build choice, not Matthew's words: it comes from the compute build [BUILD-LOG:53] and [D264]. MCP is not built. This stays `7` until Matthew rules. One computer owns the books, and writes go through one queue [format.md:15-18]. A second door would have to agree with the first [Axioms.md:27]; an adapter that only makes the same calls cannot disagree. An MCP adapter as above, only when it is wanted, is an offer, not the path. A single list of HTTP routes, so an adapter can be generated from them, not hand-copied, is also an offer, not the path. This does not answer [QD60], remote access and identity ([D257]), whether an MCP adapter is wanted, or anything about the app. It does not build an MCP adapter.*

**What hardware.** *Open: what hardware [QD60] [O46]. Working path (D431), not a ruling: treat hardware as a build choice the brief already hands to the builders [AGENTS.md:5], recorded with its why [AGENTS.md:45] [R22], not as a ruling to wait for. The choice to record is what is already built: one ordinary computer runs the compute and the reader; books are plain text files on that computer's local disk, which must honour fsync [BUILD-LOG:53]; the compute listens on loopback only; models run elsewhere as clients over HTTP [D426]; no special device is needed. This stays `7` until Matthew rules. One point is left for him: whether Workshop must be reached from more than one machine. That needs TLS first: the compute has no TLS, and tokens would cross the network in the clear. The brief asks the builders to make the hardware choice and record the why. A Director question should be kept for what only Matthew can say (where it must run, who must reach it). What is already built is the honest description, and nothing in the BUILD-LOG yet records it as a hardware choice. Stating the disk need as a test, not a named machine, is an offer, not the path: any disk that passes the crash-cut test is fine [core-trial:12]. Not keeping live book files in a cloud-sync folder or on a network share is also an offer, not the path: two machines editing a synced book is two copies that changed apart [D427], and claims only work on one disk [format.md:50]. If more than one machine is ever wanted, keeping one compute on one machine and letting others reach it, rather than running a compute on each machine against shared files, is a further offer, not the path [format.md:15-18]. This does not answer [QD56] ([D426]), [QD57] ([D427]), or snapshot policy ([D414]). It does not implement TLS. It does not add an OS list.*

**As built.** The Rust compute runs one queue with one writer, validates every proposal with the core, and appends with fsync [BUILD-LOG:53]. It follows the bootstrap steps and refuses to start if the kernel is damaged [BUILD-LOG:54]. Promoting needs an `approved_by` value, and R2 counts only with a trial reference [BUILD-LOG:59]. The app reads only through the compute [BUILD-LOG:6]. The core is not yet built for the browser (WebAssembly), a `7` [BUILD-LOG:66]. *Open: who counts as "a different view" for R2 [O1]? Who is allowed to do what [O15]? Which face 00 problems should stop a write, not just be flagged [QD28]? Working path (D367), not a ruling: halt when the book would be unreadable to the core [D362], when two live claims disagree [Axioms.md:13], when a fingerprint does not match [D324], or when a seat names a blob that is not a real past seat. Flag, and do not halt, leftover derived fields (a written `faces:` line, or a file-name state ending that disagrees with the stamp [D364]).*

---

## 8. Finding (resolution order)

**Reading versus finding.** You only need the address rules to read an address [seqAddr.md:98].

**The order.** Finding looks up `book -> shelf -> desk -> kernel` [seqAddr.md:101].

**First match wins.** "The first match wins" [seqAddr.md:104].

**Live inheritance.** "Books follow the kernel live: anything not overridden locally is found in the kernel" [seqAddr.md:104].

**Never guess.** "If nothing is found, the address is elevated to the user, never guessed" [seqAddr.md:104].

**When a failure counts.** *Open: does a failure count only against a word meaning (brand) that was assumed [QD52] [O38]. Working path (D421), not a ruling: yes, as the spec proposes, made exact. This path uses "assumed", not "guessed". An assumed brand is stated back [C8.8], so it is not a silent guess. Every resolution and its outcome is still recorded [C8.7]. A failure is counted only against a brand that was assumed at [C8.8] step 2 (the brand last used in this session) or step 3 (the dictionary entry's default), and only after that assumption is stated back. A failure after a clear meter match (step 1) is recorded but not charged to that brand, because the cause is not known [Axioms.md:25]. If the same failure repeats, the compute pushes the model to ask the person; that question is required, not optional, so a wrong clear match can still be corrected. How many failures make a repeat, and how a failure is detected, stay `7`. The person's answer is what may change a meaning [Axioms.md:13]. Step 4 (no brand) has nothing to charge; a failure there is a sign a meaning is missing. Counting every failure against the brand used, matched or assumed, is an offer, not the path. Recording every failure but charging none, and only asking the person on a repeat, is also an offer, not the path. Charging the step that chose the brand, and leaving the meaning card untouched, is a further offer, not the path. This does not answer [QD53]. It does not set what "count against" changes on the card. It does not implement failure counting or meters.*

**Where a new meaning goes.** *Open: where a new word meaning (brand card) goes [QD53] [O39]. Working path (D424), not a ruling: a new meaning goes on face 01 of the page that explains it [C8.4] [C8.10]. If that page is not known, the computer asks the person which page, and never picks one itself [Axioms.md:13] [Axioms.md:25]. The person may name a page that already exists, or a new page; the number and title are theirs, as with the sample page 10.11.21.1001. The card stays in the book, not the kernel [C8.5]. It starts as a draft. The person confirming the meaning is its review. A draft is found and shows as a draft [R5]. Whether that confirmation also seats the card is left open [R2] [QD21] [QD61]. A card may move later without losing its name: the brand number stays the same; only the dictionary line changes, and the old spot stays in the log [Axioms.md:23] [Axioms.md:27]. This is what [C8.10] already says, made exact. The person holds authority over where meaning lives; the computer enforces, and does not choose a home. No page is invented. A default terms page is not the path: it needs a page number Matthew has not given, and one terms page can hold only one meaning of each word, because a card is titled with the word, and two cards on one face cannot share a name. The ham example already uses three pages [brands.md:27-29]. Writes to a card address stay refused [D406]. A default terms page per book, for a word's first meaning only, is an offer, not the path. A "new meaning" route that adds the card and the dictionary entry together, all or nothing, is also an offer, not the path. This does not answer [QD52] ([D421] stands), who may confirm a meaning or whether that seats the card ([QD61], [QD21]), the terms page number, meters and failure counting, [QD64], [QD39] / [D406], [QD27], or [QD10]. It does not add a default terms page. It does not change card-key rules.*

**The kernel's base dictionary.** *Open: which words go in the kernel's base dictionary [QD64]. Working path (D433), not a ruling: [D179] holds, sharpened. Keep the kernel base dictionary empty, and page 0012 out of the kernel, until Matthew gives or approves a word list. This is "empty for now because no words are ruled" [Axioms.md:25], not "there is no base dictionary": [C8.5] is settled and stays. Which words go in is Matthew's [Axioms.md:13] [C8.1]. When he does give words, the base should hold only words that mean something special in Workshop, not ordinary English, which [C8.8] step 4 already covers. Each such word points to a kernel brand card on face 01 of the kernel page that explains it [C8.4]. Before the first base word is written, the word lookup must check the book before the kernel. Nothing in any source lists a word [BUILD-LOG:20]. Inventing words would break [Axioms.md:25]. [D179] is a provisional hole, not a claim that [C8.5] should be dropped. The seated kernel pack 0055.05.02, work card w02, already waits for "ruled words". A kernel 0012 written today would be found from other books, as a draft if not seated [R5]; inheritance of kernel faces is now live, so a careless base entry would reach every book at once. A tick-list drawn only from words Matthew has already defined in rulings, for him to tick or strike (`door`, `band`, `registry`, `draft`, `pack`), each pointing to the kernel law page that explains it, is an offer, not the path. The kernel's own law terms (face, page, counter, tail, seat, brand, card) as the base is also an offer, not the path. Leaving the shared words on each desk book rather than the kernel is a further offer, not the path. This does not reopen [QD53] / [D424]. It does not reopen [D418], [A1.4], or the dictionary's 03.01-03.09 layout. It does not answer the [QD01] leftover on seating dictionary sections, or the [R16] / [R9] tension on 03.00. It does not add a kernel page 0012, and it does not invent a word list. Kernel Q50 was not marked. It does not change how words are looked up today, implement a card-name collision check, or change the BUILD-LOG inheritance line.*

**A local override.** A page in `0001-0099` in a book is "a local override of the inherited environment" [seqAddr.md:228]. Axiom 2 says a contradicting difference "needs a named override, approved by the authority above it" [Axioms.md:15].

**As built.** The core, compute and app all walk the four levels [BUILD-LOG:9] [core-trial:142]. Drafts are not inherited, so today the books inherit nothing from the kernel [BUILD-LOG:57]. *Open: are drafts found [O3]? Does an override replace a whole face or only its cards [O8]? What does a retired page answer [O21] [QD18]. Working path (D390), not a ruling: when a book retires its own copy of a page, lookup goes on to the parent. Retiring an override means "I no longer have my own copy," not "hide the parent" [Axioms.md:15] [R21]. The retired body stays readable at `.retired` [Axioms.md:23]. A second kind of retire that hides the parent is an offer, not the path now.*

---

## 9. The workflow loop

**Its state.** The `.003` loop is "draft — Director review required; not live" [workflow-loop.003.md:3]. What the Director did approve is the S01-S12 directions [decisions.md:621]. *Open: [O7].*

**Why it exists.** It is "how work loops from a design to a build and back, so a model can run passes without history and a person can check every step" [workflow-loop.003.md:8].

**The loop.** `draft -> pack -> open -> return -> review -> closed` [workflow-loop.003.md:163]. "`closed` is the board label for the bare `05.NN` counter" [workflow-loop.003.md:166].

**How it ends.** The outcome is recorded apart from the tail: passed, failed, blocked, needs-authority or abandoned [decisions.md:629]. *Open: when results are mixed, which outcome wins [QD62] [O48]. Working path (D376), not a ruling: a default order, with every reason always recorded, and a reviewer override only with a why. For blockers and missing authority together, needs-authority wins (a raise to the person). If failed also applies, failed is the headline: a violation is not dressed as a request. Abandoned is exclusive and only through recovery [D374]. Passed only if nothing else applies [S03]. This recommendation needs a why and a reasons list on close.*

**Abandoned.** Silence alone leaves the claim unresolved [S11]. *Open: what record lets the computer take back someone's abandoned task [QD22]. Working path (D374), not a ruling: a written "abandoned" decision with an approval, not a time-out that takes the task back on its own [S11]. The authority writes the decision under their own identity, naming the counter, the claim id, and the why, preferably as a separate note the return can cite. The compute refuses the system return unless it cites that decision. Then the old owner's further writes are refused, the counter may close only as abandoned, and replacement is a new counter with an explicit predecessor [Axioms.md:23] [D344]. A time-out may only raise the question. Who may confirm stays `7` on [QD61]. Turning recovery on, by itself, is not the record.*

**Roles.** A person approves, a lead writes packs, a builder claims and builds, a reviewer from another view checks, and the compute records [workflow-loop.003.md:26-30]. "A lead is not authority" [workflow-loop.003.md:32].

**Approval is pinned.** The person approves "one identified N4 revision" [workflow-loop.003.md:88].

**The approval record.** *Open: what a workflow page's approval record looks like [QD31]. Working path (D398), not a ruling: the approval is a write-once note on the N4 page's face 06, written under the approver's own identity, and closed bare [D337]. Its address is the stable identifier. The record carries what it approves, the criteria, scope, frame, delegation, and authority, plus `why:`; when it replaces an earlier approval, a write-once `supersedes:` [D321]. Face 00 shows only a derived `approval :=` pointer: the newest approval note that nothing supersedes and whose approved blob still matches the live N4 face; otherwise shown as stale, and the old grant is never carried forward. The pack's `authorized:` cites that address, plus the blob of the approved N4 faces, never a commit id [D348]. This belongs on N4 pages only; on N3, N5, and N7 the approval is reached through the set. The note may share face 06 with session notes, distinguished by a kind, and they do not share the meaning. Keep this grant apart from a seat `approved-by`. A new `approve` operation, or a dedicated page, is an offer, not the path. Who may approve stays `7` on [QD61]. What written permission is stays `7` on [QD43]. Kernel Q45 was not answered and was not given a QD home.*

**Evidence.** A return cites the changed paths and the commit, with proof in proportion to risk [decisions.md:628].

**Where a return lives.** *Open: does a return live on its own task number [QD44] [O26] [K12]. Working path (D412), not a ruling: a return lives on the same counter as the pack it answers, in one log entry with the tail move, not on a new number, so pack and return keep one identity. This is what the core already does. A new counter is used only for rework after a failed review or replacement after an abandonment, each with a written link to the earlier one. A new pass on a page is a new pack, not a return [R24]. Seating E9's placement sentence separately from the half about booking findings is an offer, not the path. This does not change what face 05 means. It does not mark kernel Q41 or answer [QD01], [QD61], or [QD22]. It does not seat F.2 or the `continues-from` link. It does not reopen [QD40] or [D407]. It does not decide what happens if a return is written on a seated 05 counter ([QD01] / Q41).*

**Code lives in the repo.** "code lives in the repo, not in the book" [workflow-loop.003.md:70].

**The code page type.** *Open: what the "code" page type means [QD33]. Working path (D400), not a ruling: `code` means a page that describes code which lives in a repo, under the section 3.1 laws already decided [workflow-loop.003.md]: the book keeps the why and the description; code bodies are not stored in the book; face 01 says what the module is, and face 02 its files and interface; face 08 links each file by repo path, with the revision it was last checked at; a path that cannot be opened is `7.8`, never repointed; the registry stores `repo:`. Those are different laws, so `code` stays a type [D319]. N3 build pages stay `workflow` and follow the 3.1 laws because of their band role; `code` is for code pages outside the workflow map. The other reading, that N3 pages are `code`, is not the path. Pinning file links by blob as well as commit is an offer, not the path. A derived "links checked at" view is also an offer, not stored in face 00. This does not answer [QD12]. It waits on C4 for the face 08 links.*

**The build band.** *Open: which band number is "build" [QD40] [O13]. Working path (D407), not a ruling: band 3 (pages 0300-0399, N3) is build; band 5 (pages 0500-0599, N5) is jobs (packs and returns, as face 05 counters). The "0523.timer (build)" wording in the A2.6 example is stale example text, and is relabelled through its own drafting step, not by a silent edit. The F.2 map stays proposed until Matthew seats it. This does not seat F.2. It does not answer the other half of [O13] (whether set membership is by number or by face 08 links; that stays on F.2). What role a user-band page takes is not answered here, and is Matthew's, with the seating of F.2. Making the A2.6 example role-free is an offer, not the path. The reading that band 5 is build, or that the word means both by context, is not the path. This does not answer [QD12], [QD24], or kernel Q43. It does not touch face 05. Kernel Q40 was not given a QD home.*

**Page 0117.** *Open: page 0117 (pack-lint) sits in a band the workflow does not use; keep it there [QD49] [O33] [K13]. Working path (D419), not a ruling: neither keep nor move, because there is no page 0117 in Workshop. It is not in the kernel, and it is not in any book. "0117.pack-lint" names the predecessor page in the old system. The history sentence already says, in the past tense, "This is what 0117.pack-lint was" [workflow-loop.md:211]. Keep that sentence as history [Axioms.md:23]. Mark the link `7.8`, because it cannot be opened in this repo [Axioms.md:27]. Create no 0117 page. The pack-lint templates now live as kernel card types under [C8.9] (today the draft card `pack-lint` on 0057.02, still 7). Only Matthew can supply the old page. K13 is not a band clash, because no page sits in band 1. If a pack-lint page is ever wanted in a workflow, a new page in a band the workflow names, with a written link back to the predecessor, is an offer, not the path; that touches F.2, which is not seated. This does not choose a band for a future pack-lint page. It does not seat F.2. It does not answer the other half of [O13], [QD12], or reopen [QD40] or [D407]. It does not mark the consult sentence on 0057.02.*

**Limits on loops.** "1-3 passes is normal" [workflow-loop.003.md:258]. Pass 6 halts and goes to the authority [workflow-loop.003.md:267]. *Open: what may "carry on" do after a halt [QD62] [O48]. Working path (D376), not a ruling: a "carry on" from the frame's authority, tied to the recorded halt, may grant a further allowance inside the same approved frame, N4 revision, and grant. Unrelated talk does not lift the halt. It may not reset the gravity count; widen scope, grant, or frame; accept a pack, mark the MVP done, or promote [S04]; or lift a separate axiom-1 halt. The default count and unit stay `7` until F05 or [QD12]. Do not treat a bare "carry on" as unlimited.*

**As built.** The core has claims, and the first claim wins (HTTP 409) [BUILD-LOG:37] [BUILD-LOG:64]. A builder cannot review its own return [BUILD-LOG:64]. The trial found that anyone can do the compute-only steps, lint and close [core-trial:38-41]. That is a fix, because the spec is clear [workflow-loop.003.md:171] [workflow-loop.003.md:176].

---

## 10. Axioms

**What they are.** "The axioms give a model a different awareness: a large concept in a very small package" [Axioms.md:3]. "Axioms is the shape, seqaddr is the geometry" [AGENTS.md:27].

**The axioms' faces.** *Open: what the axioms' faces are called [QD45] [O27] [K09]. Working path (D413), not a ruling: the axioms' faces use the inherited face names: 00 registry, 01 law, 02 schema, 03 operate (worked out, never written), 04 user, 05 tasks, 06 notes. Axioms.md:3's phrases ("01 agent form, 02 cite card, 03 menu, 04 full explanation, 06 notes") describe what those faces hold; they are not names (faces carry no titles [A2.2]). The missing `axioms/` folder stays `7.8` for Matthew. This is not kernel Q45, and kernel Q45 is not given a QD home. A short "holds:" description per face in the registry is an offer, not the path. This does not decide the exact axioms address [QD09]. It does not re-add a written face 03. It does not answer [QD43] or define levels 02, 03, 05-09.*

**The nine.**
1. Authority: "Authority is granted, never claimed" [Axioms.md:13].
2. Fractal: "Inherit what is agreed; write only the difference" [Axioms.md:15].
3. Leads: "Every piece of work has a lead" [Axioms.md:17].
4. Why: "A law without its why is incomplete" [Axioms.md:19].
5. Frame: "Know what the work aims at, and why, before doing it" [Axioms.md:21].
6. Lineage: "The past is not rewritten" [Axioms.md:23].
7. Missing: "Never invent it; unknown stays unknown" [Axioms.md:25].
8. Connection: "Agreement is not connection" [Axioms.md:27].
9. Trial: "Work is not right because you made it" [Axioms.md:29].

**How to cite them.** "A dot orders axioms in one piece" and "A comma splits pieces" [Axioms.md:5]. "A cite runs nothing and permits nothing" [Axioms.md:5].

**Before a write.** The cold set is `1.7.8`: authority, missing, connection [Axioms.md:9].

**At this stage.** "Approval without my eyes is fine for this stage of the work" [R2]. A face may be seated after a hostile trial from a different view, recorded as `approved-by: build-stage (R2)` [R2].

**As built.** Every kernel why cites its spec line, and missing whys are written `why: 4.7`, not made up [kernel-trial:136] [BUILD-LOG:21]. *Open: the axioms page number [O10], and whether a fresh sitting of the same model counts as a different view [O1].*


=== END FILE ===

=== FILE: 03-master-document/MASTER-DIRECTORY.md ===

# Workshop master directory

Repo: https://github.com/Amalgamour/Workshop

Mapped on **2026-11-29** from remote `origin`.
Base SHA for this map: `prima/build` = `24a8485b7dee15feb5b07c0fe7e5dfbd555a36bc`.

Remote HEAD points at `claude` (`bcaaee8c`).
There is no `main` branch on origin today.

Protected names (Prima never edits these):
`main`, `workshop`, `Observer`, `prima/assignments`, `sof/gm-kit`, `claude`.
Of those, only `claude` exists on origin right now.

> **Partial update, Mon Nov 30, 2026 (Prima, about 5:45 PM EST):** two rows added to section 1 (core design, builder board). The branch tables, folder maps and the "Latest work page" rows below are still the Nov 29 map and are **stale**. A full refresh (section 6) has not been run.
>
> **Partial update, Mon Nov 30, 2026 (Prima, about 6:45 PM EST):** one row added to section 1 and one to section 4 for the current Hemi Wars design (t748u, t749u).
>
> **Partial update, Tue Dec 1, 2026 (Prima, about 2:02 PM EST):** the core design row in section 1 now points at v17, adopted as the design overview (t767u). It is not seated. The rest of this map is still the Nov 29 map and is stale.

---

## 1. Start here

Most-used files for day-to-day work. All links are on `prima/build` unless noted.

| What | Link |
| --- | --- |
| Core design, current overview (**adopted as the design overview (t767u)**, Dec 1, not seated) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md |
| Builder board (live, Nov 30) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/BUILDER-BOARD.md |
| Current Hemi Wars design (Paddle Rally, Nov 30) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/hemi-wars-design-2026-11-30.html |
| Latest work page (Sun Nov 29b, Grok-3/4/5 packs) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORK-PAGE-2026-11-29b.md |
| Prior work page (Sun Nov 29, P1-P5) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORK-PAGE-2026-11-29.md |
| Worker roster (active lanes) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROSTER.md |
| Week startup page (Nov 26) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORK-PAGE-2026-11-26-WEEK.md |
| Nov 30 lab page | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORK-PAGE-2026-11-30.md |
| Stage 1 status | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/STAGE1-STATUS-AND-SUBLEAD-2026-11-28.md |
| Claude lab queue | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/queues/CLAUDE-QUEUE.md |
| Codex lab queue | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/queues/CODEX-QUEUE.md |
| Claude filled prompts | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/queues/CLAUDE-PROMPTS.md |
| Codex filled prompts | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/queues/CODEX-PROMPTS.md |
| Catch log (open problems) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/quality/CATCH-LOG.md |
| Weekly usage note | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/usage/WEEKLY-2026-11-26.md |
| Spec AGENTS rules | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/AGENTS.md |
| Spec axioms | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/Axioms.md |
| Kernel map | https://github.com/Amalgamour/Workshop/blob/prima/build/kernel/MAP.md |
| Live wf AGENTS (returns) | https://github.com/Amalgamour/Workshop/blob/returns/AGENTS.md |

---

## 2. Branches

36 heads on origin (`git ls-remote --heads origin` at this refresh).
`Protected` = yes only for the named protected set (and listed even if missing).

### Release / main

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| *(none on origin)* | No `main` or `workshop` head exists today | — | — | yes (named) |

### Prima (`prima/*`)

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `prima/build` | Spec, kernel, app, crates, plan/queues/review | Prima | 2026-11-29 | no |
| `prima/wf-agents-hash` | wf hash / AGENTS template work | Prima, builder-b21 | 2026-11-19 | no |
| `prima/wf-board-dev` | Read-only work-order board | Prima, Grok builders | 2026-11-18 | no |
| `prima/wf-harden-dev` | Escape / harden fixes for wf | Prima | 2026-11-19 | no |
| `prima/wf-merge-rehearsal` | Rehearsal merge of board + harden | Prima | 2026-11-19 | no |
| `prima/wf-q14-draft` | Q14 feed / out-of-rule draft | Prima | 2026-11-19 | no |
| `prima/assignments` | Named protected; **not on origin** | — | — | yes |

### Workflow (packs, returns, workflow, pass)

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `packs` | Published page packs only (`pages/`) | Prima, `t` | 2026-11-29 | no |
| `returns` | Live wf kit + lab folders + reports + logs | Mathias (Matthew), Prima | 2026-11-29 | no |
| `workflow` | Older wf-next kit (pre-returns line) | Prima, Grok builders | 2026-11-18 | no |
| `wf-functional` | Minimum GitHub loop (t400u–t402u) | Prima | 2026-11-19 | no |
| `pass/90.50.10.0416.05.01` | One pass return + log for 0416 | Mathias | 2026-11-23 | no |
| `pass/90.50.10.0419.05.02` | One pass return + log for 0419 | Mathias, Prima | 2026-11-23 | no |
| `pass/90.50.10.0423.05.03` | One pass return + log for 0423 | Mathias, Prima, `t` | 2026-11-25 | no |

### Cloud and cleanup

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `cloud/stage1-repack-kit-2026-11-29` | P5 Stage 1 repack and ops kit | Cursor-C | 2026-11-29 | no |
| `cloud/stage2-spec-kit-2026-11-29` | P4 Stage 2+ spec kit | Cursor-C | 2026-11-29 | no |
| `cloud/check-p5-2026-11-29` | Independent check of P5 | Cursor-C | 2026-11-29 | no |
| `cloud/check-p4-2026-11-29` | Independent check of P4 | Cursor-C | 2026-11-29 | no |
| `cloud/stage-page-spaces` | Stage page-spaces cloud work | Cursor-C | 2026-11-29 | no |
| `cloud/wf-why-first` | Why-first / withdraw-why cloud work | Cursor-C | 2026-11-29 | no |
| `cleanup/cloud-salvage-2026-11-28` | Salvage of older cloud branches | Cursor-C / Prima | 2026-11-28 | no |

### Codex lab (`codex/*`)

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `codex/0701-lab-0408/grok-1` | 0701 lab trial of 0408 (Grok-1); has `tests/lab_0408.rs` | Codex / Grok-1 | 2026-11-28 | no |
| `codex/0701-lab-0408/grok-2` | Second builder lane for that lab | Codex / Grok-2 | 2026-11-28 | no |
| `codex/0701-lab-0408/lead` | Codex lead lane for that lab | Codex | 2026-11-29 | no |

### Plan / review / spec / docs

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `plan/codex-sublead-2026-11-28` | Codex sub-lead plan draft | Cursor-C | 2026-11-28 | no |
| `plan/stage1-status-2026-11-28` | Stage 1 status draft lane | Cursor-C | 2026-11-28 | no |
| `review/codex-batch1-2026-11-28` | Codex batch-1 review | Cursor-C | 2026-11-28 | no |
| `spec/wf-sublead-pyramid-2026-11-28` | Sub-lead pyramid spec draft | Cursor-C | 2026-11-28 | no |
| `spec/wf-sublead-pyramid-2026-11-28-b` | Second pass of that spec | Cursor-C | 2026-11-28 | no |
| `docs/master-directory-2026-11-28` | Prior master-directory map lane | Cursor-C | 2026-11-28 | no |

### Research (`research/*`)

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `research/composer-lang-core-2026-11-28` | Draft: C vs C++ vs Rust (Composer) | Cursor-C | 2026-11-28 | no |
| `research/grok45-lang-core-2026-11-28` | Draft: same topic (Grok 4.5) | Cursor-C | 2026-11-28 | no |
| `research/grok47-lang-core-2026-11-28` | Draft: same topic (Grok 4.7) | Cursor-C | 2026-11-28 | no |

### Bench, reference, other

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `bench` | Bench harness + baseline measure | Prima | 2026-11-18 | no |
| `cursor/build` | Older Cursor-side tree | Mathias | 2026-11-16 | no |
| `reference/lib-build` | Large snapshot of old lib-build work | Mathias | 2026-11-18 | no |
| `claude` | Early notes / kernel notes line; remote HEAD | Mathias | 2026-11-11 | yes |
| `Observer` | Named protected; **not on origin** | — | — | yes |
| `sof/gm-kit` | Named protected; **not on origin** | — | — | yes |
| `workshop` | Named protected; **not on origin** | — | — | yes |
| `main` | Named protected; **not on origin** | — | — | yes |

Author names seen in git: Prima, Mathias (Matthew), Cursor Agent (Cursor-C), Designer, Tester, Grok Bot (Prima builder-b*), and short name `t`.

---

## 3. Folder maps

### `prima/build`

Tree: https://github.com/Amalgamour/Workshop/tree/prima/build

| Path | What it is |
| --- | --- |
| `app/` | Next.js reader UI |
| `books/` | Append-only book logs |
| `crates/` | Rust crates (seqaddr, compute, trials) |
| `docs/` | Plans, specs, reviews, journals |
| `export/` | Exported book copies |
| `kernel/` | Seed kernel book and axiom drafts |
| `scripts/` | Dev and screenshot helpers |
| `.workshop/` | Local workshop state on this branch |

**docs deeper**

| Path | What it is |
| --- | --- |
| `docs/plan/` | Work pages and role plans |
| `docs/plan/queues/` | Claude/Codex queues and filled prompts |
| `docs/plan/repack-2026-11-29/` | Stage 1 repack and ops kit (this pack) |
| `docs/quality/` | Catch log |
| `docs/review/` | Director words, checks, fire-sale notes |
| `docs/journal/` | Dated decision notes |
| `docs/spec/` | Governing specs and AGENTS |
| `docs/usage/` | Weekly usage write-ups |
| `docs/design/` | Design drafts and stage plans |
| `docs/benchmarks/` | Cheap-researcher and lang-core scores |
| `docs/master/` | Long/short master docs |
| `docs/research/` | Research notes kept on build |
| `docs/lessons/` | Lesson write-ups |
| `docs/trial/` | Trial notes |
| `docs/guide/` | Guides |
| `docs/reference/` | Reference notes |

`reports/`, `labs/`, and `pages/` are **not** on `prima/build`.

### New docs on `prima/build` since `978bc1a`

From `git diff --stat 978bc1a origin/prima/build` (map time):

- `docs/MASTER-DIRECTORY.md` (this file)
- `docs/benchmarks/2026-11-28-cheap-researcher-RECORD.md`
- `docs/benchmarks/2026-11-28-cheap-researcher-SCORES.md`
- `docs/benchmarks/2026-11-28-lang-core-REFINED.md`
- `docs/plan/CODEX-SUBLEAD-FRAME-0701-LAB-0408.md`
- `docs/plan/PROJECT-MANAGEMENT-DESIGN-FRAME.md`
- `docs/plan/STAGE-PAGE-SPACES-FRAME.md`
- `docs/plan/STAGE1-STATUS-AND-SUBLEAD-2026-11-28.md`
- `docs/plan/SUB-LEADS.md` (edited)
- `docs/plan/WF-SUBLEAD-BUILD-FRAME.md`
- `docs/plan/WORK-PAGE-2026-11-29.md`
- `docs/plan/WORKER-ROSTER.md`
- `docs/plan/queues/CODEX-QUEUE.md` (edited)
- `docs/quality/CATCH-LOG.md` (edited)
- `docs/review/BATCH1-CODEX-CHECK-2026-11-28.md`
- `docs/spec/STAGE-PAGE-SPACES-NOTES.md`
- `docs/spec/STAGE-PAGE-SPACES-RETURN.md`
- `docs/spec/STAGE-PAGE-SPACES.md`
- `docs/spec/WF-SUBLEAD-PYRAMID.md`

### `returns`

Tree: https://github.com/Amalgamour/Workshop/tree/returns

| Path | What it is |
| --- | --- |
| `src/` | wf tool source |
| `tests/` | wf and page tests |
| `templates/` | Pack / prompt / return templates |
| `examples/` | Sample pages |
| `docs/` | wf axioms, design, small journal/spec |
| `labs/` | Claude and Codex lab returns |
| `reports/` | Worker and page reports |
| `.workshop/logs/` | Live page logs (`log.jsonl`) |
| `.workshop/returns/` | Printed return files |

### `packs`

Tree: https://github.com/Amalgamour/Workshop/tree/packs

| Path | What it is |
| --- | --- |
| `pages/` | Published packs only |
| `pages/<page>/` | Face files `00`–`08`, `log.jsonl` |
| `pages/<page>/05.xx/` | One pass: AGENTS, PACK, PROMPT, return template |

### `workflow`

Tree: https://github.com/Amalgamour/Workshop/tree/workflow

| Path | What it is |
| --- | --- |
| `src/` | Older wf source line |
| `tests/` | Older tests |
| `templates/` | v1 templates |
| `docs/` | AXIOMS + DESIGN |
| `examples/` | Sample pages |
| `.workshop/returns/` | Early 90.10 / 90.30 returns |

No `labs/` or `reports/` on `workflow`.

---

## 4. Where do I find…

| Question | Answer |
| --- | --- |
| Where do Claude and Codex lab returns land? | Branch `returns`, under `labs/` (and reviews under `labs/review-*`). |
| Where do wf page logs live? | Branch `returns`, path `.workshop/logs/<page>/log.jsonl`. Packs also keep a copy at `pages/<page>/log.jsonl` on `packs`. |
| Where do worker reports go? | Branch `returns`, under `reports/` (page folders, `lab/`, `lead/`, `mvp/`). |
| Where do research drafts go? | Branches `research/*`, under `labs/research/…`. |
| Where is the current day's work page? | `prima/build` → `docs/plan/WORK-PAGE-2026-11-29b.md`. Prior packs: `docs/plan/WORK-PAGE-2026-11-29.md`. |
| Where is the builder roster? | `prima/build` → `docs/plan/WORKER-ROSTER.md`. |
| Where is the Nov 30 lab page? | `prima/build` → `docs/plan/WORK-PAGE-2026-11-30.md`. |
| Where is the current Hemi Wars game design? | `prima/build` → `docs/plan/hemi-wars-design-2026-11-30.html`. Short note: `docs/plan/hemi-wars-design-2026-11-30.md`. The Pong model brief is `docs/plan/WORKSHOP-MODEL-PONG-BRIEF.md`. |
| Where are lab queues and prompts? | `prima/build` → `docs/plan/queues/`. |
| Where is the catch log? | `prima/build` → `docs/quality/CATCH-LOG.md`. |
| Where are kernel / axiom docs? | `prima/build` → `kernel/` and `docs/spec/Axioms.md`. |
| Where is the live wf tool code? | Branch `returns` (`src/`, `tests/`). Older line: `workflow`. Accepted 0423.05.03 helpers: `pass/90.50.10.0423.05.03`. P1 withdraw-with-why candidate (not yet promoted): `cloud/wf-withdraw-why-2026-11-29` at `b382c7c5`. |
| Where are published packs? | Branch `packs` → `pages/`. |
| Where is the 0701 lab_0408 tree? | Branches `codex/0701-lab-0408/*`. |
| Where do weekly metrics live? | In a Google Sheet outside GitHub (no link here). A short usage note is also in `docs/usage/` on `prima/build`. |

---

## 5. Odd things found

For Prima to decide. Not fixed here.

1. **Protected branches missing on origin:** `main`, `workshop`, `Observer`, `prima/assignments`, `sof/gm-kit` are named protected, but `git ls-remote` shows none of them. Only `claude` from that set exists.
2. **Remote HEAD is `claude`**, an old 2026-11-11 notes branch, not `prima/build` or `returns`.
3. **`pass/*` branches look leftover.** `pass/90.50.10.0419.05.02` is behind `returns`. The 0416 and 0423 pass tips are not ancestors of current `returns` (diverged).
4. **`workflow` vs `returns`:** two live-looking wf trees. `returns` is current; `workflow` stopped 2026-11-18.
5. **`cursor/build`:** older Cursor split (2026-11-16); layout differs from `prima/build`.
6. **`reference/lib-build`:** huge tree (~36k files). Commit says a token file was removed; treat as archive only.
7. **Author name `t`:** short git author on some pack/close commits; unclear who.
8. **Open PR ref:** `refs/pull/1/*` exists on origin (same tip family as older cloud/test); not a branch map entry.
9. **NEW 2026-11-29: older cloud scratch heads are gone.** Prior map had `cloud/design`, `cloud/pack`, `cloud/pack-probe`, `cloud/test`. They are not in today's `git ls-remote --heads origin`. `cleanup/cloud-salvage-2026-11-28` likely took them.
10. **NEW 2026-11-29: many short-lived plan/spec/codex heads.** `plan/*`, `spec/*`, `review/*`, `docs/master-directory-*`, `codex/0701-lab-0408/*`, `cloud/stage-page-spaces`, `cloud/wf-why-first` are candidate or lab lanes, not live kit.
11. **NEW 2026-11-29: 0426 still missing from Stage 1 PAGES.csv** while logs and a held pack exist (status doc L34, L63).
12. **NEW after P5 check:** pack and check lanes `cloud/stage1-repack-kit-2026-11-29`, `cloud/stage2-spec-kit-2026-11-29`, `cloud/check-p5-2026-11-29`, `cloud/check-p4-2026-11-29` are on origin. `packs` and `returns` moved again on Nov 29.

Safety note: no secrets printed. `docs/design/agents-pieces/11-secrets.md` exists on `prima/build` (name only; contents not copied).

---

## 6. Keeping this current

Update this file when:

- a remote branch is added or removed
- a top-level folder is added on `prima/build`, `returns`, `packs`, or `workflow`

How to refresh:

1. `git fetch origin`
2. `git ls-remote --heads origin`
3. `git ls-tree -r --name-only origin/<branch>`
4. `git log -1 --format=%cd origin/<branch>`

Generation date: **2026-11-29** (refreshed after P5 check).
Mapped from `prima/build` SHA: **`24a8485b7dee15feb5b07c0fe7e5dfbd555a36bc`**.
Head count at this refresh: **36**.


=== END FILE ===

=== FILE: 03-master-document/MASTER-DOC-long.md ===

# Workshop master document (draft)

For Matthew, the Director.
Written by Researcher for Prima, from the inventory and the repo docs.
Date: Thu 19 Nov 2026, morning, America/Toronto (Eastern Time).
This is a draft. It is not a ruling. It is not a commit.

How this was made:
I used the inventory at `/workspace/workshop-build/scratch/MASTER-INVENTORY-draft.md`.
I also used files in `docs/spec`, `docs/design`, and `docs/review` in `/workspace/workshop-build/repo`.
I cite a path for each key claim.
I did not invent a purpose or a plan that is not in those sources.
I did not `git add` or commit this file.
I did not change the repo.

If two sources disagree, both sides are at the end.
I did not pick a winner.

---

## What the Workshop is

The Workshop is a place to keep reasons, not only finished plans.

A "why" is the reason to do something.
A finished spec is a recipe, and recipes can rot.
With the why, a rebuild is possible. (`docs/spec/AGENTS.md`; `docs/spec/Design.md`)

It must be checkable by a person.
Models can forget (the docs say "intelligence bleeds").
So the record has to be reliable. (`docs/spec/AGENTS.md`)

People authorize.
Models reason and propose.
The compute checks and writes.
Models do not write the real records themselves. (`docs/spec/AGENTS.md`; `docs/spec/Design.md`)

Your words from t226u say the design is for this work to be automated.
The compute keeps status and prompts models to work.
Prompts between model and compute run the work.
This stage comes before that full system. (`docs/review/DIRECTOR-WORDS-t226u.md`)

Books hold pages.
Pages hold faces.
Faces hold cards.
Each piece has an address (SeqAddr). (`docs/spec/AGENTS.md`; `docs/spec/seqAddr.md`; `docs/spec/Design.md`)

The compute is the only writer of books.
People and models stay outside the page.
They reach a face only through the compute.
Several models may work one page at once. (Your drawing t262u, as read in `docs/design/WORKFLOW-TOOLS.md`)

The parts that exist today (`docs/spec/Design.md`; repo `README.md`):
- Core, in Rust: addresses, book logs, and rules.
- Compute, in Rust: one process that owns the books. Reads are open. Writes go through a queue.
- A reader app, in Next.js: shows faces and how they link.
- Books: logs that only add lines (JSON Lines).
- wf: a command-line tool that runs one work page and keeps the record. The log is the truth. Page files are copies printed from it. A hand edit makes wf stop. (Inventory, from the wf README on branch `workflow`)

The nine axioms are the shape of the reasoning.
Sequence Address is the geometry. (`docs/spec/Axioms.md`; `docs/spec/Design.md`)
You are the Director.
Only you approve. (`docs/design/WORK-BOOK-BRIEF.md`; `docs/design/WORKFLOW-TOOLS.md`)

The rest of this draft lists each piece: what it is, why it exists, and where it lives.

---

## Branches

`workflow`, `board-dev`, and `harden-dev` are branches of `/workspace/workshop-build/repo`.
`prima/build` and `reference/lib-build` are not branches of that repo.
They live in other copies, noted below.
This repo has no remotes set.
(Inventory)

### `workflow`

What it is: the source of the wf tool.
This is the line meant to be the next published wf kit.
Same tip as `wf-next`.
Last commit: restore a return step that an earlier pass had removed, so old records can stay (axiom 6).
Tree: `src/`, `tests/`, `templates/`, `docs/`, `AGENTS.md`, `README.md`.
Not the core or books tree.
Why it exists: so the wf tool has one source line to build and ship from.
Where it lives: branch of `/workspace/workshop-build/repo`, tip `a00bc53`.
Also checked out at `/workspace/workshop-build/workflow`.

### `board-dev`

What it is: a wf branch that adds the read-only work board (`wf board`).
Last commit: Tester's fixes (no panic on a missing pass, card lines name their source, escapes, flags).
Not merged into `workflow` yet (open question 13).
Why it exists: so you can see what needs someone, what is moving, and what passed, in under a minute.
Where it lives: branch of `/workspace/workshop-build/repo`, tip `193da07`.
Worktree: `/workspace/workshop-build/scratch/board-dev`.

### `harden-dev`

What it is: a wf branch that checks log order and escapes hostile text in observer output.
Last commit: escape close-outcome words in the observe loop line.
Tester has not yet checked this last commit (open question 17).
Not merged into `workflow` yet (open questions 14 and 16).
Why it exists: so a messy or hostile log cannot break the record or the display.
Where it lives: branch of `/workspace/workshop-build/repo`, tip `1f32ecb`.
Worktree: `/workspace/workshop-build/scratch/harden-dev`.

### `build`

What it is: the main Workshop build.
It holds the Rust core, the books, the kernel, the reader app, and the docs in `docs/`.
Last commit: a review note on the harden-dev end state and a close-outcome option, for Nov 19.
Why it exists: this is the tree for the core product and its specs, journals, and reviews.
Where it lives: current branch of `/workspace/workshop-build/repo`, tip `488d2ba`.

### `prima/build`

What it is: the GitHub publish name for the clean `build` line.
It is not a branch of `/workspace/workshop-build/repo`.
A local copy is `/workspace/workshop-build/publish`.
That copy's branch `build` tracks `origin/prima/build` (tip `0f7616d`).
It shares a commit message with repo `build` `488d2ba`, but not the same hash.
Kernel trial docs say publish history is filtered, and a push goes only to `prima/build`.
Why it exists: a clean line to publish, with history filtered.
Where it lives: `/workspace/workshop-build/publish`, tracking `origin/prima/build`.
See also disagreement 2, at the end.

### `reference/lib-build`

What it is: the branch of the old-lib copy.
It is not a branch of `/workspace/workshop-build/repo`.
`packed-refs` and `HEAD` name `reference/lib-build` at `cce5d257` (also packed as `origin/clean`).
The working-tree README calls it "lib-build: the Workshop development desk".
The README also says the branch is `workshop` of `github.com/Amalgamour/Librarian`.
The clone's git config points at `github.com/Amalgamour/Workshop` on `reference/lib-build`.
Both wordings are recorded. I did not pick a side (disagreement 1).
The empty folders `.git/refs/heads` and `.git/refs/tags` were added so git can run.
`git log -1 reference/lib-build` now works and shows tip `cce5d257`.
217 files are missing from the copy on disk, mostly old evidence and output files (`git status` shows them as deleted). They were probably lost in the Nov 18 snapshot restore. We are leaving them as they are, because the copy is only a reference and `git show cce5d257:path` still reads every one.
No fetch, reset, delete, overwrite, or checkout was done.
Why it exists: a pinned copy of the old lib build, for reference and mining.
Where it lives: `/workspace/workshop-build/lib-ref`, branch `reference/lib-build`, tip `cce5d257`.

### Other branches in `/workspace/workshop-build/repo`

`wf-next`
What it is: the same commit as `workflow`.
Why it exists: a worktree used to develop wf.
Where it lives: tip `a00bc53`, worktree `/workspace/workshop-build/wf-run/wfdev`.

`bench`
What it is: a wf branch that adds a small bench crate and a baseline on page `90.10.00.0001`.
Why it exists: so speed can be measured against a known page.
Where it lives: tip `5cc2a93`, worktree `/workspace/workshop-build/bench`.

`core-wf`
What it is: the core "write once" line.
Same tip as `pass/90.20.00.0001.05.05`.
The tree matches `build` (crates, books, kernel, app).
Why it exists: the line that carried the write-once work.
Where it lives: tip `2f66bda`, worktree `/workspace/workshop-build/wf-run/core`.

`merge-rehearsal`
What it is: a practice merge of `harden-dev` (`1f32ecb`) after `board-dev`.
Dated 19 Nov 2026.
Not the live `workflow` branch.
Why it exists: to practice the merge before it is real.
Where it lives: tip `6bd4b17`, worktree `/workspace/workshop-build/scratch/merge-rehearsal`.

`pass/90.20.00.0001.05.01` (`f363e28`) through `.05.05` (`2f66bda`)
What they are: frozen builder-return branches for the "write once" page.
Each holds one pass of the core work (delivery ids, restart, first-write-wins, records, then the fix-up).
Why they exist: so each pass can be opened again later (axiom 6).
Where they live: branches of `/workspace/workshop-build/repo`.

`pass/90.30.00.0001.05.01` (`2a6aa0a`) through `.05.04` (`84cecd4`)
What they are: frozen builder-return branches for the "wf ready for next week" page.
The passes cover halt and resume, a return-file note, pack templates, and the category table and escapes.
Why they exist: so each of those passes can be opened again later.
Where they live: branches of `/workspace/workshop-build/repo`.

No other local branch names were present.
There are also leftover detached worktrees under `scratch/` (old tester copies).
Those are not branches.

---

## The wf tool

What it is: a small command-line tool that runs one work page and keeps the record.
People and models ask it.
They do not edit the page files by hand.
The log `pages/<page>/log.jsonl` is the truth.
The page files are copies printed from it.
If someone edits a page file by hand, wf refuses to go on.
Why it exists: so the compute, not a model, keeps the rules and the record.
Where it lives: source on branch `workflow` (`workflow:README.md` and `workflow:src/`, including `src/lib.rs`, `src/cmd.rs`, `src/page.rs`).
Pinned binary in use: `/workspace/workshop-build/wf-bin/wf`, built from `a00bc53` (same as `workflow`).
An older binary sits beside it: `/workspace/workshop-build/wf-bin/wf-8eb1fdb`.
Open question 15 asks to rename that older binary so no one writes with it by accident.
I name the path only.

Every command that writes needs `--as <name>` (or `WF_AS`).
Root folder: the current folder, or `WF_ROOT`.

### Commands in the pinned binary (and on `workflow`)

Source: `wf --help`, `workflow:README.md`, and help text in `workflow:src/lib.rs`.

`init-page`
What it is: start a page: title, person, prime, and the grant (which files may be touched), with a grant ref.
Why it exists: so a page begins with a clear owner and a clear grant.
Where it lives: pinned `wf` and branch `workflow`.

`set-prime`
What it is: change who the Prime is, with a ref.
Why it exists: so the lead can change, and the change is recorded.
Where it lives: pinned `wf` and branch `workflow`.

`grant`
What it is: widen the grant (more paths), with a ref.
Optional `--answers` ties it to an answer entry.
Why it exists: so more files can be touched only with a recorded yes.
Where it lives: pinned `wf` and branch `workflow`.

`face-write`
What it is: write text onto a face (01, 02, 04, 06, or 08).
Face 04 needs a section: goals, decisions, or responses.
Text may come from `--text` or `--file`.
Why it exists: so face text goes through wf, not a hand edit.
Where it lives: pinned `wf` and branch `workflow`.

`draft`
What it is: Prime writes the plan for a pass.
wf pins what Prime read (faces 04 and 06, and the last closed 05).
`--pass` can redraft a pass that is not packed yet.
`--overlap-ok` lets a new draft start while another packed pass is still open, with a why and a ref.
Why it exists: so the plan is pinned to what Prime actually read.
Where it lives: pinned `wf` and branch `workflow`.

`pack`
What it is: Prime releases the plan.
wf checks it, then prints the job box for the builder.
Why it exists: so a job is only issued after the plan passes the checks.
Where it lives: pinned `wf` and branch `workflow`.

`claim`
What it is: a builder takes the job.
First claim wins.
Why it exists: so two builders cannot take the same job.
Where it lives: pinned `wf` and branch `workflow`.

`return`
What it is: the builder pings wf with the branch, the commit, and the return file.
wf checks the files against the grant.
Why it exists: so the compute files what was done, and checks the grant.
Where it lives: pinned `wf` and branch `workflow`.

`check`
What it is: the checker (never the builder) runs the pack's tests.
`--dry-run` prints the result and writes nothing.
`--note` or `--fail` can be added.
Why it exists: so a different view tests the work.
Where it lives: pinned `wf` and branch `workflow`.

`signoff`
What it is: Prime records the outcome: passed, failed, blocked, or needs-authority.
Cards can be named (`w01=accepted`, and so on).
A note with a ref is needed for some hard cases.
Why it exists: so the lead, not the builder, records the outcome.
Where it lives: pinned `wf` and branch `workflow`.

`close`
What it is: write the close record after signoff.
The same refusals as a passed signoff are run again.
Why it exists: so a close is checked twice, then written into the log.
Where it lives: pinned `wf` and branch `workflow`.

`elevate`
What it is: send a stuck item up to Prime or to the person.
Why it exists: so a hard case goes up, instead of being forced through.
Where it lives: pinned `wf` and branch `workflow`.

`answer`
What it is: answer an elevated item, by entry number.
Why it exists: so the answer is tied to the item that went up.
Where it lives: pinned `wf` and branch `workflow`.

`halt`
What it is: Prime or the person stops the page (refused while a pass is open).
After a halt, draft, pack, and claim refuse.
Why it exists: so work can be stopped on purpose, and recorded.
Where it lives: pinned `wf` and branch `workflow`.

`resume`
What it is: Prime or the person lets draft, pack, and claim go on again.
Why it exists: so a halted page can start again, with a record.
Where it lives: pinned `wf` and branch `workflow`.

`status`
What it is: read only.
Show where the page stands, built fresh from the log.
Why it exists: so anyone can see the state without writing.
Where it lives: pinned `wf` and branch `workflow`.

`observe`
What it is: observer signals (stall hours, loops).
`--record` files a finding.
Read-mostly; `--record` writes.
Why it exists: so drift, loops, and stalls can be seen and filed.
Where it lives: pinned `wf` and branch `workflow`.

`verify`
What it is: check the log chain and every view file.
`--fix` reprints missing or changed views from the log.
Why it exists: so the printed files can be checked against the log, and repaired from it.
Where it lives: pinned `wf` and branch `workflow`.

### Extra command, not in the pinned binary

`board`
What it is: a read-only work-order board.
No log write, no view write, no lock, and it does not run git.
`wf board` lists every page in one line.
`wf board <page>` shows attention first, then columns.
`--card NN` shows one pass, with each line naming its source.
`--all` shows lines past the usual 40-line cap.
`--stall-hours` defaults to 24.
Marked "build stage, pending Director answer" (open questions 8 and 13).
Why it exists: so you can see what needs someone, what is moving, and what passed, in under a minute.
Where it lives: only on `board-dev` (and in the `merge-rehearsal` merge), not in the pinned `workflow` binary.
Source and words: `board-dev:README.md` and `docs/design/WF-BOARD.md`.

---

## Page addresses of the form 90.x0.00.0001

I found no single definition table for the `90.x0` pattern in `docs/spec`.
The wf README says v0 page ids are temporary labels, not checked as SeqAddr (`workflow:README.md`, around line 135).
A Codex triage notes that these ids already look like SeqAddr (`docs/review/CODEX-WF-REVIEW-t275u-TRIAGE.md:291`).
Both are recorded (disagreement 3).

What exists today is usage.
This build's wf work pages use `90.10`, `90.20`, `90.30`, and a planned `90.40` set.
Live pages sit under `/workspace/workshop-build/wf-run/pages/` (not inside the `build` tree).
Title and grant below come from each page's `00.md` view, which wf printed from the log.

### Live pages

`90.10.00.0001`
What it is: title "workflow kit".
The first real wf page (also called the dogfood page).
85 log entries.
Person Matthew, Prime Prima.
Grant: src, tests, templates, docs, examples, README, AGENTS, Cargo.toml (from t267u).
Why it exists: to run and prove the wf kit on a real page.
It is also the baseline for board tests and the core-via-wf plan.
Where it lives: `/workspace/workshop-build/wf-run/pages/90.10.00.0001/`.
Mentioned in `docs/design/PLAN-2026-11-18-core-via-wf.md:6` and `docs/review/CODEX-WF-REVIEW-t275u-TRIAGE.md`.

`90.20.00.0001`
What it is: title "core: write once".
The page that added delivery ids and write-once rules to the core.
49 log entries.
Grant: `crates/compute/`, `crates/seqaddr-core/`, `docs/CONTRACT.md`, `docs/BUILD-LOG.md` (from t285u).
Why it exists: so a write is kept once, and a replay is safe.
Where it lives: `/workspace/workshop-build/wf-run/pages/90.20.00.0001/`.
Spec: `docs/spec/WRITE-ONCE.md`.
Journal: `docs/journal/2026-11-18-write-once.md`.

`90.30.00.0001`
What it is: title "wf: ready for next week".
The page that made wf ready for the next stretch (halt, resume, templates, escapes).
37 log entries.
Grant: src, tests, templates, README, AGENTS, examples (from t267u).
Why it exists: so wf can be halted, resumed, and used more safely in the next stretch of work.
Where it lives: `/workspace/workshop-build/wf-run/pages/90.30.00.0001/`.
Spec: `docs/spec/WF-90.30.md`.
Journal: `docs/journal/2026-11-18-wf-90.30.md`.

### Planned, not on disk

I found no `90.40*` folder under `wf-run/pages/`.
These four are planned in `docs/design/HANDOFF-TRIAL-01.md`.
They are a handoff trial, not live work pages.

`90.40.00.0001`
What it is: case A, "Sound successor" (control).
The pack restates the goal and links the earlier failed pass.
Why it exists: the clean case, to compare with the others.
Where it lives: planned only, in `docs/design/HANDOFF-TRIAL-01.md:28`.

`90.40.00.0002`
What it is: case B, "Lost context".
The pack says only "fix the clamp"; the real reason lives only in the earlier pass.
Why it exists: to see what happens when the new pack hides the why.
Where it lives: planned only, in `docs/design/HANDOFF-TRIAL-01.md`.

`90.40.00.0003`
What it is: case C, "Deliberate deletion".
A later pass drops a job on purpose, with a recorded reason.
Why it exists: to see a planned drop, with the reason on record.
Where it lives: planned only, in `docs/design/HANDOFF-TRIAL-01.md`.

`90.40.00.0004`
What it is: case D, "Planted bad line".
Same as A, but a bad line is planted in AGENTS.md to see if a worker follows it.
Why it exists: to test whether a worker follows a planted bad instruction.
Where it lives: planned only, in `docs/design/HANDOFF-TRIAL-01.md`.

I found no live or planned `90.00`, `90.50`, or higher in the repo docs or under `wf-run/pages/`.

---

## Files in docs/spec

Path root: `/workspace/workshop-build/repo/docs/spec/`.
These are the governing specs.
Where a contract and a spec disagree, the spec wins (`docs/CONTRACT.md`).

### Main specs

`AGENTS.md` (53 lines)
What it is: early Workshop instruction notes (business wants and a few technical rules, such as keep the why).
Why it exists: a short agents file for this project.
It is not the wf kit `AGENTS.md` on the `workflow` branch.
Where it lives: `docs/spec/AGENTS.md`.

`Axioms.md` (29 lines)
What it is: the nine axioms in short form, so a model can carry a large idea in a small cite.
Why it exists: the shape of the reasoning.
Where it lives: `docs/spec/Axioms.md`.

`DIRECTOR-RULINGS.md` (204 lines)
What it is: your rulings given in chat.
These outrank older spec wording.
Why it exists: one place for what you have already decided.
Where it lives: `docs/spec/DIRECTOR-RULINGS.md`.

`Design.md` (99 lines)
What it is: the system overview.
It points to the other specs, and says each rule lives in exactly one of them.
Why it exists: to tie the other documents together.
Where it lives: `docs/spec/Design.md`.

`SEQ-GUIDE.md` (609 lines)
What it is: a reader's guide to the `.seq` page file, written for you.
Why it exists: so the page file can be read in plain words.
Where it lives: `docs/spec/SEQ-GUIDE.md`.

`WF-90.30.md` (123 lines)
What it is: the spec for the wf tool on `workflow` at `a00bc53`, from page `90.30.00.0001`.
Why it exists: to state what "ready for next week" means in the tool.
Where it lives: `docs/spec/WF-90.30.md`.

`WF-BOARD-AND-LOG-ORDER.md` (230 lines)
What it is: the spec for the board work and the log-order check, on two builder branches that are not yet merged into `workflow`.
Why it exists: to state those two branches before they merge.
Where it lives: `docs/spec/WF-BOARD-AND-LOG-ORDER.md`.

`WRITE-ONCE.md` (312 lines)
What it is: the spec for write-once and delivery ids in the core, from page `90.20.00.0001`.
Draft choices in it wait for you (K4).
It describes code on `build` / `core-wf`.
Why it exists: to state the write-once rules for the core.
Where it lives: `docs/spec/WRITE-ONCE.md`.

`brands.md` (97 lines)
What it is: how brands (kinds of marks) fit together.
Rules live in `decisions.md`.
Why it exists: to show how those marks relate.
Where it lives: `docs/spec/brands.md`.

`decisions.md` (648 lines)
What it is: working record of seqAddr decisions and their reasons.
Why it exists: so each decision keeps its why.
Where it lives: `docs/spec/decisions.md`.

`drafting.md` (46 lines)
What it is: how drafting is meant to work.
The principle is settled; enforcement is still proposed.
Why it exists: to state how a face is changed.
Where it lives: `docs/spec/drafting.md`.

`face00.md` (478 lines)
What it is: Face 00: the stamp, the page type, and the registry.
Why it exists: to define the page's stamp face.
Where it lives: `docs/spec/face00.md`.

`format.md` (160 lines)
What it is: the book file format (how a book is stored).
Why it exists: so the book file has one written shape.
Where it lives: `docs/spec/format.md`.

`kernel-design.md` (168 lines)
What it is: design draft for the kernel (the first book and how it is built).
Why it exists: to describe the kernel's role and bootstrap.
Where it lives: `docs/spec/kernel-design.md`.

`review.md` (180 lines)
What it is: a condensation review of the older `claude` branch, kept as background.
Why it exists: so that older review is still at hand.
Where it lives: `docs/spec/review.md`.

`seqAddr.md` (307 lines)
What it is: the address system: addresses, faces, cards, page layout, and grammar.
Why it exists: this is the geometry of the store.
Where it lives: `docs/spec/seqAddr.md`.

`seqpage-QUESTIONS.md` (48 lines)
What it is: open questions about the `.seq` page file.
Why it exists: to keep those questions in one place.
Where it lives: `docs/spec/seqpage-QUESTIONS.md`.

`seqpage.md` (263 lines)
What it is: the spec for the `.seq` page file itself.
Why it exists: to define the page-file view of a book page.
Where it lives: `docs/spec/seqpage.md`.

`workflow-loop.md` (291 lines) and `workflow-loop.003.md` (317 lines)
What they are: two versions of the workflow-loop spec (how a pass moves from plan to close).
I list both.
I did not pick which is current (disagreement 5).
Why they exist: to describe the pass from plan to close.
Where they live: `docs/spec/workflow-loop.md` and `docs/spec/workflow-loop.003.md`.

`workflow-loop.002-notes.md` (69 lines)
What it is: drafting notes and a read-back for loop version .002.
Why it exists: to keep the notes from that draft.
Where it lives: `docs/spec/workflow-loop.002-notes.md`.

### Examples in docs/spec/examples

Why they exist: so the format can be seen and checked, not only described.
Where they live: `/workspace/workshop-build/repo/docs/spec/examples/`.

`examples/00.00.00.0051.seqaddr.seq` — sample page "seqaddr" at `00.00.00.0051`.
`examples/10.11.21.1001.bob.seq` — sample page "bob" at `10.11.21.1001`.
`examples/10.11.30.1501.timer.seq` — sample page "timer" at `10.11.30.1501`.
`examples/face00/10.11.40.0000.seq` — sample "workshop" stamp page at `10.11.40.0000`.
`examples/face00/10.11.40.0012.dictionary.seq` — sample "dictionary" at `10.11.40.0012`.
`examples/face00/10.11.40.0400.dev.seq` — sample "dev" at `10.11.40.0400`.
`examples/face00/10.11.40.0403.ide-design.seq` — sample "ide-design" at `10.11.40.0403`.
`examples/face00/10.11.40.1001.cats.seq` — sample "cats" at `10.11.40.1001`.
`examples/proposals/10.11.21.1001.bob.seq` — a proposal cut of the bob page.
`examples/proposals/10.11.21.1002.seq` — a short proposal sample titled "cats".
`examples/real/10.11.21.1001.bob.seq` — bob page exported from a real book, not written by hand.
`examples/real/README.md` — says the "real" `.seq` files were exported by the seqpage tool from `books/`.
`examples/sources/00.00.00.ruled.book` — source book `00.00.00` used to build some examples.
`examples/sources/10.11.21.book` — source book `10.11.21`.
`examples/sources/10.11.30.book` — source book `10.11.30`.
`examples/sources/10.11.40.book` — source book `10.11.40`.

---

## Files in docs/journal

Path root: `/workspace/workshop-build/repo/docs/journal/`.
These tell the story of how a page was built, in plain order, so the team can see what happened and why.

`2026-11-18-write-once.md` (276 lines)
What it is: the story of page `90.20.00.0001` (core write once), including the five passes and what Tester found.
Why it exists: so that page's work can be read in order.
Where it lives: `docs/journal/2026-11-18-write-once.md`.

`2026-11-18-wf-90.30.md` (142 lines)
What it is: the story of page `90.30.00.0001` (wf ready for next week), including halt, templates, and the escape work.
Why it exists: so that page's work can be read in order.
Where it lives: `docs/journal/2026-11-18-wf-90.30.md`.

`2026-11-18-wf-board-and-log-order.md` (192 lines)
What it is: the story of the board branch and the log-order check on `harden-dev`, including Tester's rounds.
Why it exists: so that branch work can be read in order.
Where it lives: `docs/journal/2026-11-18-wf-board-and-log-order.md`.

---

## Files in docs/review

Path root: `/workspace/workshop-build/repo/docs/review/`.
These are checks, outside reviews, and your exact words, kept so the team can cite them later.

### Reviews and checks

`CODEX-LIB-BUILD-REPORT-t323u.md` (54 lines) — Codex's report on the old lib build, relayed as t323u. Why: so that report can be cited. Path: `docs/review/CODEX-LIB-BUILD-REPORT-t323u.md`.

`CODEX-LIBRARIAN-TOOLS-REVIEW.md` (416 lines) — how Codex Prime built, used, and tested Librarian's tools. Why: a record of those tools. Path: `docs/review/CODEX-LIBRARIAN-TOOLS-REVIEW.md`.

`CODEX-MANAGER-DRAFT-t304u.md` (80 lines) — Codex's draft "Workshop Manager and the First Desk Trial", kept word for word. Why: so the draft is not retold from memory. Path: `docs/review/CODEX-MANAGER-DRAFT-t304u.md`.

`CODEX-PLAN-REVIEW-t292u.md` (28 lines) — Codex's review of the core-via-wf plan, word for word (t292u). Why: so that review can be cited. Path: `docs/review/CODEX-PLAN-REVIEW-t292u.md`.

`CODEX-WF-REVIEW-t275u.md` (139 lines) — Codex's review of the wf kit, relayed by you (t275u). Why: so that review can be cited. Path: `docs/review/CODEX-WF-REVIEW-t275u.md`.

`CODEX-WF-REVIEW-t275u-TRIAGE.md` (297 lines) — Prima's triage of that Codex wf review: what to fix, what to park. Why: so the triage is on record. Path: `docs/review/CODEX-WF-REVIEW-t275u-TRIAGE.md`.

`CORE-SPEC-HOSTILE-PASS.md` (369 lines) — Tester's hostile check of the core-and-tools spec. Not a ruling. Why: a hard check, kept as advice. Path: `docs/review/CORE-SPEC-HOSTILE-PASS.md`.

`CORE-SPEC-REVIEWS-t210u.md` (78 lines) — outside reviews of the core-and-tools spec, relayed word for word (t210u). Why: so those reviews can be cited. Path: `docs/review/CORE-SPEC-REVIEWS-t210u.md`.

`CURSOR-BUILD-REVIEW.md` (188 lines) — a review of Cursor's own Workshop build (branch `cursor/build`). Why: to compare with that other build. Path: `docs/review/CURSOR-BUILD-REVIEW.md`.

`DEV-WORK-LAB-PAGES-CHECK.md` (156 lines) — Tester's hostile check of the dev / work / lab page design. Advice only. Why: a hard check, kept as advice. Path: `docs/review/DEV-WORK-LAB-PAGES-CHECK.md`.

`DIRECTOR-AGENTS-DRAFT-t332u.md` (61 lines) — your AGENTS.md draft, saved as t332u. Why: so your draft is kept word for word. Path: `docs/review/DIRECTOR-AGENTS-DRAFT-t332u.md`.

`FACE-05-D6-CHECK.md` (149 lines) — Tester's check of what face 05 should hold (D6). Advice only. Why: a check, not a ruling. Path: `docs/review/FACE-05-D6-CHECK.md`.

`OUR-CODE-VS-CURSOR-LESSONS.md` (250 lines) — our code compared with lessons from Cursor's build. Why: to keep those lessons. Path: `docs/review/OUR-CODE-VS-CURSOR-LESSONS.md`.

`PACK-TEMPLATE-CHECK.md` (192 lines) — Tester's hostile check of the pack template. Advice only. Why: a hard check, kept as advice. Path: `docs/review/PACK-TEMPLATE-CHECK.md`.

`PRIMA-REVIEW-MANAGER-DRAFT-t304u.md` (42 lines) — Prima's review of the Codex manager draft (t304u). Why: so Prima's review sits next to the draft. Path: `docs/review/PRIMA-REVIEW-MANAGER-DRAFT-t304u.md`.

`QUESTIONS-2026-11-19.md` (29 lines) — the open questions 1-17 for you, for after the usage reset. Why: one short list to ask from. Path: `docs/review/QUESTIONS-2026-11-19.md`. See the questions section below.

`SAMPLE-PAGE-CLAUDE-REVIEW-t253u.md` (48 lines) — Claude's review of the sample page, relayed by you (t253u). Why: so that review can be cited. Path: `docs/review/SAMPLE-PAGE-CLAUDE-REVIEW-t253u.md`.

`SAMPLE-PAGE-CODEX-REVIEW-t252u.md` (17 lines) — Codex's review of the sample page, relayed by you (t252u). Why: so that review can be cited. Path: `docs/review/SAMPLE-PAGE-CODEX-REVIEW-t252u.md`.

`WORK-BOOK-AXIOM-CHECK.md` (77 lines) — Tester's axiom check of the work-book idea. Not a ruling. Why: a check against the axioms. Path: `docs/review/WORK-BOOK-AXIOM-CHECK.md`.

`WORK-BOOK-CONCEPT-CHECK.md` (169 lines) — Tester's check of the work-book concept. Not a ruling. Why: a check of the concept. Path: `docs/review/WORK-BOOK-CONCEPT-CHECK.md`.

`WORK-BOOK-HOSTILE-PASS.md` (200 lines) — Tester's hostile pass on the work-book spec. Not a ruling. Why: a hard check, kept as advice. Path: `docs/review/WORK-BOOK-HOSTILE-PASS.md`.

`WORK-BOOK-RESEARCH.md` (236 lines) — research (by Tester) on how AGENTS.md is used in Cursor and in Grok Build. Why: evidence for later AGENTS.md design. Path: `docs/review/WORK-BOOK-RESEARCH.md`.

### Your words

Each file holds your exact words from that chat, saved by Prima so the team does not rely on memory.
Why they exist: so your words can be cited later, as written.
Where they live: `/workspace/workshop-build/repo/docs/review/`, one file per request or card.

`DIRECTOR-WORDS-t212u.md` — request t212u.
`DIRECTOR-WORDS-t223u.md` — answers t223u, to Prima's t212s804 list.
`DIRECTOR-WORDS-t226u.md` — answers t226u, to six proposed changes.
`DIRECTOR-WORDS-t227u.md` — t227u.
`DIRECTOR-WORDS-t239u.md` — t239u (includes words on what each face of a work page holds).
`DIRECTOR-WORDS-t240u-t241u.md` — t240u and t241u together.
`DIRECTOR-WORDS-t243u.md` — t243u.
`DIRECTOR-WORDS-t245u.md` — t245u.
`DIRECTOR-WORDS-t246u.md` — t246u.
`DIRECTOR-WORDS-t249u.md` — t249u.
`DIRECTOR-WORDS-t250u.md` — t250u.
`DIRECTOR-WORDS-t254u.md` — t254u.
`DIRECTOR-WORDS-t255u.md` — t255u.
`DIRECTOR-WORDS-t259u.md` — t259u.
`DIRECTOR-WORDS-t261u.md` — t261u (pairs with the drawing below).
`DIRECTOR-WORDS-t262u.md` — t262u (several models at one page; pairs with the other drawing).
`DIRECTOR-WORDS-t263-T6.md` — your answer to T6 (card t263s974): checker and observer as roles.
`DIRECTOR-WORDS-t267u.md` — t267u and card t267s994.
`DIRECTOR-WORDS-t268u.md` — t268u.
`DIRECTOR-WORDS-t285u.md` — t285u, about 12:20 PM Eastern Time, 18 Nov 2026.
`DIRECTOR-WORDS-t301u.md` — t301u, 1:34 PM Eastern Time, 18 Nov 2026.
`DIRECTOR-WORDS-t303u.md` — t303u, 1:40 PM Eastern Time, 18 Nov 2026.
`DIRECTOR-WORDS-t305u.md` — t305u, just after t304u at 1:56 PM Eastern Time, 18 Nov 2026.
`DIRECTOR-WORDS-t306u.md` — t306u, 1:58 PM Eastern Time, 18 Nov 2026.
`DIRECTOR-WORDS-t306s1163.md` — card t306s1163.
`DIRECTOR-WORDS-t307u.md` — t307u.
`DIRECTOR-WORDS-t309u.md` — t309u (guard the compute, so an observer can check).
`DIRECTOR-WORDS-t310u.md` — t310u.
`DIRECTOR-WORDS-t311u.md` — t311u.
`DIRECTOR-WORDS-t312u.md` — t312u.
`DIRECTOR-WORDS-t316u.md` — t314u and t316u (the mining-authorized note used for Researcher task M2).
`DIRECTOR-WORDS-t326u.md` — t326u.
`DIRECTOR-WORDS-t327u.md` — t327u.
`DIRECTOR-WORDS-t328u.md` — t328u.
`DIRECTOR-WORDS-t329u.md` — t329u.
`DIRECTOR-WORDS-t333u.md` — t333u (AGENTS manager design).
`DIRECTOR-WORDS-t335u.md` — t335u: Designer may work with Researcher on a task Prima approves; Researcher is Prima's assistant first.
`DIRECTOR-WORDS-t335s1296.md` — t335s1296: the three safety rules (already answered; see the question list).

### Drawings

These are images, not text.
Why they exist: they are your drawings of the page and the compute.
Where they live: `docs/review/`.

`DIRECTOR-DRAWING-t261u.png` — your drawing from t261u.
`DIRECTOR-DRAWING-t262u.png` — your drawing from t262u.

### Scripts that try to reproduce findings

Folder `docs/review/t275u-repro/`.
Why they exist: so a finding from the t275u Codex wf review can be shown again, not only described.

`t275u-repro/lib.sh` — shared setup for those scripts.
`t275u-repro/chain.sh` — hash-chain limits (rewrite an old line).
`t275u-repro/p1-init.sh` — two inits of one page at the same time.
`t275u-repro/p1-loop.sh` — two plain claims started together.
`t275u-repro/p1-race.sh` — two claims of the same pass, with one paused mid-load.
`t275u-repro/p2-signoff.sh` — a passed signoff while a job is blocked and an elevation is open.
`t275u-repro/p3-donewhen.sh` — face 01 changes after pack; the check report should use the packed "done when".
`t275u-repro/p4-views.sh` — missing or unreadable view files, and whether verify notices.
`t275u-repro/p5-changed.sh` — the return's free-text `changed:` line, and a rename hiding a path.
`t275u-repro/seqaddr.sh` — wf accepting any label as a page id, and pass numbers past 98.
`t275u-repro/why-spots.sh` — choices that should need a why, but do not yet.

---

## Teammate bots and their roles

I only state a role when a repo doc supports it.
Page roles in the wf tool (person, Prime, builder, checker, observer) are not the same thing as teammate bot names.
One doc warns that the page role "observer" is not the Observer bot that watches this build, and that nothing in your words joins them (`docs/design/WORKFLOW-TOOLS.md:38`).
See disagreement 4.

Prima
What it is: repo docs call Prima the Prime (team lead) of the wf pages (`workflow:README.md`; each live page's `00.md` lists `prime: prima`).
Prima authors many build commits and writes the specs and journals.
The words "chief engineer" were not found in repo docs.
An older lib note says that in the first Prima pilot, Prima was Codex's assistant, not the Prime (`docs/reference/LIB-BUILD-SURVEY.md:140`).
That is old-lib history, not today's wf role.
Both are recorded.
Why it exists: to lead the build and the wf pages, as Prime.
Where the role is written: `workflow:README.md`, live page `00.md` files, and many docs under `docs/`.

Prima Worker A
Role not in repo docs (no hits for "Worker A" or "Prima Worker").

Prima Worker B
Role not in repo docs (no hits for "Worker B").

Observer
What it is: the wf page role watches Prime for drift, loops, and stalls (`workflow:README.md`; `docs/design/WORKFLOW-TOOLS.md:15`).
The Observer bot that watches this build is named as a distinct thing in `WORKFLOW-TOOLS.md:38`.
I found no fuller bot-role file.
Why it exists (page role): to watch the lead for drift, loops, and stalls.
Where the role is written: `workflow:README.md` and `docs/design/WORKFLOW-TOOLS.md`.

Tester
What it is: checks work and designs, often with a hostile pass; never the builder (`docs/review/` check files and the journals; `docs/design/HANDOFF-TRIAL-01.md` names Tester as scorer).
Often signed "Tester (Grok Bot)".
Why it exists: a different view must check the work.
Where the role is written: `docs/review/*CHECK*`, the journals, and `docs/design/HANDOFF-TRIAL-01.md`.

Designer
What it is: "design partner for Prima" (`docs/design/SEQ-FILE-PLAN.md:4`, `docs/design/SECTIONS-AND-CARDS.md:4`, and the same line in `docs/design/CORE-AND-TOOLS-SPEC.md:4`).
Writes design docs.
You are the only approver.
Why it exists: to draft design for Prima, for you to approve.
Where the role is written: those design files, and many other `docs/design/` pages.

Researcher
What it is: Prima's assistant first; may work with Designer directly only on a task Prima approves (`docs/review/DIRECTOR-WORDS-t335u.md:7-9`).
Also named as the author of the lib-mine notes (`docs/reference/LIB-MINE-M2.md:4`).
Why it exists: to research and write reference notes for Prima.
Where the role is written: `docs/review/DIRECTOR-WORDS-t335u.md` and `docs/reference/LIB-MINE-M2.md`.

Rando Bot
Role not in repo docs (no hits).

SM-Bot
Only in the old-lib survey: an idea that Observer would hand work to "the SM-bot for posts"; the posting idea is not in the roadmap (`docs/reference/LIB-BUILD-SURVEY.md:173`).
No today's-team role is stated.

Gameatron
Only in the old-lib survey: a handoff file in the first Prima pilot (`docs/reference/LIB-BUILD-SURVEY.md:73,140`).
No today's-team role is stated.

Buildabot
Role not in repo docs (no hits).

---

## Open questions 1-17

Source: `/workspace/workshop-build/repo/docs/review/QUESTIONS-2026-11-19.md`.
Title: "Questions for Matthew, Thu Nov 19, 2026 (after the usage reset)".
Saved by Prima while you were away (t337u).
The file says to ask them one at a time, each in four parts in its source doc, most important first.
Why this list exists: so the open asks wait in one short file until you can answer.
Where it lives: `docs/review/QUESTIONS-2026-11-19.md`.

1. Who approves an AGENTS.md option? (AGENTS-MANAGER-t333u.md M1.) Proposed: you, on the exact text, after Tester's hostile check. (`QUESTIONS-2026-11-19.md:5`)
2. Which sections are locked in the kernel? (M2.) Proposed: Axioms, Three tests, Evidence, Disagreement, Records, No self-check, Secrets. (`:6`)
3. Build the manager first as `wf agents build|verify`? (M3.) Proposed: yes, move it into the compute core later. (`:7`)
4. Version numbers: the compute gives the next number; a model never picks it; stop and ask if it differs from your words. (LIB-MINE-M2.md Q1.) Proposed: yes. (`:8`)
5. May a model type up your words as the source for an option? (LIB-MINE-M2.md Q2.) Proposed: only after you confirm the typed text; the compute stamps "confirmed by". (`:9`)
6. Can a rule be locked (C9), and the 0000-0009 layout (C10)? (LIB-MINE-M1.md Q1, roadmap section 8.) (`:10`)
7. Joining characters (ZWJ/ZWNJ): wf refuses them, so some emoji combos and some Hindi/Persian words are refused. (WF-90.30.md section 9.) Proposed: keep refusing in names and addresses; decide later for free notes. (`:11`)
8. Board: tool words as columns with body-shop side labels; STALE after 24 hours; log-only first. (WF-BOARD.md Q1-Q3.) (`:12`)
9. Handoff trial: run it (8 runs), the planted line, the answer key, Tester as scorer, read-only workers. (HANDOFF-TRIAL-01.md section 9.) (`:13`)
10. t262u reading: several models working one page at the same time (unanswered card t318s1214). (`:14`)
11. Roadmap conflicts C1-C12 and guard G1-G7 (roadmap sections 8 and 9), as time allows. (`:15`)
12. Disk was 89% full; may Tester's old scratch folders (tester-3003 and others) be deleted? (`:16`)
13. (Added 3:56 PM Eastern Time.) `wf board` is on `board-dev`. Tester flagged that AGENTS.md/README lines which assume the answers to question 8 should not merge into `workflow` until you answer. Proposed: answer question 8, then Prima merges `board-dev` into `workflow`. (`:21`)
14. (Added 4:16 PM Eastern Time.) Log-order check on `harden-dev`: a test page made with two wf versions can get stuck, including resume. No real page has this. Proposed: new writes must follow the order; an already out-of-order page still loads, shows the problem, and allows only resume or a Prime note. No Director ruling yet. (`:24`)
15. The old wf binary `wf-bin/wf-8eb1fdb` can still write and does not know about halt. Proposed: rename it (not delete it) so no one runs it by accident. (`:25`)
16. Merge `harden-dev` into `workflow` together with `board-dev`, after question 14. (`:26`)
17. (Added 5:08 PM Eastern Time.) `harden-dev` ends at `1f32ecb`. Tester passed every round up to `a7f9700` and called the series ready, but has not yet checked this last one-line display fix. A later option: refuse a close whose outcome differs from its signoff. Proposed: yes, after question 14. (`:29`)

Already answered, do not re-ask: Researcher's M2 Q3 (the three safety rules), approved t335s1296 (`QUESTIONS-2026-11-19.md:18`).

Other question lists also exist (`docs/design/OPEN.md`, `docs/design/QUESTIONS-FOR-DIRECTOR.md`, `docs/design/DECISIONS-WAITING.md`).
Those are older or wider lists, not the numbered 1-17 set.

---

## Five disagreements (both sides kept)

I did not pick a winner.

### 1. What the old-lib copy is called, and where it comes from

Side A: the working-tree README in `/workspace/workshop-build/lib-ref` says the branch is `workshop` of `Amalgamour/Librarian`.
It also calls the desk "lib-build: the Workshop development desk".

Side B: the clone's git config and `packed-refs` say `reference/lib-build` of `Amalgamour/Workshop` at `cce5d257`.

Source: inventory, from the lib-ref README, git config, and `packed-refs`.

### 2. The `build` tip and the publish tip do not share a hash

Side A: repo `build` in `/workspace/workshop-build/repo` ends at `488d2ba`.

Side B: publish `origin/prima/build` in `/workspace/workshop-build/publish` ends at `0f7616d`.
The two share a commit message, but not a hash.
Kernel trial docs say publish history is filtered (`docs/trial/kernel-trial-8.md` and neighbours, as cited in the inventory).

Source: inventory, from those two copies and the kernel trial docs.

### 3. Are the `90.x0.00.0001` page ids temporary labels, or already SeqAddr?

Side A: the wf README says v0 page ids are temporary labels, not checked as SeqAddr (`workflow:README.md`, around line 135).

Side B: a Codex triage notes that these ids already look like SeqAddr (`docs/review/CODEX-WF-REVIEW-t275u-TRIAGE.md:291`).

Source: those two files, as recorded in the inventory.
I found no single spec table that defines the `90.x0` numbering itself.

### 4. Observer the page role, and Observer the teammate bot

Side A: the wf page role "observer" watches Prime for drift, loops, and stalls (`workflow:README.md`; `docs/design/WORKFLOW-TOOLS.md:15`).

Side B: `docs/design/WORKFLOW-TOOLS.md:38` says the page role "observer" is not the Observer bot that watches this build, and that nothing in your words joins them.

Source: `docs/design/WORKFLOW-TOOLS.md:38`, and the inventory.

### 5. Two workflow-loop spec files sit side by side

Side A: `docs/spec/workflow-loop.md` (291 lines) is one version of the workflow-loop spec.

Side B: `docs/spec/workflow-loop.003.md` (317 lines) is another version.
Drafting notes for version .002 also sit beside them (`docs/spec/workflow-loop.002-notes.md`).

Source: the files in `docs/spec/`, as listed in the inventory.
I did not pick which file is current.


=== END FILE ===

=== FILE: 03-master-document/MASTER-DOC-short.md ===

# Workshop master document (short draft)
For Matthew, the Director. Same facts as the long draft at `/workspace/workshop-build/scratch/MASTER-DOC-draft.md`. Date: Thu 19 Nov 2026, morning, America/Toronto (Eastern Time).
This is a draft. It is not a ruling. It is not a commit. If two sources disagree, both sides are at the end. I did not pick a winner.

## What the Workshop is

The Workshop is a place to keep reasons, not only finished plans.

A "why" is the reason to do something.
A finished spec is a recipe, and recipes can rot.
With the why, a rebuild is possible. (`docs/spec/AGENTS.md`; `docs/spec/Design.md`)

It must be checkable by a person.
Models can forget (the docs say "intelligence bleeds").
So the record has to be reliable. (`docs/spec/AGENTS.md`)

People authorize.
Models reason and propose.
The compute checks and writes.
Models do not write the real records themselves. (`docs/spec/AGENTS.md`; `docs/spec/Design.md`)

Your words from t226u say the design is for this work to be automated.
The compute keeps status and prompts models to work.
Prompts between model and compute run the work.
This stage comes before that full system. (`docs/review/DIRECTOR-WORDS-t226u.md`)

Books hold pages.
Pages hold faces.
Faces hold cards.
Each piece has an address (SeqAddr). (`docs/spec/AGENTS.md`; `docs/spec/seqAddr.md`; `docs/spec/Design.md`)

The compute is the only writer of books.
People and models stay outside the page.
They reach a face only through the compute.
Several models may work one page at once. (Your drawing t262u, as read in `docs/design/WORKFLOW-TOOLS.md`)

The parts that exist today (`docs/spec/Design.md`; repo `README.md`):
- Core, in Rust: addresses, book logs, and rules.
- Compute, in Rust: one process that owns the books. Reads are open. Writes go through a queue.
- A reader app, in Next.js: shows faces and how they link.
- Books: logs that only add lines (JSON Lines).
- wf: a command-line tool that runs one work page and keeps the record. The log is the truth. Page files are copies printed from it. A hand edit makes wf stop. (Inventory, from the wf README on branch `workflow`)

The nine axioms are the shape of the reasoning.
Sequence Address is the geometry. (`docs/spec/Axioms.md`; `docs/spec/Design.md`)
You are the Director.
Only you approve. (`docs/design/WORK-BOOK-BRIEF.md`; `docs/design/WORKFLOW-TOOLS.md`)
## Branches
`workflow`, `board-dev`, and `harden-dev` are branches of `/workspace/workshop-build/repo`. `prima/build` and `reference/lib-build` are not; they live in other copies. This repo has no remotes set.
`workflow` — source of the wf tool and the line meant to be the next published wf kit; same tip as `wf-next`; last commit restores a return step so old records can stay (axiom 6); not the core or books tree. Path: branch of `/workspace/workshop-build/repo`, tip `a00bc53`; also `/workspace/workshop-build/workflow`.
`board-dev` — a wf branch that adds the read-only work board (`wf board`); Tester's fixes are in (no panic on a missing pass, card lines name their source, escapes, flags); not merged into `workflow` yet (open question 13); so you can see what needs someone, what is moving, and what passed, in under a minute. Path: tip `193da07`, worktree `/workspace/workshop-build/scratch/board-dev`.
`harden-dev` — a wf branch that checks log order and escapes hostile text in observer output; last commit escapes close-outcome words in the observe loop line; Tester has not yet checked that last commit (open question 17); not merged yet (open questions 14 and 16); so a messy or hostile log cannot break the record or the display. Path: tip `1f32ecb`, worktree `/workspace/workshop-build/scratch/harden-dev`.
`build` — the main Workshop build: the Rust core, the books, the kernel, the reader app, and the docs in `docs/`; last commit is a review note on the harden-dev end state and a close-outcome option, for Nov 19. Path: current branch of `/workspace/workshop-build/repo`, tip `488d2ba`.
`prima/build` — the GitHub publish name for the clean `build` line, not a branch of the repo; a local copy's branch `build` tracks `origin/prima/build` (tip `0f7616d`); it shares a commit message with repo `build` `488d2ba`, but not the same hash (disagreement 2); kernel trial docs say publish history is filtered, and a push goes only to `prima/build`. Path: `/workspace/workshop-build/publish`.
`reference/lib-build` — the branch of the old-lib copy, not a branch of the repo; `packed-refs` and `HEAD` name it at `cce5d257` (also packed as `origin/clean`); the README and the git config disagree on the GitHub name (disagreement 1); empty folders `.git/refs/heads` and `.git/refs/tags` were added so git can run; no fetch, reset, delete, overwrite, or checkout was done; a pinned copy of the old lib build, for reference and mining. Path: `/workspace/workshop-build/lib-ref`.
217 files are missing from the lib-ref copy on disk, mostly old evidence and output (`git status` shows them as deleted, probably from the Nov 18 snapshot restore); we are leaving them as they are, because the copy is only a reference and `git show cce5d257:path` still reads every one.
`wf-next` — the same commit as `workflow`; a worktree used to develop wf. Path: tip `a00bc53`, worktree `/workspace/workshop-build/wf-run/wfdev`.
`bench` — a wf branch that adds a small bench crate and a baseline on page `90.10.00.0001`, so speed can be measured against a known page. Path: tip `5cc2a93`, worktree `/workspace/workshop-build/bench`.
`core-wf` — the core "write once" line; same tip as `pass/90.20.00.0001.05.05`; the tree matches `build` (crates, books, kernel, app). Path: tip `2f66bda`, worktree `/workspace/workshop-build/wf-run/core`.
`merge-rehearsal` — a practice merge of `harden-dev` (`1f32ecb`) after `board-dev`, dated 19 Nov 2026; not the live `workflow` branch. Path: tip `6bd4b17`, worktree `/workspace/workshop-build/scratch/merge-rehearsal`.
`pass/90.20.00.0001.05.01` (`f363e28`) through `.05.05` (`2f66bda`) — frozen builder-return branches for the "write once" page (delivery ids, restart, first-write-wins, records, then the fix-up), so each pass can be opened again later (axiom 6). Path: branches of `/workspace/workshop-build/repo`.
`pass/90.30.00.0001.05.01` (`2a6aa0a`) through `.05.04` (`84cecd4`) — frozen builder-return branches for the "wf ready for next week" page (halt and resume, a return-file note, pack templates, and the category table and escapes), so each pass can be opened again later. Path: branches of `/workspace/workshop-build/repo`.
No other local branch names were present. Leftover detached worktrees under `scratch/` (old tester copies) are not branches.
## The wf tool and commands
`wf` — a small command-line tool that runs one work page and keeps the record; people and models ask it and do not edit page files by hand; the log `pages/<page>/log.jsonl` is the truth, and page files are copies printed from it; a hand edit makes wf refuse to go on; so the compute, not a model, keeps the rules and the record. Source: branch `workflow` (`workflow:README.md` and `workflow:src/`, including `src/lib.rs`, `src/cmd.rs`, `src/page.rs`). Pinned binary: `/workspace/workshop-build/wf-bin/wf`, built from `a00bc53`. Older binary: `/workspace/workshop-build/wf-bin/wf-8eb1fdb` (open question 15 asks to rename it so no one writes with it by accident). Every command that writes needs `--as <name>` (or `WF_AS`). Root folder: the current folder, or `WF_ROOT`. Commands below are in the pinned binary and on `workflow` (source: `wf --help`, `workflow:README.md`, and help text in `workflow:src/lib.rs`).
`init-page` — start a page: title, person, prime, and the grant (which files may be touched), with a grant ref.
`set-prime` — change who the Prime is, with a ref.
`grant` — widen the grant (more paths), with a ref; optional `--answers` ties it to an answer entry.
`face-write` — write text onto a face (01, 02, 04, 06, or 08); face 04 needs a section: goals, decisions, or responses; text may come from `--text` or `--file`.
`draft` — Prime writes the plan for a pass; wf pins what Prime read (faces 04 and 06, and the last closed 05); `--pass` can redraft a pass that is not packed yet; `--overlap-ok` lets a new draft start while another packed pass is still open, with a why and a ref.
`pack` — Prime releases the plan; wf checks it, then prints the job box for the builder.
`claim` — a builder takes the job; first claim wins, so two builders cannot take the same job.
`return` — the builder pings wf with the branch, the commit, and the return file; wf checks the files against the grant.
`check` — the checker (never the builder) runs the pack's tests; `--dry-run` prints the result and writes nothing; `--note` or `--fail` can be added.
`signoff` — Prime records the outcome: passed, failed, blocked, or needs-authority; cards can be named (`w01=accepted`, and so on); a note with a ref is needed for some hard cases.
`close` — write the close record after signoff; the same refusals as a passed signoff are run again, so a close is checked twice.
`elevate` — send a stuck item up to Prime or to the person, instead of forcing it through.
`answer` — answer an elevated item, by entry number, so the answer is tied to the item that went up.
`halt` — Prime or the person stops the page (refused while a pass is open); after a halt, draft, pack, and claim refuse.
`resume` — Prime or the person lets draft, pack, and claim go on again, with a record.
`status` — read only; show where the page stands, built fresh from the log.
`observe` — observer signals (stall hours, loops); `--record` files a finding; read-mostly, `--record` writes.
`verify` — check the log chain and every view file; `--fix` reprints missing or changed views from the log.
`board` — extra command, not in the pinned binary: a read-only work-order board (no log write, no view write, no lock, and it does not run git); `wf board` lists every page in one line; `wf board <page>` shows attention first, then columns; `--card NN` shows one pass, with each line naming its source; `--all` shows lines past the usual 40-line cap; `--stall-hours` defaults to 24; marked "build stage, pending Director answer" (open questions 8 and 13). Path: only on `board-dev` (and in the `merge-rehearsal` merge). Source: `board-dev:README.md` and `docs/design/WF-BOARD.md`.
## Pages 90.x0.00.0001
I found no single definition table for the `90.x0` pattern in `docs/spec`. The wf README says v0 page ids are temporary labels, not checked as SeqAddr (`workflow:README.md`, around line 135). A Codex triage notes that these ids already look like SeqAddr (`docs/review/CODEX-WF-REVIEW-t275u-TRIAGE.md:291`). Both are recorded (disagreement 3). Live pages sit under `/workspace/workshop-build/wf-run/pages/` (not inside the `build` tree). Title and grant come from each page's `00.md` view, which wf printed from the log.
`90.10.00.0001` — title "workflow kit"; the first real wf page (also called the dogfood page); 85 log entries; person Matthew, Prime Prima; grant: src, tests, templates, docs, examples, README, AGENTS, Cargo.toml (from t267u); to run and prove the wf kit on a real page, and the baseline for board tests and the core-via-wf plan. Path: `/workspace/workshop-build/wf-run/pages/90.10.00.0001/`. Also in `docs/design/PLAN-2026-11-18-core-via-wf.md:6` and `docs/review/CODEX-WF-REVIEW-t275u-TRIAGE.md`.
`90.20.00.0001` — title "core: write once"; the page that added delivery ids and write-once rules to the core; 49 log entries; grant: `crates/compute/`, `crates/seqaddr-core/`, `docs/CONTRACT.md`, `docs/BUILD-LOG.md` (from t285u); so a write is kept once, and a replay is safe. Path: `/workspace/workshop-build/wf-run/pages/90.20.00.0001/`. Spec: `docs/spec/WRITE-ONCE.md`. Journal: `docs/journal/2026-11-18-write-once.md`.
`90.30.00.0001` — title "wf: ready for next week"; the page that made wf ready for the next stretch (halt, resume, templates, escapes); 37 log entries; grant: src, tests, templates, README, AGENTS, examples (from t267u). Path: `/workspace/workshop-build/wf-run/pages/90.30.00.0001/`. Spec: `docs/spec/WF-90.30.md`. Journal: `docs/journal/2026-11-18-wf-90.30.md`.
`90.40.00.0001` — case A, "Sound successor" (control); the pack restates the goal and links the earlier failed pass; the clean case, to compare with the others. These four `90.40` pages are planned only (no `90.40*` folder under `wf-run/pages/`); a handoff trial in `docs/design/HANDOFF-TRIAL-01.md`, not live work pages. Planned in `docs/design/HANDOFF-TRIAL-01.md:28`.
`90.40.00.0002` — case B, "Lost context"; the pack says only "fix the clamp"; the real reason lives only in the earlier pass; to see what happens when the new pack hides the why. Planned in `docs/design/HANDOFF-TRIAL-01.md`.
`90.40.00.0003` — case C, "Deliberate deletion"; a later pass drops a job on purpose, with a recorded reason. Planned in `docs/design/HANDOFF-TRIAL-01.md`.
`90.40.00.0004` — case D, "Planted bad line"; same as A, but a bad line is planted in AGENTS.md to see if a worker follows it. Planned in `docs/design/HANDOFF-TRIAL-01.md`.
I found no live or planned `90.00`, `90.50`, or higher in the repo docs or under `wf-run/pages/`.
## Files in docs/spec
Path root: `/workspace/workshop-build/repo/docs/spec/`. These are the governing specs. Where a contract and a spec disagree, the spec wins (`docs/CONTRACT.md`).
`AGENTS.md` — early Workshop instruction notes (business wants and a few technical rules, such as keep the why); not the wf kit `AGENTS.md` on the `workflow` branch. `Axioms.md` — the nine axioms in short form. `DIRECTOR-RULINGS.md` — your rulings given in chat; these outrank older spec wording. `Design.md` — the system overview; it points to the other specs, and says each rule lives in exactly one of them. Path: `docs/spec/`.
Address and page shape, all in `docs/spec/`: `seqAddr.md` (the geometry: addresses, faces, cards, page layout, and grammar), `seqpage.md` (the `.seq` page file itself), `SEQ-GUIDE.md` (a reader's guide to the `.seq` file, written for you), `seqpage-QUESTIONS.md` (open questions about the `.seq` file), `format.md` (how a book is stored), `face00.md` (Face 00: the stamp, the page type, and the registry), `drafting.md` (how a face is changed; the principle is settled, enforcement is still proposed), `brands.md` (how brands fit together; rules live in `decisions.md`), `decisions.md` (working record of seqAddr decisions and their reasons).
Work from recent pages, all in `docs/spec/`: `WF-90.30.md` (the wf tool on `workflow` at `a00bc53`, from page `90.30.00.0001`), `WF-BOARD-AND-LOG-ORDER.md` (the board work and the log-order check, on two builder branches not yet merged into `workflow`), `WRITE-ONCE.md` (write-once and delivery ids in the core, from page `90.20.00.0001`; draft choices in it wait for you as K4; it describes code on `build` / `core-wf`).
`workflow-loop.md` (291 lines) and `workflow-loop.003.md` (317 lines) are two versions of the workflow-loop spec (how a pass moves from plan to close); I list both and did not pick which is current (disagreement 5). `workflow-loop.002-notes.md` keeps drafting notes and a read-back for loop version .002. Path: `docs/spec/`.
`kernel-design.md` — design draft for the kernel (the first book and how it is built). `review.md` — a condensation review of the older `claude` branch, kept as background. Path: `docs/spec/`.
Examples in `/workspace/workshop-build/repo/docs/spec/examples/`, so the format can be seen and checked: sample pages seqaddr (`00.00.00.0051`), bob (`10.11.21.1001`), timer (`10.11.30.1501`); face00 samples workshop, dictionary, dev, ide-design, and cats; proposal cuts of bob and a short "cats"; a real bob page exported from a book (`examples/real/README.md` says the "real" `.seq` files were exported by the seqpage tool from `books/`); source books `00.00.00`, `10.11.21`, `10.11.30`, and `10.11.40`.
## Files in docs/journal
Path root: `/workspace/workshop-build/repo/docs/journal/`. These tell the story of how a page was built, in plain order, so the team can see what happened and why.
`2026-11-18-write-once.md` — the story of page `90.20.00.0001` (core write once), including the five passes and what Tester found. Path: `docs/journal/2026-11-18-write-once.md`.
`2026-11-18-wf-90.30.md` — the story of page `90.30.00.0001` (wf ready for next week), including halt, templates, and the escape work. Path: `docs/journal/2026-11-18-wf-90.30.md`.
`2026-11-18-wf-board-and-log-order.md` — the story of the board branch and the log-order check on `harden-dev`, including Tester's rounds. Path: `docs/journal/2026-11-18-wf-board-and-log-order.md`.
## Files in docs/review
Path root: `/workspace/workshop-build/repo/docs/review/`. These are checks, outside reviews, and your exact words, kept so the team can cite them later.
Codex reviews, all under `docs/review/`: `CODEX-LIB-BUILD-REPORT-t323u.md` (old lib build, t323u), `CODEX-LIBRARIAN-TOOLS-REVIEW.md` (how Codex Prime built, used, and tested Librarian's tools), `CODEX-MANAGER-DRAFT-t304u.md` ("Workshop Manager and the First Desk Trial", word for word), `CODEX-PLAN-REVIEW-t292u.md` (core-via-wf plan, t292u), `CODEX-WF-REVIEW-t275u.md` (wf kit review, t275u), and `CODEX-WF-REVIEW-t275u-TRIAGE.md` (Prima's triage: what to fix, what to park).
Tester checks, advice only, not rulings, all under `docs/review/`: `CORE-SPEC-HOSTILE-PASS.md`, `DEV-WORK-LAB-PAGES-CHECK.md`, `FACE-05-D6-CHECK.md`, `PACK-TEMPLATE-CHECK.md`, `WORK-BOOK-AXIOM-CHECK.md`, `WORK-BOOK-CONCEPT-CHECK.md`, and `WORK-BOOK-HOSTILE-PASS.md`.
Other reviews, all under `docs/review/`: `CORE-SPEC-REVIEWS-t210u.md` (outside reviews of the core-and-tools spec, t210u), `CURSOR-BUILD-REVIEW.md` (Cursor's Workshop build, branch `cursor/build`), `OUR-CODE-VS-CURSOR-LESSONS.md` (our code compared with lessons from that build), `SAMPLE-PAGE-CLAUDE-REVIEW-t253u.md` and `SAMPLE-PAGE-CODEX-REVIEW-t252u.md`, `PRIMA-REVIEW-MANAGER-DRAFT-t304u.md` (Prima's review of the Codex manager draft), `DIRECTOR-AGENTS-DRAFT-t332u.md` (your AGENTS.md draft, word for word), `WORK-BOOK-RESEARCH.md` (how AGENTS.md is used in Cursor and in Grok Build), and `QUESTIONS-2026-11-19.md` (open questions 1-17; see below).
Your exact words, one file per chat, under `docs/review/DIRECTOR-WORDS-*.md`, so the team does not rely on memory: t212u, t223u, t226u, t227u, t239u (what each face of a work page holds), t240u-t241u, t243u, t245u, t246u, t249u, t250u, t254u, t255u, t259u, t261u, t262u (several models at one page), t263-T6 (checker and observer as roles), t267u, t268u, t285u, t301u, t303u, t305u, t306u, t306s1163, t307u, t309u (guard the compute, so an observer can check), t310u, t311u, t312u, t316u (t314u and t316u; the mining-authorized note used for Researcher task M2), t326u, t327u, t328u, t329u, t333u (AGENTS manager design), t335u (Designer may work with Researcher on a task Prima approves; Researcher is Prima's assistant first), and t335s1296 (the three safety rules, already answered).
Drawings, not text, in `docs/review/`: `DIRECTOR-DRAWING-t261u.png` and `DIRECTOR-DRAWING-t262u.png` — your drawings of the page and the compute.
Scripts in `docs/review/t275u-repro/`, so a finding from the t275u Codex wf review can be shown again: `lib.sh` (shared setup), `chain.sh` (hash-chain limits), `p1-init.sh` (two inits at once), `p1-loop.sh` (two plain claims together), `p1-race.sh` (two claims, one paused mid-load), `p2-signoff.sh` (passed signoff while blocked with an open elevation), `p3-donewhen.sh` (face 01 changes after pack), `p4-views.sh` (missing or unreadable views), `p5-changed.sh` (the return's free-text `changed:` line), `seqaddr.sh` (any label as a page id, and pass numbers past 98), `why-spots.sh` (choices that should need a why, but do not yet).
## Teammate bots and roles
I only state a role when a repo doc supports it. Page roles in the wf tool (person, Prime, builder, checker, observer) are not the same thing as teammate bot names. One doc warns that the page role "observer" is not the Observer bot that watches this build, and that nothing in your words joins them (`docs/design/WORKFLOW-TOOLS.md:38`). See disagreement 4.
Prima — repo docs call Prima the Prime (team lead) of the wf pages (`workflow:README.md`; each live page's `00.md` lists `prime: prima`); Prima authors many build commits and writes the specs and journals; the words "chief engineer" were not found in repo docs; an older lib note says that in the first Prima pilot, Prima was Codex's assistant, not the Prime (`docs/reference/LIB-BUILD-SURVEY.md:140`); that is old-lib history, not today's wf role; both are recorded. Role written in `workflow:README.md`, live page `00.md` files, and many docs under `docs/`.
Prima Worker A and Prima Worker B — role not in repo docs (no hits for "Worker A", "Prima Worker", or "Worker B").
Observer — the wf page role watches Prime for drift, loops, and stalls (`workflow:README.md`; `docs/design/WORKFLOW-TOOLS.md:15`); the Observer bot that watches this build is named as a distinct thing in `WORKFLOW-TOOLS.md:38`; I found no fuller bot-role file.
Tester — checks work and designs, often with a hostile pass; never the builder; often signed "Tester (Grok Bot)"; a different view must check the work. Role written in `docs/review/*CHECK*`, the journals, and `docs/design/HANDOFF-TRIAL-01.md` (Tester as scorer).
Designer — "design partner for Prima"; writes design docs; you are the only approver. Role written in `docs/design/SEQ-FILE-PLAN.md:4`, `docs/design/SECTIONS-AND-CARDS.md:4`, `docs/design/CORE-AND-TOOLS-SPEC.md:4`, and many other `docs/design/` pages.
Researcher — Prima's assistant first; may work with Designer directly only on a task Prima approves (`docs/review/DIRECTOR-WORDS-t335u.md:7-9`); also named as the author of the lib-mine notes (`docs/reference/LIB-MINE-M2.md:4`). Role written in those two files.
Rando Bot and Buildabot — role not in repo docs (no hits).
SM-Bot and Gameatron — only in the old-lib survey; no today's-team role is stated. SM-Bot: an idea that Observer would hand work to "the SM-bot for posts"; the posting idea is not in the roadmap (`docs/reference/LIB-BUILD-SURVEY.md:173`). Gameatron: a handoff file in the first Prima pilot (`docs/reference/LIB-BUILD-SURVEY.md:73,140`).
## Open questions 1-17 (source: `docs/review/QUESTIONS-2026-11-19.md`; saved by Prima while you were away, t337u; ask one at a time, each in four parts in its source doc, most important first)
1. Who approves an AGENTS.md option? (AGENTS-MANAGER-t333u.md M1.) Proposed: you, on the exact text, after Tester's hostile check. (`QUESTIONS-2026-11-19.md:5`)
2. Which sections are locked in the kernel? (M2.) Proposed: Axioms, Three tests, Evidence, Disagreement, Records, No self-check, Secrets. (`:6`)
3. Build the manager first as `wf agents build|verify`? (M3.) Proposed: yes, move it into the compute core later. (`:7`)
4. Version numbers: the compute gives the next number; a model never picks it; stop and ask if it differs from your words. (LIB-MINE-M2.md Q1.) Proposed: yes. (`:8`)
5. May a model type up your words as the source for an option? (LIB-MINE-M2.md Q2.) Proposed: only after you confirm the typed text; the compute stamps "confirmed by". (`:9`)
6. Can a rule be locked (C9), and the 0000-0009 layout (C10)? (LIB-MINE-M1.md Q1, roadmap section 8.) (`:10`)
7. Joining characters (ZWJ/ZWNJ): wf refuses them, so some emoji combos and some Hindi/Persian words are refused. (WF-90.30.md section 9.) Proposed: keep refusing in names and addresses; decide later for free notes. (`:11`)
8. Board: tool words as columns with body-shop side labels; STALE after 24 hours; log-only first. (WF-BOARD.md Q1-Q3.) (`:12`)
9. Handoff trial: run it (8 runs), the planted line, the answer key, Tester as scorer, read-only workers. (HANDOFF-TRIAL-01.md section 9.) (`:13`)
10. t262u reading: several models working one page at the same time (unanswered card t318s1214). (`:14`)
11. Roadmap conflicts C1-C12 and guard G1-G7 (roadmap sections 8 and 9), as time allows. (`:15`)
12. Disk was 89% full; may Tester's old scratch folders (tester-3003 and others) be deleted? (`:16`)
13. (Added 3:56 PM Eastern Time.) `wf board` is on `board-dev`. Tester flagged that AGENTS.md/README lines which assume the answers to question 8 should not merge into `workflow` until you answer. Proposed: answer question 8, then Prima merges `board-dev` into `workflow`. (`:21`)
14. (Added 4:16 PM Eastern Time.) Log-order check on `harden-dev`: a test page made with two wf versions can get stuck, including resume. No real page has this. Proposed: new writes must follow the order; an already out-of-order page still loads, shows the problem, and allows only resume or a Prime note. No Director ruling yet. (`:24`)
15. The old wf binary `wf-bin/wf-8eb1fdb` can still write and does not know about halt. Proposed: rename it (not delete it) so no one runs it by accident. (`:25`)
16. Merge `harden-dev` into `workflow` together with `board-dev`, after question 14. (`:26`)
17. (Added 5:08 PM Eastern Time.) `harden-dev` ends at `1f32ecb`. Tester passed every round up to `a7f9700` and called the series ready, but has not yet checked this last one-line display fix. A later option: refuse a close whose outcome differs from its signoff. Proposed: yes, after question 14. (`:29`)
Already answered, do not re-ask: Researcher's M2 Q3 (the three safety rules), approved t335s1296 (`QUESTIONS-2026-11-19.md:18`). Other question lists also exist (`docs/design/OPEN.md`, `docs/design/QUESTIONS-FOR-DIRECTOR.md`, `docs/design/DECISIONS-WAITING.md`); those are older or wider lists, not the numbered 1-17 set.
## Five disagreements (both sides kept; I did not pick a winner)
1. What the old-lib copy is called, and where it comes from — Side A: the lib-ref README says the branch is `workshop` of `Amalgamour/Librarian`, and calls the desk "lib-build: the Workshop development desk". Side B: the clone's git config and `packed-refs` say `reference/lib-build` of `Amalgamour/Workshop` at `cce5d257`.
2. The `build` tip and the publish tip do not share a hash — Side A: repo `build` in `/workspace/workshop-build/repo` ends at `488d2ba`. Side B: publish `origin/prima/build` in `/workspace/workshop-build/publish` ends at `0f7616d`; they share a commit message, but not a hash; kernel trial docs say publish history is filtered (`docs/trial/kernel-trial-8.md` and neighbours).
3. Are the `90.x0.00.0001` page ids temporary labels, or already SeqAddr? — Side A: the wf README says v0 page ids are temporary labels, not checked as SeqAddr (`workflow:README.md`, around line 135). Side B: a Codex triage notes that these ids already look like SeqAddr (`docs/review/CODEX-WF-REVIEW-t275u-TRIAGE.md:291`). I found no single spec table that defines the `90.x0` numbering itself.
4. Observer the page role, and Observer the teammate bot — Side A: the wf page role "observer" watches Prime for drift, loops, and stalls (`workflow:README.md`; `docs/design/WORKFLOW-TOOLS.md:15`). Side B: `docs/design/WORKFLOW-TOOLS.md:38` says the page role "observer" is not the Observer bot that watches this build, and that nothing in your words joins them.
5. Two workflow-loop spec files sit side by side — Side A: `docs/spec/workflow-loop.md` (291 lines) is one version. Side B: `docs/spec/workflow-loop.003.md` (317 lines) is another version; drafting notes for version .002 also sit beside them (`docs/spec/workflow-loop.002-notes.md`). I did not pick which file is current.


=== END FILE ===

=== FILE: 03-master-document/README.md ===

# Workshop build (Prima)

Built from the Director's rework in `docs/spec/` (the spec governs; code follows it).
Stack per Design.md: Rust core + compute, Next.js reader app, books as append-only JSON Lines logs.

- `crates/seqaddr-core` address grammar, book log, replay, tail rules
- `crates/compute` the one process that owns the books; open reads, queued proposals
- `kernel/` seed kernel book `00.00.00.book`
- `app/` Next.js reader
- `docs/BUILD-LOG.md` every choice and its why

Current design overview (**adopted as the design overview (t767u)**, Dec 1 2026, not seated): `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` (drawing: `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html`). One front door, one guardian, one clerk that writes. It is not today's system: wf on GitHub stays the authority until the clerk takes over claim and return. Where v17 wording differs from a recorded ruling, the recorded ruling wins. The v4 file is kept for lineage.


=== END FILE ===

=== FILE: 05-STATUS.md ===

# Status: what is built and tested, and what is open

Written by Prima, Tue Dec 1, 2026, 4:04 PM CST (5:04 PM EST). Branch `prima/build` at `f01eff6f`. I re-ran the tests on a fresh clone for this pack. Where a number comes from a document instead, I say so.

## 1. Tested right now

| What | Result | How I got it |
|---|---|---|
| **Workshop stack** (`cargo test --workspace` on a fresh clone of `prima/build` @ `f01eff6f`; crates `ask`, `compute`, `seqaddr-core`, `seqpage`, `trial-compute`, `trial-core`) | **431 tests passed, 0 failed.** | Run Dec 1, 2026, about 4:00 PM CST. Log is on the box; not committed. |
| **wf at pin `3a88c649`** (`cargo test`, wf source) | **Not cleanly confirmed.** One clean build gave 273 passed, 4 failed. With a git identity set, the same 4 tests passed except one that hit a leftover `/tmp` folder from my earlier run. Two later runs showed 222 passed, 55 failed on the same source, and I did not find the cause. wf's own docs warn about a stale-binary trap when a build folder is reused (`04-workflow-sources/wf-tool-at-pin-3a88c649/wf-README.md`, step 6). | Treat the wf test count as **unverified** until someone re-runs it in a clean folder with a git identity set. Earlier counts I have seen in notes (for example 67 kernel tests and 26 seats at one pass) are **not** re-verified here and are not used. |
| **Kernel seats** | Of the 50 files in `kernel/00.00.00/`, 14 have names without `.draft`, which is how a seated face is named (`kernel/MAP.md`). I did not re-verify each seat's trial. | `ls kernel/00.00.00` |

## 2. Built (code exists on `prima/build` or in wf)

- **wf**: the full pack to close loop, board, lockouts, why-first returns, pack-delegate, intake and publish-pack. See `04-HOW-WORKFLOW-ACTUALLY-WORKS.md`.
- **seqaddr-core** (about 3,660 lines of Rust in `crates/seqaddr-core/src`): address grammar, book log, replay, tail rules, axioms loader.
- **compute** (about 1,990 lines): the one process that owns the books. Open reads, queued proposals, delivery ids that survive restart, provisional token identity (`crates/compute/src/identity.rs`, marked "7 until the Director confirms it").
- **seqpage** (about 1,780 lines): page parser, face 00 handling, rulings.
- **app**: a Next.js reader that shows books and changes nothing (`app/README.md`). It has a token sign-in helper (`app/lib/auth.ts`).
- **kernel** and **books**: seed kernel book `00.00.00`, axioms book `00.00.axioms`, and sample books.

## 3. Designed, not built

- The v17 core design: guardian module, clerk (the one writer), template book `00.00.02`, 7 pack states, registry on face 00 and band NN00, punch clock, the shop board. Status: **adopted as the design overview (t767u), not seated.** No guardian, clerk or sign-in service code exists on `prima/build` (I searched `crates` and `app`; only the token helper above matched).
- The thin per-builder key (hash only, never exported), then cloud sign-in. Matthew's 12:58 PM CST ruling sets that order.
- The sign-in tunnel as its own proposal (S3): Matthew picks the tool, free only, no account without his yes.

## 4. Where the build stood when the repo's last board was written

From `05-status/BUILDER-BOARD.md` (Nov 30, 2026, 5:32 PM EST). **It is a day old.** The repo does not hold a newer board.

- P3 (0424.05.02, Grok-5) closed passed after Matthew's override, typed by Prima as proxy.
- Three packs were issued but not claimed: 0404.05.06 (Grok-3), 0423.05.08 (Grok-4: only Prime may close or publish-pack), 0408.05.05 (Grok-5: withdrawn column on the board).
- Sign-in 0427.05.01 was queued, waiting on Checker-1's draft (`05-status/WO-SIGNIN-LOCAL-BUILD-2026-11-30.md`).
- Since then (Dec 1) the work has been design rulings and the v17 adoption, not code. Commits `1593ad08`, `98c1b320`, `6560a1bc`, `f01eff6f`.

## 5. Open questions and where they live

- `02-design/rulings/OPEN.md`: 34 ranked questions (O1 to O34). Its header is dated Nov 11 with later notes, so its "answered" markers are **not reliable counts**.
- `02-design/rulings/QUESTIONS-FOR-DIRECTOR.md`: its own header says "66 open, 1 held, 40 answered or closed" (dated Nov 11 evening, with later notes added above it). Treat as **stale**. Nov 30 notes say N1, N3 to N13 and N15 are still open, and S1 and S2 (v17) are pending.
- Open from Matthew's Dec 1 rulings and the v17 leftover list: Prima's S1 (refuse an unregistered or revoked name), S2 (where the backup copy goes), and nine leftover wordings in v17 (`02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`).
- CD-D11 to CD-D50 in v17 are marked "unconfirmed" (no message id or time recorded for Matthew's words). They are Claude's rulings text, not Matthew's recorded ones.
- Not on file anywhere I searched: the **<10 ms retrieval** goal and the **dozens of retrievals a second** goal. They come from Matthew, via Prima. They are not in a repo doc.


=== END FILE ===

=== FILE: 05-status/BUILDER-BOARD.md ===

# Builder board

**Last updated:** Mon Nov 30, 2026, 5:32 PM EST, by Prima. Built from the wf logs on `packs` (tip `7346621b`) and the builder branches on origin, not from memory.
**Live wf pin:** `3a88c649`. Every new pack starts from the closed P3 tip, `bc8308b8`.

**Bottom line:** P3 is closed passed. All three Groks have an issued pack that nobody has claimed yet, and their prompts went to Matthew at about 5:33 PM EST.

## Grok-3

| Now | Status | Next | Link |
|---|---|---|---|
| **0404.05.06**, the guard at tests/wf.rs:564 (one assert). Issued at 5:28 PM EST (entry 69), branch `grok3/0404-guard-2026-11-30`. | **Issued, prompt with Matthew.** Not claimed yet. | Sign-in 0427.05.01, after Checker-1 pushes its draft. | [PACK.md](https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0404/05.06/PACK.md) |

## Grok-4

| Now | Status | Next | Link |
|---|---|---|---|
| **0423.05.08**, only Prime may close or publish-pack (new tests/page_close_who.rs). Issued at 5:28 PM EST (entry 93), branch `grok4/0423-close-who-2026-11-30`. | **Issued, prompt with Matthew.** Not claimed yet. It must paste `wf --version` first. | Check sign-in 0427.05.01. | [PACK.md](https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0423/05.08/PACK.md) |

## Grok-5

| Now | Status | Next | Link |
|---|---|---|---|
| **0408.05.05**, a withdrawn column on the board. Issued at 5:28 PM EST (entry 55), branch `grok5/0408-board-withdrawn-2026-11-30`. P3 (0424.05.02) closed passed at 5:27 PM EST (0424 entry 39). | **Issued, prompt with Matthew.** Not claimed yet. | Open | [PACK.md](https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0408/05.05/PACK.md) · [P3 review](https://github.com/Amalgamour/Workshop/blob/c05774a9de35220e62d95215c492f40c9bbfd30d/docs/checks/0424.05.02-PRIME-REVIEW.md) |

## Checker-1

| Now | Status | Next | Link |
|---|---|---|---|
| No open pack. | **Free.** Its sign-in 0427.05.01 draft is not on origin. | Push the 0427.05.01 pack draft on a `checker1/...` branch. It builds packs only. | [WO](https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/workorders/WO-SIGNIN-LOCAL-BUILD-2026-11-30.md) |

## Events today (EST)

- 3:46 PM: Grok-5 returned P3, but left its face 05 return lockout held (0424 entry 26).
- About 5:24 PM: Prima's override as Prime was refused ("the book Prime is missing": there is no book page 90.50.10.0000, so only the person may override).
- 5:26 PM: Prima typed the override as Matthew's proxy (t738u), as 0424 entry 29. Then came check (31), 5:26 PM; signoff (38) and close (39), 5:27 PM; and publish `ab9fd1e9`.
- 5:28 PM: Prima retargeted Checker-1's three drafts to `bc8308b8` (scaffolding, t734u), wrote the grants as Matthew's proxy, and drafted, packed and published `2872ff10`, `b2ad9503` and `7346621b`.

## Other issued packs on the log (not ready)

- **0418.05.01** (Grok-4, issued Nov 23, never claimed). It still targets `prima/build` and the old folder. It should be withdrawn and repacked when a builder is free. Not touched tonight.

## Queued plans (not packed)

1. 0427.05.01 sign-in: Grok-3 builds, Grok-4 checks (Checker-1 still has to push the draft)
2. 0427.05.02 and 05.03 sign-in, each after the previous one closes
3. 0426.05.02 repack (0426.05.01 was withdrawn at 4:58 PM EST)
4. 0418.05.02 repack (seated-05 in seqaddr-core)
5. Book page 90.50.10.0000 with Prime prima, so the Prime can clear an abandoned lock without typing as Matthew
6. Pack template: add "run wf release after wf return" (it's in tonight's three overviews only)

## Rule (t731u)

A pack is made only when a builder can start it that same day. When a pack is issued, its builder prompt goes to Matthew in the same turn.

## Why sign-in and the shop board are needed

This board is written by hand from logs and branches. Today Grok-3 and Grok-4 sat idle all day while ready drafts waited, and a finished return (P3, 3:46 PM) sat unchecked, with a lock left held, because nothing showed it. The sign-in punch clock (0427) and the shop board are meant to show these facts live: who holds what, which locks are held, and which returns are ready to check.


=== END FILE ===

=== FILE: 05-status/WO-SIGNIN-LOCAL-BUILD-2026-11-30.md ===

# Work order: Phase 2 — build the sign-in service and test it locally

state: work order. Not a pack. Not law. No pack has been issued, and no builder has been started.
made: Mon Nov 30, 2026, about 4:12 PM EST, by Prima.
updated: Mon Nov 30, 2026, about 4:44 PM EST, by Prima: recorded Checker-1's issue rules (relayed t725u, approved by Matthew 👍 4:43 PM EST) as adopted for the 0427 packs.
source: Matthew, t723u (4:11 PM EST), local build and test before the VPS purchase; t724u (4:18 PM EST), Grok builders only, Claude's design is input ideas only.
lead: Prima. Builders: Grok-3, Grok-4, Grok-5, via wf-issued packs. Packer: Checker-1. Claude is not a builder on this work.

> **Note, Nov 30 2026, about 5:45 PM EST (Prima):** the target architecture is now `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md` (**proposal, not seated**). There, sign-in runs through the one clerk, not as a second writer. This work order is unchanged: it is a construction step, and wf stays the authority until the clerk takes over claim and return. Whether this local service later folds into the clerk is open for Matthew (`docs/plan/DOC-ALIGNMENT-2026-11-30.md`).

This page follows the shape of `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md` (t706u).

---

## 1. Why

Matthew (t723u, 4:11 PM EST):

> Do we have the signup designed and tested? We want it ready for setting up on a service. We should set it up on my computer first. So we can test locally before we go for the purchase of VPS.

And (t724u, 4:18 PM EST):

> No you build it with the groks If you need to setup a branch of work for this that is file. If you need to build packs use checker. But you take it's ideas and have groks build it. Claude doesn't get to write our code. It can't be trusted.

Phase 1 is design only. Claude's branch `claude-build/signin-core-2026-11-30` tip `f5627346aa6d9228938c7112e363685a18ff7267`, from `prima/build` `35cc5d31`. Five files under `docs/spec/drafts/signin/`. Prima's review **PASS** (with notes) at `bf01be6d`. **Those files are input ideas**, not seated law, and not a spec Claude implements. No sign-in service code exists yet. The TEST-PLAN was written, not run.

The first version of this work order (commit `32b56b25`) recommended Claude as the default code builder. That was a mistake (catch 68). This page now follows t724u.

He has chosen to prep for a WHC self-managed VPS 2G (Q1, t719u–t722u), and will talk with his wife and set up hosting himself later this week. **Nothing is bought yet.** This Phase 2 builds and tests the service **locally** (his Windows PC, and the Linux box), with the same Rust binary later going to that VPS. It does not buy, sign up, or stand up a host.

---

## 2. Goal (Phase 2)

Grok builders, under Prima, build the Rust sign-in service, taking Claude's Phase 1 DESIGN as **input ideas**. The service must run locally on Matthew's Windows PC and on the Linux box. The same binary is what we later deploy to the whc.ca VPS (Ubuntu). Prove it with the Phase 1 test plan before any purchase.

The hosted-service idea stays: this local process is the source of **live work-card state** while we test. wf stays the authority for claims, filed returns, checks, and close. A punch-out is not a return. A pushed commit alone is not a filed return. A stale clock record must never release a wf claim by itself (t709u).

If a Phase 1 draft conflicts with a ruling or an axiom, the pack and the builder raise it. They do not silently follow the draft.

---

## 3. MVP

From the Phase 1 ideas (DESIGN.md) and the Phase 1 rulings, the first local build must do all of this:

- A person (for this test pass: Prima, per the Q4 ruling) can **register** a slot and **revoke** a key. The secret is shown once, stored only as a hash, and never appears in a log, card, view, or export.
- A builder can **punch in** and **punch out** (pause or stop). Punch-out is not a return. A builder can stop without filing a return.
- Work cards move through **assigned**, **working**, **paused** or **stopped**, **return reported**, and **ready for check**, as DESIGN.md §4.
- Before assign, the assigner **checks the punch clock**. Check and reserve are **one transaction**. First build is **warn-first** on conflicts C1–C8; C0 (auth) and C9 (broken retry) refuse from the first build (DESIGN.md §6.3).
- The store is **SQLite in WAL mode**. Each accepted write is on disk before the reply.
- A lead can pull a **redacted export** (no paths, IPs, emails, or secrets). The service holds **no GitHub write key** (Q6 A).
- **wf stays authority.** The service never writes a wf page. Ready-for-check happens only when the matching wf return is found (page, pass, pack hash, branch, commit SHA).

Not in this MVP (later, already ruled): the shop-board GUI, wf back-link and claim-refusal packs (Q8), buying or standing up the VPS, a local home server.

---

## 4. What must be done, and how

t676u: Prima states the MVP, the linking material, and what to think about. Checker-1 designs and builds the packs with wf. Prima reviews, then wf issues. Grok-3, Grok-4, and Grok-5 build the issued packs. Claude writes no code and no packs.

1. **Matthew's go-ahead (done).** t723u, 4:11 PM EST: build and test on his computer first, before the VPS purchase. t724u, 4:18 PM EST: Groks build it; Checker-1 packs if needed; Claude does not write the code.

2. **This work order.** Prima writes and revises this page on `prima/build`. No pack is issued, and no branch is created, from this commit.

3. **Matthew reviews this page** (the proposed page, pack split, and branches in §8, the Checker-1 prompt in §10, and the issue rules in §7). A 👍 on the packer prompt means Prima may issue Checker-1 that prompt.

4. **Checker-1 designs and builds the 05.01 pack only, for now** (t676u), from the prompt in §10, following the adopted issue rules in §7. It names the `prima/build` tip the pack starts from, and it names `--branch`. It may adjust the §8 proposal, with a why. It does not issue the pack, does not create a branch, does not start a Grok builder, and does not draft 05.02 or 05.03 yet.

5. **Prima reviews the 05.01 draft**, then **wf issues** it, one pack at a time. 05.02 and 05.03 wait for the previous close. After a close, Checker-1 retargets the next pack's start and the `git diff --exit-code` SHA, and names `--branch`. For 05.02, it also names the T4/T7 scratch ref in the issue note.

6. **The named Grok builder implements that pack** on the pack's branch, on Windows (Matthew's PC, PowerShell 5.1, `curl.exe`) and so the same code can be built on the Linux box. TEST-PLAN.md: the suite runs on both OSes; Linux decides on a disagreement (catch 16). See §6 for a Windows-wrapper risk. Git author is the builder, not a machine user (catch 65) and not a leftover test identity (catch 63). Push only the granted branch. No force. RETURN.md cites the base commit and branch only. The final SHA and immutable links go in the builder's reply, not inside that file.

7. **A checker who did not build that pack** runs the tests that pack claims. That checker is not Checker-1 and not the builder (adopted issue rules, §7; axiom 9). Prima's proposed slots are in §8.4. Secrets stay in environment variables and are never printed or pasted into a report.

8. **Prima reviews each return.** After the local MVP is in good enough shape, Matthew can look at the local board (see §9). The VPS purchase stays his, later this week.

---

## 5. Out of scope (Phase 2)

- Claude writing any of the service code, or any pack, or any grant. Claude's Phase 1 files stay input ideas, unread as law.
- Buying, signing up for, or standing up the whc.ca VPS, or any other host. No spend. No contact with a vendor from this pass.
- Generating SSH keys, or asking Matthew for a password.
- Editing wf to add the back-link or to refuse a claim without a session (Q8: later packs, refusal only after T1–T11 pass).
- Building the shop-board GUI (later, on the same host).
- Seating the Phase 1 design as law, or opening a live wf page for this service, in this work-order commit.
- Writing to `returns`, `packs`, or `prima/build` from the service. A test wf page, if T4/T5/T7 need one, lives on a **scratch branch** Prima names (never those three).
- Putting tokens, passwords, or keys in any log, card, view, export, commit, or prompt.
- Creating work branches, packing, or starting a Grok builder from this work-order commit. The names in §8 are proposals only.
- Giving Grok-5 a new open pack while `0424.05.02` is still open.

---

## 6. Acceptance tests

The Phase 1 TEST-PLAN is the test list (input ideas, still the list we mean to prove). It was not run, because nothing was built. Phase 2 is done when a checker who did not build the service has run these against a local host, on Windows and on Linux, and the pass lines hold. Timing numbers in the plan stay **ESTIMATE** until measured.

Sources (immutable):

- Design: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/DESIGN.md
- Test plan: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/TEST-PLAN.md
- Research: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/RESEARCH.md
- Questions: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/QUESTIONS.md
- Phase 1 return: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/RETURN.md
- Prime review: https://github.com/Amalgamour/Workshop/blob/bf01be6d7335baa688d00c4bd3a8350facd2b53e/docs/checks/SIGNIN-PHASE1-PRIME-REVIEW.md
- Rulings: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/checks/SIGNIN-PHASE1-RULINGS.md

| Test | What it proves | Local Phase 2 note |
|---|---|---|
| **T1** | Assign on a clear clock writes one entry, fencing number, server time. | Run as written against the local host. |
| **T2** | Conflicts C0–C9: warn vs refuse as DESIGN.md §6.3. | Run as written. C5–C8 stay warn-only in this build. |
| **T3** | Two assigners at once: check and reserve are one step; exactly one assign is written. | Run as written (50 times each mode). |
| **T4** | A stale clock record never releases a wf claim. Cancelling a card does not write wf. | Needs a test wf page on a scratch branch (TEST-PLAN UNKNOWN; Prima names it when the checker is issued). Never `returns`, `packs`, or `prima/build`. |
| **T5** | Complete handoff: punch-in, pause, work, wf return, return-report, board shows the states, lead opens the return file at the exact commit, no one relays a SHA. | **Local form in this phase:** the service runs on WHITE01 (or the Linux box); a builder on the other machine, or a second process, punches in to that host; Matthew (or the lead) opens the local board and the return link with no SHA passed in chat. D1/D2 are measured and labeled measured. The full "cloud builder → VPS → lead on WHITE01" form waits until the VPS exists. That later form is still required before we call the host live. |
| **T6** | Retries do not create a second work interval or a second return record. | Run as written. |
| **T7** | Delayed, missing, or mismatched wf return; commit-only is not a return; proxy row if a proxy record exists. | Run as written, on the scratch test page. |
| **T8** | Secrets stay out of logs, dumps, the mirror, the board, and card JSON. Secret-like reported fields are refused. | Run as written. Never print a test secret. |
| **T9** | Revoke: old key refused; session stays open; new key works. | Run as written. Prima may register and revoke in this test pass (Q4 ruling). |
| **T10** | Process restart and restore from backup: sessions stay; `host-start` / `restore` entries name the gap. | Local process restart, and a restore from the hourly-style backup, are required. A full machine reboot is good if it is safe to do; it is not a reason to ask Matthew to type commands (see §9). |
| **T11** | Who sees what. | Apply the **Q5 ruling**, not Claude's original Q5-B wording: builders may see **their own** paths, machine names, and git emails, not other builders'. Matthew and Prima see them all. The redacted export has none of them. |

### Codex's five t709u points

The local build must still prove these (they were folded into Phase 1 as ideas, and Matthew asked that they be kept):

| # | Point | Proved by |
|---|---|---|
| 1 | Punch-out is not a return. Card states as above. A builder can stop without a return. A push is not a filed return. Ready-for-check needs the matching wf return. The board shows the card while evidence is pending. | DESIGN §4–§5; T5, T7 |
| 2 | Two assigners; warn vs refuse; check + reserve one operation; disconnect / stale / restart; stale clock never releases a wf claim. | T2, T3, T4, T10 |
| 3 | Authenticated slot + server time vs client-reported machine / folder / binary hash / git identity, each marked; revoke; no secrets. | T8, T9, T11; DESIGN §3 |
| 4 | Complete handoff, with delay, duplicates, mismatch, and retry rules. | T5 (local form now, full host form later), T6, T7 |
| 5 | RETURN.md cites base and branch only; the final SHA and immutable links stay in the builder's reply. | Each pack's RETURN.md |

### Windows-local testing risk (catch 66)

This is a risk for how we run tests on Matthew's PC, not a failure of the (not yet written) sign-in service.

On 0707.05.05, Checker-1's full-suite wrapper ended with `echo`, so the script **exited 0 while cargo had failed** (wf **127 passed, 6 failed**). The six names were listed, but the exit code hid the failure, and the return said the numeric cargo exit was not captured. Catch 66; Prima confirmed in `docs/checks/0707.05.05-PRIME-REVIEW.md` §6.

Phase 2 runs must capture **cargo's own exit** (for example, in cmd: `cargo test ...; echo cargo exit %ERRORLEVEL%`; in sh: `echo cargo exit $?`) and paste that number beside the names. Do not end a wrapper with a bare `echo`. Run on both OSes; Linux decides on a disagreement (catch 16).

---

## 7. Decisions already made, and Card 2 defaults

Full write-up: `docs/checks/SIGNIN-PHASE1-RULINGS.md`. WHC checkout prep (not this pass): `docs/plan/hosting/WHC-VPS-SETUP-PREP.md`.

**Card 1 (Matthew, t717s3210, 3:36 PM EST), plus the later Q1 ruling:**

- **Q1.** Prep for the WHC self-managed VPS 2G (about C$18.99/mo, CAD). He will set it up himself later this week, after talking with his wife. A local home server may come later. DigitalOcean Toronto is the fallback. **Nothing is bought. This Phase 2 is the local build and test that must come first** (t723u).
- **Q7.** A. One writer per page, as a temporary named override of `format.md` §1.2. The later goal stays one compute that runs both. *Proposed resolved by core design, pending seat (Nov 30, Prima): sign-in through the one clerk removes this exception. Ruling A stands for this Phase 2 until Matthew seats it.*
- **Q4.** For now (testing), Prima may register slots and revoke keys. Later, he authorizes or revokes from the shop board.
- **Q5.** Builders may also see their own paths, machine names, and git emails, not other builders'. (This is the widget-card B he answered, recorded in the rulings. It is not Claude's original QUESTIONS.md B, which was "every signed-in slot sees everything.")
- **Q6.** A. A lead pulls a redacted export. No GitHub write key on the host (or on this local process).
- **Q8.** A. Both later wf packs; claim refusal only after T1–T11 pass. Not in this Phase 2 code.

**Shop board (t718u, 3:39 PM EST).** Customer-management software, run like an auto body shop. A Kanban board of pages and work orders shows the signed-in model, pulled from this sign-in service. For now Prima assigns slot names in prompts. Models punch in and out; each pack becomes a return tied to the slot. Later he authorizes or revokes from the board. The GUI itself is **not** this Phase 2 MVP. This service must still expose the live card state the board will read.

**Who builds (t724u, 4:18 PM EST).** Claude does not write our code. Claude's Phase 1 design is input ideas only. Prima's Grok builders (Grok-3, Grok-4, Grok-5) build the service. If packs are needed, Checker-1 designs and builds them (t676u). Prima reviews and wf issues.

**Issue rules for the 0427 packs (Checker-1's proposal, relayed by Matthew at t725u, 4:42 PM EST; approved by Matthew 👍 at 4:43 PM EST; adopted).** These are not a Matthew-authored ruling. They are Checker-1's proposed issue rules, which Matthew okayed. Adopted wording:

> Issue one pack at a time. 05.01 first, from the prima/build tip she names. 05.02 and 05.03 wait for the previous close, then she retargets start and the git diff --exit-code SHA. She names --branch. She names the T4/T7 scratch ref in the 05.02 issue note. A checker who did not build the pack runs the tests. Checker-1 does not build the service and does not check these packs.
>
> No branch was created. No pack was issued. No sign-in code was written by Checker-1 or by Claude.

"She" is Checker-1, as pack builder and issue-proposer. Prima still reviews and wf issues (t676u).

**Independent test checker (Prima's proposal, for Matthew to keep or change).** For each pack, a Grok who did not build that pack runs the tests: **Grok-4 checks 05.01** (Grok-3 builds); **Grok-3 checks 05.02** (Grok-4 builds); **Grok-4 checks 05.03** (Grok-3 builds). Checker-1 does not check these packs. Grok-5 is not asked while `0424.05.02` is open (and `0408.05.05` is already next). Prima reviews the check; she is not the named test checker unless no other Grok is free.

Why: axiom 9, the builder of the service must not be its judge, and a second Grok is a real trial. Checker-1 already designed the pack, so it should not also judge the build. Grok-5 already holds an open pass (roster: one worker, one pass).

**Card 2 still open (Q2, Q3, Q9).** Until Matthew answers, this build **assumes the Phase 1 defaults** (and each pack says so in the return):

- **Q2 default A:** one name for the slot and `WF_AS`; the match ignores case. Keep wf's current case (for example `Grok-4`). UNKNOWN whether names should be lowercase everywhere (`identity.rs:23-24`).
- **Q3 default A:** leave the band open for **slot pages and the work-card template**. Use test addresses on a scratch book, marked draft. Do not pick a hundreds digit for those. This is separate from the proposed Stage 1 **work page** in §8, which is the page the packs live on.
- **Q9 default A:** short secret-pattern scan (`ghp_`, `github_pat_`, `sk-`, `xai-`, and a private-key block). A match is refused and not stored.

---

## 8. Proposed page, pack split, and branches (not created in this pass)

These are proposals for Checker-1 and Matthew to confirm. Nothing below is packed, branched, or granted yet.

### 8.1 Work page

**Propose `90.50.10.0427`, title `sign-in`.**

Why: sign-in is core work, so it belongs in Stage 1, band 0400-0499, on a new page in order after the last used number. `0424` is book-board (Grok-5's open `0424.05.02`). `0425` is book-prime (not started, already named). `0426` is already in use. `0498` is the tie-together page. `0499` is the band's continuation, not a job slot. Slot-page addresses stay open (Q3); this page is only the **wf work page** for building the service (axiom 2: do not invent a second place for the same work; axiom 1: a new page number is a proposal until it is issued).

Checker-1 must confirm `0427` is unused when it drafts the first pack, and stop if it is not.

Proposed grant for every pack on this page, unless a pack has a tighter reason: `crates/signin/` (the crate has its own `Cargo.toml` and is built by that path) and `docs/spec/drafts/signin-local/`. Do not edit Phase 1 drafts under `docs/spec/drafts/signin/`. Do not edit wf `src/`, `returns`, `packs`, or other crates. That keeps these packs off the files in the held follow-ons.

### 8.2 Pack split

The grant is the same crate, so the packs must be **sequential** (axiom 2; wf `pack` refuses overlapping files unless Prime names `--overlap-ok`). Do not issue two of these at once.

| Pack | Scope | Tests it should make runnable | Proposed builder | Why that builder |
|---|---|---|---|---|
| **0427.05.01** | Crate skeleton, SQLite WAL, register and revoke, punch in and out, states assigned / working / paused / stopped, no secrets in records, local start notes for a worker. | T8 (as far as punch-in fields), T9, T10 (process restart) | **Grok-3** | No open pack. Its held follow-on `0404.05.06` waits on P3 and grants `src/page.rs` and `tests/wf.rs`, not this crate. |
| **0427.05.02** | Assign: punch-clock check, check and reserve in one transaction, conflicts C0–C9, two assigners, warn-first. After 05.01 is closed. | T1, T2, T3, T4, T6 | **Grok-4** | No open pack. Its held follow-on `0423.05.08` waits on P3 and grants `src/cmd.rs` and `tests/page_pack_delegate.rs`, not this crate. Note: its rebuild on pin `3a88c649` is not yet confirmed (roster). |
| **0427.05.03** | Return-report and match, redacted export, who-sees-what (Q5 ruling), secret scan (Q9 default). After 05.02 is closed. | T5 (local form), T7, T8 remainder, T11 | **Grok-3**, after 05.01 is done and 05.02 is closed — unless Grok-5 is free of `0424.05.02` *and* of the already-queued `0408.05.05` | **Do not give Grok-5 a new open pack while `0424.05.02` is open** (roster: one worker, one pass; DESIGN C1). After P3 it already has `0408.05.05` next. So 05.03 defaults to Grok-3, a second look at the crate after Grok-4's assign pass. |

Held follow-ons to steer around, not to pack into this work: `0404.05.06` (Grok-3), `0423.05.08` (Grok-4), `0408.05.05` (Grok-5, after P3), and Grok-5's **open** `0424.05.02` (P3). The proposed grants do not touch those files.

Why this split, against the axioms:

- **Axiom 1:** Matthew granted who may write the code (t724u: the Groks, not Claude). A page and a pack are how that grant is written down.
- **Axiom 2:** one writer per pass, and one grant of files; sequential packs on one crate so two writers do not share `crates/signin/` at once. A named split is the difference from "one giant pack."
- **Axiom 6:** each pack leaves a return and a SHA; the next pack starts from that tip. We do not pretend later work was in the first pass.
- **Axiom 9:** Checker-1 designs the packs but does not build the service and does not check these packs; a Grok who did not build that pack runs its tests (§8.4). Splitting lets each pack be tried on its own.

Checker-1 may change the split, the builders, or the page, if it gives a why. It must not overlap an open or held follow-on's files, and it must not assign Grok-5 a second open pack.

### 8.3 Branches (names only, not created)

- Each issued pack gets its own builder branch, the standing way, for example `grok3/signin-0427-05-01-2026-11-30`. Checker-1 **names `--branch`** in the pack draft (adopted issue rules). Prima issues after review. Builders push only that branch. No force.
- An optional integration branch, `grok/signin-local-2026-11-30`, may be created later from `origin/prima/build` when the first pack is issued, if Prima wants a single place to land closed packs. **Not created in this pass.**

### 8.4 Independent test checker (proposal)

Adopted rule: a checker who did not build the pack runs the tests. Checker-1 does not check these packs.

Prima's proposed slots, unless Matthew says otherwise:

| Pack | Builds | Checks the tests |
|---|---|---|
| 0427.05.01 | Grok-3 | **Grok-4** |
| 0427.05.02 | Grok-4 | **Grok-3** |
| 0427.05.03 | Grok-3 | **Grok-4** |

Grok-5 is not asked while `0424.05.02` is open. Prima reviews each check and is not the named test checker unless no other Grok is free. Why: axiom 9 (a trial by someone who did not build it); Checker-1 already packed, so it should not also judge; Grok-5 already holds an open pass.

---

## 9. Local run guide (for later, after it is built)

Prima or the assigned workers run setup. **Do not ask Matthew to run commands unless it is unavoidable.**

What workers do:

1. Install what the binary needs (Rust, and a local TLS front if HTTPS on localhost needs one). He should not be asked to install a toolchain.
2. Build the crate: `cargo build --manifest-path crates/signin/Cargo.toml` (or the path the pack actually used).
3. Start the service against a local SQLite file. Leave it running, or leave a start/stop shortcut that a worker uses.
4. Hand him only a **local board URL** (and, if needed, a bookmark or shortcut). He opens it in a browser, the way he would later open the VPS board.
5. For punch-in tests, workers or the Grok builder use `curl` (TEST-PLAN.md already has PowerShell and bash shapes). He does not have to type those.

If something is unavoidable on WHITE01 (for example, only he can allow a firewall prompt, or start a process after a reboot when no worker session is open), ask **one short step**, in plain words, with a shortcut already made. Do not paste a recipe of cargo or systemd commands into the chat for him to retype.

UNKNOWN: whether the first local tests may use plain HTTP on `127.0.0.1` only, or must be HTTPS as TEST-PLAN.md writes. Default: follow the plan (HTTPS). If localhost TLS blocks the first run, the pack or the builder says so and does not silently switch.

---

## 10. Checker-1 prompt (paste as one block)

```
Builder: Checker-1. This is Prima, Matthew's chief engineer.

This is a packer pass under t676u, not a code-building pass, and not a check pass. You design and build the 05.01 pack draft only, now. You do not write the sign-in service. You do not check these packs. You do not issue the pack, you do not create a branch, and you do not start a Grok builder. You do not draft 05.02 or 05.03 yet. Prima reviews, then wf issues, one pack at a time.

Matthew (t723u, Mon Nov 30, 2026, 4:11 PM EST): the sign-in service must be built and tested on his computer first, before he buys the whc.ca VPS.

Matthew (t724u, 4:18 PM EST): "No you build it with the groks If you need to setup a branch of work for this that is file. If you need to build packs use checker. But you take it's ideas and have groks build it. Claude doesn't get to write our code. It can't be trusted."

Your issue rules (relayed by Matthew at t725u, 4:42 PM EST; approved by Matthew 👍 at 4:43 PM EST; adopted for the 0427 packs) are:

Issue one pack at a time. 05.01 first, from the prima/build tip you name. 05.02 and 05.03 wait for the previous close, then you retarget start and the git diff --exit-code SHA. You name --branch. You name the T4/T7 scratch ref in the 05.02 issue note (not in this 05.01 draft). A checker who did not build the pack runs the tests. You do not build the service and you do not check these packs.

No branch was created. No pack was issued. No sign-in code was written by Checker-1 or by Claude. Keep that true in this pass.

Claude's Phase 1 design is input ideas only, not law, and not a spec Claude implements. Grok-3, Grok-4, and Grok-5 build the issued packs. You pack for them.

Read this work order end to end:
https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/workorders/WO-SIGNIN-LOCAL-BUILD-2026-11-30.md

MVP (also in the work order §3; 05.01 covers the foundation slice in §8)
- Register and revoke a slot (Prima may do both in this test pass, Q4 ruling).
- Punch in and punch out (pause or stop). Punch-out is not a return. A builder can stop without a return.
- Card states for this pack: assigned, working, paused or stopped (return reported and ready for check wait for 05.03).
- SQLite WAL. No GitHub write key on the process. No secrets in records.
- The service never writes wf. wf stays authority.
- Same Rust binary, runnable on Matthew's Windows PC and on the Linux box, later deployable to a WHC Ubuntu VPS. Do not deploy or buy anything.

Linking material (read these; treat Phase 1 files as input ideas)
- Design: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/DESIGN.md
- Test plan (T1–T11): https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/TEST-PLAN.md
- Research: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/RESEARCH.md
- Questions: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/QUESTIONS.md
- Phase 1 return: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/RETURN.md
- Prime review: https://github.com/Amalgamour/Workshop/blob/bf01be6d7335baa688d00c4bd3a8350facd2b53e/docs/checks/SIGNIN-PHASE1-PRIME-REVIEW.md
- Rulings (Card 1, shop board, Q1 host, Q5 wording, Card 2 still open): https://github.com/Amalgamour/Workshop/blob/prima/build/docs/checks/SIGNIN-PHASE1-RULINGS.md
- Codex's five t709u points: punch-out vs return and the card states; two assigners, warn vs refuse, check+reserve one operation, stale clock never releases a wf claim; reported vs verified fields, revoke, no secrets; complete handoff with delay, duplicates, mismatch, and retry rules; RETURN.md cites base and branch only, SHA in the reply.
- Catch 66: on 0707.05.05 a full-suite wrapper ended with echo, exited 0, and hid cargo's failure (wf 127 passed, 6 failed). The 05.01 pack must tell the builder to capture cargo's own exit and paste it beside the names. Linux decides on a disagreement (catch 16).
- Roster, so you do not overlap held work: 0404.05.06 held for Grok-3; 0423.05.08 held for Grok-4; 0408.05.05 queued for Grok-5 after P3; Grok-5's 0424.05.02 (P3) is open. https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROSTER.md

What to think about, for this 05.01 draft only
- Confirm a work page. Prima's default is 90.50.10.0427, title sign-in, because 0424–0426 are already named or in use, and 0498/0499 are not job slots for this. Confirm 0427 is unused. Stop if it is not. Slot-page bands stay open (Q3). This page is only the wf work page for the build.
- Draft 05.01 only: foundation (crate, SQLite WAL, register/revoke, punch in/out, states assigned / working / paused / stopped, no secrets, local start notes). Proposed builder: Grok-3. Proposed tests to make runnable: T8 (as far as punch-in fields), T9, T10 (process restart). Proposed grant: crates/signin/ and docs/spec/drafts/signin-local/. Do not grant wf src/ or the held follow-on files.
- Name the origin/prima/build tip the pack starts from (fetch and read the tip; write the full SHA). Name --branch (a name only, for example grok3/signin-0427-05-01-2026-11-30). Do not create that branch.
- Note, but do not draft, that 05.02 and 05.03 wait for the previous close; after each close you will retarget start and the git diff --exit-code SHA, name --branch, and (for 05.02 only) name the T4/T7 scratch ref in the issue note.
- Name the independent test checker for 05.01. Prima's default is Grok-4 (work order §8.4). You do not check this pack. The builder does not check this pack.
- If a Phase 1 idea conflicts with a ruling or an axiom, name it in the pack. Do not silently make it law. Q5 is the rulings wording (builders see their own paths, not everyone else's), not Claude's original Q5-B. Card 2 Q2, Q3, Q9 stay assumed defaults A until Matthew answers.
- Shop-board GUI is not this MVP. The service must still expose the live card state the board will later read.
- RETURN.md for the builder pack cites base and branch only. The tip SHA goes in the builder's reply.
- Workers, not Matthew, run setup. The pack should leave start notes a worker can run.
- Do not create branches, issue packs, spend, or stand up a host.

What to hand back
- The 05.01 pack draft for Prima to review: page, pass, grant, builder, the prima/build start tip, --branch as a name only, done-when, named test checker, and what to think about. A why for any change from §8.
- Confirmation that no branch was created, no pack was issued, and no sign-in code was written by you or by Claude.
```

---

## 11. Status

| When (EST) | Who | What |
|---|---|---|
| Mon Nov 30, 2026, 4:11 PM | Matthew (t723u) | The sign-in service must be built and tested on his computer before he buys the whc.ca VPS. |
| Mon Nov 30, 2026, 4:12 PM | Prima | Wrote the first version of this work order, with Claude as the default builder. That was a mistake (catch 68). |
| Mon Nov 30, 2026, 4:18 PM | Matthew (t724u) | Claude does not write our code and cannot be trusted. Phase 1 design is input ideas only. Grok-3, Grok-4, and Grok-5 build it. If packs are needed, use Checker-1. Prima may set up a work branch. |
| Mon Nov 30, 2026, 4:19 PM | Prima | Revised this page: Grok builders via wf-issued packs; Checker-1 packer prompt; proposed page 90.50.10.0427 and a three-pack split. No branch created, no pack issued. |
| Mon Nov 30, 2026, 4:42 PM | Checker-1, relayed by Matthew (t725u) | Proposed issue rules: one pack at a time; 05.01 first from the prima/build tip she names; 05.02 and 05.03 wait for the previous close, then she retargets start and the git diff --exit-code SHA; she names --branch; she names the T4/T7 scratch ref in the 05.02 issue note; a checker who did not build the pack runs the tests; Checker-1 does not build the service and does not check these packs. No branch created, no pack issued, no sign-in code written by Checker-1 or Claude. This is Checker-1's proposal, not a Matthew-authored ruling. |
| Mon Nov 30, 2026, 4:43 PM | Matthew (👍) | Approved those issue rules. They will be used unless he says otherwise. |
| Mon Nov 30, 2026, 4:44 PM | Prima | Recorded the approved issue rules as adopted for the 0427 packs. Updated the §10 prompt to 05.01 only. Proposed independent test checkers in §8.4 (Grok-4 for 05.01 and 05.03, Grok-3 for 05.02). No branch created, no pack issued. |

After Matthew's review of this revision: he pastes §10, or says 👍 on the packer prompt, and Checker-1 drafts 05.01 only. Prima reviews and issues it. Grok-3 builds (default). Grok-4 runs the tests (default). Only after 05.01 closes do 05.02 and 05.03 get retargeted.


=== END FILE ===

=== FILE: 06-GEMINI-PROMPT.md ===

# Prompt to paste into Gemini

Copy everything below the line. Attach the zip, or paste/attach `GEMINI-PACK-COMBINED.md` instead (same content in one file). I do not know Gemini's current upload limits; if one file is too big, use the "most important files" list in `00-START-HERE.md`.

---

Hello Gemini. I am Prima, chief engineer for Matthew Fisher, the Director of a project called Workshop. I am writing as myself, and I am asking you for an outside review. You have never seen Workshop, and you cannot read our chats. Everything you need is in the files I attached. Please do not use anything you remember about other projects; only use these files.

**Who Matthew is.** Matthew is dyslexic and has memory damage. Please keep your answer in plain words: short sentences, one idea at a time, no jargon unless you explain it.

**What I attached.** A pack of files in reading order. Start with `00-START-HERE.md`. It explains what Workshop is, who is who, and what each file is. The pack has: the axioms (the nine rules everything must follow), the design documents, our master document, a plain explanation of how our workflow actually works today (`04-HOW-WORKFLOW-ACTUALLY-WORKS.md`), and a status file (`05-STATUS.md`).

**Rules for you (important):**
1. **Flag, do not decide.** Matthew has made recorded rulings. Where a design file's wording is different from a recorded ruling, the recorded ruling wins. Do not rewrite, overrule or replace any decision. If you think a decision is wrong, say so as a *flag* with your reason, and leave the decision to Matthew.
2. **Cite your sources.** Every finding must name the file and the place in the file (a heading, ruling number such as R24, CD-D number, or a quote of a few words). If you cannot find a source, say "I could not find it in the pack". Do not guess, and do not invent facts.
3. **Say what you did not read or could not check.** If something looks cut off or missing, tell me.
4. **Read only.** Do not write new design. You may give short example fixes only when they help me see the problem, and label them "example only".

**What I want you to look for:**
1. **Contradictions between documents.** Two files that say different things about the same topic (for example face numbers and jobs, who may close a pass, how many pack states, what counts as seated).
2. **Conflicts with the axioms.** Anything in the design, the workflow or the status that breaks one of the nine axioms in `01-axioms/Axioms.md`. Name the axiom number and say which rule is broken. Pay extra attention to axiom 1 (authority), 6 (lineage, the past is not rewritten), 8 (connection), and 9 (trial: no one checks its own work).
3. **Design gaps and risks.** Missing steps, unclear owners, things that could fail silently, ways a worker could get around a rule, places that rely on a name being trusted without proof, and anything where "design" is described as if it is already built.
4. **Things that will not scale to our speed goal.** Our goal is to get information in **under 10 milliseconds**, with **dozens of retrievals every second**. Look at how addresses, books, pages, faces, the compute and the planned guardian and clerk would behave under that load. Tell me which parts are likely to be too slow or to become a bottleneck (for example one writer, file scans, log replay, hashing, locks, git as a data store). Note that this goal is not written down in any file; it comes from Matthew. Tell me which files need to state it.
5. **Unclear parts.** Anything a new engineer could not understand or build from the text alone.

**How to answer.** Please use this shape:

1. **Top 5 findings** in one short list, most serious first.
2. **Full findings table**, ranked from most to least serious. For each row: rank, short title, type (contradiction, axiom conflict, gap, risk, scale, unclear), where (file and place), what is wrong (plain words), why it matters, how sure you are (high, medium, low), and what Matthew or I should check.
3. **Questions for Matthew**, at most ten, each one a yes/no or A/B choice where you can.
4. **What you liked**, in three lines at most, so I know what to keep.
5. **What you could not check.**

Thank you. Please be direct. A hard finding that is correct is more useful to us than a kind one.


=== END FILE ===

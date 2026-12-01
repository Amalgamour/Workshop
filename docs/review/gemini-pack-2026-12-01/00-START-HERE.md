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

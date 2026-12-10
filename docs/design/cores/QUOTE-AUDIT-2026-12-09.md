# Quote audit — stages 2–9 core designs

**Date:** 2026-12-10
**Branch:** `cursor/stage2-cores-2026-12-09`
**Review:** REVIEW-20 @ `253ad109`; **REVIEW-21** narrow quote corrections @ this commit.

Scope: Matthew quoted sentences on stage 2–9 `*Core Design.html` pages. Excludes `wf Core Design.html`, `Pack Design.html`, `core-template.html`.

**Quotes checked:** 65
**Quotes corrected (REVIEW-20):** 2
**REVIEW-21 corrections:** S2-D10 (t813u); C1 ×5 Band Open (Matthew C1 answer); S2-D8 → Answered (Follow-up A, unquoted); D156 (t798u); S3-Q6 t310u spacing.
**Citation fix:** S2-Q1 Answered — removed t829u/t830u (night-plan messages; framing only).

**Branch sources added:** `docs/review/DIRECTOR-WORDS-t813u.md`, `docs/review/DIRECTOR-WORDS-t828u.md`.

---

### `stage2/Band Open Core Design.html` · C1
- **Quote:** "Yes that is correct."
- **Attribution:** wf is the compute and holds every template (wf Core Design lead).
- **Source:** wf Core Design.html Decided C1 (Matthew answer; lead explains)
- **Status:** corrected REVIEW-21

### `stage2/Band Open Core Design.html` · S2-D8
- **Quote:** They need to be built before a Prime can open a Stage 2 band this way (no quotes — not Matthew's words)
- **Attribution:** STAGE-PAGE-SPACES-NOTES.md Follow-up A — notes, not Matthew's words.
- **Source:** STAGE-PAGE-SPACES-NOTES.md Follow-up A
- **Status:** moved to Answered REVIEW-21 (design note, not quoted ruling)

### `stage2/Lock the Door Core Design.html` · S2-D4
- **Quote:** "a separate machine account owns books/; writer list moves out of books/; refuse, not cut; fsync"
- **Attribution:** Roadmap Stage 2 built list (framing). Source: ROADMAP-2026-11-18.md §3 Stage 2 bullets.
- **Source:** ROADMAP-2026-11-18.md
- **Status:** corrected this pass

### `stage2/NN00 Register Core Design.html` · S2-D5
- **Quote:** "The register should be controlled by the compute, the compute is the heart of the system.  A prime can create a band for work.  But it should all be templated.  So we need the templates done up."
- **Attribution:** Note 1. Source: STAGE-PAGE-SPACES-NOTES.md lines 15–25.
- **Source:** STAGE-PAGE-SPACES-NOTES.md
- **Status:** already verbatim

### `stage2/NN00 Register Core Design.html` · S2-D6
- **Quote:** "Door is a symbol of the band's sentinels that is the NN00 and NN99 on a band.  … NN00 is the door into the location. NN99 points to the continuation.  Which is a NN00<>NN99<>NN00... and so on."
- **Attribution:** Note 2 verbatim (ellipsis in middle). R13 remains seated — amendment Follow-up C.
- **Source:** docs/spec/STAGE-PAGE-SPACES-NOTES.md Note 2
- **Status:** already verbatim (ellipsis excerpt)

### `stage2/NN01 Master Core Design.html` · S2-D7
- **Quote:** "NN01 should be the master authority, lead, frame of the work"
- **Attribution:** Q2 cite in STAGE-PAGE-SPACES.md §1.2 and frame doc.
- **Source:** STAGE-PAGE-SPACES.md
- **Status:** already verbatim

### `stage2/Sign-in and Writer Core Design.html` · t823u
- **Quote:** "The notes are part of the return. … The 06 isn't for workers it's for leads."
- **Attribution:** Worker note in return; face 06 for leads. wf Core Design / Pack Design v5.
- **Source:** Pack Design.html t823u · 1 card (ellipsis excerpt)
- **Status:** already verbatim

### `stage2/Sign-in and Writer Core Design.html` · t828u
- **Quote:** "Ready should be the state where it's ready for building. The return is after it's been completed."
- **Attribution:** Matthew to Prima, 2026-12-09. Adds to t823u pass cycle; does not replace it.
- **Source:** docs/review/DIRECTOR-WORDS-t828u.md
- **Status:** already verbatim

### `stage2/Sign-in and Writer Core Design.html` · D156
- **Quote:** "A sub prime should already have it's authority it needs to do this work. This is what is breaking it. It should be able to complete the work in the pages, check the MPV of the goals. Then it comes back to yoyu. You waste resources when I run everything through grok bots."
- **Attribution:** DECISIONS-INDEX D156 (Matthew t798u); close stays with Lead/Prime.
- **Source:** docs/design/DECISIONS-INDEX.md D156
- **Status:** corrected REVIEW-21

### `stage2/Stage 2 Labs Core Design.html` · t432
- **Quote:** "The labs should be a separate page in it's own band.  we might have 10 stage bands but only need 30 labs for all of it.  We want those labs to be reusable.  So a seperate band for storing them makes sense to me."
- **Attribution:** DIRECTOR-WORDS-t432.md plain words on Q9.
- **Source:** docs/review/DIRECTOR-WORDS-t432.md
- **Status:** corrected REVIEW-20

### `stage2/Stage 2 Labs Core Design.html` · S2-D9
- **Quote:** "It should live at 1700-1799."
- **Attribution:** Matthew's answer Note 5 (STAGE-PAGE-SPACES-NOTES). Drops shared 0700 for Stage 2+.
- **Source:** STAGE-PAGE-SPACES-NOTES.md
- **Status:** already verbatim

### `stage2/Stage 2 Overview Core Design.html` · S2-D10
- **Quote:** "So be careful about over working.  We are aiming for a complete loop weakness in if only prime can close does need to be done.  But later.  This is like adding locks to the doors before the framing is completed."
- **Attribution:** These cores show shape; enforcement detail is named as later. DIRECTOR-WORDS-t813u.md (Matthew, t813u).
- **Source:** docs/review/DIRECTOR-WORDS-t813u.md
- **Status:** corrected REVIEW-21

### `stage2/Stage 2 Overview Core Design.html` · S2-D2
- **Quote:** "N4 is the dev space we start with.  N0 is the location the MPV, specs, design, docs,  N7 is the labs space, everything else is TBD.  We don't have work for them yet."
- **Attribution:** Matthew widget answer, Note 6 (STAGE-PAGE-SPACES-NOTES.md). Stage 2 N4 = 1400–1499 per §2 table.
- **Source:** STAGE-PAGE-SPACES-NOTES.md
- **Status:** already verbatim

### `stage2/Stage 2 Overview Core Design.html` · S2-D1
- **Quote:** "It should live at 1700-1799.  1000-1999 is stage 2 N7 is the normal place for labs.  So labs band would be 1700-1799"
- **Attribution:** Stage 2 thousand and N7 labs band. Source: STAGE-PAGE-SPACES-NOTES.md Note 5 (Matthew).
- **Source:** STAGE-PAGE-SPACES-NOTES.md
- **Status:** already verbatim

### `stage3/Band Open Core Design.html` · C1
- **Quote:** "Yes that is correct."
- **Attribution:** wf is the compute and holds every template (wf Core Design lead).
- **Source:** wf Core Design.html Decided C1
- **Status:** corrected REVIEW-21

### `stage3/First Proof Core Design.html` · S3-D5
- **Quote:** "proof one model acts on another's review, nothing typed by hand"
- **Attribution:** ROADMAP-2026-11-18.md §3 Stage 3 unlocks line (plan text).
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage3/Guardianship Rule List Core Design.html` · S3-D3
- **Quote:** "Rules block; AI flags."
- **Attribution:** GUARDIAN-LAYER.md §2 principle 1 (relayed decision). Proposal until Director confirms Q1.
- **Source:** GUARDIAN-LAYER.md
- **Status:** already verbatim

### `stage3/Guardianship Rule List Core Design.html` · S3-D4
- **Quote:** "The guard is separate from the kernel."
- **Attribution:** §2 principle 2. wf must call on every job and return. Proposal until Director confirms Q1 (S3-Q7).
- **Source:** docs/spec/drafts/GUARDIAN-LAYER.md §2 principle 2
- **Status:** already verbatim

### `stage3/Guardianship Rule List Core Design.html` · S3-Q6 · YES
- **Quote:** "What is the why?  If the why is bad, it's an automatic flag for the model." (t310u) · "Where is the authority for this action." (t311u)
- **Attribution:** Instruction guard ≠ guardianship. Cross-link only here. Do not merge (GUARDIAN-LAYER Q9). Prima answer, 2026-12-09.
- **Source:** DIRECTOR-WORDS-t310u.md · DIRECTOR-WORDS-t311u.md
- **Status:** corrected REVIEW-21 (t310u double space); already verbatim t311u

### `stage3/NN01 Master Core Design.html` · S2-D7
- **Quote:** "NN01 should be the master authority, lead, frame of the work"
- **Attribution:** STAGE-PAGE-SPACES.md §1.2 — same role at 2001 / 2401 / 2701.
- **Source:** STAGE-PAGE-SPACES.md
- **Status:** already verbatim

### `stage3/Stage 3 Labs Core Design.html` · S3-D6
- **Quote:** "Later, building and testing the guard (code, tests) belongs in Stage 3 N4 (2400-2499), with trials in N7 (2700-2799)."
- **Attribution:** GUARDIAN-LAYER.md §3 Option A (draft prose).
- **Source:** GUARDIAN-LAYER.md
- **Status:** already verbatim

### `stage3/Stage 3 Overview Core Design.html` · S3-D2
- **Quote:** "Rules block; AI flags."
- **Attribution:** GUARDIAN-LAYER.md §2 principle 1 (proposal until Q1 confirm).
- **Source:** GUARDIAN-LAYER.md
- **Status:** already verbatim

### `stage4/Band Open Core Design.html` · C1
- **Quote:** "Yes that is correct."
- **Attribution:** wf is the compute and holds every template (wf Core Design lead).
- **Source:** wf Core Design.html Decided C1
- **Status:** corrected REVIEW-21

### `stage4/Five-Step Write Core Design.html` · S4-D5
- **Quote:** "a delivery id can't change its content"
- **Attribution:** R37 item 2 (DIRECTOR-RULINGS.md); ties to B6 lost-reply row.
- **Source:** DIRECTOR-RULINGS.md
- **Status:** already verbatim

### `stage4/Journal Core Design.html` · S4-D9
- **Quote:** "Design with a min and a max, so we can shift the amount of logging we do up or down, we don't really know how much information we should be capturing in a log yet."
- **Attribution:** DIRECTOR-RULINGS.md R37 item 9 (Director's words, t210u batch).
- **Source:** DIRECTOR-RULINGS.md
- **Status:** already verbatim

### `stage4/Locked Face 00 Core Design.html` · S4-D6
- **Quote:** "Ok so on face 00 think of it like windows registry. We have fields that nevere change and lock, like it's address, it's title, it's page type. Others could change. We can have a split on this."
- **Attribution:** DIRECTOR-RULINGS.md R36 (t200u).
- **Source:** DIRECTOR-RULINGS.md
- **Status:** already verbatim

### `stage4/NN01 Master Core Design.html` · S2-D7
- **Quote:** "NN01 should be the master authority, lead, frame of the work"
- **Attribution:** STAGE-PAGE-SPACES.md §1.2 — same role at 3001 / 3401 / 3701.
- **Source:** STAGE-PAGE-SPACES.md
- **Status:** already verbatim

### `stage4/NN01 Master Core Design.html` · S4-D10
- **Quote:** "the storage Matthew ruled for, on a proven base; Part F re-run on it."
- **Attribution:** ROADMAP-2026-11-18.md §3 Stage 4 unlocks (plan text).
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage4/Page Index and Chain Hash Core Design.html` · S4-D4
- **Quote:** "I agree"
- **Attribution:** R32 item 3 — face 00 holds type and face list; face positions in page index (DIRECTOR-RULINGS.md).
- **Source:** DIRECTOR-RULINGS.md
- **Status:** already verbatim

### `stage4/Recovery and Power-Cut Test Core Design.html` · S4-D8
- **Quote:** "recovery rule and power-cut test"
- **Attribution:** ROADMAP-2026-11-18.md §3 excerpt. Full Stage 4 built list on Overview S4-D1.
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage4/Small Files Core Design.html` · S4-D2
- **Quote:** "Yes we can keep small files then have the ability to export books later."
- **Attribution:** DIRECTOR-RULINGS.md R26 (t171u).
- **Source:** DIRECTOR-RULINGS.md
- **Status:** already verbatim

### `stage4/Small Files Core Design.html` · S4-D3
- **Quote:** "So no it doesn't need to be. It can just be code. for every face other then 04."
- **Attribution:** DIRECTOR-RULINGS.md R27 (t171u).
- **Source:** DIRECTOR-RULINGS.md
- **Status:** already verbatim

### `stage4/Stage 4 Overview Core Design.html` · S4-D10
- **Quote:** "the storage Matthew ruled for, on a proven base; Part F re-run on it."
- **Attribution:** ROADMAP-2026-11-18.md §3 Stage 4 unlocks (plan text).
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage4/Stage 4 Overview Core Design.html` · S4-D1
- **Quote:** "recovery rule and power-cut test; move to small files (R26, R27); page index and chain hash (B5); five-step write (B6); locked face 00 fields (R36); start-up check (K5)."
- **Attribution:** ROADMAP-2026-11-18.md §3 Stage 4 built (plan text).
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage5/Band Open Core Design.html` · C1
- **Quote:** "Yes that is correct."
- **Attribution:** wf is the compute and holds every template (wf Core Design lead).
- **Source:** wf Core Design.html Decided C1
- **Status:** corrected REVIEW-21

### `stage5/Bots Read from Compute Core Design.html` · S5-D2
- **Quote:** "bots read messages from the compute, never from each other directly."
- **Attribution:** ROADMAP Stage 5 built bullet.
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage5/NN01 Master Core Design.html` · S2-D7
- **Quote:** "NN01 should be the master authority, lead, frame of the work"
- **Attribution:** STAGE-PAGE-SPACES.md §1.2 — same role at 4001 / 4401 / 4701.
- **Source:** STAGE-PAGE-SPACES.md
- **Status:** already verbatim

### `stage5/NN01 Master Core Design.html` · S5-D4
- **Quote:** "today bots talk outside the record, and the WF bench found questions and observer findings lost in chat. After this, every word between bots can be checked by a person."
- **Attribution:** ROADMAP-2026-11-18.md §3 Stage 5 unlocks (plan text, verbatim).
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage5/Stage 5 Overview Core Design.html` · S5-D4
- **Quote:** "today bots talk outside the record, and the WF bench found questions and observer findings lost in chat. After this, every word between bots can be checked by a person."
- **Attribution:** ROADMAP-2026-11-18.md §3 Stage 5 unlocks (plan text, verbatim).
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage5/Stage 5 Overview Core Design.html` · S5-D2
- **Quote:** "every message is a log entry on a page, hash-chained like the WF log; nothing can be edited or lost; each message names sender, recipient and what it answers; bots read messages from the compute, never from each other directly. Prima's proposal: messages about a pass land on that page's log."
- **Attribution:** ROADMAP-2026-11-18.md §3 Stage 5 built (plan text).
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage5/Stage 5 Overview Core Design.html` · S5-D1
- **Quote:** "I think we need a system like the grok bots ability to talk to each other for but we have the compute to do. So we keep the hold system honest from breaking or drifting."
- **Attribution:** ROADMAP-2026-11-18.md Stage 5 (Matthew, t288u).
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage5/Who May Message Whom Core Design.html` · Ax.1
- **Quote:** "Authority is granted, never claimed. A person holds it, in full or in part, and grants it on. Compute enforces it. A model works within it. That is the order. The live record is where authority is kept: location, state, and a lawful connection decide what is live. A draft, a copy, or a memory does not outrank it. Two live claims with no lawful connection: halt, and raise it to whoever holds more. Do not choose."
- **Attribution:** docs/spec/Axioms.md axiom 1 — verbatim.
- **Source:** Axioms.md
- **Status:** already verbatim

### `stage6/Band Open Core Design.html` · C1
- **Quote:** "Yes that is correct."
- **Attribution:** wf is the compute and holds every template (wf Core Design lead).
- **Source:** wf Core Design.html Decided C1
- **Status:** corrected REVIEW-21

### `stage6/Copy Check Core Design.html` · R35 · 1
- **Quote:** "Yes this is where the elevate comes in. If the comp can't solve according to it's code, it gives it to the model, if the model can't solve to a high degree of certainty. then it goes to the person."
- **Attribution:** DIRECTOR-RULINGS.md R35 item 1 (Matthew, t197u).
- **Source:** DIRECTOR-RULINGS.md
- **Status:** already verbatim

### `stage6/Menus Core Design.html` · S6-D4
- **Quote:** "models get short menus, not whole books"
- **Attribution:** ROADMAP unlock (partial cite on Menus core).
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage6/Menus Core Design.html` · R35 · 2
- **Quote:** "Yes of course, a page might contain the piece of a story. As such it might be broken into a number of sections perhaps dozens or more. So instead of the model eating everything it only gets what it needs."
- **Attribution:** DIRECTOR-RULINGS.md R35 item 2 (Matthew, t197u).
- **Source:** DIRECTOR-RULINGS.md
- **Status:** already verbatim

### `stage6/Menus Core Design.html` · R35 note
- **Quote:** "Yes the menu is how the compute handles giving information to a model. If a model has a general query about \"Jim\" for example. The compute might have \"jim\" as a key word in 4 pages. instead of handing the model all the data in those pages it hands it the menu. So the model can decide what it should request first."
- **Attribution:** DIRECTOR-RULINGS.md R35 note (Matthew, t198u).
- **Source:** DIRECTOR-RULINGS.md
- **Status:** already verbatim

### `stage6/NN01 Master Core Design.html` · S2-D7
- **Quote:** "NN01 should be the master authority, lead, frame of the work"
- **Attribution:** STAGE-PAGE-SPACES.md §1.2 — same role at 5001 / 5401 / 5701.
- **Source:** STAGE-PAGE-SPACES.md
- **Status:** already verbatim

### `stage6/NN01 Master Core Design.html` · S6-D4
- **Quote:** "models get short menus, not whole books; hard cases reach Matthew only when compute and a model cannot settle them."
- **Attribution:** ROADMAP-2026-11-18.md §3 Stage 6 unlocks (plan text).
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage6/Stage 6 Overview Core Design.html` · S6-D4
- **Quote:** "models get short menus, not whole books; hard cases reach Matthew only when compute and a model cannot settle them."
- **Attribution:** ROADMAP §3 Stage 6 unlocks (plan text).
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage6/Stage 6 Overview Core Design.html` · S6-D2
- **Quote:** "elevation desk (T7), menus (T3), copy check (T6), journal and day view (T9), preflight (T8), retire and promote (T12), book export (T11), handbacks (B12). WF moves inside the compute: \"Build it in rust because it's going to become part of the core.\" (t268u:5)"
- **Attribution:** ROADMAP §3 Stage 6 built (plan text).
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage6/Stage 6 Overview Core Design.html` · S6-D1
- **Quote:** "Build it in rust because it's going to become part of the core."
- **Attribution:** ROADMAP-2026-11-18.md Stage 6 (Matthew, t268u:5).
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage6/WF Inside Compute Core Design.html` · S6-D1
- **Quote:** "Build it in rust because it's going to become part of the core."
- **Attribution:** ROADMAP Stage 6 built (Matthew, t268u:5).
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage7/Body-shop Portal Core Design.html` · U7
- **Quote:** "You log in, see both boards, and assign or move work. Every assign or move is a command to the compute, written in the log. A drag that only changes the screen is not allowed."
- **Attribution:** ROADMAP-2026-11-18.md §U7 · Prima's proposal, not seated.
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage7/Status Strip Core Design.html` · t259u · 2.5
- **Quote:** "Yes we need this to be part of it.  lead model and person need this part.  It's hard right now to keep in my mind everything that is going on. which is what we are doing."
- **Attribution:** DIRECTOR-WORDS-t259u.md (Matthew, t259u).
- **Source:** docs/review/DIRECTOR-WORDS-t259u.md
- **Status:** already verbatim

### `stage7/Workshop on Matthew's Machine Core Design.html` · t212u
- **Quote:** "So here is what I am thinking.  I want cursor to build a localized version of this in my local  space."
- **Attribution:** DIRECTOR-WORDS-t212u.md (Matthew, t212u).
- **Source:** docs/review/DIRECTOR-WORDS-t212u.md
- **Status:** already verbatim

### `stage7/Workshop on Matthew's Machine Core Design.html` · t212u
- **Quote:** "We are going to setup a workflow system, as a book for you giving work.  I can hand that to cursor or grok builder.  Grok builder is cheap and we need to build it back into our design."
- **Attribution:** DIRECTOR-WORDS-t212u.md · request, not ruling.
- **Source:** docs/review/DIRECTOR-WORDS-t212u.md
- **Status:** already verbatim

### `stage8/Compute Runs the Work Core Design.html` · t226u:9
- **Quote:** "Yes I agree, can we make that work now?  I wasn't sure we could do it at this stage, but yes the workshop design is for this workflow to be fully automated with compute doing status and prompting models to work.  We use prompts between model and compute to run the work.  This is a forunning to that system."
- **Attribution:** DIRECTOR-WORDS-t226u.md:9 (Matthew, item 2).
- **Source:** docs/review/DIRECTOR-WORDS-t226u.md
- **Status:** already verbatim

### `stage8/Compute Runs the Work Core Design.html` · t259u · 2.6
- **Quote:** "That is right, when a model finishes it's work it pings the compute so the compute can file the completed 05."
- **Attribution:** DIRECTOR-WORDS-t259u.md.
- **Source:** docs/review/DIRECTOR-WORDS-t259u.md
- **Status:** already verbatim

### `stage8/Several Models on One Page Core Design.html` · t262u
- **Quote:** "The page is the what the compute sits in.  person, model sit outside, sometimes multiple models can sit at this."
- **Attribution:** DIRECTOR-WORDS-t262u.md (Matthew, t262u).
- **Source:** docs/review/DIRECTOR-WORDS-t262u.md
- **Status:** already verbatim

### `stage8/Stage 8 Overview Core Design.html` · S8-D4
- **Quote:** "If we build a driving game.  We would break it into pages, each on to achieve a different piece.  With a page for completing the work.  Maybe it's 50 pages of work."
- **Attribution:** ROADMAP §3 · t239u:10 · S8-A5.
- **Source:** ROADMAP-2026-11-18.md · DIRECTOR-WORDS-t239u.md
- **Status:** already verbatim

### `stage9/Every Bot Gives Input Core Design.html` · t288u
- **Quote:** They all get input.
- **Attribution:** ROADMAP Stage 9 (Matthew, t288u) — theme on Overview.
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage9/Matthew Picks the Game Core Design.html` · t289u
- **Quote:** Next week I'll share with you the ledger based game idea I have.
- **Attribution:** ROADMAP · verbatim · not default (S9-A7).
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage9/Stage 9 Overview Core Design.html` · t288u
- **Quote:** Let the team know when we succeed we'll build a game. They all get input. The more we grow the more fun we can have.
- **Attribution:** ROADMAP Stage 9 (Matthew, t288u).
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

### `stage9/Stage 9 Overview Core Design.html` · t290u
- **Quote:** It's also build on seqaddr.
- **Attribution:** ROADMAP Stage 9 (Matthew, t290u).
- **Source:** ROADMAP-2026-11-18.md
- **Status:** already verbatim

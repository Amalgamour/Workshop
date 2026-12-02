# DRAFT — Face 06 as the page's handoff memory (rev 2)

**Rev 2 (2026-12-02)** folds in Matthew's answers to F1–F3 (§8). The source is Matthew in chat with Claude, 2026-12-02; the message id and EST time are unconfirmed. Rev 1: `c302ae9a`.

**DRAFT. Proposal, not seated. Design only, no code (t724u).** Nothing here is built.
Designer: Claude. Asked for by Matthew on 2026-12-02:
- His question: "when I created 06 It was first so a model had a location it could place its insides into a page. It's not that anymore. So how would you adjust and make it more useful. It might just be a stale idea."
- His go: "Yes, write it up".

Base: `prima/build` at `6f1986bad837a9d2447895250e00b5b8a94870fe`.

Cite keys:
- **SEQ**: `docs/spec/seqAddr.md`
- **DECISIONS-INDEX Dn**: `docs/design/DECISIONS-INDEX.md`
- **CD-Dn**: Workshop Core Design v17
- **SQ-n**: SeqQL proposal rev 3 (`claude-build/seqql-proposal-2026-12-02`)

A guess is marked **UNKNOWN**.

---

## 0. The answer in five lines

1. **Face 06 isn't stale. Its job has narrowed.** The other faces each took a job: 05 holds the work and the return, 09 is the log, and 04 is the person's why. What no face holds is **what a model learned that isn't the deliverable.**
2. Make face 06 the page's **handoff memory**: one note per session, filled from a short template, written for the next model on that page.
3. The clerk **serves recent notes in the next pass's pull**, so the next model starts where the last one stopped.
4. Prime (the lead) **reviews the notes at close** and promotes lessons that last, by a recorded step. They can go to the face 05 seat, to the new **face 06 seat** (the page's "read this first" instructions, which only the lead controls; §2.1), or to the template book. Notes themselves are never edited.
5. This builds on what's already written: one counter per session (SEQ §5.1; DECISIONS-INDEX D39), the working-path note fields (DECISIONS-LOG D420), and the 05 seat's "lessons learned" (SEQ §5.7).

---

## 1. Why this file exists

- **The problem it solves.** `docs/spec/AGENTS.md` lists the business requirements:
  - "Intelligence bleeds so reliablity is important."
  - "Record: Intelligence that doesn't take notes and review them is processes not recovered."
- Models forget between sessions. A return records what was delivered, not the dead ends, the surprises or the half-finished thinking. The next model on the page pays for that loss again.
- **Axiom 2.** We reuse face 06's existing job ("models leaving information: one counter per session", SEQ §5.1) and the working-path fields. We don't invent a new face.
- **Axiom 6.** Notes are written once and never edited. Lessons move forward by new entries that cite them.

---

## 2. Where face 06 sits among the faces

| Face | Holds | Written for | Changes |
|---|---|---|---|
| 01 | goals and MVP | the model doing the work | editable fields, tracked (CD-D57) |
| 04 | the why, long form | a person | the Google Docs way (R29) |
| 05.NN | a pass and its return: what was delivered and why | the lead and the checker | new entries only |
| 05 seat | the reviewed best version of the pass, and its **lessons learned** | the next builder of this pass | seated (SEQ §5.7) |
| **06 seat** | **the page's "read this first" instructions for any model working on it** | **every model on this page, before anything else** | **only the lead writes it; tracked edits (CD-D57); see §2.1** |
| **06.NN** | **one session's handoff note: what the model did, tried, learned, where it stopped, and what the next model needs** | **the next model on this page** | **written once, never edited; never seated** |
| 09 | the page's log, every change | the record (the compute) | append only (R28) |

So the 06 notes are **raw and per-session**. The two seats and the template book are **reviewed and lasting**. A lesson leaves a note only through the lead's review (§4, step 6).

### 2.1 The face 06 seat (F2, Matthew's direction)

Matthew, 2026-12-02: "The only seat on 06 would be controlled by the lead model. So it could seat instructions for other models to look at first. Then all other entries would be in ascending order."

**The shape.** It copies how face 05 already works (SEQ §5.7, t511, t512):

| Address | What it is |
|---|---|
| `DD.SS.BB.PPPP.06` (no counter) | **the seat**: the page's standing instructions for models, read first |
| `DD.SS.BB.PPPP.06.00` | the board: every note counter and its tail |
| `DD.SS.BB.PPPP.06.01`, `.02`, ... | the session notes, in ascending order, one per session |

**Rules:**
- **Only the lead writes the seat.** That's Prime, or whoever holds the lead level on that page's shelf or desk (SQ-1). Workers, checkers and sub-leads can't write it. They can propose a change through a note's `unresolved` field.
- The seat's fields are editable and every change is tracked (CD-D57). Old versions stay readable (axiom 6).
- The seat holds **instructions, not a diary**: current gotchas, the order to do things in, what not to touch, and pointers to the pages that matter. Each line cites the note or ruling it came from (axiom 8).
- The pull serves **the seat first**, then the recent notes (§4, step 4).

**My view: yes, this is the right shape.**
- It fits the fractal rule (axiom 2), because 05 already works as seat, board and counters.
- It gives the next model a short, reviewed briefing instead of making it read every note.
- It keeps raw notes raw, because only the lead turns them into instructions.

**What it needs to stay clear.** With three reviewed places, each holds a different scope:

| Scope | Place | Example |
|---|---|---|
| running **this pass** again | the 05 seat's lessons learned (SEQ §5.7) | "pass 05.02 needs the 05.01 return as its test input" |
| anyone working on **this page** | the **06 seat** | "read page 1404's check wording before writing checks here" |
| every page **of this kind** | the template book (CD-D37) | "every return template uses the exact 40-hex commit check" |

When a lesson fits more than one scope, it goes to the widest scope that's true, and the narrower places cite it instead of copying it.

**This needs a spec change.** SEQ §5.7 says "Face 06 is counted and is never seated." Seating 06 changes that line, the same way t511 and t512 changed it for face 05. Prima should record it as a seqAddr amendment once Matthew confirms. The notes themselves are still never seated, so kernel Q35 ("can 06 notes be seated?") is answered as **no** for notes and **one lead-controlled seat** for the face.

---

## 3. A note's fields

The template sits on face 02 of a note template in the template book. Each field has its check beside it (CD-D7), and the model sees the checks (CD-D10).

**From the working path (DECISIONS-LOG D420; Director's v2:83-87; DECISIONS-INDEX D39):**

| Field | Filled by | What it holds | Check |
|---|---|---|---|
| `by` | the clerk | the model (or person) and its level | must match the log entry's writer |
| `date` | the clerk | the session's start and end times, from the server clock | must match the log |
| `refs` | the model | the pages it refers to, by page number and title (SQ-1; CD-D42). The clerk stores the addresses | each ref resolves inside the writer's grant; one that can't be opened is `7.8` |
| `why` | the model | why this note exists | required |
| `unresolved` | the model | findings or questions left open | may be "none", with a why |

**Added here for the handoff (proposal):**

| Field | What it holds | Check |
|---|---|---|
| `pass` | the pass worked on (`05.NN`), filled by the clerk at punch-in | must be the open pass the session was punched in on |
| `doing` | one or two lines: what I was working on | required |
| `tried` | what I tried that didn't work, and why | may be "none" |
| `learned` | what I learned that the next model should know | may be "none" |
| `stopped-at` | exactly where I stopped | required |
| `next` | what the next model needs to do or know first | required |

- **State is not a field.** A note is a counter, so its tail holds its state (DECISIONS-LOG D420; SEQ §4). Proposed tails: `open` while the session runs, and bare (closed) when it ends.
- **Keep it short.** Each field is a few lines. Long material belongs in the return or in face 04.
- **No secrets.** The read-only secret check runs on every note before it's written (CD-D54).

---

## 4. A note's life

1. **Punch-in.** The clerk opens `06.NN`, the next free counter (tail `open`). It stamps `by`, `date` (start) and `pass`. One counter per session, never reused across sessions (SEQ §5.1). DECISIONS-LOG D420 notes that some kernel 06.01 notes hold several passes in one counter; that isn't repeated.
2. **During the session.** The model may add to its open note. Each addition is a new, tracked entry (CD-D57).
3. **Punch-out or return.** The model fills the handoff fields. The clerk stamps the end time and closes the counter (bare). A note can't close while `why`, `doing`, `stopped-at` or `next` is empty. If the session ends without that (a crash, or silence past the stale time), the clerk closes it marked "closed without a handoff". It never guesses the missing fields (axiom 7).
4. **The next pass.** The template's **pull** (CD-D38) serves **the 06 seat first** (§2.1), then this page's recent closed notes. They're served as content only (CD-D40), inside the model's book grant (SQ-1), like a face 03 menu (R35), so the model asks for full notes only if it needs them. Proposed default (ESTIMATE): the last 3 notes, plus every note with an `unresolved` item that hasn't been answered.
5. **An answer.** When a lead answers an `unresolved` item, the answer is a new entry that cites the note. The note isn't edited, and the item drops out of the pull.
6. **Close review.** When Prime closes the pass (CD-D39), Prime reads that pass's notes and, for each lasting lesson, chooses one of three:
   - **promote it to the 05 seat's lessons learned** (SEQ §5.7), if it's about running this pass again
   - **promote it to the 06 seat** (§2.1), if anyone working on this page should read it first
   - **promote it to the template book** by a recorded pack (CD-D37), if it should change how every similar piece of work is done. This is how the template book improves itself.
   - **leave it** in the note, as history only

   Each promotion is a new entry citing `06.NN`, and the note gets a link back. Nothing is copied without a cite (axiom 8).

---

## 5. Example

```
06.04   (page 1403 "kernel template: return face", pass 05.02)   tail: bare
by:          grok-3 (worker)
date:        2026-12-03 14:05 to 15:10 EST (server)
pass:        05.02
refs:        page 1403 "kernel template: return face"; page 1404 "kernel template: check note"
why:         handoff after pass 05.02's first session
doing:       writing the field checks for the commit and files rows
tried:       a regex for the commit field also matched 7-character short SHAs; dropped it for an exact 40-hex check
learned:     the check-note template on page 1404 already defines "cites evidence"; reuse its wording, don't restate it
stopped-at:  the tests row is half written: "passed only with output" is in, "not run" isn't
next:        finish the tests row, then run the template against the 05.01 return as a check
unresolved:  should "not run" need a why? (for the lead)
```

At close, Prime might put `learned` into the 06 seat for page 1403: "read page 1404's 'cites evidence' wording before writing checks here". If every return template should reuse it, it goes to the template book instead, and the 06 seat cites that. The `unresolved` question would be answered by a new entry.

---

## 6. During construction

- wf on GitHub stays the authority until the clerk takes over claim and return (CD-D4). wf's current "prime notes" on face 06 stay as written (CD-D8).
- Nothing in wf changes because of this file. Matthew wants to look at wf first (F3), so the step below is **a proposal only**.

### 6.1 Proposal P1: a "Handoff" section in wf returns (not adopted)

**What:** builder prompts would ask for a short "Handoff" section at the end of each wf return, with the same fields as a 06 note:

```
## Handoff
doing:       what I was working on
tried:       what didn't work, and why (or "none")
learned:     what the next builder should know (or "none")
stopped-at:  exactly where I stopped
next:        what the next builder needs first
unresolved:  questions for the lead (or "none", with a why)
```

**Why:**
- It tests the note fields on real work before the clerk exists. Fields nobody fills, or that come back empty, can be dropped before the template is seated (axiom 9).
- When the clerk takes over, notes change place (from the return file to `06.NN`), not content.
- The lead gets the same review habit now: read the handoffs at close, and lift lasting lessons into the pack's next version or the template drafts.

**Cost and risk:**
- It's prompt text only. No wf code changes, and no wf pass is needed.
- Builders write a little more per return, about six short lines.
- The risk is that it duplicates a return's existing "what I did and why" section. To avoid that, the Handoff covers only what the return doesn't: dead ends, where the work stopped, and what's next.

**How it would start, if adopted:**
1. Prima adds the block to the builder prompt template.
2. One pack tries it.
3. The lead reviews whether the handoff helped the next builder.
4. Matthew decides whether to keep it.

**Status:** not adopted. It waits for Matthew to look at wf (F3).

---

## 7. Tests for an independent checker (axiom 9)

| # | Test | Pass |
|---|---|---|
| H1 | punch in, then out with all handoff fields | one new `06.NN`, tail bare; `by`, `date` and `pass` stamped by the clerk |
| H2 | punch out with `next` empty | the note isn't closed; the model is told which field is missing |
| H3 | a session that goes silent past the stale time | the note closes as "closed without a handoff"; no field is filled by the clerk |
| H4 | two sessions on one pass | two counters (`06.NN`, `06.NN+1`), never one shared counter |
| H5 | the next pass's pull | the last 3 closed notes plus unanswered `unresolved` ones, by page number and title, no addresses, and nothing from another book |
| H6 | Prime promotes a `learned` line to the template book | a recorded pack citing `06.NN`; the note is unchanged; the note shows a link to where it went |
| H7 | a note with a key-shaped string | refused by the read-only secret check before writing (CD-D54) |
| H8 | try to edit a closed note | refused; a correction is a new entry that cites it |
| H9 | a worker, then a sub-lead, tries to write the 06 seat | both refused, and the refusal is recorded. A lead's write is accepted and tracked (CD-D57) |
| H10 | the pull for a new pass on a page with a seat and notes | the 06 seat comes first, then the notes, in order |
| H11 | the lead changes a seat line | the old version stays readable in the seat's history; the new line cites its note |

---

## 8. Matthew's answers

| # | Asked | His words | Result |
|---|---|---|---|
| F1 | Should face 06 become the page's handoff memory, with these fields? | "Yes that makes sense to me as well." | **Agreed.** §1–§5 stand |
| F2 | Do lasting lessons leave 06 only through the lead's review, with notes never seated? | "The only seat on 06 would be controlled by the lead model. So it could seat instructions for other models to look at first. Then all other entries would be in ascending order. How do you feel about that?" | **His direction, and Claude agrees:** one 06 seat controlled by the lead, served first, with the notes ascending below it (§2.1). The notes themselves are still never seated. It needs a seqAddr §5.7 amendment once confirmed |
| F3 | Should wf returns carry a "Handoff" section now? | "Make a a proposal for now. I'm not sure I want to look at WF first." | **Kept as proposal P1, not adopted** (§6.1) |

Times and message ids for these answers are unconfirmed.

---

## 9. Axiom check

- **1:** F1–F3 are Matthew's. Only the lead writes the 06 seat and promotes lessons; other models propose through notes.
- **2:** reuses face 06's job, the working-path fields, the 05 seat's lessons and the template book.
- **4:** each part says why.
- **6:** notes are written once. Answers and promotions are new entries.
- **7:** a missing handoff is marked as missing, never filled in by guessing.
- **8:** every promoted lesson cites its note.
- **9:** a checker runs H1–H11.

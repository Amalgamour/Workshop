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

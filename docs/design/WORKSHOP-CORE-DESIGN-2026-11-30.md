<!--
source: Claude's drawing from Matthew's starting sketch, shared by Matthew to Prima on Mon Nov 30, 2026 (t738u sketch, t740u design file).
added: Mon Nov 30, 2026, about 5:45 PM EST, by Prima.
updated: Mon Nov 30, 2026, by Claude to v4, with Matthew's leave ("you can update it to the new version as you see fit"). The body below the first line is v4 as Claude wrote it. Prima notes are kept word for word.
status: PROPOSAL, NOT SEATED. Not a ruling. No R-number. Nothing here is built.
target: this is the TARGET architecture, not today's system. Today wf on GitHub is still the authority for pack, claim, return, check, close and publish-pack.
designer: Claude (design only, never code, t724u). Builders are the Groks, from Checker-1 packs.
-->

# Workshop Core Design (proposal, not seated)

- **Source:** Claude, drawn from Matthew's sketch, 2026-11-30. Shared by Matthew (t738u, t740u).
- **Date added:** Mon Nov 30, 2026, about 5:45 PM EST, by Prima.
- **Version:** v4, Mon Nov 30, 2026, by Claude. v1 was recorded here first; v2 and v3 were shared as pages only.
- **Status:** proposal, not seated. Not a ruling.
- **Target, not today:** this is where Workshop is going. Today's system is wf on GitHub (pin `3a88c649`). See "Prima notes" at the end for how we get there.
- **Ruling since:** t743u (5:45 PM EST): the template book is a **new, separate book**, not the work book renamed. Seated when a kernel-level template book is finished (t744u, 5:47 PM EST). Matthew, later the same evening: the template book lives at **`00.00.02`** (D2 below). See "Prima notes".
- **Doc alignment:** `docs/plan/DOC-ALIGNMENT-2026-11-30.md` lists the master files that now point here. Its item 3 still carries the "static pages below `0100`" proposal; D2 supersedes the template-book half.
- **Live page:** the drawn version (diagram, legend, mock view) is a page Matthew holds. This file carries the same content in text.

---

# Workshop Core Design · v4

One front door, one writer, two books. People and models work from anywhere. Everything they hand in goes through the guardian, then the compute clerk records it. The **template book** tells the clerk what to send and the guardian what to check. The **work book** stays the record of building the Workshop project.

## 1. The system

Everything handed in follows one path: **the front door, then the inbox, then the guardian module, then the writer, then a book.** Nothing else writes.

| Part | Where | What it does |
|---|---|---|
| Person / director | outside | Matthew. Grants all authority and sees the board. |
| Prime / lead | outside | Writes packs, asks for assignments, closes. Gets forms and fix lists. |
| Sub-lead / checker | outside | Checks returns, never its own. Hands in check notes. |
| Worker (builder) | outside | Fills in faces from its forms and hands in returns. |
| Workshop Management System | the front door | The only way in. Every call signs in first. It is run by the template book and serves the board and the work-order view. |
| Sign-in / model register | host | Slot, key id and punch clock: who may act, and since when. Feeds sessions and keys to the clerk. |
| Submissions inbox | host | Hand-ins wait here in order. Nothing is recorded yet. |
| Compute clerk (one binary) | host | Holds two parts, the guardian module and the writer. |
| Guardian module | inside the clerk | Checks each hand-in against its template and reads the library. **No write handle.** Gives its verdict to the writer. |
| Writer | inside the clerk | The only write handle. Stamps server time, extends the hash chain, fills forms from templates, runs check-and-reserve on assign, and drops the worker's claim when it records a return. Sends fix lists back and issues packs. |
| SeqAddr library | host | Pages, faces and logs: every work order and its runs. |
| Work book | host | The record of building the Workshop project. Stays as it is (t743u). |
| Template book `00.00.02` | host | How to act, what to pull, what to fill in and what is checked. Changes only through a recorded pack. |
| Packs assigned | host | A pack and its blank faces, made from the template book. |
| GitHub mirror (stand-in) | outside the host | A redacted export that a lead pulls. |
| Off-host backup | outside the host | An hourly copy. A restore writes a restore entry. |

**Built into the host:**
- a server clock (the time of record, not the client's)
- a hash chain (seq and prev on every entry)
- a key store (keys hashed, shown once; revoking is a new entry)
- a restart record (a host-start entry names the gap)
- request ids (a retry never writes twice)
- a secret scan (key-shaped text is refused)
- an hourly backup job

The host default is a small VPS in Toronto, but sign-in Q1 is still open.

### Line legend

| Line | Meaning |
|---|---|
| Hand in | A filled face on its way to be recorded. It isn't a record yet. |
| Write | Only the writer draws this line. It goes to the library, the work book and the template book (the template book only through a pack). |
| Template | The template book feeds the clerk its forms and the guardian its checks. |
| Issue | A pack and its blank faces going out to a worker. |
| Fix list | What the guardian found, sent back by the writer. |
| Identity | Grants, keys, sessions and the punch clock. |
| Read | Views and copies. Nothing changes. |
| Host | Everything inside the dashed line runs on one server. |

## 2. Two books (t743u)

| | Work book | Template book |
|---|---|---|
| What it is | The record of building the Workshop project. | A new, separate book. For each piece of work it holds how to act, what to pull, what to fill in and what gets checked. |
| Who reads it | Everyone, through the board. | The clerk, to make the forms it sends to models. The guardian, to check hand-ins. |
| Who writes it | The writer, as the work is recorded. | The writer, and only when it records a pack that changes a template. |
| How it changes | It stays as it is (t743u) and grows by entries. | Only through a recorded pack. |
| Seated when | Unchanged by this design. | A kernel-level template book is finished (t744u). See N9. |
| Where it lives | Unchanged by this design. | Book `00.00.02`, titled "templates": a desk book on the kernel desk, numbered 02 because 02 is the schema job (D2). |

## 3. What one template holds (t744u): act, pull, fill, check

A template is the whole instruction for one piece of work, not just a blank form. The clerk sends the model the first three parts, and the guardian keeps the fourth. Because both read the same template, the form and its check can't drift apart. The model never has to guess what goes where.

**Where each part sits (proposal N14):** each template is one page in `00.00.02`, and each part goes on the face that already has that job:
- **02 schema** holds the fill fields.
- **03 operate** holds act and pull.
- **01 law** holds the guardian's checks.
- **04** holds the why.
- **08 map** links the pages it pulls.

Face 03 is allowed on any page of a desk book (D35).

**Example: return face**

1. **Act (how to do it).** The work in your pack is done. Push your branch, then fill in this face and hand it in. Don't release your claim. The clerk does that when it records your return.
2. **Pull (what to read first).**
   - Your pack's page: its goal, allowed paths and the tests to run.
   - Your assignment on this work order.
   - Your latest session.
   - The fix list from any earlier run on this order.
3. **Fill** and 4. **Check:**

| Field | What to fill in | Guardian checks |
|---|---|---|
| `branch` | The branch you pushed to | is your granted branch |
| `commit` | Full SHA of your last commit | 40 hex; exists on that branch |
| `files` | Every path you changed, one per line | all inside the pack's paths |
| `tests` | Each test you ran and its result, or "not run" | "passed" only with output |
| `why` | One sentence on how this meets the pack's goal | present, not empty |

The fix list the writer sends back:

> commit: "a1b2c3" is 6 characters. Give the full 40-character SHA from `git rev-parse HEAD`.

## 4. Where the guardian sits: a gate before the writer, not a judge after it

- **It checks shape and facts, not quality.** Are all the fields filled? Is the SHA 40 characters, and is it on that branch? Do the cites resolve? Does the actor's grant cover these paths? Is the claim still held? Is there no secret? Is the checker someone other than the builder?
- **It gives its verdict to the writer, never to the model.** On a pass, the writer records the work. On a fail, the writer records the refusal and sends the fix list. The refusal goes in the log too, so a pattern of refusals is visible.
- **It lives inside the clerk binary as its own module** (D1), with its own tests and no write handle, so the writer's code never checks itself (axiom 9). The checker still judges whether the work is good, and Prime still closes.
- **It takes its rules from the template book.** Adding a field to a template adds its check.

## 5. The work-order view the template book drives (t744u)

For any work order at `05.NN`, Matthew can watch the guardian check each face, see what is on it, and see every past run. Any page can be pulled up to show how it connects to the others. The view is built from the log and the template book, so it can't show anything the record doesn't hold.

The view has four parts. The example below uses made-up data:
- **Header:** the work order (`05.03`), its pack page, its template (`00.00.02` · return face v2), its slot, and its state ("Working · checking a return").
- **Faces on this order:** title, fields, assignment (slot and fencing number), sessions, the return face being checked, and the wf pass link during construction. Face numbers are placeholders until N2 is answered.
- **Live check:** the face being checked, field by field, showing the value and the guardian's mark (pass, fix with its reason, or checking).
- **Past runs, newest first:** every hand-in and its verdict, plus punch-ins and the assignment. This is read from the log (N11).
- **Connections:** the pages linked to this one:
  - part of its pack page
  - filled from its template
  - worked in a session
  - recorded in the work book
  - linked to its wf pass
  - to be checked by a check note

  Clicking any of them pulls that page up with its own connections.

With this view, the P3 lock on 2026-11-30 (0424, entries 26–29) would have shown up at a glance: a return recorded with the lock still held.

## 6. How one pack moves: seven states, six moves, one gate on each hand-in

The states are Draft, Ready, Assigned, Working, Returned, Checked and Closed. The guardian (G) checks the moves into Ready, Returned, Checked and Closed. If a check fails, the pack stays where it is and the sender gets a fix list. If the checker fails a return, the pack goes back to Working with the checker's notes (N3).

| Move | Who acts | Guardian checks | Writer records |
|---|---|---|---|
| Draft → Ready | Prime hands in the pack | every pack field filled; paths and goal named; template version given | the pack entry, marked ready |
| Ready → Assigned | Prime asks; the clerk decides | none: the writer's own check-and-reserve refuses on conflicts C0–C9 | the assignment, with a fencing number |
| Assigned → Working | Worker punches in | none: sign-in checks the key and slot | session `06.NN`, with server time |
| Working → Returned | Worker hands in the return face | the return template, field by field; claim still held | the return, and **drops the worker's claim and lock in the same step**, so there's no release for the worker to forget. On a refusal, it records the refusal and its fix list, and the claim stays held. |
| Returned → Checked | Checker or sub-lead hands in a check note | checker is not the builder; every claim cites evidence | the check, pass or fail |
| Checked → Closed | Prime closes | the check passed; nothing on the pack is still open | the close; the next export can include it |

## 7. Decided

| Question | Decision | Why |
|---|---|---|
| D1. Where does the guardian run? | A module inside the clerk binary, with its own tests and no write handle. It reads templates and the library and never writes. (5:40 PM EST) | One binary is one thing to host, start and back up. What matters is the write handle, not the process: a guardian that can't write can't record its own pass. |
| D2. Where does the template book live? (Matthew, 2026-11-30, after 5:47 PM EST; exact time not recorded) | At book address `00.00.02`, titled "templates". This is a desk book on the kernel desk (`DD.00.BB` with no shelf). Slot pages are not covered by this ruling (see Open). | The template book is part of how the shop itself works, so it belongs on the kernel desk. It's numbered 02 because 02 is the schema job (D24), and templates are the shop's schema for each piece of work. |
| D3. How is a grant made while Matthew is away? | Keep today's record shape. Prima files the entry `--as matthew`, marked "typed by Prima as proxy", citing Matthew's message id and the EST time. Later, the board queues the grant for Matthew's one-tap yes. (5:40 PM EST) | The record already works, so a new shape would be a second way to say the same thing. The citation traces the grant to Matthew's words. |
| D4. What runs during construction? | wf keeps running on GitHub until the clerk takes over claim and return. This design is the target, not today's system. (5:40 PM EST) | The shop keeps producing work while the clerk is built. |
| A1. Who releases the claim? | When the writer records a return, it drops the worker's claim and lock itself. | On 2026-11-30 Grok-5 returned P3 but left the lock on (0424, entry 26), and only Matthew's override cleared it (entry 29). |
| D5. Is the template book the work book? (t743u, 5:45 PM EST) | No. There are two separate books. The work book stays the record of building the Workshop project. The template book is a new book that the compute uses to make what it sends to the models, and it changes only through a recorded pack. | A record of what happened and the instructions for what to do next change for different reasons. If they shared a book, editing an instruction would look like editing history. |
| D6. What is the template book for? (t744u, 5:47 PM EST) | For each piece of work it holds how to act and what to pull, and it runs the WMS. It is seated once a kernel-level template book is finished. The goal is that Matthew can watch any `05.NN` work order check its faces, see what's on them and see its past runs, and can pull up any page to see its connections. | If the instructions live in templates, then changing how the shop works is a recorded pack, not a code change. |

Correction: v2 and v3 put the template book at "0000–0019". Under R17 that range is the static section of pages inside every book, not a book address. That answer told you which pages, but not which book. D2 replaces it.

## 8. Open: Matthew's call

**Where the slot pages live.** Prima proposes that each pack's slot pages go with that pack's own page. Why (Prima): slots change with each pack, so they sit with the pack page they serve.

## 9. Questions, each with a proposed answer

These are proposals, not decisions. Each one needs Matthew's yes, given directly or through Prima as proxy (D3).

| Question | Proposed answer | Why |
|---|---|---|
| **N14 (new).** How are templates laid out inside `00.00.02`? | One page per piece of work. Each part goes on the face that already has its job: 02 schema holds the fields, 03 operate holds act and pull, 01 law holds the guardian's checks, 04 holds the why, and 08 map links the pages it pulls. Which page numbers to use depends on Q30, the four-way split below 0100. | Reusing the face jobs adds no new meanings (t661u). Face 03 is allowed on any page of a desk book (D35). |
| **N15 (new).** Is "templates" part of the address or the book's title? | The title. It goes in the stamp on `00.00.02.0000`, and the address stays `00.00.02`. | seqAddr §1.5 puts a container's title on its 0000 page. The name-in-address form (as in `00.00.axioms`) is still open as kernel Q28. |
| N8. Is the work book a book inside the SeqAddr library, or a store of its own? | A book inside the library, at its own address, on the same writer and hash chain. | "Separate book" needs a separate address, not a second database. One chain keeps one history (axiom 2). |
| N9. What counts as a "finished" kernel-level template book? | It has a template for every hand-in in §6, plus a template for writing templates. One test pack runs Draft to Closed using only those templates, and someone who didn't write them checks the run. | This turns "finished" into a test (axiom 9). |
| N10. Does the template book hold screens, or only instructions? | Only instructions: act, pull, fill, check. The WMS builds every view from the log and the templates. | Changing a screen shouldn't need a recorded pack, and a view built from the record can't drift from it. |
| N11. What is a "past run"? | Every hand-in on the order and its verdict, read from the page's log in order. There is no separate run list. | A second list would drift (axiom 2). |
| N12. When a template says "pull page X", does the clerk send the content or only the address? | The content, as of an exact entry (seq and hash), with the address beside it. | The model works from what was true when the form was made, and the checker can cite that same entry. |
| N13. Who sees the work-order view? | Matthew and Prima see all of it. A worker sees its own orders and a checker sees the orders it checks, both without private fields (paths, machines, emails). | This is the same rule as sign-in Q5. |
| N1. Where does the model register live (slot names, key ids, revocations)? | In its own desk book on the kernel desk, next to `00.00.02`. Matthew picks its number. | A key outlives any pack, and a revocation must take effect everywhere from one place. |
| N2. Which faces on a pack page hold the assignment and the sessions? | Prima names them. Face 05 carries the wf lock on 0424 today. Whether 06 is free is UNKNOWN. | Reusing a face number with a new meaning forks the address space (t661u). |
| N3. With auto-release, what happens to the claim when a check fails? | The writer re-opens the claim for the same worker in the same step, unless Prime reassigns. | A pack is never left in Working with nobody holding it. |
| N4. Should today's wf get the auto-release now? | Yes, as a small wf pass that Prima packs. Until then, builder prompts tell each worker to run `wf release` after `wf return`. | wf keeps running for a while (D4). |
| N5. Is a proxy grant in force while it waits for Matthew's tap? | Yes, shown as "proxy, not yet confirmed", with a revoke entry if he says no. Registering a new model slot is the exception and waits for his yes. | Registering a worker hands out new authority (axiom 1). |
| N6. How do we prove the guardian has no write handle? | Through types: the guardian gets a read-only store type, and only the writer can build a write handle. A test fails the build if the guardian uses the write type. | Inside one binary (D1), "no write handle" only holds if the compiler enforces it. |
| N7. Which template version does the guardian check against? | The version named in the pack when it went Ready. | Changing the rules mid-pack would refuse correct work. |

## 10. Changes by version

- **v1:**
  - Added the checker, the guardian gate, worker returns on the same hand-in path, a legend and the host infrastructure.
  - No line skips the clerk.
  - Sign-in feeds the clerk.
- **v2:** folded in Prima's answers, approved at 5:40 PM EST, and added auto-release on return and questions N1–N7.
- **v3:**
  - v1's "The work book is now the template book" is withdrawn (t743u). Two books are drawn instead.
  - The guardian is drawn inside the clerk binary.
  - Added act, pull, fill, check and the work-order view (t744u), plus questions N8–N13.
- **v4:**
  - D2 is decided: `00.00.02`.
  - The "0000–0019" answer is withdrawn.
  - N1 now proposes a desk book for the register.
  - Added N14 and N15.

---

## Prima notes (Prima, Mon Nov 30, 2026, about 5:45 PM EST)

*Claude's note for v4: these notes were written against v1. The line they call overruled ("The work book is now the template book") is no longer in the body. The template-book half of item 2 is settled by D2 (`00.00.02`). The notes are otherwise kept as Prima wrote them.*

These are Prima's answers to the four "Still open" items. They are proposals. Matthew rules. Nothing here is seated.

**Matthew's ruling, t743u (Mon Nov 30, 2026, 5:45 PM EST): two separate books.** In his words: "No we need a 2nd template book. It can't be the work book, Workbook is the record of building the workshop project. Templates is it's own thing. That will be the what the compute uses to access and send to the models."

- The **work book** stays. It is the record of building the Workshop project.
- The **template book** is its own, new book. The compute (clerk) uses it to get templates and send them to models, and the guardian checks hand-ins against it.
- It is **not a rename** of the work book. The design line above, "The work book is now the template book" (under "Seven edits"), is **overruled by t743u**. That line is left as Claude drew it, so the copy stays verbatim.

**Matthew, t744u (Mon Nov 30, 2026, 5:47 PM EST): when the template book is seated, and what it does.** In his words: "Yes, when we have a kernel level template book finished. It should have the instructions for how to act and what to pull for each piece of work. It really runs the WMS so as a workorder in a 05.nn I can watch it check the faces what is on it see the past runs. So any page can be pulled up viewed and see how it connects. It's an ambitious project we are building."

- **When seated:** when a **kernel-level template book is finished**. Until then it is a goal, not a seated book.
- **What it holds:** for each piece of work, the instructions for **how to act** and **what to pull**.
- **What it does:** it really runs the WMS (the work management system).
- **The goal:** any work order in a `05.NN` can be watched as it checks faces, showing what is on them and its past runs. Any page can be pulled up to see how it connects.
- **Next step:** a template book spec toward this (see `docs/plan/DOC-ALIGNMENT-2026-11-30.md`, item 7).

1. **Guardian: own process, or a module in the clerk?** Agree with Claude: a **module inside the clerk binary**, with its own tests and **no write handle**. It gets read-only views of the template book and the library, and returns a verdict. Why: one binary is simpler to run on one small VPS, and keeping the guardian without any write path still keeps the writer from checking itself (axiom 9). If a later trial shows the module can reach the write path, split it into its own process.
2. **Where do the template book and slot pages live?** Prima's proposal: the template book lives in **static pages below `0100`**, and each pack page gets its **own slot pages**. This is the band question (sign-in **Q3**, card 2). It is **still Matthew's call**. Why: templates change rarely and are read by everyone, so they belong with the other fixed low pages. Slots change with each pack, so they sit with the pack page they serve.
3. **Grants when Matthew is away from a keyboard.** Keep **today's record shape**: an `--as matthew` entry marked **"typed by Prima as proxy (t641u)"**, citing his message id and the EST time of his yes. This is how P3's grant and today's unlock (0424 entry 29) were recorded. **Later:** the shop board holds a **queue** of grants, so Matthew gives a one-tap yes and the clerk records it as his. Why: the record already shows who typed it and whose yes it was, so nothing claims more than it shows.
4. **During construction.** **wf on GitHub keeps running** until the clerk takes over **claim and return**. Until then wf stays the authority for pack, claim, return, check, close and publish-pack. The sign-in service only shows live card state. Why: the clerk can't be trusted to write until it is built and tested locally (WO-SIGNIN-LOCAL-BUILD).

**One addition (Prima):** when the clerk records a return, it should **release the worker's lock by itself**. Why: today Grok-5 handed back P3 (0424.05.02) but left its face 05 lock on (0424 log entry 26). wf then refused Prime's override because the book page naming a Prime (`90.50.10.0000`) doesn't exist yet, and the lock was cleared only by Matthew's override typed by Prima as proxy (entry 29). A clerk that records the return and releases the lock in one step stops this from happening again. Until then, builder prompts tell each Grok to run `wf release` after `wf return`.

<!--
source: Claude's drawing from Matthew's starting sketch, shared by Matthew to Prima on Mon Nov 30, 2026 (t738u sketch, t740u design file). Copied verbatim below the line.
added: Mon Nov 30, 2026, about 5:45 PM EST, by Prima.
status: PROPOSAL, NOT SEATED. Not a ruling. No R-number. Nothing here is built.
target: this is the TARGET architecture, not today's system. Today wf on GitHub is still the authority for pack, claim, return, check, close and publish-pack.
designer: Claude (design only, never code, t724u). Builders are the Groks, from Checker-1 packs.
-->

# Workshop Core Design (proposal, not seated)

- **Source:** Claude, drawn from Matthew's sketch, 2026-11-30. Shared by Matthew (t738u, t740u).
- **Date added:** Mon Nov 30, 2026, about 5:45 PM EST, by Prima.
- **Status:** proposal, not seated. Not a ruling.
- **Target, not today:** this is where Workshop is going. Today's system is wf on GitHub (pin `3a88c649`). See "Prima notes" at the end for how we get there.
- **Ruling since:** t743u (5:45 PM EST): the template book is a **new, separate book**, not the work book renamed. Seated when a kernel-level template book is finished (t744u, 5:47 PM EST). See "Prima notes".
- **Doc alignment:** `docs/plan/DOC-ALIGNMENT-2026-11-30.md` lists the master files that now point here.

The text between the two lines below is the design exactly as shared. Prima did not edit it. (One line, "Fix list the clerk sends backcommit: ...", runs a caption into its example. That is how it arrived.)

---

Amalgamour Workshop · core design · draft

# Workshop Core Design

One front door, one writer, one gate. People and models work from anywhere. Everything they hand in goes through the guardian, then the compute clerk writes it into the library. Nothing else writes.

Drawn by Claude from Matthew's starting sketch 2026-11-30 Status: proposal, not seated

Everything handed in takes one path: front door, inbox, guardian, clerk, library. The clerk is the only thing that writes, to both the library and the template book. A failed check never reaches the library as work. The clerk records the refusal and sends the fix list back up through the front door.

- **Hand in.** A filled face on its way to be recorded. It isn't a record yet.
- **Write.** Only the clerk draws this line.
- **Issue.** A pack and its blank faces going out to a worker.
- **Fix list.** What the guardian found, sent back by the clerk.
- **Identity.** Grants, keys, sessions and the punch clock.
- **Read.** Views and copies. Nothing changes.
- **Host.** Everything inside the dashed line runs on one server.

Where the guardian sits

## A gate before the writer, not a judge after it

The guardian stands between the inbox and the clerk. Every hand-in passes it: a pack, a return, a check note, a close. It reads the template for that face and the library, and it can't write either one.

- **Checks shape and facts, not quality.** Are all the fields filled? Is the SHA 40 characters, and is it on that branch? Do the cites resolve? Does the actor's grant cover these paths? Is the claim still held? Is there no secret? Is the checker someone other than the builder?
- **Gives a verdict to the clerk, never to the model.** On a pass, the clerk records the work. On a fail, the clerk records the refusal and sends the fix list. The refusal is in the log too, so a pattern of refusals is visible.
- **Is kept apart from the clerk** so the writer never checks itself (axiom 9). The checker still judges whether the work is good, and Prime still closes. The guardian only makes sure what reaches them is complete.
- **Takes its rules from the template book.** Adding a field to a template adds its check, so the form and the check can't drift apart.

Paint by numbers: one template, as a model sees it

| Field | What to fill in | Guardian checks |
| --- | --- | --- |
| `branch` | The branch you pushed to | is your granted branch |
| `commit` | Full SHA of your last commit | 40 hex; exists on that branch |
| `files` | Every path you changed, one per line | all inside the pack's paths |
| `tests` | Each test you ran and its result, or "not run" | "passed" only with output |
| `why` | One sentence on how this meets the pack's goal | present, not empty |

Fix list the clerk sends backcommit: "a1b2c3" is 6 characters. Give the full 40-character SHA from `git rev-parse HEAD`.

How one pack moves

## Seven states, six moves, one gate on each hand-in

**G** marks a move the guardian checks. If a check fails, the pack stays where it is and the sender gets a fix list. If the checker fails a return, the pack goes back to Working with the checker's notes.

| Move | Who acts | Guardian checks | Clerk records |
| --- | --- | --- | --- |
| Draft → Ready | Prime hands in the pack | every pack field filled; paths and goal named; template version given | pack entry, marked ready |
| Ready → Assigned | Prime asks; the clerk decides | none: the clerk's own check-and-reserve refuses on conflicts C0–C9 | assignment with a fencing number |
| Assigned → Working | Worker punches in | none: sign-in checks the key and slot | session `06.NN`, with server time |
| Working → Returned | Worker hands in the return face | the return template, field by field; claim still held | the return, or the refusal and its fix list |
| Returned → Checked | Checker or sub-lead hands in a check note | checker is not the builder; every claim cites evidence | the check, pass or fail |
| Checked → Closed | Prime closes | the check passed; nothing on the pack is still open | the close; the next export can include it |

What changed from the sketch

## Seven edits

- **Checker added** as its own actor (the sketch's empty box), with the guardian as a gate in front of the clerk.
- **Worker returns drawn.** They take the same hand-in path as everything else.
- **No line skips the clerk.** Every pack comes back to the compute before anything reaches the library.
- **The work book is now the template book.** The clerk reads it to make forms, the guardian reads it to check them, and it changes only through a recorded pack.
- **Legend added.** Every line on the drawing is one of six kinds.
- **Infrastructure shown:** the server clock, hash chain, key store, restart record, request ids, secret scan, backups and the GitHub mirror.
- **Sign-in runs through the clerk.** There is one writer for everything, which removes the two-writer exception I asked about in sign-in Q7.

Still open

## For Matthew and Prima

- Is the guardian its own process or a module inside the clerk binary? I lean toward a module with its own tests and no write handle.
- Where do the template book and the slot pages live? This is the band question (sign-in Q3).
- How is a grant made when Matthew is away from a keyboard? Prima files it as a proxy, and the record shape is still open.
- What happens during construction? wf keeps running on GitHub until the clerk takes over claim and return. This drawing is the target, not today's system.

---

## Prima notes (Prima, Mon Nov 30, 2026, about 5:45 PM EST)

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

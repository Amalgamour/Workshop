<!--
source: Claude's Workshop Core Design v4, drawn from Matthew's starting sketch, shared by Matthew to Prima on Mon Nov 30, 2026 (t745u, 6:02 PM EST). Earlier versions: t738u sketch, t740u design file.
updated: Mon Nov 30, 2026, about 6:10 PM EST, by Prima: body replaced with a markdown rendering of v4.
updated: Mon Nov 30, 2026, about 6:47 PM EST, by Prima: D8-D10 (N16-N18) recorded in Prima notes from Claude's v6 note (t750u). v6 file pending from Matthew. v4 body untouched. Status stays proposal, not seated.
updated: Tue Dec 1, 2026, by Claude, on Matthew's go ("Yes, do both"): body replaced with a markdown rendering of v16 (D1-D50, open S1-S2). The v16 HTML is kept verbatim at docs/design/WORKSHOP-CORE-DESIGN-v16-2026-12-01.html. Prima notes are kept word for word. Status stays proposal, not seated.
status: PROPOSAL, NOT SEATED. Not a ruling. No R-number. Nothing here is built.
target: this is the TARGET architecture, not today's system. Today wf on GitHub is still the authority for pack, claim, return, check, close and publish-pack.
designer: Claude (design only, never code, t724u). Builders are the Groks, from Checker-1 packs.
-->

# Workshop Core Design (proposal, not seated)

- **Source:** Claude, drawn from Matthew's sketch, 2026-11-30.
- **Current version: v16** (2026-12-01). It holds every ruling Matthew gave in chat with Claude, as D1–D50, plus the two questions still open (S1, S2).
- **v16 file (verbatim HTML):** `docs/design/WORKSHOP-CORE-DESIGN-v16-2026-12-01.html`. The body below is a markdown rendering of its text, made with a small converter and checked by hand. The drawing and the connection map are given as tables and lists, because markdown can't hold the SVG.
- **Superseded:** the v4 body that was here before (Prima, `ab99555d` to `3a0a6282`). Git history keeps it, along with `docs/design/WORKSHOP-CORE-DESIGN-v4-2026-11-30.html`.
- **Status:** proposal, not seated. Not a ruling.
- **Target, not today:** this is where Workshop is going. Today's system is wf on GitHub (pin `3a88c649`).
- **Ruling times:** D1–D10 carry the times Prima recorded (t741u, t743u, t744u, t746u, t750u). Matthew answered D11–D50 in chat with Claude on Nov 30 and Dec 1, in eight batches. Their times weren't recorded.
- **Doc alignment:** `docs/plan/DOC-ALIGNMENT-2026-11-30.md` lists the master files that point here. Its open-item list predates D11–D50.

---

# Workshop Core Design · v16

One front door, one writer, two books. People and models work from anywhere. Everything they hand in goes through the guardian, then the compute clerk records it. The **template book** tells the clerk what to send and the guardian what to check. The **work book** stays the record of building the Workshop project.

## The system

The drawing, as parts:

| Part | Where | What it does |
|---|---|---|
| Person / director | outside | Matthew. Grants all authority and sees the board |
| Prime / lead | outside | writes packs, assigns, closes. Gets forms and fix lists |
| Sub-lead / checker | outside | checks returns, never its own. Hands in check notes |
| Worker (builder) | outside | fills faces from its forms and hands in returns |
| Workshop Management System | the front door | the only door in. Every call signs in first. Run by the template book. Serves the board and the work-order view |
| Sign-in / model register | host | registered on book `0010` and band `NN00`. Feeds sessions and keys to the clerk |
| Submissions inbox | host | hand-ins wait in order. Nothing is recorded yet |
| Compute clerk (one binary) | host | holds the guardian module and the writer |
| Guardian module | in the clerk | checks each hand-in against its template and reads the library. No write handle. A concept now, built later (D30) |
| Writer | in the clerk | the only write handle. Server time, hash chain, fills forms, check-and-reserve, drops the claim on a return |
| SeqAddr library | host | pages, faces and logs: every work order and its runs |
| Work book | host | the record of building the Workshop project (t743u) |
| Template book `00.00.02` | host | how to act, what to pull, what to fill, what is checked. Changes only through a recorded pack |
| Packs assigned | host | a pack and its blank faces, made from the template book |
| Built into the host | host | server clock, hash chain, key store, restart record, request ids, secret scan (the guardian's job, later: D49), backup job |
| Backup copy | off the clerk's disk | hourly. Target is S2 |

The host is Matthew's PC for testing, with a VPS later, once it's proven (D11). There is no GitHub mirror (D47).

Lines on the drawing:
- hand-ins run from the actors through the front door to the inbox, then the guardian, then the writer
- the writer writes to the library, the work book and the template book (the template book only through a pack)
- the template book feeds the clerk its forms and its checks
- the writer issues packs out through the front door
- fix lists go back out through the front door
- sign-in feeds sessions and keys to the clerk
- the board and views are served read-only

*Every hand-in takes one path: the front door, the inbox, the guardian module, the writer, then a book. The guardian and the writer share one binary (D1), but only the writer holds a write handle. The template book (teal) is the one source the clerk reads to make forms and the guardian reads to check them. The work book is a separate book: the record of building the Workshop project.*

- **Hand in.** A filled face on its way to be recorded. It isn't a record yet.
- **Write.** Only the writer draws this line.
- **Template.** Instructions the clerk sends out and the guardian checks against.
- **Issue.** A pack and its blank faces going out to a worker.
- **Fix list.** What the guardian found, sent back by the writer.
- **Identity.** Grants, keys, sessions and the punch clock.
- **Read.** Views and copies. Nothing changes.
- **Host.** Everything inside the dashed line runs on one server.

## Two books (t743u)

### The work book records what was built. The template book says how to do the work.

|  | Work book | Template book |
|---|---|---|
| What it is | The record of building the Workshop project. | A new, separate book. For each piece of work it holds how to act, what to pull, what to fill in and what gets checked. |
| Who reads it | Everyone, through the board. | The clerk, to make the forms it sends to models. The guardian, to check hand-ins. |
| Who writes it | The writer, as the work is recorded. | The writer, and only when it records a pack that changes a template. |
| How it changes | It stays as it is (t743u) and grows by entries. | Only through a recorded pack. |
| Seated when | Unchanged by this design. | It never finishes. It's a self-improving set of commands, forms, information and specs (D37). When it is first seated isn't a concern yet (D41). |
| Where it lives | Unchanged by this design. | Book `00.00.02`, titled "templates": a desk book on the kernel desk, with no shelf. It's numbered 02 because 02 is the schema job (D2). |

## What one template holds (t744u)

### Act, pull, fill, check

A template is the whole instruction for one piece of work, not just a blank form. Each field and its check sit side by side on face 02 (t746u). The clerk fills forms from them and the guardian runs the checks. Because both read the same row, the form and its check can't drift apart. This is what "paint by numbers" means here: the model never has to guess what goes where. There will be templates for every face, book type, band type, pack, return and more (D30).

**1 · Act: how to do it**

The work in your pack is done. Push your branch, then fill in this face and hand it in. Don't release your claim. The clerk does that when it records your return.

**2 · Pull: what to read first**

- The page's goals and MVP (face 01) and its why (face 04)
- Your pass: the pack on `05.NN`
- The returns of earlier passes on this page
- References already in the kernel, found by title (D38, D40)

**Edit: what you may and may not change (D38)**

- **May:** your return on your pass, and files inside the pack's paths
- **May not:** faces 01 and 04, other passes, other pages, or any template

**Where each part sits (decided, D7 · t746u)**

Each template is one page in `00.00.02`:

- **02 schema:** each fill field, with the guardian's check beside it
- **03 operate:** act and pull
- **04:** the why
- **08 map:** links to the pages it pulls
- **01 law:** the page's meaning card for models (seqAddr.md:150-151)

Face 03 is allowed on any page of a desk book (D35).

> Fix list the writer sends backcommit: "a1b2c3" is 6 characters. Give the full 40-character SHA from `git rev-parse HEAD`.

**3 · Fill and 4 · Check, side by side on face 02 · example: return face**

| Field | What to fill in | Guardian checks |
|---|---|---|
| `branch` | The branch you pushed to | is your granted branch |
| `commit` | Full SHA of your last commit | 40 hex; exists on that branch |
| `files` | Every path you changed, one per line | all inside the pack's paths |
| `tests` | Each test you ran and its result, or "not run" | "passed" only with output |
| `why` | One sentence on how this meets the pack's goal | present, not empty |

## Where the guardian sits

### A gate before the writer, not a judge after it

- **It checks shape and facts, not quality.** Are all the fields filled? Is the SHA 40 characters, and is it on that branch? Do the cites resolve? Does the actor's grant cover these paths? Is the claim still held? Is there no secret? Is the checker someone other than the builder?
- **It gives its verdict to the writer, never to the model.** On a pass, the writer records the work. On a fail, the writer records the refusal and sends the fix list. The refusal goes in the log too, so a pattern of refusals is visible.
- **It is a module inside the clerk binary** (D1), with its own tests and no write handle, so the writer's code never checks itself (axiom 9). The checker still judges whether the work is good, and Prime still closes.
- **It reads each check from face 02 of the template,** in the same row as the field it checks (D7). Adding a field adds its check.
- **It isn't built yet (D30).** For now it's the concept of checking before a write is approved, and it's handled later as a security feature. Until it exists, the basic checker in use today runs the checks (D33).

## The view the template book drives (t744u)

### Watching a work order

A page's face 01 sets the goals and MVP, and face 04 says why. Each pass of work is a counter on face 05, starting at `05.01` and counting up (D39). For any of them, Matthew can watch the checks run on each face, see what is on it, and see every earlier pass. What each person sees depends on their authority level, which is set at sign-in (D43, D44). Models work from page number and title (D42). Any page can be pulled up to show how it connects to the others. The view is built from the log and the template book, so it can't show anything the record doesn't hold.

#### Page 4203 · pass 05.03

pass counter 05.03 on pack page 4203 · template: 00.00.02 · return face v2 · slot grok-3 Working · checking a return Example data

**Faces on this page**

- 01 · Goals and MVP — open until the MVP is met
- 04 · Why — filled
- 05.01 · Pass 1 — closed returned, MVP not met
- 05.02 · Pass 2 — closed partial return
- 05.03 · Pass 3 · assignment — grok-3 · fencing 14
- 06.01 · Session — 16:20–16:58 · paused
- 06.02 · Session — open since 17:05
- 05.03 · Return, run 3 — checking now
- 08 · wf pass — linked (construction)

**Return face · run 3 · live check against return face v2**

| Field | On the face | Guardian |
|---|---|---|
| `branch` | grok3/wo-0503 | pass |
| `commit` | a1b2c3 | fix 6 characters, needs 40 |
| `files` | 3 paths | pass |
| `tests` | cargo test · 41 passed · output attached | checking |
| `why` | Adds the missing release step… | pass |

**Past runs · newest first**

- 18:02 · Run 3: return handed in. checking
- 17:40 · Run 2: return refused. One file is outside the pack's paths. refused
- 17:05 · Session 06.02 punched in.
- 16:20 · Session 06.01, paused at 16:58.
- 16:12 · Assigned to grok-3, fencing 14.
- 16:02 · Ready, using return face v2.

**How this page connects** (click any page to pull it up with its own connections): part of pack page 4203; filled from `00.00.02` · return face v2; worked in session 06.02 · grok-3; recorded in the work book entry; linked to the wf pass (face 08); to be checked by a check note (pending).

Example data. The addresses, times and values are made up to show the shape of the view. With this view, the P3 lock on 2026-11-30 (0424, entries 26–29) would have shown up at a glance: a return recorded with the lock still held.

## How one pack moves

### Seven states, six moves, one gate on each hand-in

***G** marks a move the guardian checks. If a check fails, the pack stays where it is and the sender gets a fix list. If the checker fails a return, the pack goes back to Working with the checker's notes. A return is always filed, even on a failure (D28). Under each state is the settled counter tail it uses (D32).*

| Move | Who acts | Guardian checks | Writer records |
|---|---|---|---|
| Draft → Ready / `draft → pack` | Prime hands in the pack | every pack field filled; paths and goal named; template version given | the pack entry, marked ready |
| Ready → Assigned / `stays pack (N34)` | Prime asks; the clerk decides | none: the writer's own check-and-reserve refuses on conflicts C0–C9 | the assignment, with a fencing number |
| Assigned → Working / `pack → open` | Worker punches in | none: sign-in checks the key and slot | session `06.NN`, with server time |
| Working → Returned / `open → return` | Worker hands in the return face | the return template, field by field; claim still held | the return, and **drops the worker's claim and lock in the same step**, so there's no release for the worker to forget. On a refusal, it records the refusal and its fix list, and the claim stays held. A return is always required, even when the work fails the MVP (D28). |
| Returned → Checked / `return → review` | Checker or sub-lead hands in a check note | checker is not the builder; every claim cites evidence | the check, pass or fail |
| Checked → Closed / `review → bare` | The lead reviews and closes the pack | the check passed; nothing on the pack is still open | the close. When the MVP is met, the lead also marks face 01 complete. Otherwise the next pass opens as `05.NN+1` (D39). |

## Decided

### Rulings folded in

| Question | Decision | Why |
|---|---|---|
| D1. Where does the guardian run? | A module inside the clerk binary, with its own tests and no write handle. It reads templates and the library and never writes. (t741u, 5:40 PM EST) | One binary is one thing to host, start and back up. What matters is the write handle, not the process: a guardian that can't write can't record its own pass. |
| D2. Where does the template book live? (Matthew, confirmed 6:34 PM EST: "Yes, the template book is 00.00.02") | At book address `00.00.02`, titled "templates". This is a desk book on the kernel desk (`DD.00.BB` with no shelf). Slot pages are not covered by this ruling (see Open). | The template book is part of how the shop itself works, so it belongs on the kernel desk. It's numbered 02 because 02 is the schema job (D24), and templates are the shop's schema for each piece of work. |
| D3. How is a grant made while Matthew is away? | Keep today's record shape. Prima files the entry `--as matthew`, marked "typed by Prima as proxy", citing Matthew's message id and the EST time. Later, the board queues the grant for Matthew's one-tap yes. (t741u, 5:40 PM EST) | The record already works, so a new shape would be a second way to say the same thing. The citation traces the grant to Matthew's words, and the one-tap yes later makes it his direct act. |
| D4. What runs during construction? | wf keeps running on GitHub until the clerk takes over claim and return. This drawing is the target, not today's system. (t741u, 5:40 PM EST) | The shop keeps producing work while the clerk is built. Nothing moves to the clerk until it has passed its tests. |
| A1. Who releases the claim? | When the writer records a return, it drops the worker's claim and lock itself. | On 2026-11-30 Grok-5 returned P3 but left the lock on (0424, entry 26), and only Matthew's override cleared it (entry 29). A step the system can do shouldn't depend on a model remembering it. |
| D5. Is the template book the work book? (t743u, 5:45 PM EST) | No. There are two separate books. The work book stays the record of building the Workshop project. The template book is a new book that the compute uses to make what it sends to the models, and it changes only through a recorded pack. | A record of what happened and the instructions for what to do next change for different reasons. If they shared a book, editing an instruction would look like editing history. |
| D6. What is the template book for? (t744u, 5:47 PM EST) | For each piece of work it holds how to act and what to pull, and it runs the Workshop Management System. It is seated once a kernel-level template book is finished. The goal is that Matthew can watch any `05.NN` work order check its faces, see what's on them and see its past runs, and can pull up any page to see its connections. | If the instructions live in templates, then changing how the shop works is a recorded pack, not a code change. The view lets a person check the shop by watching it, not by asking a model. |
| D7. Which faces hold a template's parts? (t746u, 6:35 PM EST: "Yes I agree 02 is better for where the guardian works.") | One page per piece of work in `00.00.02`. Face 02 holds each fill field with its check beside it. 03 holds act and pull, 04 the why, and 08 the map. 01 stays the page's meaning card for models. This overrules v4's "01 law holds the guardian's checks". Which pages to use still waits on Q30. | The spec gives 02 "templates, formats, exact processes" and gives 01 "the meaning of the page" (seqAddr.md:150-151). With a field and its check in one row, they can't drift apart. |
| D8. What happens to wf's "prime notes" on face 06 when sessions move there? (was N16; Matthew, 2026-11-30, in chat with Claude, time not recorded: "I agree. We use the counter on face 06 so it holds a .nn so we can store additional notes.") | The notes stay exactly as written. Face 06 is a counter: each note and each session is its own `06.NN`, so more notes can always be added. New session counters continue the numbering after the last note, and every entry says its kind (note or session). | Nothing on record is rewritten or renumbered (axiom 6). Both kinds are information a model left on the page, which is face 06's job (seqAddr.md:155). The counter means notes never run out of room. |
| D9. Does each run get its own counter? (was N17; Matthew: "I agree") | No. Every run (hand-in, verdict, release, re-open) is an entry on the pass counter `05.NN`'s log. The work-order view reads the runs from there. | One pass is one counter. A counter per run would be a second list that could drift (N11). |
| D10. Does the model see the checks when the clerk sends a form? (was N18; Matthew: "yes that is good") | Yes. The clerk sends the whole face 02 table, each field with its check, plus 01 (meaning) and 03 (act, pull). The guardian still runs every check on the hand-in. | A model that knows the test fills the field right the first time, which means fewer refusals and fix lists. The check isn't a secret, and seeing it doesn't let anyone skip it. |
| D11. Where does the clerk run first? (was sign-in Q1; Matthew, batch 1, time not recorded) | Locally on Matthew's PC for testing. A VPS is added later, once the clerk is proven. | The budget is tight, so nothing is paid for until the clerk has proven itself. |
| D12. How is a band laid out? (Matthew, batch 1) | Taking a band started at `12NN` as the example: `1200` is the band's sentinel, with the entry. `1201` holds the band's stage, goals, MVP and spec, and is "where everything is". `1202` is the first open slot, and slots run through `1297`. `1298` is the project's closing page in this band. | Every band opens, explains itself and closes at fixed page numbers, so any band can be read the same way. This replaces the per-builder "slot pages" idea (see N20). |
| D13. Where are a book's registered users listed? (was N1; Matthew, batch 1) | On page `0010` of that book, which is the book's registry. | Each book says who may work in it, on a fixed page inside its static section (0000–0019, R17). This replaces v4's proposal of a separate desk book. |
| D14. Is a builder's slot name its wf name? (was sign-in Q2; Matthew: "Yes I agree") | Yes, one name. The match ignores case. | A mapping table would be a second place that can drift. |
| D15. Who registers, who revokes, and how is usage approved? (was sign-in Q4 and N5; Matthew: "Yes") | Matthew registers. Matthew, or Prima as his proxy, revokes. A proxy grant is in force right away, shown as "not yet confirmed", except a new registration, which waits for Matthew's yes. Prima's condition applies: a proxy grant is filed only on Matthew's own message, cited by id. **Added by Matthew:** a Prime can request usage for a task from the WMS, but unless it has an existing budget, it has to request one. | Registering hands out authority, so it stays with Matthew. Revoking is a safety step and should be fast. Spending needs a budget that is already granted, or a request. |
| D16. Who can reach the clerk while it is local? (was N19; Matthew, batch 2: "yes local only for now. We'll wait on that.") | Only builders on Matthew's PC. Nothing is opened to the internet. Cloud builders keep using wf on GitHub (D4) until the VPS. | This avoids exposing a home PC, and the local test only has to prove the clerk. |
| D17. Where is a builder registered? (was N20; Matthew, batch 2) | In two places: the band it works in, on the band's sentinel page `NN00`, and the book's registry `0010`. A model needs access at both. A slot is a page for work (NN02–NN97), not a page per builder. | The book decides who may work in it, and the band decides who works on this project. The guardian checks both before any hand-in in the band is accepted. The per-builder page from my sign-in draft is dropped. |
| D18. What is page NN99? (was N21; Matthew, batch 2) | The end sentinel, which is the transition to a continuation. When a band has used all its open slots, it activates `NN99` as its end, and that page bridges to the next continuation. | A project can outgrow one band without losing its thread: NN99 marks where it carries on. NN98 is still the closing page when the project ends inside the band. |
| D19. Where does one revoke take effect? (was N22; Matthew, batch 2) | Not on the kernel desk. Anything at desk address 00 is kernel, which is where locked work that is ready is stored. The registry that a revoke goes through is found on the local desk. | The kernel desk holds finished, locked work, not live records like a registry. The exact page is N26. |
| D20. What is a budget, and where is it written? (was N23; Matthew: "Yes that is fine") | Matthew grants a budget per band on its NN01 page. The WMS counts each task's usage against it. A request that would go over it goes to Matthew's grant queue (D3). Switched on later (D23). | NN01 already holds the band's goals and spec, so the spending sits next to the plan. |
| D21. Where does a continuation go? (was N25; Matthew, batch 3: "the next hundred band is the next best place for a continuation") | To the next hundred band: 1299 bridges to 1300. NN99's map names the new band's NN00, and that NN00 points back. The new band gets its own NN01. Its NN00 copies the builders forward with an entry citing the old band. | The project stays in one run of pages, and the two-way link lets anyone follow it forward and back. |
| D22. Where are the registries? (was N26; Matthew, batch 3) | Every book, shelf and desk has a registry on page `0010`. A desk's own books have the shelf axis `.00`, so desk 10's registry is `10.00.00.0010`, shelf 10.11's is `10.11.00.0010`, and book 10.11.21's is `10.11.21.0010`. | One page number does the same job at every level, so anyone can find the registry of any container. |
| D23. When are budgets switched on? (was N27; Matthew, batch 3) | They are planned for now (D20) but not implemented until a later stage, once the critical path is working. The unit is decided then. | The critical path comes first, so budgets don't hold up the first working clerk. |
| D24. Where is the template book built? (was N28; Matthew, batch 3) | `00.00.02` is where the template book is seated in time (D2). For now we just need a template book. Where it's built doesn't matter yet. | The work is getting a template book at all, and the seat address is already fixed for when it's ready. |
| D25. Upper or lower case? (was N24; Matthew, batch 3) | Everything in an address is lowercase, always. Titles may use capitals elsewhere, but when a title is part of an address, it is lowercase. | One form in addresses can't drift, and titles stay readable where they're shown. |
| D26. What if the next hundred band is taken? (was N29; Matthew, batch 4) | Move to the next ideal open hundred band. NN99's map names wherever it lands. | The chain holds whichever band it lands in. |
| D27. What does a builder need in order to work? (was N30, working part; Matthew, batch 4) | It must be registered in the book (0010) and in the band it works in (NN00). It also needs a page to do its face 05 work on, as a counter `05.NN`. | Registration says who may work here, and the counter is where the work is recorded (D9). |
| D28. What happens when work fails? (was N3; Matthew, batch 4) | For now, on a failure we switch to hand-written work or report the issue. If the rest of the pack can still be done, it should be. **A return is always required, even when the work fails the MVP.** | A failure is information. A missing return hides it, while a return that says what failed lets the next step start from the truth. |
| D29. Today's wf auto-release (was N4; Matthew, batch 4) | Yes, but this is for Prima to help Matthew solve. It's on the "For Prima" list below. | It's a change to today's wf, which is Prima's lane. |
| D30. What is the guardian for now? (was N6; Matthew, batch 4) | For now the guardian is a concept: how we check before we approve write requests. It's the reason we're going to have templates for every face, book type, band type, pack, return and more. It's a module that isn't built yet. As a security feature, it's handled later. | The templates come first, and they're useful on their own. The guardian that enforces them can follow once they exist. |
| D31. How far does a revoke reach? (was N31; Matthew, batch 5) | A desk revoke blocks the child books and shelves under it. | One act at the top cuts everything below, so revoking stays fast (D15, D19). |
| D32. What does a failed return carry? (was N32; Matthew, batch 5: "Returns have tails that is already settled.") | No new fields. A return is the counter's tail move `open → return`, with a body, and the counter tails are already settled (`draft → pack → open → return → review → bare`, seqAddr.md:128). A failed or partial return is the same tail move, and its body says what failed (D28). | The record already has the shape. Adding fields would make a second way to say the same thing (axiom 2). The pack states in this design now map onto these tails. |
| D33. Until the guardian is built, who runs the checks? (was N33; Matthew, batch 5) | The basic checker we're already using. | It works today, and the guardian (D30) comes later. |
| D34. Which template version does a pack get checked against? (was N7; Matthew, batch 5) | The version it was made against. In time the kernel becomes static and updates only from well-tested drafts, but that isn't important for now. | Correct work isn't refused because the rules changed partway through. |
| D35. Is the work book a book inside the library? (was N8; Matthew: "Yes it is.") | Yes. It has its own address, with the same writer and the same chain. | One history (axiom 2). |
| D36. Pack states mapped to tails (was N34; Matthew, batch 6: "Yes I agree write it up") | Draft = `draft`. Ready and Assigned are both `pack`: the assignment is an entry on the counter. The claim moves it `pack → open` (Working). Then `return`, `review`, and bare for closed. | It matches the wf order already on record and adds no new tails. |
| D37. Does the template book ever finish? (was N9; Matthew, batch 6) | No. It's a self-improving set of templates (commands, forms, information, specs and so on) that the compute navigates and retrieves from so the model can do its work. This refines D6's "seated once finished" (see N35). | How the shop works keeps improving, so its instructions never stop improving either. |
| D38. What is a template? (was N10; Matthew, batch 6) | It works like how a pack is built: how the work should go, what information the model fills in, what it may and may not edit, and how to find the references it needs that are already in the kernel. It holds instructions, not screens. | The model gets everything it needs to act, and nothing it may change by mistake. |
| D39. How does work move on a page? (was N11; Matthew, batch 6) | Face 01 sets the goals and MVP, and face 04 says why. Face 05 is where the work is done, as a counter starting at `05.01` and counting up with each pass. A pack is built at `05.01`, a worker runs it, finishes the work, and writes a return saying what it did and why. The lead reviews and closes the pack, and when the MVP is met, marks face 01 complete. If more passes are needed, the record shows `05.01`, `05.02` and so on. | The page's history is its run of passes, so "past runs" are just the earlier counters. No separate list is needed. |
| D40. Does a model see addresses? (was N12; Matthew, batch 6) | No. The model gets only the content. Addresses are protected from models: they work mainly from titles, and the SeqAddr is never exposed to them. | The address is the shop's internal map. Keeping it from models stops them writing to the wrong place or going around the clerk. |
| D41. When is the template book first seated? (was N35; Matthew, batch 7) | Not a concern for now. We just need to start building it. | The building comes first, and seating can wait. |
| D42. How does a model cite a page? (was N36; Matthew, batch 7) | By page number and title. | That's enough to point at a page without exposing the full address (D40). |
| D43. Who may see addresses? (was N37; Matthew, batch 7) | It depends on authority level. An average user would never see one, and power users can likely inspect them. | Most people need only the content. Those trusted with more can look underneath. |
| D44. Who sees what in the WMS? (was N13 and sign-in Q5; Matthew, batch 7) | That's the WMS we're making. Every employee of a workshop has a level of access, and sign-in records who they are and what authority they have. It's basically an honor system for now, and security comes later. | The critical path comes first, so access levels exist now and enforcement is added later. |
| D45. Is "templates" in the address or the title? (was N15; Matthew, batch 7) | Already solved. | No further design needed here. |
| D46. Human authority levels (was N38; Matthew, batch 8: "for humans that is good, we need it for models as well") | The levels for people are user, power user, lead and director, each given at sign-in on the registry (0010). Models need levels too (see N39). | Every workshop employee has a level of access (D44), and that includes models. |
| D47. Is there a GitHub mirror? (was sign-in Q6; Matthew, batch 8) | No. There is no mirror on GitHub, and sign-in isn't hosted on GitHub. It runs locally on Matthew's PC first, then on a VPS once it works (D11). | My mirror was a leftover from the GitHub-as-stand-in plan. The drawing no longer shows it. |
| D48. Later wf changes (was sign-in Q8; Matthew, batch 8) | Not Claude's concern right now. | wf changes are Prima's lane (D29). |
| D49. Secret scan (was sign-in Q9; Matthew, batch 8) | That's the guardian's job, added later (D30). | Checking before a write is approved is exactly what the guardian is for. |
| D50. Model authority levels (was N39; Matthew: "Yes, those four") | **Worker** runs a pass on `05.NN` and files its return. **Checker** reviews returns, never its own. **Sub-lead** checks and runs a group of workers under a lead. **Lead** builds packs, assigns, reviews and closes. Each model gets one level at sign-in, recorded on the registry (0010). No model gets the director level. | These match the jobs models already do. Granting authority stays with Matthew (axiom 1). |

D1, D3 and D4 are Matthew's t741u at 5:40 PM EST: "your answers are good to me". N2 (which faces hold the assignment and sessions) is settled by D8 and D9: the assignment and runs go on `05.NN`, sessions and notes on `06.NN`. The times of Matthew's batch 1–8 answers weren't recorded.

## How the pieces fit (D8, D9, D12, D13, D17, D18)

### One band, read top to bottom

| Page | Role | What sits on it |
|---|---|---|
| 0010 | The registry (D13, D22) | Who may work here: people and models, with their key ids. No secrets are stored here. Every book, shelf and desk has its own registry on 0010. |
| 1200 | Band sentinel | The band's entry, which opens the band. Also the band's registration: the builders working in this band (D17). |
| 1201 | Band stage | Stage, goals, MVP and spec: "where everything is". Also the band's budget (D20), once budgets are switched on (D23). |
| 1202–1297 | Open slots | One piece of work per page. Its assignment and every run go on the pass counter `05.NN` (D9). Its sessions and notes go on `06.NN` (D8). |
| 1298 | Closing page | The project's close in this band. |
| 1299 | End sentinel | Activated when the open slots are used up. It bridges to the continuation in the next hundred band, such as 1300 (D18, D21). |

v2 and v3 wrongly put the template book at "0000–0019". Under R17 that range is the static section of pages inside every book, not a book address. D2 replaced it with a real book address, `00.00.02`.

## Questions, each with a proposed answer

### Two open, from the sign-in rewrite

| Question | Proposed answer | Why | Prima's view |
|---|---|---|---|
| **S1.** Should the clerk refuse a name that isn't registered, or is revoked, even under the honor system (D44)? | Yes. A name that isn't on the book's `0010` and the band's `NN00`, or is revoked at any level above, is refused at punch-in and at assign. Every other conflict only warns. | D17 says a model needs access at both locations, and D31 says a desk revoke blocks everything under it. That only means something if the clerk acts on it. Refusing here just reads Matthew's own record. Security against an attacker still comes later. | Not yet asked. |
| **S2.** Where does the hourly backup copy go on Matthew's PC (D11)? | A folder on a second drive, if WHITE01 has one. Otherwise a folder Matthew names outside the clerk's own folder. | A copy in the same folder is lost with that folder. A second drive costs nothing, which keeps to D11's budget. Only Matthew knows WHITE01's drives. | Not yet asked. |

D1–D50 are answered. S1 and S2 came from rewriting the sign-in drafts to match them (`claude-build/signin-core-2026-11-30`, rev 2, `37e2da7d`).

## For Prima

### Items Matthew handed to Prima

- **Auto-release in today's wf (D29).** When `wf return` is recorded, it should drop the claim and lock, as A1 does in the target design. Matthew wants Prima to help him solve it. Prima's own condition: pack it only when a builder can start it that day (catch 69). Until then, prompts tell workers to run `wf release` after `wf return`.

## Changes by version

### v1 to v16

- **v1:** added the checker, the guardian gate, worker returns on the same hand-in path, a legend and the host infrastructure. No line skips the clerk, and sign-in feeds the clerk (one writer).
- **v2:** folded in Prima's answers, approved at 5:40 PM EST, and added auto-release on return and questions N1–N7.
**v3:**

  - v1's line "The work book is now the template book" is withdrawn, as overruled by t743u. Two separate books are drawn instead.
  - The template book feeds the clerk (forms) and the guardian (checks).
  - The guardian is drawn as a module inside the clerk binary, next to the writer (D1).
  - Added the template's four parts (act, pull, fill, check) and the work-order view (t744u).
  - The template book's location is moved back to open, as Matthew's call.
  - Added questions N8–N13.
- **v4:** D2 is decided: the template book is book `00.00.02`, titled "templates", on the kernel desk. The wrong "0000–0019" answer is withdrawn, because that range is a section of pages inside a book, not a book address. N1 now proposes a desk book for the register. Added N14 (which faces hold which template parts) and N15 (title or address). Slot pages are still open.
**v5:**

  - N14 is ruled as D7 (t746u): the guardian's checks sit on face 02, beside each field, and face 01 stays the page's meaning card.
  - D2 is confirmed at 6:34 PM EST, and D1, D3 and D4 cite t741u.
  - N2 now carries Prima's answer: assignment on `05.NN`, sessions on `06.NN`, no 09. The work-order view drops its placeholder note and shows that layout, with the return on its pass counter.
  - Prima's view is added to each open question.
  - Added N16–N18.
  - Restored the "where the guardian sits" section, which dropped out of the page in v3 (v4's markdown copy still had it).
- **v16:** Added S1 (refuse an unregistered or revoked name) and S2 (where the backup copy goes), both raised by the sign-in rewrite.
- **v15:** The model levels are D50 (worker, checker, sub-lead, lead). No questions are open.
**v14:** Matthew's batch 8 answers are now D46–D49:

  - D46: human levels are set, and models need levels too.
  - D47: there's no GitHub mirror, so it's removed from the drawing.
  - D48: wf changes are not Claude's concern.
  - D49: the secret scan is the guardian's job, later.
- The only open item is N39, the model levels.
**v13:** Matthew's batch 7 answers are now D41–D45:

  - D41: just start building the template book.
  - D42: models cite by page number and title.
  - D43: whether addresses are visible depends on authority level.
  - D44: the WMS gives every employee an access level through sign-in, on an honor system for now.
  - D45: already solved.
- Added N38. Sign-in Q6, Q8 and Q9 are listed as the last open items.
**v12:** Matthew's batch 6 answers are now D36–D40:

  - D36: pack states map to the tails.
  - D37: the template book never finishes and keeps improving.
  - D38: a template covers how the work goes, what to fill in, what may and may not be edited, and where to find references.
  - D39: face 01 holds goals and the MVP, face 04 the why, and face 05 holds passes `05.01`, `05.02` and so on. The lead marks face 01 complete when the MVP is met.
  - D40: models see content and titles, never addresses.
- The template section adds an "Edit" part. The work-order view now shows a page with its passes. Added N35–N37.
**v11:** Matthew's batch 5 answers are now D31–D35:

  - D31: a desk revoke blocks the children under it.
  - D32: returns use the settled tails, so there are no new return fields.
  - D33: the basic checker runs the checks for now.
  - D34: a pack is checked against the template version it was made against.
  - D35: the work book is in the library.
- The pack states now show their counter tails (`draft`, `pack`, `open`, `return`, `review`, bare). Added N34. Sign-in Q7 (two writers) is withdrawn, because the clerk is the one writer (D1).
**v10:** Matthew's batch 4 answers are now D26–D30:

  - D26: move to the next ideal open hundred band.
  - D27: a builder is registered in the book and the band, and works on a `05.NN` counter.
  - D28: on a failure, switch to hand-written work or report it. Finish what can be finished, and always file a return.
  - D29: wf auto-release goes to Prima.
  - D30: the guardian is a concept for now and is built later.
- Added a "For Prima" list and questions N31–N33. N9 now covers templates for every face, book type and band type.
**v9:** Matthew's batch 3 answers are now D21–D25:

  - D21: a continuation goes to the next hundred band.
  - D22: every book, shelf and desk has a registry on 0010.
  - D23: budgets are planned now and switched on after the critical path works.
  - D24: we just need a template book, and where it's built doesn't matter yet.
  - D25: addresses are always lowercase.
- Added N29 and N30.
**v8:** Matthew's batch 2 answers are now D16–D20:

  - D16: local only for now.
  - D17: builders are registered on the band's NN00 and the book's 0010, and need access at both.
  - D18: NN99 is the end sentinel that bridges to a continuation.
  - D19: the registry for revokes is on the local desk, not the kernel desk, because desk 00 holds locked work that is ready.
  - D20: the budget sits on NN01.
- The band table is updated. Added N25–N28. N28 flags that the template book can't sit on desk 00 until it is finished.
**v7:** Matthew's batch 1 answers are now D11–D15:

  - D11: local on his PC first, a VPS later.
  - D12: band layout NN00–NN98.
  - D13: each book's registry on page 0010.
  - D14: one name.
  - D15: who registers and revokes, plus usage needs a budget.
- N1, N2 and N5 are closed. A band table is added, and the drawing's host label and backup box are updated. The example pack page moves from 4200 (now a band sentinel) to 4203. Added N19–N24.
- **v6:** Matthew agreed to N16, N17 and N18, which are now D8 (face 06 counters hold the notes and the sessions, so more notes can be added), D9 (runs are entries on the pass counter) and D10 (the model sees each check beside its field). No new questions.

---

*Claude's note for v16: Prima's notes below were written against v4 and v6. The rulings they record are all in the Decided table above (D1–D10). They are kept word for word.*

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

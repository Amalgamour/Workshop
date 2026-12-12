Companion write-up beside RESEARCH.md. This one has the fuller template shapes (T1 to T5), book setup, and page kinds. Proposal, not seated.

# Workshop Manager research: templates, books, pages, and how to build the stack

**Status: proposal, not seated.** This is research only. It changes no ruling, opens no pass, and seats nothing.
Written Wed Dec 9, 2026, about 8:05 PM CST, for Matthew (t833u).
Repo read: Amalgamour/Workshop. Branch `cursor/stage2-cores-2026-12-09` at `a89b8474`, plus `workflow` at `f8ae3863` for wf's live templates.

Short lines. Findings first. Details after.

---

## 1. Findings first

1. **Real shop systems all share one shape.** A work order is a card. It sits in one column at a time. One person holds it. A clock records who is working on it. Our design already has this shape: pages are the cars, `05.NN` passes are the work orders.
2. **The best systems keep a log and build every screen from it.** Temporal and event sourcing both work this way. Our rule "the log is the truth, faces are views" matches. Keep it.
3. **Good forms put the check right next to the field.** GitHub issue forms and AI "structured outputs" both do this. That is exactly t746u: guardian checks on face 02, beside each field.
4. **Moving a card is a gated step, not a drag.** Jira runs conditions, validators, and post-functions on each move. Our version: wf is the clerk, the guardian checks each hand-in, and the board only reads.
5. **A template should be a pair: hand-out and hand-back.** The model gets act, pull, and the fields to fill. The compute keeps the checks. Both read the same template page, so they cannot drift.
6. **Five template shapes cover the first loop:** work (pack + return), check note, band open (NN00 + NN01), sign-in session, and a template for writing templates. Each one reuses a draft we already have.
7. **A book starts at its door (`0000`) and grows by bands.** Each band opens with a register (`NN00`, compute-owned) and a master (`NN01`, the frame and goals). Work pages come after.
8. **Build the stack in layers, bottom up:** record, clerk (wf), guardian, template book, views (the Workshop Manager), sign-in. Each layer only talks to the one below it.
9. **Build first: a thin slice that works end to end.** This is Cockburn's "walking skeleton" and Gall's law. For us that slice is the four Stage 2 goals: open the Workshop Manager, show the board, add sign-in, read wf.
10. **Nothing here overrides a ruling.** Nine places where research or older drafts differ from a ruling are listed in section 8. The ruling is kept every time.

---

## 2. What already exists (read before proposing)

Everything below is on `cursor/stage2-cores-2026-12-09` (`a89b8474`) unless marked.

| Piece | Where | What it gives us |
|---|---|---|
| Two books, template book design | `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md` | t743u (two books), t744u (act, pull, fill, check), D2 (`00.00.02` "templates"), the work-order view, N9 test for "finished" |
| Template rulings | `docs/plan/V17-RULINGS-TO-CONFIRM-2026-12-07.md` Theme 6; `docs/design/DECISIONS-INDEX.md` D140 | CD-D24 seat at 00.00.02; CD-D34 pack checked against its template version; CD-D38 template holds how, what to fill, what may be edited, kernel refs; D140 temporary book now, vetted before all desks |
| Templates as fields | `docs/spec/drafts/TEMPLATE-FIELDS.md` (draft) | field record (owner, kind, data, checks, when), field kinds, data kinds, worked return example |
| NN00 register template | `docs/spec/templates/NN00-REGISTER-TEMPLATE.md` (draft) | what compute fills at band open, what a Prime fills |
| NN01 master template | `docs/spec/templates/NN01-MASTER-TEMPLATE.md` (draft) | goal, why, minimum deliverable, done when, order, out of frame |
| Stage 2 cores | `docs/design/cores/stage2/` (Overview, NN00, NN01, Band Open, Sign-in and Writer, Labs) | Stage 2 goals (t832u), band open flow, pass cycle (t823u, t828u) |
| Workshop Manager demo | `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md` | five screens: Board, Page, Work order, Who is working, Review notes. Read-only from the wf log |
| Board plan | `docs/design/WF-BOARD.md` | columns, attention rules, stale shown as stale |
| Punch clock | `docs/plan/workorders/WO-PUNCH-CLOCK-01-2026-12-08.md` | off clock / standby / working (D146); clock never writes wf |
| Sign-in | `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md`, `docs/checks/SIGNIN-PHASE1-RULINGS.md` | local, not secured first (D139, D143, D145) |
| Book layout | `docs/design/book-layout.md` (draft, Q30 open) | door, overrides, required static pages, working pages, bands |
| Face jobs | `DECISIONS-INDEX.md` D24 | 01 law, 02 schema, 03 operate, 04 user why, 05 tasks, 06 notes, 07 reserved, 08 map |
| Address code | `crates/seqaddr-core/` | address parse, faces, log, validate |
| wf's live templates | `workflow` branch `templates/v5/prompt.txt`, `templates/v5/return.txt` | today's real hand-out and hand-back |
| Stage 8 cores | `docs/design/cores/stage8/` ("Compute Runs the Work", "Desks Shelves and Books") | the long-term automation picture |

**What does not exist yet:** any page in `00.00.02`. Stage 1 goal G6 (first two templates, pack and return) is "Not started" (`docs/plan/STAGE-1-GOALS-AND-ASSESSMENT-2026-12-07.md`).

---

## 3. Best practices from real systems

### 3.1 Work orders

- **Body shops.** CCC ONE builds a repair plan out of repair phases, such as teardown, bodywork, mechanical, and refinish. Shops watch them on digital production boards. [S1, S2]
- **Shopmonkey.** An order has only one status at a time: estimate, repair order, or invoice. Moving it to a set board column changes its status. [S3]
- **Take for us:** one work order = one `05.NN` pass. It is in one state at a time: draft, ready, return, review, or closed (t823u, t828u).
- **Do not take:** "drag a card to change status". On our board a card moves only when wf records a step (CD-D4, G5).

### 3.2 The board

- **Kanban Method:** see the work, limit work in progress, manage flow, make policies explicit. [S4]
- **Jira:** a column shows one or more statuses. Teams can set limits on a column. [S5]
- **Take for us:**
  - one row per page, one card per work order (WF-BOARD, WM demo).
  - columns from D152: Draft, Ready, Working, Waiting check, Checked, Closed.
  - "make policies explicit" = show **next** on every row: who owes the next move.
  - an **attention** list first (WF-BOARD §4). Stale shown as stale.
- **Later, not now:** limits on work in progress per column. No ruling covers it yet.

### 3.3 Sign-in and the clock

- **Tekmetric:** a technician clocks in to a job. The clock keeps running until stopped. When the labor is marked complete, the clock stops on its own. [S6]
- **Take for us:**
  - sign in, then on clock (standby), on clock (working), off clock (D146).
  - the clock stops when the return is filed, so no one forgets.
    The 11-30 design already says: filing a return drops the claim and lock in the same step.
  - the clock records time. It **never** writes wf (Q7 ruling A).

### 3.4 Assignment

- **Camunda user tasks:** a task has one `assignee`, plus `candidateUsers` and `candidateGroups` who may claim it. [S7]
- **GitHub issue forms** can set default assignees in the form. [S8]
- **Take for us:**
  - a pass in Ready has "candidates" (who may claim). Once claimed, it has one holder.
  - this matches "claimed by" and "lock held by" (D152).
  - who may claim comes from the template and the grant, not from the board.

### 3.5 Status moves (the gate)

- **Jira:** each move can have conditions (may this person do it?), validators (is the input good?), and post-functions (what happens after). Moves are one-way. [S9, S10]
- **Jira:** editing a live workflow makes a draft first, then publishes it. [S9]
- **Take for us:**
  - condition = sign-in and grant.
  - validator = the guardian, reading the checks on face 02 of the template.
  - post-function = the writer records the entry (and drops the claim on return).
  - changing a template = a new pass on the template page, never an edit in place. CD-D34 then checks each pack against the template version it was made with.

### 3.6 The record

- **Event sourcing:** every change is stored as an event, in order. The past state can be rebuilt from the log. [S11]
- **Temporal:** the event history is the full log of a workflow run. It is how a run recovers after a crash. [S12, S13]
- **Take for us:** this is our page log. "Past runs" = the log, read in order (N11). The Workshop Manager must not keep a second list.

---

## 4. How the compute runs a template

### 4.1 The run, in five steps

1. **Pick.** The clerk (wf) finds the template for this hand-in in `00.00.02`, at an exact entry.
2. **Pull.** It gathers what the template says to pull: the pack page, the grant, past fix lists. It sends the **content**, pinned to an exact entry (N12, v17 item 9).
3. **Hand out.** It sends the model: act (how), pull (what to read), and fill (the fields). Compute-owned fields are already filled.
4. **Take back.** The model hands in the filled fields.
5. **Check and record.** The guardian runs each field's check from face 02. Pass: the writer records it. Fail: the writer records the refusal and sends a fix list. The claim stays.

This is the "prompt chaining with a gate" pattern: each step is checked by code before the next. [S14]
AI structured outputs show the same lesson: a schema forces required fields and allowed values, but the app must still check rules the schema cannot say. [S15] For us that is the checker, who judges meaning (TEMPLATE-FIELDS §4).

### 4.2 Where each part of a template sits (faces)

One template = one page in `00.00.02`. Each part goes on the face that already has that job (D24).

| Face | Job (D24) | On a template page |
|---|---|---|
| 00 | stamp and registry | address, title, template kind, which pages and faces it may be used for |
| 01 | law | the rules that govern this template: axioms cited, who may use it |
| 02 | schema / templates | **every field, with its guardian check right next to it (t746u)** |
| 03 | operate | act (how to do it) and pull (what to read first) |
| 04 | user why | why this template exists, in plain words |
| 05 | tasks | its own passes: how the template itself changes (lineage) |
| 06 | notes | lessons from past runs |
| 07 | reserved | not used |
| 08 | map | links to the pages it pulls and the pages that use it |

Reuses: the 11-30 design N14 (one page per piece of work), with the checks moved to face 02 by t746u. See conflict K1.

### 4.3 One field row on face 02

Reused from TEMPLATE-FIELDS §4. Each field is one row.

| key | label | owner | required | data | when | guardian check |
|---|---|---|---|---|---|---|

- **owner** is compute, person, or model (axiom 3).
- A compute-owned field is never typed by a model. If one is, the return is refused.
- The guardian checks shape only. The checker judges meaning.

### 4.4 Template shape T1: work (pack + return)

The main one. Reuses wf v5 `prompt.txt` and `return.txt`, TEMPLATE-FIELDS §8, and the 11-30 return-face example.

```
00.00.02.PPPP   title: work · return            (page number waits on Q30)

03 operate · act
  Do the jobs in your pack. Write the why first for each job.
  Commit on your pass branch. Then fill this face and hand it in.
  Do not release your claim. The clerk does that when it records your return.

03 operate · pull
  - the pack page: goal, done when, may touch, stop if (face 01, 05)
  - your claim on this work order
  - the fix list from any earlier run on this order

02 schema · fill + check
  key            owner    data       guardian check
  pass           compute  text       matches page.05.NN
  pack           compute  SHA        sha256 of the pack entry; model may not type it
  commit         compute  SHA        40 hex; on the pass branch; from start commit
  files          compute  paths      every path inside may-touch
  job.why        model    why        not empty; not a placeholder; names pack axioms
  job.status     model    choice     done | partly-done | declined | need | blocked
  job.did        model    text       not empty
  tests          model    text       "passed" only with output
  not-done       model    text       not empty ("none" allowed)

04 why    The return is how a worker proves the work against the pack.
08 map    used by: every 05.NN pack · pulls: pack page, claim, fix list
```

### 4.5 Template shape T2: check note

Reuses the moves table in the 11-30 design (Returned → Checked).

```
title: work · check note
03 act    Read the return and the commit. Run the tests. Judge each claim.
03 pull   the return, the pack, the commit diff, the test output
02 fill + check
  verdict    checker  choice  pass | fail
  checker    compute  text    not the builder (from sign-in)
  findings   checker  list    each finding cites evidence (file, line, or output)
  fix-list   checker  list    required if verdict is fail
```

### 4.6 Template shape T3: band open (NN00 register + NN01 master)

Reuses the NN00 and NN01 draft templates and the Band Open core.

```
title: band · open
03 act    Open a band. The compute makes NN00. You frame NN01.
02 fill + check (NN00, register)
  address         compute  SeqAddr  ends in 00
  master          compute  SeqAddr  same hundred, ends in 01
  contents        compute  list     derived from pages in NN00-NN99
  title           prime    text     required
  role            prime    choice   plan-docs | dev | labs
02 fill + check (NN01, master)
  goal            prime    text     not empty
  why             prime    why      not empty
  minimum         prime    text     not empty
  done-when       prime    list     each line checkable
  band-register   compute  SeqAddr  must match NN00 (both-way link, axiom 8)
```

### 4.7 Template shape T4: sign-in session

Reuses WO-PUNCH-CLOCK-01 (D146) and the sign-in rulings (D139: not secured first).

```
title: session · punch
02 fill + check
  who        person/model  choice  a known slot name (t718u)
  state      compute       choice  off clock | on clock (standby) | on clock (working)
  page-pass  compute       text    a real claim in the wf log
  time       compute       time    server clock, zone named
rule: the clock never writes wf. A return filed stops "working".
```

### 4.8 Template shape T5: template for templates

Reuses N9 ("a template for writing templates").

```
title: template · write
02 fill + check
  title          prime    text     not empty
  used-for       prime    list     page types and faces it may be used with
  fields         prime    list     each row has key, owner, data, check
  act / pull     prime    text     not empty
  why            prime    why      not empty
  tried-by       compute  text     someone who did not write it ran it (axiom 9)
```

With T1 to T5, plus small ones for pack, assignment, and close, the N9 test can run: one pack from Draft to Closed using only templates, checked by someone who did not write them.

---

## 5. How to set up a book

### 5.1 Two books (t743u)

| | Work book | Template book |
|---|---|---|
| What | the record of building the Workshop project | how to act, what to pull, what to fill, what is checked |
| Address | its own address in the library (N8, CD-D35) | `00.00.02`, titled "templates", a desk book on the kernel desk |
| Who reads | everyone, through the board | the clerk (to make forms) and the guardian (to check) |
| Who writes | the writer, as work is recorded | the writer, only when a pack changes a template |
| Now | exists | temporary book now; vetted before all desks use it (D140) |

The template book is not a renamed work book (t743u).

### 5.2 What a book holds (from the book-layout draft; Q30 still open)

| Range | What it is |
|---|---|
| `0000` | the door: the book's identity (title in the stamp, N15) |
| `0001-0009` | overrides (none while the app is built, R21) |
| `0010-0019` | required static pages: contents, dictionary, concordance |
| `0020-0099` | working pages (R17) |
| `0100-0999` | standard bands from the kernel |
| `1000-9998` | user space: our bands |
| `9999` | continuation |

### 5.3 How a book starts

1. **Door.** The compute writes `0000` with the title.
2. **Required pages.** Contents, dictionary, concordance. The compute keeps contents up to date.
3. **First band.** A Prime asks wf to open a band. The compute makes `NN00` from template T3. The Prime frames `NN01`.
4. **Work pages.** Each piece of work gets its own page. Its passes are work orders on `05.NN`.

### 5.4 Register and master

- **NN00, register.** The door into the band. Owned by the compute. Lists what is in the band and points to the master and the continuation. Not a job page.
- **NN01, master.** The frame of the band: goal, why, minimum deliverable, done when, order, out of frame. Authority and lead.
- Each points at the other. A mismatch is a finding (axiom 8).

### 5.5 How templates connect to books

- A work page **cites** the template it was made with, by address, title, and entry (CD-D34).
- The template content is **sent**, pinned to that entry (N12). The worker never browses the template book (v17 item 9).
- A template change is a new pass on the template page. Old packs keep their old version.

---

## 6. The kinds of pages we need

| Page kind | Where | Who writes it | How it works |
|---|---|---|---|
| Door | `0000` | compute | identity only (face 00) |
| Contents, dictionary, concordance | `0010-0019` | compute | lists built from the log |
| Register | `NN00` | compute | door into a band; lists pages |
| Master | `NN01` | Prime (compute checks links) | band frame and goals |
| Work page (the car) | `NN02-NN98` (proposed, not seated) | wf, from passes | holds the job; passes on `05.NN` are the work orders |
| Continuation | `NN99` | compute | points to the next `NN00` |
| Labs page | Stage band N7 | Prime | trials, linked from work pages |
| Template page | `00.00.02` | writer, by pack only | act, pull, fill, check (section 4) |
| Model register | own desk book beside `00.00.02` (N1, proposal) | Prime | slot names, keys later |

**How every page works:**
- it has an address and a title, fixed forever once paired (R31).
- its faces are printed from its log. Nobody hand-edits a face.
- its links go both ways (axiom 8).
- the Workshop Manager can open any of them and show how it connects (face 08).

---

## 7. How to build a complex stack like this

### 7.1 Layers

Each layer only talks to the layer under it.

```
6  Sign-in and clock     who is working          (local, not secured first)
5  Views                 Workshop Manager, board  read only, built from the log
4  Template book         00.00.02                 what to send, what to check
3  Guardian              checks each hand-in      reads templates, no write handle
2  Clerk / writer        wf                       the only writer
1  Record                page logs, seqaddr-core  the truth
```

### 7.2 Rules from the research

- **The log is the truth.** Screens are built from it. [S11, S12]
- **One writer.** Everything goes through wf. The board and clock never write wf.
- **Forms and checks live together.** Field and check on one face. [S8, S15]
- **Write decisions down.** A short record per decision, with its reason. We already do this in DECISIONS-INDEX. This is the ADR habit. [S16]
- **Draw it at a few zoom levels.** The whole system, then its parts, then the parts inside a part. This is the C4 model, and our core pages already work this way. [S17]
- **Start simple and working.** "A complex system that works is invariably found to have evolved from a simple system that worked." [S18] Build a thin end-to-end slice first, using real parts. [S19]

### 7.3 What to build first (maps to the Stage 2 goals)

1. **Goal 1, start the Workshop Manager.** Build WM demo 01 as it is designed: a local, read-only page over a wf log snapshot.
2. **Goal 2, show the board.** Use wf's own rules for holder, step, and next. Test against `wf board` output.
3. **Goal 3, add sign-in.** A name picker marked "not secured", then the local punch clock (D139, D146).
4. **Goal 4, connect wf.** The Workshop Manager reads the live wf log instead of a snapshot.
5. **Templates, alongside.** Write T1 (work) as the first page in the temporary template book (G6, D140). The Work order screen shows it: each field, its check, pass or fix.

**Later:** the guardian as its own module, WIP limits, T2 to T5, lock the door, hosting.

---

## 8. Conflicts with rulings (flagged; the ruling is kept)

| # | Where | What differs | What we keep |
|---|---|---|---|
| K1 | 11-30 core design, N14 | puts guardian checks on face 01 | **t746u:** checks on face 02, next to each field |
| K2 | TEMPLATE-FIELDS draft §1 | uses older face jobs (01 agents card, 02 pseudo code, 03 menu, 04 dev, 07 labs, 08 connections) | **D24 face jobs:** 01 law, 02 schema/templates, 03 operate, 04 why, 05 tasks, 06 notes, 07 reserved, 08 map. The draft's `face` column needs remapping. |
| K3 | 11-30 design (seven states); WF-BOARD (tails draft/pack/open/return/review/closed) | different state lists | **Pass cycle:** draft, ready, return, review, closed (t823u, t828u). "Assigned" and "Working" are board views from the claim and clock, not pass states. |
| K4 | Shop software (Shopmonkey) | drag a card to change its status | **Read-only board;** wf is the clerk (CD-D4, G5) |
| K5 | Industry habit | lock down sign-in first | **t832u:** lock the door moved to a later stage. Sign-in is local and not secured first (D139, D143, D145). |
| K6 | Tekmetric | the clock is part of the shop system | **Q7 ruling A:** the clock never writes wf |
| K7 | TEMPLATE-FIELDS, v17 (R28) | name the page log "face 09" | **Faces 00-08.** Show "page log" as its own tab (WM demo C8). |
| K8 | Stage 2 core list, item 6 | "After the door locks, who may sign in" | **t832u:** sign-in is a Stage 2 goal; locking is later. The line is stale. |
| K9 | TEMPLATE-FIELDS §8 and §11 Q9 (a "templates band") | templates on a band in the work desk | **D2 / t743u:** templates live in their own book, `00.00.02` |

No research finding is used to change a ruling.

---

## 9. Open questions

**No new questions for Matthew.** Everything above is settled from rulings or marked as a proposal.

Already open elsewhere, and they touch this work:
- **Q30:** which page numbers templates use inside `00.00.02`. Until then, T1 to T5 have no page numbers.
- **N2:** which faces on a pack page hold the assignment and sessions.
- **Which later stage gets lock the door** (t832u left it open).

---

## 10. Sources

### Outside sources (all opened Dec 9, 2026)

- S1. CCC, "Overview - Repair Plans and Repair Phases". https://help.cccis.com/webhelp/repair_facility/estimating/web/Content/Profiles/Repair%20Plans/Overview%20Repair%20Plans%20and%20Repair%20Phases.htm
- S2. CCC, "Vehicle Workflow Management" (digital production boards). https://www.cccis.com/collision-repairers/shop-management/vehicle-workflow
- S3. Shopmonkey, "Repair Order Status". https://support.shopmonkey.io/hc/en-us/articles/38743969407124-Repair-Order-Status
- S4. Kanban University, "The Official Guide to the Kanban Method". https://kanban.university/kanban-guide/
- S5. Atlassian, "Configure columns" (Jira Cloud). https://support.atlassian.com/jira-software-cloud/docs/configure-columns/
- S6. Tekmetric, "How to Use Job Clock - Technicians". https://support.tekmetric.com/hc/en-us/articles/360040457873-How-to-Use-Job-Clock-Technicians
- S7. Camunda 8 Docs, "User tasks". https://docs.camunda.io/docs/components/modeler/bpmn/user-tasks/
- S8. GitHub Docs, "Syntax for issue forms". https://docs.github.com/en/communities/using-templates-to-encourage-useful-issues-and-pull-requests/syntax-for-issue-forms
- S9. Atlassian, "Working with workflows" (Jira Server). https://confluence.atlassian.com/adminjiraserver0908/working-with-workflows-1236936082.html
- S10. Atlassian, "Configure advanced work item workflows". https://support.atlassian.com/jira-cloud-administration/docs/configure-advanced-issue-workflows/
- S11. Martin Fowler, "Event Sourcing". https://martinfowler.com/eaaDev/EventSourcing.html
- S12. Temporal, "Event History". https://docs.temporal.io/encyclopedia/event-history
- S13. Temporal, "What is Durable Execution?". https://docs.temporal.io/durable-execution
- S14. Anthropic, "Building effective agents". https://www.anthropic.com/research/building-effective-agents
- S15. OpenAI, "Structured model outputs". https://developers.openai.com/api/docs/guides/structured-outputs
- S16. Michael Nygard, "Documenting Architecture Decisions". https://www.cognitect.com/blog/2011/11/15/documenting-architecture-decisions
- S17. C4 model, "Introduction". https://c4model.com/introduction
- S18. John Gall, quoted on Wikiquote. https://en.wikiquote.org/wiki/John_Gall
- S19. Kieran Potts, "Walking skeleton" (quotes Alistair Cockburn). https://kieranpotts.com/garden/walking-skeleton.html

### Workshop docs used

Branch `cursor/stage2-cores-2026-12-09` at `a89b8474`:
- `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md`
- `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`
- `docs/design/DECISIONS-INDEX.md` (D24, D140, D146, D152)
- `docs/plan/V17-RULINGS-TO-CONFIRM-2026-12-07.md` (Theme 6)
- `docs/plan/STAGE-1-GOALS-AND-ASSESSMENT-2026-12-07.md` (G3, G5, G6)
- `docs/spec/drafts/TEMPLATE-FIELDS.md`
- `docs/spec/templates/NN00-REGISTER-TEMPLATE.md`, `docs/spec/templates/NN01-MASTER-TEMPLATE.md`
- `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md`
- `docs/design/WF-BOARD.md`
- `docs/plan/workorders/WO-PUNCH-CLOCK-01-2026-12-08.md`
- `docs/design/book-layout.md`
- `docs/design/cores/README.md`, `docs/design/cores/stage2/` (Overview, STAGE2-CORE-LIST.md)
- `docs/design/cores/stage8/Compute Runs the Work Core Design.html`

Branch `workflow` at `f8ae3863`: `templates/v5/prompt.txt`, `templates/v5/return.txt`.

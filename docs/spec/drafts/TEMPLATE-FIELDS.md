# DRAFT — Templates as fields, owned by leads

**DRAFT.** Not seated. Not law.
For Matthew and Prima to read.
Date: Sunday, 29 November 2026 (America/Toronto).
Sources: Matthew, t657u, t660u, t661u, t662u.
Writer: Prima (this draft). Trailer on the commit: `Model: Grok Bot (Prima)`.

This is a design draft.
It does not change wf code.
It does not replace the live v4 templates, and it does not promote Grok-3's v5 candidate.
A later pack, issued by wf, would build any of this (t651u, t227u).

---

## Purpose (t662u)

Matthew's words:

> Our templates should be very strong in time. It's the main work the compute will do. When a model has a task or work its to be doing. Templates of how work should be able to be handed so it know what it needs to hand back so it can do the work correctly.

Templates are the compute's **main way of handing work to a model**.

Every **work template** is a pair:

- **Hand-out:** what the model gets before it starts: instructions, inputs, authority (the grant and may-touch), and Done-when.
- **Hand-back:** exactly which fields it must return, their data kinds, and the checks the compute runs on them, so the model knows what "done correctly" looks like before it works.

"Strong in time" means templates are built to last.
They grow by lineage, not by rewrite.
A change is a new step on face 05 (we climb 05.CC, then seat 05; later we climb again and reseat an update; the older seat stays in the line) (R24; axiom 6).
Design them for a long life.

---

## Governing rule (t661u)

Matthew's words:

> It needs to work as a child and functional part of the seqaddr design working with the concept as a whole, not a breakaway fork.

This rule governs the rest of the draft.

Templates **are SeqAddr pages**.
They are not a side system.

A template has an address and a title.
It uses faces 00-09 with their existing meanings.
Its face 00 registry holds the template's page-type fields (R19).
It has a log.
It uses the normal wf lifecycle: draft, pack, seat, and lineage through 05.CC.
It lives in a band, like any other page.

There is no separate schema store, file format, or id scheme outside SeqAddr.
Fields map onto existing faces and registry entries.

---

## Matthew's other words

**t657u.** We use fields. They are controlled by different leads: compute, person, or model. When the compute opens a template, it shows the fields that are required, what choices a lead has, and who fills each one. Instruction fields and answers to model questions are both fields. This is how we make templates, and we can then do it for anything.

**t660u.** We also need what kind of face a template can be, and what kind of pages it can be used with. The id address needs to include its SeqAddr and title.

---

## 1. How templates fit SeqAddr

Each piece of a template reuses a piece that already exists.
Nothing below invents a parallel store.

| Template piece | Existing design it reuses | Cite |
|---|---|---|
| Identity | The page's full SeqAddr plus its title. Once an address is given a title, that pairing is fixed forever. Titles may be reused; a retired page does not block its title. A link is to the page (address plus title) and gives the current page. | R31 item 1; R32 item 1; R34 item 3 (C23) |
| Faces 00-08 | The same faces as any page: 00 stamp and registry, 01 agents card (goal and Done-when), 02 pseudo code, 03 menu, 04 dev space, 05 work, 06 prime notes, 07 labs, 08 connections. | kit DESIGN §2; t243u |
| Face 09 | The page's log: one line per change, written by the compute, never rewritten. In wf v0 the live log is `log.jsonl`; face 09 is the planned name for that log (not yet seated in the core). | R28; CORE-AND-TOOLS-SPEC ("Face 09 is the page's log"); kit DESIGN §3 |
| Face 00 registry | Stamp, type, and type-varying registry fields. The compute fills compute-only fields. | R19; `docs/spec/face00.md` |
| Band and door | The template lives on a page in a band. NN00 is the register / door; NN99 is the continuation. Work goes on NN01-NN98. | STAGE-PAGE-SPACES Notes 1-2; t413u; seqAddr.md §6.1, §7.1 |
| Lifecycle | Draft, pack, claim, return, check, signoff, close. Seat the best pack on face 05 after a climb of 05.CC. A later change starts a new pass from that seat; the older seat stays in the line. | kit DESIGN §5; R22, R23, R24; axiom 6 |
| Authority | A person grants. Compute enforces. A model works within the grant. | axiom 1; face 00 grant; t227u (only wf writes page views) |
| Leads | Person, model, and compute each lead the part they do best. A lead is not authority. | axiom 3; t657u |
| Views | Faces are printed from the log. Nobody hand-edits a view. | kit DESIGN §3; t227u |
| Connection | A template used by a work page is a written link, with its back-link. A pointer points; the source governs. | axiom 8; R32 |
| Trial before promotion | A template is not law because we wrote it. Another view tries to break it before it is seated. | axiom 9; R2, R20 |

### Forks in the first draft (6e834364), and the fix

The first draft had four places that started to fork. They are fixed here (t661u).

1. **A sidecar field list** (a TOML or JSON file beside the template text, hashed as the store).
   **Fix:** the template *page* is the store. Field records live on that page's faces and registry. The compute already reads those. A lab write-up may *describe* the records in a doc, but that doc is not authority.

2. **A short homemade id** as the only identity (`job.why`, `stamp.address`).
   **Fix:** a template's id address is its full SeqAddr plus its title (t660u; R31). A field may still have a short key on a face, like other card keys, but that key is not a second address scheme.

3. **`wf show-template` as if it opened a new kind of object.**
   **Fix:** showing a template is opening a SeqAddr page and listing that lead's fields from its faces and registry. Any later command is only a view of that page (t643u).

4. **Template versions as a parallel file kit only** (v1-v5 as the long-term system).
   **Fix:** today's `templates/v4` and `templates/v5` files stay, byte-for-byte, as the live wf kit until they are migrated (0404.05.03 requires that). The lasting design versions a template the SeqAddr way: lineage on face 05 (05.CC, seat, reseat), not a second version store.

---

## 2. The idea, in plain words

A template is a SeqAddr page that the compute uses to hand work out and take work back.

Each field on that page has an owner lead: person, model, or compute (axiom 3).
A lead is not authority.
The person still grants. The compute still enforces. The model still works within that grant (axiom 1).

When a lead asks the compute for a template, the compute opens that page and shows:

1. the fields that lead must fill,
2. the choices those fields allow,
3. the fields already filled, as read-only.

The same shape can describe a return, a pack, a grant, or a face 00 registry.
That is the "do it for anything" part (axiom 2; t657u).

---

## 3. A template record (t660u)

Every template is one page. Its record includes:

| Part | What it holds |
|---|---|
| id address | full SeqAddr plus title, for example `90.50.10.TNNN` + `return template`. The pairing is fixed forever (R31 item 1). Titles may be reused (R34 item 3). |
| allowed faces | the faces this template may be used as or for, for example 01 (agents / goal and Done-when), 04 (dev / goals), 05 (work: pack and return), 00 (registry). |
| page types | the page types it may be used with, from the named types in face00.md §2 (`general`, `workflow`, `band`, `system`, `code`, `pointer`, and any later seated type). |
| hand-out | the instruction and input fields the model receives, plus authority and Done-when (t662u). |
| hand-back | the fields the model must return, their data kinds, and the compute's checks (t662u). |

A new page type named `template` is **PROPOSED** only (`7`).
`docs/spec/face00.md` invents no new types.
Until Matthew or the kernel seats a type, a template page uses a named type (likely `workflow` or `system`) and records "this page is a template" in its registry, or it waits on the type question in §11.

---

## 4. A field record

Every field is one record on the template page (a card key or registry key on a named face), not a row in a side file.

| Part | What it holds |
|---|---|
| `key` | the short name on its face, like `why` or `address`. This is a card key, not a second address. |
| `label` | short words a person can read |
| `owner` | the lead who fills it: `compute`, `person`, or `model` |
| `required` | `required` or `optional` |
| `kind` | the field kind (section 5) |
| `data` | the data kind (section 6) |
| `choices` | the allowed list, or none |
| `who-may-fill` | who is allowed to write the value (often the owner; see below) |
| `when` | the wf step when it is filled (`draft`, `pack`, `claim`, `return`, `check`, `signoff`, `close`, `grant`, `band-open`, …) |
| `checks` | what the compute runs when the value is written |
| `face` | the existing face this field lives on, where that fits (t660u) |
| `page-types` | the page types this field applies to, where that fits (t660u; R19 already does this for registry fields) |

**Who may fill** is not always the same as **owner**.

- The owner is the lead the field is for.
- `who-may-fill` is the role that may write it.
- Another lead may *propose* a value (a question-to-lead).
- Only the owner, or a person with authority, *sets* it.
- The set is a new log step (axiom 6). It does not rewrite an earlier value.

**Checks the compute can run** (examples):

- required and not empty,
- value is in the choice list,
- data kind is right (a SHA looks like a SHA; a SeqAddr parses; a yes/no is yes or no),
- the writer is in `who-may-fill`,
- the step in `when` is the live step,
- a compute-owned field was not typed by a model or a person,
- a pin or hash still matches the thing it points at,
- the field's face and page type are allowed for this template.

The compute does not grade meaning.
It does not decide if a why is honest (axiom 3; WF-WHY-FIRST.md Q5).
That stays with the checker and Prime.

The printed PACK.md, PROMPT.md, and RETURN-TEMPLATE.md stay as views the compute prints from the log (kit DESIGN §3; t227u).
Nobody hand-edits a printed view.

---

## 5. Field kinds

These are kinds of *job* the field does, not kinds of data.

### Instruction (hand-out)

Written by the person or by Prima (as the person's Prime).
Read-only to the model.
This is the frame: the goal, the axioms, "may touch", "stop if", "done when".
It is printed into AGENTS.md and PROMPT.md, from face 01 and the pack.
The model may quote it. The model may not edit it (t227u, t380u).

### Compute-filled

The compute writes the value from the log, from git, or from the clock.
The model may never type these.

Examples: pack hash, log entry number, start SHA, return commit SHA, clock time, pin hashes, derived `faces` and `contents`.

This is the fix for two faults seen today:

- **SHA-chase commits.** A builder was asked to put a commit SHA into a return, then made a new commit only to update that SHA, then another, and so on (P1, P5, and P2). The SHA belongs to the compute. `wf return` already knows the commit. The stub leaves the SHA blank. The compute fills it.
- **Typed-time drift.** A model that types a time can be wrong, or can use the wrong zone. The clock belongs to the compute. The compute stamps the time (America/Toronto for Matthew, with the zone named).

If a model types into a compute-owned field, `wf return` (or the step that writes that field) refuses, and records the refusal. Nothing is written to the log except that refusal.

### Model answer (hand-back)

The builder writes this: `why`, `did`, `issues`, a decline report, `noticed`, `proof` words, the look-back.
The compute checks shape (required keys, allowed status words, not a placeholder).
The checker judges meaning.

### Person ruling

The person, or Prime acting as the person's lead, writes this.
Examples: a signoff outcome, an override of a decline (t638u), a grant of paths, a "yes, promote this trial".
The model may not fill it.
The model may ask, in a question-to-lead field.

### Question-to-lead, plus answer

A lead can leave a question for another lead.
The question is one field. The answer is another.
The answer is empty until that lead fills it.
A missing required answer is a hole (axiom 7), not a guess (axiom 4).

Example: the model declines a job and asks Prime, "carry this to the next pack?"
Prime answers `carried` or `discarded` at signoff, with `--cards` and `--note` (WF-WHY-FIRST.md Q8).

---

## 6. Data kinds

What can live in a field:

| Data kind | What it is | Typical owner |
|---|---|---|
| `text` | plain words, one or more lines | model or person |
| `choice` | one value from a fixed list | any, when the list is known |
| `number` | a count or an entry number | often compute |
| `SeqAddr` | a Workshop address, checked by the parser | compute or person |
| `SHA` | a git or sha256 hash; the compute copies it, nobody types it | compute |
| `file-path` | a path inside the grant | person (grant / may-touch) or compute (check) |
| `link` | a recorded pointer, with its back-link when needed (axiom 8) | person or compute |
| `timestamp` | a time from the clock, with its zone | compute |
| `yes-no` | yes or no | person or model |
| `list` | a list of items of one other data kind | any |
| `why-answer` | a why, against the cited axioms; not invented (axiom 4) | model (return) or person (ruling) |

A `choice` field must name its allowed list.
A `why-answer` is text plus a rule: it must name the pack axioms, and it must not be a placeholder.
The compute can refuse a blank why.
The checker judges a fake why (WF-WHY-FIRST.md Q5).

---

## 7. How the compute shows a template

A lead asks. The compute opens the template **page**. Nothing is written yet.

Plain shape (a view of an existing page; no new object type — t661u, t643u):

1. The lead says who they are (person, Prime, builder, checker) and which template page (SeqAddr plus title).
2. The compute reads that page's faces and registry, and checks that this lead and this work page's type are allowed.
3. It lists, for that lead:
   - required fields still empty, with allowed choices,
   - optional fields still empty,
   - fields already filled (read-only), and which lead filled them, and when.
4. For a work template, it shows the **hand-out** first, then the **hand-back** the model must fill (t662u).
5. Fields the lead may not fill are shown by label only, or hidden, except when the lead needs them as context (instruction fields are always shown to the model, because they are the frame).

Until a later pack adds a convenience command, today's printed PACK.md, PROMPT.md, and RETURN-TEMPLATE.md are that show step.
They must stay views of the page, not a second source of truth.

---

## 8. Worked example: today's why-first return, as fields

Live packs still print **template v4** from kit files.
Grok-3's pack 0404.05.03 is adding **v5** as a candidate, not yet promoted.
Those files are the current kit, not the lasting store (see §1, fork 4).

This example describes the v5 why-first **work template** as fields, with its hand-out and hand-back (t637u, t638u, t639u, t662u).
Q1–Q8 defaults from `docs/spec/WF-WHY-FIRST.md` are used where a choice is needed.
Those defaults are still trial, not law.

**Template identity (proposed, not seated).**
Id address: a page SeqAddr in the templates band (band still open, §11 Q9) plus the title `why-first return`.
Allowed faces: 05 (the pack and the return), and 01 (the agents card the prompt copies).
Page types it can be used with: `workflow` (and other work pages once named).

**Hand-out** (what the builder is given): face 01 goal and Done-when, the job list, axioms, may-touch, stop-if, grant, start SHA, pack hash (compute-filled).
**Hand-back** (what the builder must return): the header fields in §8.1 and the per-job fields in §8.2, with the checks listed there.

### 8.1 Header fields (hand-back, plus compute-filled)

Filled once for the whole return.

| key | face | label | owner | required | kind | data | who may fill | when | checks |
|---|---|---|---|---|---|---|---|---|---|
| `pass` | 05 | pass name | compute | required | compute-filled | text | compute | pack, then print | matches `{page}.05.{NN}` |
| `pack` | 05 | pack hash | compute | required | compute-filled | SHA | compute | pack | sha256 of the pack entry; model does not type it |
| `done` | 05 | what you did, in plain words | model | required | model answer | text | builder | return | not empty, not a leftover placeholder |
| `changed` | 05 | builder's summary of creates, modifies, deletes | model | required | model answer | text | builder | return | not empty; the *list of files* is taken from git by the compute, not typed as authority |
| `changed.files` | 05 / 09 | files the commit actually changed | compute | required | compute-filled | list of `file-path` | compute | return | every path is inside may-touch, or is the official return file |
| `noticed` | 05 | what you noticed, or none | model | required | model answer | text | builder | return | not empty (`none` is allowed) |
| `pack-review` | 05 | look-back over every why and response | model | required on v5 | model answer | text | builder | return, after all jobs | not empty, not a placeholder; sits before `proof` (WF-WHY-FIRST Q4) |
| `proof` | 05 | commits, tests run, and what they showed | model | required | model answer | text | builder | return | not empty; commit SHAs inside it should match compute-filled SHAs, not a later chase commit |
| `return.commit` | 05 / 09 | the return commit | compute | required | compute-filled | SHA | compute | `wf return` | taken from `--commit`; must be on the pack branch, descended from `start` |
| `design-review` | 05 | design files compared, what matched, what differs | model | required from v4 on | model answer | text | builder | return | not empty, not a leftover `<...>`; at least kit `docs/AXIOMS.md` and `docs/DESIGN.md` (t416u) |
| `not-done` | 05 | what you did not do, and why, or none | model | required | model answer | text | builder | return | not empty |
| `unprompted` | 05 | work that was not asked, or none | model | required | model answer | text | builder | return | not empty; stays near the end (t226u; kit DESIGN §6) |
| `overflow` | 05 | ideas past this job, or none | model | required | model answer | text | builder | return | not empty; last (t226u) |

`pack`, `pass`, `changed.files`, and `return.commit` are compute-filled.
The builder still writes a short `changed:` and `proof:` in words.
They do not type the hash the tool already has.

v4 has no `pack-review` field, and no per-job `why` / `did` / `issues` block.
v5 adds those, and keeps `design-review` (t416u is still in force).

### 8.2 Fields for one task item (`wNN`) (hand-back)

Repeated once per packed job. Order is fixed (t637u; WF-WHY-FIRST.md §2).

The job *text* itself is hand-out (instruction, from the pack on face 05, drafted by Prime).

| key | face | label | owner | required | kind | data | choices | who may fill | when | checks |
|---|---|---|---|---|---|---|---|---|---|---|
| `job.id` | 05 | job id | compute | required | compute-filled | text | the packed `wNN` list | compute | pack, then print | must be a job on the pack |
| `job.ask` | 05 / 01 | the task text | person | required | instruction | text | — | Prime, at draft / pack | draft | copied from the pack; model may not edit it |
| `job.axioms` | 01 / 05 | axioms this job is judged against | person | required | instruction | text | the pack `axioms:` chain | Prime, at draft / pack | draft | inherited from the pack unless a job names its own |
| `job.why` | 05 | why do you think this task exists? | model | required on v5 | model answer | why-answer | — | builder | return, *before* status | not empty; not a placeholder; names pack axioms; a missing why refuses the return (`return-refused`) |
| `job.status` | 05 | how this job ended | model | required | model answer | choice | `done`, `partly-done`, `declined`, `need`, `blocked` (WF-WHY-FIRST Q1) | builder | return | one of the five; v1–v4 still use only `done`, `need`, `blocked` |
| `job.did` | 05 | what was done | model | required on v5 | model answer | text | — | builder | return | not empty; `none` when declined |
| `job.issues` | 05 | problems found, or none | model | required on v5 | model answer | text | — | builder | return | not empty; `none` is allowed |
| `job.decline-report` | 05 | why the task is bad or incomplete, whether it was done, and why | model | required if status is `declined` | model answer | text | — | builder | return | must say whether any work was done, and why it should not be forced (t638u) |

A decline is a model answer, not a person ruling.
Prime or Matthew may override it later, as a **new** log step (t638u; axiom 6).
They do not edit the decline in place.

If Prime later accepts a pack that still has a declined job, that is a person ruling at `signoff`: `--cards` plus `--note` with a why and a ref (WF-WHY-FIRST Q8).
Without that, a passed signoff is refused.

---

## 9. Second example: a face 00 registry, and a short grant

This is the "do it for anything" test, now also as SeqAddr pages (t661u).

### 9.1 Face 00 registry (R19)

**Template identity (proposed).**
Id address: a page SeqAddr plus the title `face 00 registry`.
Allowed faces: 00 (stamp and registry).
Page types: every page type, with extra fields by type (R19).

R19 already says each page type can have a different set of registry fields.
The compute shows the fields for that type.
Compute-only fields stay compute-only.

| key | face | label | owner | required | kind | data | who may fill | when | checks |
|---|---|---|---|---|---|---|---|---|---|
| `stamp.address` | 00 | page address | compute | required | compute-filled | SeqAddr | compute | page / band open | must match the real address; a mismatch is elevated (A3.2) |
| `stamp.title` | 00 | page title | person | required on pages 1000+ | person ruling | text | Prime (or person) | band open | required for 1000+ (A2.8.1); with the address, this pairing is then fixed (R31) |
| `stamp.type` | 00 | page type | person | required (or inherited) | person ruling | choice | Prime | band open | one of the named types, or a finding (face00.md §2) |
| `stamp.state` | 00 | live, draft, or retired | person | required | person ruling | choice | Prime | open / retire | one of `live`, `draft`, `retired` |
| `stamp.axioms` | 00 | axiom chain the page cites | person | optional | person ruling | text | Prime | open | cite form only (`1.7.8`); a cite runs nothing |
| `registry.faces` | 00 | faces and their state | compute | required | compute-filled | text | compute | whenever a face changes | derived, not hand-written (face00.md §3.1) |
| `registry.contents` | 00 | pages in a band (type `band`) | compute | required on `band` | compute-filled | list of SeqAddr | compute | band open, then when pages are added | derived |
| `registry.lead` | 00 | default lead letters for the band | person | required on `band` | person ruling | text | Prime | band open | axiom-3 letters, e.g. `3MPC` |
| `registry.role` | 00 | band role | person | required on `band` | person ruling | choice | Prime | band open | `plan-docs` (N0) / `dev` (N4) / `labs` (N7) / TBD |
| `registry.default-type` | 00 | type for band pages with no stamp type | person | optional on `band` | person ruling | choice | Prime | band open | usually `workflow` for an N4 band |

### 9.2 A grant request (short)

**Template identity (proposed).**
Id address: a page SeqAddr plus the title `grant request`.
Allowed faces: 00 (the grant list lives on the stamp), and 05 when a builder asks in a return.
Page types: any page that has a grant.

`wf grant` today is already close (`src/cmd.rs` `grant()`, live kit on `returns`).
Only the person may run it.
It needs `--paths` and `--ref`.

| key | face | label | owner | required | kind | data | who may fill | when | checks |
|---|---|---|---|---|---|---|---|---|---|
| `grant.paths` | 00 | paths to allow | person | required | person ruling | list of `file-path` | person | grant | not empty; text check |
| `grant.ref` | 00 / 09 | why this grant, as a ref | person | required | person ruling | why-answer / text | person | grant | not blank (`--ref`) |
| `grant.who` | 09 | who ran it | compute | required | compute-filled | text | compute | grant | must be the person |
| `grant.entry` | 09 | log entry number | compute | required | compute-filled | number | compute | grant | next entry in the page log |
| `grant.time` | 09 | when it was recorded | compute | required | compute-filled | timestamp | compute | grant | from the clock, not typed |
| `grant.ask` | 05 | model asking for a wider grant | model | optional | question-to-lead | text | builder (in a return `need`) | return | the model may ask; the model may not grant |

---

## 10. Mapping to what already exists

| Existing piece | How this draft uses it |
|---|---|
| t662u purpose | Templates are the compute's main work: hand-out paired with hand-back, strong in time. |
| t661u | Child of SeqAddr, not a fork. Section 1 is the map. |
| t660u | Id address is SeqAddr plus title. Templates and fields name allowed faces and page types. |
| t657u | Fields owned by leads; the compute shows required fields and choices. |
| Axiom 3, three leads | Every field names its owner lead. A lead is not authority. |
| Axiom 1 | Person grants. Compute enforces who may fill. Model works within the hand-out. |
| Axiom 4 | `why-answer` is a data kind. A blank why is refused. A fake why is not invented. |
| Axiom 5 | The hand-out *is* the frame: instructions, inputs, authority, Done-when. |
| Axiom 6 and R24 | Values and template changes are new steps. Climb 05.CC, seat, reseat. No rewrite, no SHA chase. |
| Axiom 7 | Required vs optional. A decline names a hole instead of a fake `done`. |
| Axiom 8 | `SeqAddr`, `SHA`, and `link` are data kinds. Written links, with back-links. |
| Axiom 9 | This file is a draft. v5 is a trial. Nothing here is promoted without a hostile pass and a Director yes. |
| R19 and face 00 | Registry fields already vary by page type. Some are already compute-only. |
| R31, R32, R34 | Address plus title is the id; the pairing is fixed; titles may be reused; a link gives the current page. |
| NN00 register template | Already splits compute-filled fields from Prime-filled fields. This draft reuses that split. |
| Pack and return templates | Live kit is still v4 on `returns`. Those files remain until a migration pack moves them onto pages. |
| Why-first trial | `docs/spec/WF-WHY-FIRST.md`. Pack 0404.05.03 is the code trial. This draft does not change Q1–Q8 there. |
| t416u, t226u, t227u, t637u–t639u, t651u | Kept as in the first draft. |

No recorded ruling is changed here.

---

## 11. The standing check

### Does it align with the axioms?

Yes, as a draft, and now also as a child of SeqAddr (t661u).

It gives each lead the part it does best (3).
It keeps authority with the person and enforcement with the compute (1).
It stores the why with the choice (4).
The hand-out is the frame (5).
It refuses a silent rewrite of SHAs, times, and seated packs (6, R24).
It lets a bad task be named (7, t638u).
It uses written addresses and hashes (8).
It stays a trial until another view breaks it and Matthew says yes (9).
The same page shape repeats for a return, a grant, and a registry (2).

### Is it better than what exists now?

Yes, in four places. It still falls short in others.

**Better:**

1. Today's templates are prose files with `{{slots}}`. The compute checks a few keys. It does not record which lead may type which value. That is how SHA-chase commits happened.
2. A work template now states the hand-out and the hand-back together, so a model knows what to hand back before it starts (t662u).
3. Identity, faces, and page types are the SeqAddr ones (t660u, t661u), not a side id scheme.
4. R19 and the NN00 template already split person fields from compute fields. One field record, on the page, stops those designs from drifting apart.

**Still short:**

- This is a draft. There is no seated template page, and no templates band yet (Q9).
- The compute still must not pretend to grade a why (WF-WHY-FIRST Q5).
- Face 00 layout is still open (face00.md F9). Face 09 as the page log is planned, not seated in wf v0.
- A `template` page type is only proposed (`7`).
- v1–v5 kit files must stay byte-for-byte until a migration pack.
- Grok-3's v5 files are a candidate, not the live kit.

### Does it account for all three leads?

Yes.

- **Person:** instruction fields (hand-out), grant paths and `--ref`, page type and title, band lead letters, signoff, decline override.
- **Model:** why, status, did, issues, decline report, pack review, noticed, proof-in-words, questions to a lead (hand-back).
- **Compute:** pack hash, entry numbers, start and return SHAs, clock time, changed-file list, may-touch enforcement, derived registry fields, and the checks on the hand-back.

---

## 12. Open questions

Each has a proposed default, and a why.
None of these is a ruling until Matthew says so.

| # | Question | Proposed default | Why |
|---|---|---|---|
| Q1 | Where do field records live? | On the template **page**: keys on named faces and in the face 00 registry (R19). No sidecar TOML or JSON file is authority. | t661u: no schema store or file format outside SeqAddr. The first draft's sidecar default was a fork; it is withdrawn. |
| Q2 | How do today's v4 and v5 kit files relate to template pages? | Keep v1–v5 files byte-for-byte as the live kit until a migration pack. After that, the page is the source and the printed files are views. Lineage is 05.CC on the template page (R24), not a second version store. | 0404.05.03 requires old versions to stay unchanged. Axiom 6: the past is not rewritten. |
| Q3 | Who may change a template page? | Only a wf-issued pack on that page, closed after a trial, then a person yes. Improvement is a new 05 step, not a rewrite of a seated face. | t227u, t651u, R24, R31. Templates must be strong in time (t662u). |
| Q4 | Should `wf return` fill compute-owned SHAs and times, and refuse a model-typed value there? | Yes. The stub leaves those fields blank. The tool fills them from git and the clock. A typed value in a compute-owned field is `return-refused`. | Direct fix for SHA-chase and typed-time drift. |
| Q5 | Is a new `wf show-template` needed? | Not as a new object type. First seat template pages. A later pack may add a command that only opens the page and lists that lead's hand-out and hand-back. Until then, the printed PACK / PROMPT / RETURN-TEMPLATE is the show step. | t661u, t643u. |
| Q6 | What is seated first? | The design of the return work template (hand-out and hand-back), as SeqAddr pages. Then grants. Then face 00, using the fields face00.md already names. | Why-first v5 is already in flight. Face 00 still has open layout questions (F9). |
| Q7 | May a model propose a value for a person-owned field? | Yes, but only in a question-to-lead field. The person or Prime writes the ruling as a new log step. | Axiom 3 and axiom 1. |
| Q8 | Which clock zone is stamped on compute time fields? | America/Toronto, with the zone named on the stamp. A UTC source is converted before it is shown. | Standing rule for Matthew. |
| Q9 | Where do template pages themselves live? (t660u) | In a **templates band** of the same book, with a normal NN00 register and NN99 continuation, like any other band. Work pages of the template live on NN01-NN98. The hundreds digit for Stage 1 (and for Stage 2+) is **TBD** until Matthew names it (STAGE-PAGE-SPACES: N0, N4, and N7 are named; everything else is TBD). Do not invent a new thousands meaning. | t661u: live in a band like any other page. t413u: work is not on NN00 or NN99. Leaving the hundreds open avoids a silent fork of the stage map. |
| Q10 | Is `template` a new page type? | Not yet. Mark it PROPOSED (`7`). Until it is seated, use a named type and say "this page is a template" in the registry, or wait for Q10. | face00.md invents no new types. Types are kernel cards (decisions.md:287). |

---

## 13. What this draft is not

- Not a pack, and not a prompt for a builder.
- Not a change to the live v4 kit on `returns`.
- Not a promotion of Grok-3's v5 files.
- Not a change to Q1–Q8 in `docs/spec/WF-WHY-FIRST.md`.
- Not a new seated page type, and not a new face 00 layout.
- Not a sidecar schema store.

If Matthew wants this, the next honest step is a wf-issued lab pack that writes the full design as docs, including a fork-risk check and the hand-out / hand-back pairing, and then later packs that migrate kit files onto SeqAddr pages.

---

## 14. Links

Live v4 kit (same bytes at a823, on `returns`, and at P1 tip `b382c7c5`):

- [return v4](https://github.com/Amalgamour/Workshop/blob/returns/templates/v4/return.txt)
- [prompt v3 (used by v4)](https://github.com/Amalgamour/Workshop/blob/returns/templates/v3/prompt.txt)
- [agents v3 (used by v4)](https://github.com/Amalgamour/Workshop/blob/returns/templates/v3/agents.txt)
- [pack](https://github.com/Amalgamour/Workshop/blob/returns/templates/pack.txt)
- [close](https://github.com/Amalgamour/Workshop/blob/returns/templates/close.txt)
- [how wf picks the version](https://github.com/Amalgamour/Workshop/blob/returns/src/render.rs)

Grok-3's v5 candidate (not promoted):

- [return v5](https://github.com/Amalgamour/Workshop/blob/grok3/wf-why-first-impl-2026-11-29/templates/v5/return.txt)
- [prompt v5](https://github.com/Amalgamour/Workshop/blob/grok3/wf-why-first-impl-2026-11-29/templates/v5/prompt.txt)
- [agents v5](https://github.com/Amalgamour/Workshop/blob/grok3/wf-why-first-impl-2026-11-29/templates/v5/agents.txt)
- [the pack that asked for v5](https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0404/05.03/PACK.md)

Design this draft read:

- [Axioms](https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/Axioms.md)
- [Design](https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/Design.md)
- [Face 00 / R19](https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/face00.md)
- [Director rulings (R19, R24, R31, R32, R34)](https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/DIRECTOR-RULINGS.md)
- [NN00 register template](https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/templates/NN00-REGISTER-TEMPLATE.md)
- [Stage page spaces](https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/STAGE-PAGE-SPACES.md)
- [WF why-first (trial)](https://github.com/Amalgamour/Workshop/blob/cloud/wf-why-first/docs/spec/WF-WHY-FIRST.md)
- [Master directory](https://github.com/Amalgamour/Workshop/blob/prima/build/docs/MASTER-DIRECTORY.md)

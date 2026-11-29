# DRAFT — Templates as fields, owned by leads

**DRAFT.** Not seated. Not law.
For Matthew and Prima to read.
Date: Sunday, 29 November 2026 (America/Toronto).
Source: Matthew, t657u.
Writer: Prima (this draft). Trailer on the commit: `Model: Grok Bot (Prima)`.

This is a design draft.
It does not change wf code.
It does not replace the live v4 templates, and it does not promote Grok-3's v5 candidate.
A later pack, issued by wf, would build any of this (t651u, t227u).

---

## 0. Matthew's words (t657u)

> We use fields. That are controlled by different leads, be it compute, person or model. When a compute accesses a template, it should show the fields that are required, what choices a lead has for completing the work. This is I think how we make our templates, we can then do it for anything. We can have instruction fields, answers to model questions. What kinds of data can exist in each one. Who fills that field out.

---

## 1. The idea, in plain words

A template is a list of fields, plus the printed text that shows them.

Each field has an owner lead: person, model, or compute (axiom 3).
A lead is not authority (axiom 3).
The person still grants. The compute still enforces. The model still works within that grant (axiom 1).

When a lead asks the compute for a template, the compute shows:

1. the fields that lead must fill,
2. the choices those fields allow,
3. the fields already filled, as read-only.

The same field record can describe a return, a pack, a grant, or a face 00 registry.
That is the "do it for anything" part (axiom 2: the same shape at every scale).

---

## 2. A field record

Every field is one record. The compute stores the records with the template.
The printed `.txt` / `.md` is the view a person can read.
Nobody hand-edits a printed view (t227u; kit DESIGN §3).

| Part | What it holds |
|---|---|
| `id` | stable name, like `job.why` or `stamp.address` |
| `label` | short words a person can read |
| `owner` | the lead who fills it: `compute`, `person`, or `model` |
| `required` | `required` or `optional` |
| `kind` | the field kind (section 3) |
| `data` | the data kind (section 4) |
| `choices` | the allowed list, or none |
| `who-may-fill` | who is allowed to write the value (often the owner; see below) |
| `when` | the wf step when it is filled (`draft`, `pack`, `claim`, `return`, `check`, `signoff`, `close`, `grant`, `band-open`, …) |
| `checks` | what the compute runs when the value is written |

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
- a pin or hash still matches the thing it points at.

The compute does not grade meaning.
It does not decide if a why is honest (axiom 3; WF-WHY-FIRST.md Q5).
That stays with the checker and Prime.

---

## 3. Field kinds

These are kinds of *job* the field does, not kinds of data.

### Instruction

Written by the person or by Prima (as the person's Prime).
Read-only to the model.
This is the frame: the goal, the axioms, "may touch", "stop if", "done when".
It is printed into AGENTS.md and PROMPT.md.
The model may quote it. The model may not edit it (t227u, t380u).

### Compute-filled

The compute writes the value from the log, from git, or from the clock.
The model may never type these.

Examples: pack hash, log entry number, start SHA, return commit SHA, clock time, pin hashes, derived `faces` and `contents`.

This is the fix for two faults seen today:

- **SHA-chase commits.** A builder was asked to put a commit SHA into a return, then made a new commit only to update that SHA, then another, and so on (P1, P5, and P2). The SHA belongs to the compute. `wf return` already knows the commit. The stub leaves the SHA blank. The compute fills it.
- **Typed-time drift.** A model that types a time can be wrong, or can use the wrong zone. The clock belongs to the compute. The compute stamps the time (America/Toronto for Matthew, with the zone named).

If a model types into a compute-owned field, `wf return` (or the step that writes that field) refuses, and records the refusal. Nothing is written to the log except that refusal.

### Model answer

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

## 4. Data kinds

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

## 5. How the compute shows a template

A lead asks. The compute answers. Nothing is written yet.

Plain shape (proposed; no command is seated — this is under construction, t643u):

1. The lead says who they are (person, Prime, builder, checker) and which template (pack, return, grant, face 00, …).
2. The compute loads the field records for that template version.
3. It lists, for that lead:
   - required fields still empty, with allowed choices,
   - optional fields still empty,
   - fields already filled (read-only), and which lead filled them, and when.
4. Fields the lead may not fill are shown by label only, or hidden, except when the lead needs them as context (instruction fields are always shown to the model, because they are the frame).

The printed PACK.md, PROMPT.md, and RETURN-TEMPLATE.md stay.
They are the human-readable view of the same records (kit DESIGN §3).
This draft does not ask anyone to type into a raw field list.

Until a `wf show-template` (or the same idea under another name) exists, the printed files are the show step.
That is scaffolding, not a shortcut around wf (t643u, t651u).

---

## 6. Worked example: today's why-first return, as fields

Live packs still print **template v4**.
Grok-3's pack 0404.05.03 is adding **v5** as a candidate, not yet promoted.
This example describes the v5 why-first return as fields, which is what Matthew asked to see designed (t637u, t638u, t639u).
Q1–Q8 defaults from `docs/spec/WF-WHY-FIRST.md` are used where a choice is needed.
Those defaults are still trial, not law.

### 6.1 Header fields

Filled once for the whole return.

| id | label | owner | required | kind | data | choices | who may fill | when | checks |
|---|---|---|---|---|---|---|---|---|---|
| `pass` | pass name | compute | required | compute-filled | text | — | compute | pack, then print | matches `{page}.05.{NN}` |
| `pack` | pack hash | compute | required | compute-filled | SHA | — | compute | pack | sha256 of the pack entry; model does not type it |
| `done` | what you did, in plain words | model | required | model answer | text | — | builder | return | not empty, not a leftover placeholder |
| `changed` | builder's summary of creates, modifies, deletes | model | required | model answer | text | — | builder | return | not empty; the *list of files* is taken from git by the compute, not typed as authority |
| `changed.files` | files the commit actually changed | compute | required | compute-filled | list of `file-path` | — | compute | return | every path is inside may-touch, or is the official return file |
| `noticed` | what you noticed, or none | model | required | model answer | text | — | builder | return | not empty (`none` is allowed) |
| `pack-review` | look-back over every why and response | model | required on v5 | model answer | text | — | builder | return, after all jobs | not empty, not a placeholder; sits before `proof` (Q4) |
| `proof` | commits, tests run, and what they showed | model | required | model answer | text | — | builder | return | not empty; commit SHAs inside it should match compute-filled SHAs, not a later chase commit |
| `return.commit` | the return commit | compute | required | compute-filled | SHA | — | compute | `wf return` | taken from `--commit`; must be on the pack branch, descended from `start` |
| `design-review` | design files compared, what matched, what differs | model | required from v4 on | model answer | text | — | builder | return | not empty, not a leftover `<...>`; at least kit `docs/AXIOMS.md` and `docs/DESIGN.md` (t416u) |
| `not-done` | what you did not do, and why, or none | model | required | model answer | text | — | builder | return | not empty |
| `unprompted` | work that was not asked, or none | model | required | model answer | text | — | builder | return | not empty; stays near the end (t226u; kit DESIGN §6) |
| `overflow` | ideas past this job, or none | model | required | model answer | text | — | builder | return | not empty; last (t226u) |

`pack`, `pass`, `changed.files`, and `return.commit` are compute-filled.
The builder still writes a short `changed:` and `proof:` in words.
They do not type the hash the tool already has.

v4 has no `pack-review` field.
v4 also has no per-job `why` / `did` / `issues` block (see 6.2).
v5 adds those, and keeps `design-review` (t416u is still in force).

### 6.2 Fields for one task item (`wNN`)

Repeated once per packed job. Order is fixed (t637u; WF-WHY-FIRST.md §2).

| id | label | owner | required | kind | data | choices | who may fill | when | checks |
|---|---|---|---|---|---|---|---|---|---|
| `job.id` | job id | compute | required | compute-filled | text | the packed `wNN` list | compute | pack, then print | must be a job on the pack |
| `job.ask` | the task text | person | required | instruction | text | — | Prime, at draft / pack | draft | copied from the pack; model may not edit it |
| `job.axioms` | axioms this job is judged against | person | required | instruction | text | the pack `axioms:` chain | Prime, at draft / pack | draft | inherited from the pack unless a job names its own |
| `job.why` | why do you think this task exists? | model | required on v5 | model answer | why-answer | — | builder | return, *before* status | not empty; not a placeholder; names pack axioms; a missing why refuses the return (`return-refused`) |
| `job.status` | how this job ended | model | required | model answer | choice | `done`, `partly-done`, `declined`, `need`, `blocked` (Q1) | builder | return | one of the five; v1–v4 still use only `done`, `need`, `blocked` |
| `job.did` | what was done | model | required on v5 | model answer | text | — | builder | return | not empty; `none` when declined |
| `job.issues` | problems found, or none | model | required on v5 | model answer | text | — | builder | return | not empty; `none` is allowed |
| `job.decline-report` | why the task is bad or incomplete, whether it was done, and why | model | required if status is `declined` | model answer | text | — | builder | return | must say whether any work was done, and why it should not be forced (t638u) |

A decline is a model answer, not a person ruling.
Prime or Matthew may override it later, as a **new** log step (t638u; axiom 6).
They do not edit the decline in place.

If Prime later accepts a pack that still has a declined job, that is a person ruling at `signoff`: `--cards` plus `--note` with a why and a ref (Q8).
Without that, a passed signoff is refused.

Instruction fields the model also sees, but does not fill: the job text, the pack axioms, may-touch, stop-if, done-when.
Those already live on the pack and the prompt.

---

## 7. Second example: a face 00 registry, and a short grant

This is the "do it for anything" test.
The same field record already almost exists on face 00 (R19) and on the NN00 register template.

### 7.1 Face 00 registry (R19)

R19: face 00 is a registry location. It holds a stamp, a type, and a registry.
Each page type can have a different set of registry fields.

That is the same idea as this draft: a template is a set of fields, and the set depends on the type.

| id | label | owner | required | kind | data | who may fill | when | checks |
|---|---|---|---|---|---|---|---|---|
| `stamp.address` | page address | compute | required | compute-filled | SeqAddr | compute | page / band open | must match the real address; a mismatch is elevated (A3.2) |
| `stamp.title` | page title | person | required on pages 1000+ | person ruling | text | Prime (or person) | band open | required for 1000+ (A2.8.1) |
| `stamp.type` | page type | person | required (or inherited) | person ruling | choice | Prime | band open | one of the named types, or a finding (face00.md §2) |
| `stamp.state` | live, draft, or retired | person | required | person ruling | choice | Prime | open / retire | one of `live`, `draft`, `retired` |
| `stamp.axioms` | axiom chain the page cites | person | optional | person ruling | text | Prime | open | cite form only (`1.7.8`); a cite runs nothing (Axioms.md) |
| `registry.faces` | faces and their state | compute | required | compute-filled | text | compute | whenever a face changes | derived, not hand-written (face00.md §3.1; decisions.md:301) |
| `registry.contents` | pages in a band (type `band`) | compute | required on `band` | compute-filled | list of SeqAddr | compute | band open, then when pages are added | derived (R19 type fields; NN00 template §2) |
| `registry.lead` | default lead letters for the band | person | required on `band` | person ruling | text | Prime | band open | axiom-3 letters, e.g. `3MPC` |
| `registry.role` | band role | person | required on `band` | person ruling | choice | Prime | band open | `plan-docs` (N0) / `dev` (N4) / `labs` (N7) / TBD |
| `registry.default-type` | type for band pages with no stamp type | person | optional on `band` | person ruling | choice | Prime | band open | usually `workflow` for an N4 band |

When the compute shows a **band** face 00, it shows the band fields.
When it shows a **workflow** page, it shows the workflow fields (`role`, `set`, `approval` as in face00.md §3.2).
A `general` page gets only the common fields.
That is R19, written as field records.

Compute-only registry fields stay compute-only.
A hand-typed `contents` or `faces` line that does not match what the compute derives is a finding, as face00.md already says.

### 7.2 A grant request (short)

`wf grant` today is already close to this shape (`src/cmd.rs` `grant()`, live kit on `returns`).
Only the person may run it.
It needs `--paths` and `--ref`.

| id | label | owner | required | kind | data | who may fill | when | checks |
|---|---|---|---|---|---|---|---|---|
| `grant.paths` | paths to allow | person | required | person ruling | list of `file-path` | person | grant | not empty; text check |
| `grant.ref` | why this grant, as a ref | person | required | person ruling | why-answer / text | person | grant | not blank (`--ref`) |
| `grant.who` | who ran it | compute | required | compute-filled | text | compute | grant | must be the person (the command already refuses anyone else) |
| `grant.entry` | log entry number | compute | required | compute-filled | number | compute | grant | next entry in the page log |
| `grant.time` | when it was recorded | compute | required | compute-filled | timestamp | compute | grant | from the clock, not typed |
| `grant.ask` | model asking for a wider grant | model | optional | question-to-lead | text | builder (in a return `need`) | return | the model may ask; the model may not grant |

The model can report "I need a wider grant" as a question.
The person fills the ruling.
The compute records the entry, the time, and the new grant list.
Same field record. Different template.

---

## 8. Mapping to what already exists

| Existing piece | How this draft uses it |
|---|---|
| Axiom 3, three leads | Every field names its owner lead. A lead is not authority. |
| Axiom 1 | Person grants field definitions and rulings. Compute enforces who may fill and the checks. Model works within the printed instruction fields. |
| Axiom 4 | `why-answer` is a data kind. A blank why is refused. A fake why is not invented to look finished. |
| Axiom 5 | Showing a lead its required fields, choices, and what is already filled *is* the frame. |
| Axiom 6 | Values are appended. An override is a new step. Compute fills SHAs and times so the line does not get rewritten by chase commits. |
| Axiom 7 | Required vs optional. A decline report names a hole instead of forcing a fake `done`. |
| Axiom 8 | `SeqAddr`, `SHA`, and `link` are first-class data kinds. A pointer points; the source governs. |
| Axiom 9 | This file is a draft. v5 is a trial. Nothing here is promoted without a hostile pass and a Director yes. |
| R19 and face 00 | Registry fields already vary by page type. Some are already compute-only. Section 7.1 writes that as field records. |
| NN00 register template | Already splits "what the compute fills" from "what a Prime fills" (`docs/spec/templates/NN00-REGISTER-TEMPLATE.md`). This draft is the same split, named so it can be reused. |
| Pack and return templates | Live kit is v4 on `returns` (`TEMPLATE_VER = "4"` in `src/render.rs`). Pack, prompt, agents, and return are already printed from fixed templates with `{{slots}}`. This draft adds *who owns each slot*. |
| Why-first trial | `docs/spec/WF-WHY-FIRST.md` on `cloud/wf-why-first`. Pack 0404.05.03 is the code trial. This draft does not change Q1–Q8. |
| t416u | v4 and v5 both keep `design review`. This draft keeps it as a required model-answer field. |
| t226u | `unprompted` and `overflow` stay at the end. |
| t227u | Templates stay printed by wf. Nobody writes the view by hand. |
| t637u, t638u, t639u | Why first, then did, then issues; decline outlet; put the rule into the wf design. This file is that design, as fields. |
| t651u | Packs are issued by wf, not as loose prompts. Field records would be issued the same way. |

No recorded ruling is changed here.
Where a later pack would need a new command, that command is marked under construction (t641u, t643u).

---

## 9. The standing check

### Does it align with the axioms?

Yes, as a draft.

It gives each lead the part it does best (3).
It keeps authority with the person and enforcement with the compute (1).
It stores the why with the choice (4).
It shows the frame before work starts (5).
It refuses a silent rewrite of SHAs and times (6).
It lets a bad task be named instead of faked (7, and t638u).
It uses written addresses and hashes as data, not guesses (8).
It stays a trial until it is broken by another view and Matthew says yes (9).
The same field record repeats from a job line up to a face 00 registry (2).

### Is it better than what exists now?

Yes, in three places. It still falls short in others.

**Better:**

1. Today's templates are mostly prose with `{{slots}}` the compute fills at print time, then a model types into one blob. The compute checks a few keys and first words. It does not record *which lead was allowed to type which value*. That is why a builder could be asked to type a SHA the tool already had, and then chase it with extra commits (P1, P5, P2).
2. R19 and the NN00 template already split person fields from compute fields, but only for face 00. Packs and returns do not use that split yet. One field record would stop those two designs from drifting apart (axiom 2).
3. "Show the lead its required fields and choices" is a clearer frame than a long prompt the model has to scan (axiom 5). It also matches how Matthew asked to make templates, once, for anything.

**Still short:**

- This is a draft. There is no seated command, and no field catalog in the live kit.
- The compute still must not pretend to grade a why (Q5). A field record does not fix a fake why by itself.
- Face 00 layout is still open (face00.md F9). This draft must not pretend that is settled.
- v1–v4 packs must keep working byte-for-byte (0404.05.03 w05). A field catalog has to sit beside those versions, not rewrite them.
- The catalog format (how the records are stored next to `templates/v4/return.txt`) is not chosen yet. See Q1 below.
- Grok-3's v5 files are a candidate on `grok3/wf-why-first-impl-2026-11-29`. They are not the live kit. This draft must not treat them as promoted.

### Does it account for all three leads?

Yes.

- **Person:** instruction fields, grant paths and `--ref`, page type and title, band lead letters, signoff outcome, decline override.
- **Model:** why, status, did, issues, decline report, pack review, noticed, proof-in-words, questions to a lead.
- **Compute:** pack hash, entry numbers, start and return SHAs, clock time, changed-file list, may-touch enforcement, derived registry fields (`faces`, `contents`, `continues`).

No lead is asked to do another lead's part.
The model does not grant.
The person does not type the clock.
The compute does not invent a why.

---

## 10. Open questions

Each has a proposed default, and a why.
None of these is a ruling until Matthew says so.

| # | Question | Proposed default | Why |
|---|---|---|---|
| Q1 | How are field records stored next to today's `.txt` templates? | A field list beside the template text (one file per template version, hashed into the pack like the text today). The `.txt` stays the printed view. | The compute can show required fields and run checks without parsing prose. The person can still read the view. t227u stays: wf prints both. |
| Q2 | Do field records replace template versions (v4, v5), or sit under them? | Sit under them. A version is a named set of field records plus the printed text. v4 and v5 are two sets. Old packs keep their set. | Axiom 6: the past is not rewritten. 0404.05.03 already requires v1–v4 to stay byte-for-byte. |
| Q3 | Who may change a field definition? | Only a wf-issued pack that may touch `templates/`, closed after a trial, then a person yes. | Templates act like law. t227u and t651u: the compute issues them; nobody types them by habit. |
| Q4 | Should `wf return` fill compute-owned SHAs and times, and refuse a model-typed value there? | Yes. The stub leaves those fields blank. The tool fills them from git and the clock. A typed value in a compute-owned field is `return-refused`. | This is the direct fix for SHA-chase commits and typed-time drift. The tool already has the commit and the clock. |
| Q5 | Should a new `wf show-template` be built now? | Not in this draft. First seat the field records in the next template pack (v5 or v6). Add the show command in a later pack. Until then, the printed PACK / PROMPT / RETURN-TEMPLATE is the show step, marked under construction. | t643u: use scaffolding only where the stair does not exist. Do not invent a command ahead of the records it would show. |
| Q6 | Seat this schema on returns first, or on face 00 and grants at the same time? | Define it once (this file). Seat it first on the return (why-first v5 is already in flight). Then grants. Then face 00, using the fields face00.md already names. | Axiom 2 wants one shape. Axiom 9 wants one trial before promotion. Face 00 still has open layout questions (F9). |
| Q7 | May a model propose a value for a person-owned field? | Yes, but only in a question-to-lead field. The person or Prime writes the ruling as a new log step. | Axiom 3: the model may do the asking. Axiom 1: it may not take the ruling. Axiom 6: no silent edit of the person's field. |
| Q8 | Which clock zone is stamped on compute time fields? | America/Toronto, with the zone named on the stamp. A UTC source is converted before it is shown. | Standing rule for Matthew. A typed time with no zone is how drift starts. |

---

## 11. What this draft is not

- Not a pack, and not a prompt for a builder.
- Not a change to the live v4 kit on `returns`.
- Not a promotion of Grok-3's v5 files.
- Not a change to Q1–Q8 in `docs/spec/WF-WHY-FIRST.md`.
- Not a new type, and not a new face 00 layout.

If Matthew wants this, the next honest step is a wf-issued pack that adds the field catalog beside the templates, starting with the return, and teaches `wf return` to fill compute-owned SHAs and times.

---

## 12. Links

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
- [NN00 register template](https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/templates/NN00-REGISTER-TEMPLATE.md)
- [WF why-first (trial)](https://github.com/Amalgamour/Workshop/blob/cloud/wf-why-first/docs/spec/WF-WHY-FIRST.md)
- [Master directory](https://github.com/Amalgamour/Workshop/blob/prima/build/docs/MASTER-DIRECTORY.md)

# DRAFT — Field kinds, owners, data kinds, checks

**DRAFT. Not seated.** Lab 90.50.10.0706.05.03. Cite keys: DESIGN.md §0.
Builds on TF §4-§6. Fields live on faces and registry entries, never in a sidecar file (t661u).

## 1. The field card (where a field is defined)

A field is one card on face 02 of the template page (SEQ §5.3). Example:

```
## Job Why
side: hand-back
owner: model
kind: model-answer
data: why-answer
required: required
who-may-fill: builder
when: return
lands-on: 05
repeat: per-job
checks: not-empty; not-placeholder; names-pack-axioms
axioms: 4.5
```

- The key is `job-why`, the heading in title form (SEQ §5.3). It is not a dotted id.
- The card type is the face default, `schema` (SEQ §5.3), so no `type:` line is needed.
- Face 04 holds a card with the same key. It says, for a person, why the field exists (SEQ §5.4).
- Field lines are SeqAddr's `name: value` form (SEQ §5.3). The line names below are proposals, taken from TF §4.

| Line | Holds | From |
|---|---|---|
| `side` | `hand-out` or `hand-back` (non-work templates: `record`) | t662u |
| `owner` | `person`, `model` or `compute` | axiom 3; t657u |
| `kind` | §2 | TF §5 |
| `data` | §3 | TF §6 |
| `required` | `required`, `optional`, or `required-if <card-key> <value>` | TF §4 |
| `choices` | the allowed list (only on `choice` data) | TF §4 |
| `who-may-fill` | a role: person, Prime, builder, checker, compute | KD §4; TF §4 |
| `when` | the wf step: `draft`, `pack`, `claim`, `return`, `check`, `signoff`, `close`, `grant`, `band-open` | KD §5; TF §4 |
| `lands-on` | the work-page face the value is written to | t660u |
| `page-types` | narrower than the template's, if needed | t660u; R19 |
| `repeat` | `once` or `per-job` | TF §8.2 |
| `checks` | §4, by name | TF §4 |
| `axioms` | a cite chain. It runs nothing | SEQ §5.3 |

## 2. Field kinds (the job a field does)

| Kind | Owner | May fill | Model may | Example | From |
|---|---|---|---|---|---|
| **instruction** | person (or Prime for the person) | Prime at draft or pack | read and quote, never edit | goal, jobs, may-touch, stop-if, done-when | TF §5; t227u; t380u |
| **compute-filled** | compute | compute only | never type | pack hash, entry number, start and return SHA, clock time, changed files, pins, derived `faces` and `contents` | TF §5; F00 "Compute-only fields" |
| **model answer** | model | builder (or checker on a check template) | write | why, status, did, issues, decline report, noticed, proof in words, pack review | TF §5; WFY §2 |
| **person ruling** | person (Prime as the person's lead where granted) | person or Prime | ask only, via a question-to-lead | signoff outcome, decline override, grant paths, title, type | TF §5; t638u |
| **question-to-lead + answer** | the asking lead owns the question; the asked lead owns the answer | each its own half | ask; answer only if it is the asked lead | "carry this job to the next pack?" and its answer `carried` | TF §5; WFY Q8 |

- A value is a **new log step** on the work page. Setting it again is another step. It never rewrites the earlier one (axiom 6).
- A missing required answer is a hole (axiom 7). It is never filled with a guess (axiom 4).

## 3. Data kinds

Kept from TF §6: `text`, `choice`, `number`, `SeqAddr`, `SHA`, `file-path`, `link`, `timestamp`, `yes-no`, `list of <kind>`, `why-answer`.

- `choice` must name its `choices`.
- `SHA` and `timestamp` are only ever compute-filled. Nobody types them (TF §5; Q4, Q8).
- `link` follows axiom 8: a link with its back-link where one is needed.
- `why-answer` is text plus a rule: it names the pack axioms and is not a placeholder (TF §6).

## 4. Checks the compute can run (shape only)

| # | Check | Already in wf today |
|---|---|---|
| 1 | required and not empty | yes: RETURN_KEYS filled, not `<` (cmd.rs `parse_return`) |
| 2 | value is in `choices` | yes for job status: `done`, `need`, `blocked` (cmd.rs `parse_return`) |
| 3 | data kind parses (SHA form, SeqAddr parses, yes-no) | SeqAddr: yes at init (src/addr.rs `check_work`, called at cmd.rs:187); others `7` |
| 4 | writer is in `who-may-fill` | yes for roles: pack and signoff need Prime; check refuses the claim holder (`docs/spec/WF-SUBLEAD-PYRAMID.md` §2) |
| 5 | step in `when` is the live step | yes: `tail_is` (cmd.rs `ret`) |
| 6 | a compute-filled field was not typed by a model or person | `7`: proposed (TF Q4) |
| 7 | a pin or hash still matches | yes: AGENTS connection hashes; pack pins (KD §5 step 3) |
| 8 | `lands-on` is in the template's `allowed-faces`, and the page type is in `page-types` | `7`: proposed (IDENTITY.md §2-3) |
| 9 | the file list is inside may-touch | yes (cmd.rs `ret`, "outside may touch") |
| 10 | `pack` equals the pack hash | yes (cmd.rs `parse_return`) |

**The compute does not grade meaning.** It does not decide if a why is honest or good. A missing why fails at return. A fake why is the checker's judgment and a catch-log row (WFY Q5; axiom 3).

## 5. Owner leads, all three

- **Person:** instruction fields, grant, title, type, signoff, override.
- **Model:** the hand-back answers, and questions to a lead.
- **Compute:** hashes, SHAs, entries, times, file lists, derived registry fields, and every check above.

No field is left without an owner (axiom 3: "Every piece of work has a lead").

# WF why-first trial and decline outlet

**State:** design only. **TRIAL** (axiom 9). Not seated. No code changed.
**Made:** Sun Nov 29 2026, by Cursor-C (Prima builder), for Matthew.
**Base:** `prima/build`. Cite kit on branch `workflow` at `a00bc535`.
**Live kit note:** day-to-day wf now lives on `returns` (see `docs/MASTER-DIRECTORY.md`). Pack and return templates on `returns` still match `workflow` v2 text; `returns` adds later template versions. This trial proposes the same shape for both lines. Seat on the live kit when Matthew says yes.

**Related words (Director, Nov 29 2026).** Quote them as spoken:

> **t637u:** "Before each task in a pack is run, I want to amend how we run them. They should answer why they think we asked this. Like HEre is the task.... Why do you think task exists? So they can answer against the axioms. It should be the first part of the return on each task item. They what they did with it. Any issues. Then when all tasks are complete they should look over their why's and responses to the work."

> **t638u:** "if they think it's a bad task or incomplete. they write a report on it. If they complete it or not and why. So if we have 10 items we might have a bad one so we need an outlet before we force the model to preform a task that it knows will likely fail. We can override it if needed."

> **t639u:** "We'll need this updated into our WF design."

**Related (t635u):** packs should be big, often 10+ tasks, with one overall MVP. A pack that cannot finish still writes its return: the issues found, and the authority needed next.

**Read with:** `docs/spec/Axioms.md`; `docs/spec/workflow-loop.003.md` §§5–6, 8; `docs/design/PACK-TEMPLATE.md`; `docs/quality/CATCH-LOG.md`; `docs/plan/WORK-PAGE-2026-11-30.md`; kit `docs/DESIGN.md` on `workflow`.

---

## 1. The rule (TRIAL)

**Mark:** TRIAL. Use it. Measure it. Do not treat it as law until a hostile pass and a Director yes.

**In plain words:**

1. Before a builder acts on a task (`wNN`), it must say **why it thinks that task exists**, in words that name the pack axioms.
2. That why is the **first** part of that task's return line (or block).
3. Then status. Then what was done. Then issues.
4. If the builder judges the task **bad or incomplete**, it may **decline** it: write a short report, leave the task undone on purpose, and move to the next task. No forced fake finish.
5. When every task has a line, the builder **looks back** over all whys and responses and notes mismatches.
6. The checker compares each why to the pack's own reason for that task. A fake or for-show why becomes a CATCH-LOG row.
7. Prime or the Director may **override** a decline. The override is a **new step** in the log (axiom 6). Never a rewrite of the decline.

**Why this trial exists:** big packs (t635u) raise the chance one task is wrong. Today the return forces every job into `done`, `need`, or `blocked` (`src/cmd.rs:422` on `workflow`). There is no clean "this task should not be run" path before the model spends work on a known-bad ask. Axiom 4 wants a real why; axiom 5 wants a frame that can finish; axiom 7 wants holes named; axiom 9 wants a trial before we promote the rule.

---

## 2. Per-task return order

Each packed job `w01`, `w02`, … gets one block in the return. **Order is fixed:**

| Step | Field | What it holds |
|---|---|---|
| (a) | `why` | "Why do you think this task exists?" Answer against the **named axioms** on the pack (`axioms:` field) and, if present, the job's own reason. Cite axiom numbers (for example `4.5`). Do not invent a why to look finished (axiom 4). |
| (b) | `status` | One of: `done`, `partly-done`, `declined`. (See open Q1 for how this sits next to today's `need` / `blocked`.) |
| (c) | `did` | What was done: files touched, SHAs, tests. Empty when `declined` (say `none`). |
| (d) | `issues` | Problems found, or `none`. |

**Proposed one-block shape** (plain text, one job):

```text
w01:
  why: <why this task exists, against pack axioms>
  status: done | partly-done | declined
  did: <files, SHAs, tests — or none>
  issues: <problems — or none>
```

**Pack-level return fields stay.** Keep today's top fields from `templates/return.txt` on `workflow` (lines 1–10): `pack:`, `done:`, `changed:`, `noticed:`, then the job blocks, then `proof:`, `not done:`, `unprompted:`, `overflow:`. Add one new pack-level section after the job blocks and before `proof:` (or after all jobs, before unprompted — see §4):

```text
pack review: <look-back over all whys and responses; mismatches named, or none>
```

**Link to today.** Today `return_template` prints one line per job (`src/render.rs:114` on `workflow`):

```text
w01: <done | need | blocked> - <job text>
```

`parse_return` requires the first word to be `done`, `need`, or `blocked` (`src/cmd.rs:419-422`). The trial replaces that first-word-only shape with the four-part block above, and extends the allowed status set.

---

## 3. The decline outlet

### When

A builder may set `status: declined` when it judges the task:

- **bad** (wrong ask, conflicts with axioms or grant, would break the frame), or
- **incomplete** (not enough to act; missing files, authority, or a prior task; would likely fail if forced).

Decline is **before** forcing a perform. It is not a silent skip. It is not a rewrite of a done line.

### What the decline report must hold

Inside that job's block (and copied short into `issues:` if useful):

1. **Why it is bad or incomplete** (plain words; cite axiom or pack field).
2. **What would fix it** (concrete: rewrite the job, add a file, grant a path, split the task).
3. **Authority needed next** (Prime, Director/person, or a named grant). Use today's elevate path when authority is missing (`src/cmd.rs:461-465` already elevates non-`done` jobs to Prime).

Also fill pack-level `not done:` so the whole return still names unfinished work (t635u: a pack that cannot finish still returns with issues and authority needed).

### After a decline

- The builder **moves on** to the next task. The pack does not stop unless `stop if` says so.
- The return is still filed with `wf return` when the pass is ready.
- Declined jobs count as not-done for signoff of `passed` unless named and noted (same spirit as `refuse_passed` at `src/cmd.rs:473-480`).

### Override (Prime or Director)

- Who: **Prime** on the page, or the **person / Director**.
- How: a **new log step**, never an edit of the decline line (axiom 6: past is not rewritten).
- Proposed record (new event kind, name open — Q3): `override-decline` with pass, job id (`wNN`), by, role, why, (ref), and the chosen next status (`done` after rework is a **new pass** or a new job card — do not flip the old line in place).
- Effect: the decline stays visible; the override points at it; work that follows uses a new step or a successor pack/job.

---

## 4. End-of-pack review

When all task blocks are filled, the builder writes **`pack review:`**:

1. Re-read every `why` and every `status` / `did` / `issues`.
2. Note **mismatches**: why said X but the work did Y; why claimed axiom 5 but the act left the frame; two jobs with the same why; a why that only restates the job title.
3. Say what that means for the pack MVP (face 01 / `done when`).
4. If the pack is unfinished (declines, partly-done, issues), say **what authority is needed next** (t635u).

This matches t637u: "Then when all tasks are complete they should look over their why's and responses to the work."

---

## 5. The checker's part

Checker stays a different actor (`src/cmd.rs:538`: builder may not check its own work).

**New check duties (human/model judgment; wf helps with shape):**

1. For each job, open the pack job text (and any `reason` / overview) and the builder's `why`.
2. Ask: does this why match **why the pack asked** for the task, against the named axioms?
3. Mark each why: `holds` | `weak` | `fake` | `missing`.
4. A **fake or for-show why** (restates the title, invents a reason, ignores a clear pack reason) → checker or Prime writes a **CATCH-LOG** row (`docs/quality/CATCH-LOG.md`): kind `catch` or `mistake`; axiom **4** (and often **9**); evidence = return hash + pack hash + job id.
5. Declines: judge whether the decline report is honest and complete (why bad, fix, authority). A good decline can be kind `refusal` in CATCH-LOG when it blocked bad work (same file: refusals are success).
6. Overrides: confirm the override is a new step and cites the decline.

`wf check` today runs pack `checks`, frame, and job listing (`src/cmd.rs:528+`, `check_report` at `:492-516`). Proposal: extend the printed report with one line per job why-judgment when the checker passes `--note` or a later structured flag (Q5). Shape refusal of a missing why happens at **return** time (see §6), not only at check.

---

## 6. Exact changes to wf (proposed only — do not edit code in this pass)

All line cites are on branch **`workflow`** commit **`a00bc535`**, unless marked.

### 6.1 Pack template — `templates/pack.txt`

Today (lines 1–29): header, `axioms:`, `overview:`, `jobs:`, `may touch:`, `checks:`, `done when:`, `stop if:`, pins, sources.

**Add (proposed fields Prima fills; compute prints):**

| Field | Where | Why |
|---|---|---|
| `mvp:` | after `outcome:` | One overall MVP for the pack (t635u). Face 01 `done when` remains; this names the pack-level aim in the pack body. |
| `task reason:` per job | inside each `wNN` job text, or a parallel `wNN.reason` field | Pack's own reason for the task, so the checker can compare (workflow-loop.003.md §5.2 already wants `reason` on work cards). |
| `why-first: trial` | near `axioms:` | Marks the pack as under this trial so templates and parse rules apply. |

Job list today is flat (`w01: text`) filled at pack (`src/cmd.rs:353`, `361`). Prefer keeping flat text but requiring each job string to start with a reason clause, **or** teach `jobs()` / draft fields a `w01.reason` key (open Q2). Default proposed: each job line carries `reason: ... | ask: ...` in the draft field value until card types are seated (workflow-loop.003.md §8 still `7` on card types).

### 6.2 Return template — `templates/return.txt`

Today (full file, lines 1–10):

```text
# Return {{pass}}
pack: {{pack_hash}}
done: ...
changed: ...
noticed: ...
{{job_lines}}
proof: ...
not done: ...
unprompted: ...
overflow: ...
```

**Change `{{job_lines}}` generation** in `src/render.rs:110-116` (`return_template`). Today:

```text
{k}: <done | need | blocked> - {j}
```

**Proposed printed stub per job:**

```text
{k}:
  why: <Why do you think this task exists? Answer against pack axioms>
  status: <done | partly-done | declined>
  did: <files, SHAs — or none>
  issues: <problems — or none>
```

**Add after job blocks:**

```text
pack review: <look-back over whys and responses; mismatches or none>
```

Bump template version (`src/render.rs:23` `TEMPLATE_VER = "2"` → new version, e.g. `"3"` why-first) so old packs keep old parse rules (`packed_templates` at `src/render.rs:27-39`).

### 6.3 Prompt and AGENTS templates

- `templates/prompt.txt` line 14 today: `Stop if: ... (then end that job need or blocked ...)`. Add: before each job, write why; decline allowed with report; after all jobs, pack review.
- `templates/agents.txt` lines 24–30 Rules: add why-first order; decline outlet; no fake why; pack review required.

### 6.4 Commands and parse checks

| Spot | Today | Proposed |
|---|---|---|
| `RETURN_KEYS` `src/cmd.rs:15` | `done`, `changed`, `noticed`, `proof`, `not done`, `unprompted`, `overflow` | Add `pack review` as required key (non-placeholder). |
| `parse_return` `src/cmd.rs:411-425` | first word of each job `done\|need\|blocked` | Parse multi-line job blocks; require non-empty `why:`; require `status:` in `{done, partly-done, declined}` (and keep `need`/`blocked` if Q1 keeps them); require `did:` and `issues:` lines. **Refuse return** if any job lacks `why:` (record `return-refused` as today at `:453-455`). |
| `ret` elevate `src/cmd.rs:461-465` | elevate if not starting with `done` | Elevate `declined`, `partly-done`, `need`, `blocked` the same way. |
| `jobs_not_done` `src/cmd.rs:53-56` | `need` \| `blocked` | Treat `declined` and `partly-done` as not-done for `passed` signoff. |
| `check` / `check_report` `src/cmd.rs:492-516`, `:528+` | lists job strings | Print why + status; leave fake-why judgment to checker note / CATCH-LOG (compute cannot grade meaning alone). Optional later: refuse check pass if `pack review` missing when template ver ≥ why-first. |
| `signoff` / `close` `src/cmd.rs:591+`, `:637+` | `refuse_passed` on not-done jobs | Declined jobs need `--cards` + `--note` to accept a `passed` pack, or outcome stays `failed` / `needs-authority` / `blocked`. |
| New: `override-decline` | none | Prime or person appends override event (see §3). |

### 6.5 Draft / pack required fields

`REQUIRED` at `src/cmd.rs:16`: `outcome`, `repo`, `start`, `may touch`, `checks`, `stop if`. Optional add: `mvp` when `why-first: trial` is set. Pack still refuses empty jobs (`:336`).

### 6.6 What this does *not* change in this trial

- Log order / board (`docs/spec/WF-BOARD-AND-LOG-ORDER.md`).
- Claim, halt, withdraw.
- CATCH-LOG writer rule (checker or Prime only).
- Seat of kernel card types (still `7` in workflow-loop.003.md §8).

---

## 7. How the trial is measured

**Count across packs that opt into why-first** (pack field or template ver):

| Metric | Meaning |
|---|---|
| D-right | Declines later judged right (checker/Prime: task was bad or incomplete; fix applied upstream). |
| D-override | Declines overridden by Prime or Director; note whether rework succeeded. |
| Y-mismatch | Whys marked `weak` / `fake` / `missing` at check. |
| Y-holds | Whys marked `holds`. |
| Pack-unfinished-ok | Packs that returned unfinished with issues + authority named (t635u path). |

**Where logged:**

1. **Per pass:** checker report text (extend `check` report) and face 06 Prime note.
2. **Cross-pack:** append rows to `docs/quality/CATCH-LOG.md` for fake whys and for notable declines/overrides (kinds: `catch`, `refusal`, `mistake` as fits).
3. **Trial rollup (proposed new file):** `docs/trial/WF-WHY-FIRST-TRIAL.md` — one table, append-only, one row per closed why-first pass: page.pass, counts of D-right / D-override / Y-mismatch / Y-holds, link to check entry and CATCH-LOG rows. Prima or checker writes it; builder does not.

**Stop / promote rule (proposal):** after N closed why-first packs (default N=5, Q6), Prima shows the rollup to Matthew. Promote only after a hostile check of this spec (axiom 9) and a Director yes (t639u design update then becomes seated design, not trial).

---

## 8. Axiom check of this design

Cold set before a write: `1.7.8`. Leads: person, model, compute (`3`).

| Axiom | Better than today? | Still short? |
|---|---|---|
| 1 Authority | Decline names who must act next; override is granted, not claimed. | Override command and book/Prime basis not built yet. |
| 2 Fractal | Same why→status→did→issues shape at job and pack review. | Pack card `reason` vs flat `wNN:` string still two shapes until seated. |
| 3 Leads | **Person:** gets an outlet and clear authority asks on big packs. **Model:** can refuse bad work without fake done. **Compute:** can refuse missing why and record declines. | Compute still cannot judge fake why; that stays model+person. |
| 4 Why | Why is first and required; fake why → CATCH-LOG. | Models may still invent smooth whys; measurement must catch that. |
| 5 Frame | Decline protects the frame from forced fail work. | Risk: decline used to dodge hard-but-valid work (checker must watch). |
| 6 Lineage | Override is a new step; decline kept. | Need the new event kind seated in log replay tests. |
| 7 Missing | Incomplete tasks become declined or partly-done with holes named. | `partly-done` vs `need`/`blocked` overlap (Q1). |
| 8 Connection | Why ties to pack axioms and pack reason; CATCH-LOG cites hashes. | Pack `reason` must be written both ways into the job and the check. |
| 9 Trial | This whole file is marked TRIAL; promote only after hostile pass. | Not yet hostile-checked; counts are empty. |

**Verdict:** better than today for big packs and honesty of returns. Falls short until template version, parse rules, override event, and trial rollup exist in the live kit — and until fake-why catching is practiced, not only described.

---

## 9. Open questions (each with a proposed default)

| # | Question | Proposed default | Why |
|---|---|---|---|
| Q1 | Keep `need` / `blocked` beside `done` / `partly-done` / `declined`? | **Keep all five.** Map: `declined` = task should not be performed as written; `need` = authority/permission; `blocked` = missing prerequisite; `partly-done` = started, not finished; `done` = finished. | Matches t638u outlet without erasing today's elevate paths (`src/cmd.rs:422`, `:461-465`). |
| Q2 | How does the pack store each task's own reason for the checker? | **Require `reason:` inside each draft job string** until work-card types are seated. | Smallest change to `jobs()` (`src/render.rs:60-62`); matches workflow-loop.003.md §5.2. |
| Q3 | Name of the override log event? | **`override-decline`.** | Clear; append-only; parallel to `return-refused`. |
| Q4 | Where does `pack review:` sit in the return? | **After all job blocks, before `proof:`.** | Review looks at jobs; proof still covers the commit; unprompted/overflow stay last (t226u / DESIGN §6). |
| Q5 | Must `wf check` fail closed if a why is fake? | **No.** Shape missing why fails at **return**. Fake why is checker judgment + CATCH-LOG; check may still `pass` on commands with a note. | Compute must not pretend to grade meaning (axiom 3C). |
| Q6 | How many closed why-first packs before Matthew sees the rollup? | **5.** | Small enough to learn; large enough to see D-right vs D-override. |
| Q7 | Which kit branch seats the code first? | **`returns` (live),** with this spec as the design source on `prima/build`. | MASTER-DIRECTORY: live wf is on `returns`; `workflow` is the older cite line used here. |
| Q8 | May a declined job be "accepted" on a passed signoff? | **Only with `--cards` + `--note` why (ref),** same as other not-done jobs (`refuse_passed`). Default card word: `discarded` or `carried` — prefer **`carried`** if a successor pack will fix the task text. | Avoids silent pass over a known-bad ask. |

---

## 10. What "done" looks like for seating this trial

1. Matthew says yes to the trial defaults (or edits Q1–Q8).
2. A code pack on the live kit adds template ver, parse rules, and AGENTS/prompt text (separate build pass — not this file).
3. First why-first packs run; trial rollup starts.
4. Hostile review of returns + CATCH-LOG rows.
5. Only then: fold into seated WF design (t639u) and drop the TRIAL mark.

---

## Cite index (workflow `a00bc535`)

| Thing | Cite |
|---|---|
| Return required keys | `src/cmd.rs:15` |
| Pack required fields | `src/cmd.rs:16` |
| Pack command | `src/cmd.rs:325-377` |
| Job status parse | `src/cmd.rs:411-425` |
| Return command | `src/cmd.rs:428-470` |
| Elevate non-done | `src/cmd.rs:461-465` |
| Check | `src/cmd.rs:528+` |
| Signoff / outcomes | `src/cmd.rs:14`, `:591+` |
| Job line stub | `src/render.rs:114-115` |
| Template ver | `src/render.rs:23`, `:27-39` |
| Pack template | `templates/pack.txt:1-29` |
| Return template | `templates/return.txt:1-10` |
| Prompt stop line | `templates/prompt.txt:14` |
| Agents rules | `templates/agents.txt:24-30` |

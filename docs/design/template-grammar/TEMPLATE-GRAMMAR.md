# Template grammar — packs and returns (why / reason / issue)

**Status:** Design for Director review (Dec 11–12, 2026). Not seated law.  
**Branch:** `workstation` (grammar docs track the walk)  
**Rulings applied:** Matthew Dec 11 morning (1–5); t885u D162–D169; t894u worker **report** (Nov 29 / Dec 11 standing rule).

---

## 1. Director intent (plain words)

The lead **gives work and its why**. The worker **returns results**. A worker speaks a **(why)** only inside a **request** or **gap**—never as a standing question such as “why are you taking this job?”

Matthew’s column sketch is the UI shape: each **field line** has a name, datatype, what the output must contain, the worker’s **response**, optional **requests**, and optional **insights**. Bracketed phrases in the pack are **compute prompts** paired with response slots, not free-form chat.

**Clay (unchanged):** recognition may suggest where to look; the template does not treat worker fluency as proof.

---

## 2. Vocabulary

| Term | Who | Meaning |
| --- | --- | --- |
| **(why)** | Lead on work item; worker only in `requests[]` | Reasoning required; **axiom number optional** and only when it changes the outcome (D162 / t885u; cite form D17). |
| **reason** | Worker (or lead) in `insights[]` | Plain explanation of a choice; **no axiom** (D165). |
| **issue** | Worker in `insights[]` | A problem found, including when the job still “succeeded.” (D165) |
| **report** | Worker on a failed / refused item | Structured “I did or did not do this task, and why I am moving on” when work must not be forced (t894u). Lives on the item in the face 05 return tail—not a new page. |

Forbidden: worker **(why)** as its own step, `why_summary`, or a `why:` line on a completed job outside `requests`.

---

## 3. Formal shape (small grammar)

```ebnf
pack          ::= header field_line+
field_line    ::= meta_field | work_item
work_item     ::= id name datatype output_req lead_why
lead_why      ::= reasoning axiom_ref

return        ::= header item_line+
item_line     ::= work_id response requests? report? insights?
response      ::= text
requests      ::= request+
request       ::= kind payload worker_why
kind          ::= "need" | "gap" | "blocked" | "face"   # gap=D164; need/blocked=D163; face=ask face 01+ (D169)
worker_why    ::= reasoning axiom_ref
report        ::= attempted verdict body
attempted     ::= "yes" | "no" | "partial"
verdict       ::= "blocked" | "bad_task" | "incomplete"
body          ::= text
insights      ::= insight+
insight       ::= "reason" text | "issue" text
```

**Report (t894u)** — see §10. Replaces packing the full failure narrative into `requests[].blocked` alone (bench **ASSUME-FAIL-1**). Worker **(why)** for authority stays on `requests[].why` (D162); `report.body` is plain outcome prose (like **reason**, no axiom).

**Meta fields** (pack header): `pack`, `goals`, optional `done_when`, `grant`, `links` — may carry **reason** (lead prose) but not worker **(why)**.

**Work item ids:** `w01`, `w02`, … (stable across pack and return).

Machine interchange: JSON under `examples/` with `grammar_version: "tg-0.1"` (checker ships with repo).

---

## 4. Datatypes (fixed short list)

| Datatype | Use |
| --- | --- |
| `Title` | Pack title line |
| `Words` | Prose outcome / narrative |
| `Address` | SeqAddr or repo path |
| `Checklist` | Enumerated done-when bullets |
| `Grant` | May-touch / must-not pair |
| `Link` | Path + short reason (not axiom (why)) |
| `Status` | Return-only: derived `ok` / `open` / `withheld` from checks |

No other datatypes in tg-0.1 without a version bump.

---

## 5. Where slots may exist

| Slot | Pack | Return | Worker (why) allowed |
| --- | --- | --- | --- |
| `lead_why` | **Required** on each `wNN` | — | No |
| `response` | Prompt text only | **Required** per `wNN` | No |
| `requests[]` | — | Optional | **Yes** — `(why)` only here |
| `report` | — | When required (§10) | **No** axiom on `report` — use `requests[].why` when a worker (why) is needed |
| `insights[]` (`reason`) | Rare (lead notes) | Optional | **reason** text only |
| `insights[]` (`issue`) | — | Optional | **issue** only — no axiom |
| Top-level `why` / `why_summary` | — | **Forbidden** | — |

Pack **links** may include `reason` (plain) for “why read this file,” not a worker **(why)**.

---

## 6. Compute checks by layer

| Layer | Checks |
| --- | --- |
| **L1 Basic compute** | Schema version; required keys present; datatype enum; **axiom_ref** token shape if OP-TG-1 on; no `why` outside `lead_why` / `requests[].why`; forbid `why_summary`. |
| **L3 Refined compute (ws)** | Hand shows **lead_why**; collects **response** only (+ optional requests text); does **not** prompt for job why. |
| **L4 Model** | Fills responses; emits **requests** only when blocked; may add **insights**. |
| **Lead** | Wrote `lead_why` on each item; reviews gap/criticize **requests**. |
| **Person** | Judgment on substance; template does not score meaning. |

**Partial accept (Draft 02 / LI-LAB-03 gap):** checker validates **per `wNN` line**; one missing `response` flags **only** that id.

---

## 7. Worked example — pong (paddles first)

See JSON: `examples/pong/pack.tg.json`,  
`examples/pong/return-success.tg.json`,  
`examples/pong/return-need.tg.json`,  
`examples/pong/return-gap.tg.json`.

### Pack (field table)

| Field | Datatype | Output requirements | Lead (why) |
| --- | --- | --- | --- |
| Pack | Title | `pong test` | — |
| Goals | Checklist | Build a pong game; read face `01` at address `90.50.10.1701/01` | — |
| W01 | Words | What was built, how (outcome narrative) | **Paddles first because they are the skeleton and we build a first successful loop first.** (axiom: `Axioms.md:5` per OP-TG-1) |
| W02 | Words | Ball motion and scoring | **Ball second because paddle bounds define the court the ball must respect.** |
| W03 | Words | Play-test notes | **Play-test third because feel beats untested collision math.** |

Template prompts shown to worker (compute):

- W01 **Response:** `(What was the outcome?)`
- W01 **Requests:** `(If unsuccessful, what do you need?)` — empty if ok
- W02/W03 same pattern

### Return A — plain success (`return-success.tg.json`)

- W01–W03: `response` only; optional `insights.reason` on W01 (“chose rectangle paddles for speed”).

### Return B — need (`return-need.tg.json`)

- W02 `response`: partly built screen, no ball texture  
- W02 `requests[]`: `{ "kind": "need", "need": "ball sprite asset or procedural spec", "why": { "reasoning": "...", "axiom": "Axioms.md:7" } }`

### Return C — gap / criticize lead why (`return-gap.tg.json`)

- W01 `response`: paddles built  
- W01 `requests[]`: `{ "kind": "gap", "gap": "lead why missed court edge padding", "why": { "reasoning": "paddles-first is right but without inset bounds the ball escapes; your why skipped boundary definition", "axiom": "decisions.md:544" } }`

---

## 8. ws demo alignment

| Before (`ws.py`) | After (`ws-grammar.py` + tg pack) |
| --- | --- |
| Per job: why + status + did (3 prompts) | Per job: **response** (+ optional requests line if worker types) |
| Lead why absent from hand | **lead_why** read from pack, displayed, never asked |

Prompt count recorded in `RETURN.md` after test run.

---

## 9. Conflicts with older material

See `RETURN.md` **C-TG-***. Notably: practice `RETURN-TEMPLATE.md` `why_summary` and per-job `why:` conflict with Dec 11 rulings.

---

## 10. Worker report (t894u)

**Standing rule (Matthew, Nov 29, 2026; updated Dec 11):** If a builder judges a task **bad** or **incomplete**, it writes a **report** on that task instead of forcing work it expects to fail. The report states whether it attempted the task and why it is moving on. The builder continues other items. Prime or the Director may **override** that judgment on the page log.

### When a report is required

| Situation | Request on item | Report |
| --- | --- | --- |
| Item completed (D163) | **None** | **Forbidden** |
| `need` — missing permission or asset | `need` + `why` | **Optional** (short `need` text is enough) |
| `gap` — known gap outside frame (D164) | `gap` + `why` | **Forbidden** — gap text + optional `stage_note` carry the meaning |
| `face` — ask for face 01–08 (D169) | `face` + `why` (+ optional write of `FACE.md` through the walk) | **Forbidden** |

### Optional pack fields on work items (framing)

| Field | Meaning |
| --- | --- |
| `verify` | Shell command the walk runs after the item; result is stored on the return and on the face 05 pass log (`kind: verify`). Does not replace `check.py` shape checks. **If the command exits non-zero, the item is filed as `blocked` + §2c report (`verdict: incomplete`), not as done** (world-game round 2). |
| `outputs` | List of relative file paths. The walk records sha256 (and byte length) on `items[wNN].outputs` in the face 05 return. The worker may also name extra paths at the prompt. |
| `blocked` — cannot finish / must stop | `blocked` + short label + `why` | **Required** |
| Task judged **bad** or **incomplete** and work must not be forced | `blocked` + `why` (ASSUME-REPORT-2: still `blocked`, not a new kind) | **Required** with `verdict` `bad_task` or `incomplete` |

**ASSUME-REPORT-1 (opinion needed):** `incomplete` with only a `need` request does **not** require a report unless the worker is refusing to continue the item (then use `blocked` + report).

### Fields (minimal)

On `items[wNN].report`:

| Field | Type | Required | Meaning |
| --- | --- | --- | --- |
| `attempted` | `yes` \| `no` \| `partial` | **Yes** | Whether the worker tried the task before stopping. |
| `verdict` | `blocked` \| `bad_task` \| `incomplete` | **Yes** | `blocked` = external stop; `bad_task` = pack/task should not be done as written; `incomplete` = could not finish, not a judgment that the task is wrong. |
| `body` | string | **Yes** | Plain words: what happened, whether the task was done, and why the worker moves on. **No axiom** (D165-style prose). |

**Link to pack item:** the report object sits on the same `items[wNN]` as the pack work item id.

**Link to request:** when a report is required, `items[wNN].requests` must contain exactly one entry with `kind: "blocked"`. The worker **(why)** for permission or authority stays on `requests[0].why` (D162). The `blocked` string is a **one-line label** for boards; the narrative lives in `report.body` (replaces ASSUME-FAIL-1).

### Where it is filed

Inside the tg-0.1 return JSON—same document as the rest of the walk— which is filed as:

- `.ws/outbox/return.tg.json`, and
- face **05** tail `FF.return` under the pass folder, plus the usual `log.jsonl` `return` line (D169).

**Not** a new faced page and **not** a separate report file path.

### Prime / Director override (framing)

Overrides are **outside** the tg return body. After intake, Prime or the person appends a **page log** line on that pass referencing the item id:

```json
{
  "kind": "report-override",
  "pass": "05.01",
  "item": "w01",
  "decision": "accept_report",
  "note": "Task was wrong; reissue w01 on next pass.",
  "override": true,
  "basis": { "type": "live", "book": "…", "revision": "…", "prime": "…" }
}
```

| `decision` | Meaning |
| --- | --- |
| `accept_report` | Honor the report; do not force the item on this pass. |
| `reject_and_reopen` | Override the worker; item stays open for another attempt. |
| `redirect` | Accept the judgment but change who/when (named in `note`). |

**ASSUME-REPORT-3 (opinion needed):** log kind name `report-override` vs reusing `answer` with a structured payload. **ASSUME-REPORT-4:** Director equals Prime authority for override unless seated otherwise.

Checker (next build): when `report` is present, validate the three fields and require matching `blocked` request; forbid `report` on success lines.

### Examples

| File | Case |
| --- | --- |
| `examples/pong/return-blocked-report.tg.json` | Environmental `blocked` + required report |
| `examples/pong/return-bad-task-report.tg.json` | `bad_task` judgment; worker refuses bad pack item |

---

Model: Cursor (designer)
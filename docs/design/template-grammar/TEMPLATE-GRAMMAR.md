# Template grammar — packs and returns (why / reason / issue)

**Status:** Design for Director review (Dec 11, 2026). Not seated law.  
**Branch:** `cursor/template-grammar-2026-12-11`  
**Rulings applied:** Matthew Dec 11 morning (1–5); t885u D162–D168 (axiom optional/number; skip requests on success; known gap; reason/issue; workstation CLI).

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

Forbidden: worker **(why)** as its own step, `why_summary`, or a `why:` line on a completed job outside `requests`.

---

## 3. Formal shape (small grammar)

```ebnf
pack          ::= header field_line+
field_line    ::= meta_field | work_item
work_item     ::= id name datatype output_req lead_why
lead_why      ::= reasoning axiom_ref

return        ::= header item_line+
item_line     ::= work_id response requests? insights?
response      ::= text
requests      ::= request+
request       ::= kind payload worker_why
kind          ::= "need" | "gap" | "blocked"   # gap = known gap outside frame (D164); need/blocked = cannot finish or needs authority (D163)
worker_why    ::= reasoning axiom_ref
insights      ::= insight+
insight       ::= "reason" text | "issue" text
```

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

Model: Cursor (researcher)
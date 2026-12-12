# Template grammar — researcher return

**Date:** 2026-12-11  
**Branch:** `cursor/template-grammar-2026-12-11`  
**Base:** `e0aa093f` (layered-intelligence labs)

---

## Done

| Deliverable | Path |
| --- | --- |
| Grammar design (plain words + small formal shape) | `docs/design/template-grammar/TEMPLATE-GRAMMAR.md` |
| Pong pack + three good returns + negative fixtures | `docs/design/template-grammar/examples/pong/*.tg.json` |
| Checker (stdlib JSON) | `docs/design/template-grammar/check.py` |
| Grammar ws walk (copy, no wf) | `demo/workstation/ws-grammar.py` |
| Fixture pack | `demo/workstation/fixtures-grammar/pong/pack.tg.json` |
| Sample worker | `demo/workstation/sample-grammar-worker/.ws/config.json` |

Matthew’s Dec 11 rulings 1–5 are applied in the design. **wf**, **prima/build**, and **v17** overview were not edited.

---

## Checker results (`check.py --selftest`)

| Case | Expected | Result |
| --- | --- | --- |
| `pack.tg.json` | valid lead whys | **OK** |
| `return-success.tg.json` | pass | **OK** |
| `return-need.tg.json` | pass (worker why in `requests` only) | **OK** |
| `return-gap.tg.json` | pass (gap + issue insight) | **OK** |
| `return-bad-why-slot.tg.json` | fail (`why_summary`, item `why`) | **OK** rejected |
| `return-missing-w02.tg.json` | fail | **OK** — flags **only** `missing item w02` and `w03` (field-level) |

Live run on ws-grammar output:

```text
check.py --pack …/pack.tg.json --return sample-grammar-worker/.ws/outbox/return.tg.json → OK
```

---

## Prompt count (worker answers to `>`)

| Walk | Jobs / items | Prompts (`^>` lines) |
| --- | --- | --- |
| **`ws.py`** (legacy practice pack, 2 jobs) | w01, w02 | **9** (sign-in + per job: gate enter, why, status, did) |
| **`ws-grammar.py`** (pong tg pack, 3 items) | w01–w03 | **7** (sign-in + per item: response + requests line) |

Logs: `prompt-count-old.log`, `prompt-count-grammar.log`, `prompt-count.txt`.

**OP-TG-7:** Empty **requests** still consumes one prompt per item; a seated ws may skip that line when the lead marks the column omitted.

---

## OPINION NEEDED (assumptions; kept building)

| ID | Assumption |
| --- | --- |
| **OP-TG-1 / D162** | **(why)** = reasoning; **axiom number optional**, only when it changes the outcome (t885u). Cite form D17. |
| **OP-TG-2 / D165** | **reason** = plain explanation, no axiom; **issue** = problem even on success. Confirmed t885u. |
| **OP-TG-3 / D164** | `gap` = known gap outside frame, optional stage note. Old “why missed Y” → assume request/note (ASSUME-TG-GAP-1). |
| **OP-TG-4 / D169** | Pack comes from the template ws runs. Face 01 only by request (`kind: face`). Results to face 05 via tails; no field-line map; no new faced page from 05. |
| **OP-TG-5** | `template_prompt_*` in pack equals Matthew’s bracketed compute prompts beside **Response** / **Requests**. |
| **OP-TG-6** | `insights.reason` is optional on success; **issue** allowed when job still delivered partial value. |
| **OP-TG-7 / D163** | Skip requests line on success; request only for cannot-complete or needs permission/authority. |

---

## Conflicts (recorded, not overridden)

| ID | Conflict |
| --- | --- |
| **C-TG-1** | Practice `RETURN-TEMPLATE.md` (`why_summary`, per-job status/why) vs Dec 11 grammar — **legacy**. |
| **C-TG-2** | `demo/workstation/ws.py` still prompts “why are you taking this job” — **unchanged**; `ws-grammar.py` is the proposed walk. |
| **C-TG-3** | Spec `format.md` / face `why:` on 04 cards is **page law**, not ws return grammar — map separately (OP-TG-4). |
| **C-TG-4** | LI-LAB-03 wanted field-level accept — **checker** flags per `wNN`; **ws** still job-step oriented until seated template. |
| **C-TG-5** | Draft 02 “short why at each job” vs Dec 11 “lead why only on pack” — **Director ruling wins** for pack/return template. |
| **C-TG-6** | Prima quasi-math not yet confirmed by Matthew — encoded as OP-TG-1, not law. |

---

## What Matthew may want to decide

1. Axiom cite shape: SeqAddr vs `file:line` only (OP-TG-1).  
2. Whether **requests** column is omitted by default when empty (OP-TG-7).  
3. Whether `kind: gap` is the right word for “your why missed Y” (OP-TG-3).  
4. How pack field tables map to seated face 01 / 04 cards (OP-TG-4).

---

Model: Cursor (researcher)
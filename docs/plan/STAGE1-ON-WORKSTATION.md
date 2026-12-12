# Stage 1 on workstation

**Branch tip (doc authored):** `workstation` @ `63fe2d39` (content below tracks the build that closes framing gaps after that tip).  
**Source criteria:** `docs/plan/MVP-GOAL-PROPOSAL.md` §4 on `prima/build` @ `97c6309a` (written for **wf** + 0498).  
**Product now:** **workstation** grammar walk (D167–D169), tg-0.1 pack/return, face 05 `FF.return` tails, `.ws/` layout, bench tests. Report format: core design **§2c** / `TEMPLATE-GRAMMAR.md` §10 (t894u).

Framing only (t813u): no locks, guards, or secured multi-worker enforcement in this seating.

---

## Assumptions for the Director (ASSUME-S1-n)

| ID | Assumption |
| --- | --- |
| **ASSUME-S1-9** | Criterion **9** (one-worker-per-page lock) is **DEFERRED** as hardening (t813u), not “missing Stage 1 framing.” |
| **ASSUME-S1-10** | Criterion **10** (second-field trial) stays in Stage 1 but **runs after** the rest of the framing suite. |
| **ASSUME-S1-11** | Criterion **11** is the **Director’s own** walkthrough and go/hold/redo. Agents must **never run it for him**, never claim it done, and never say he “owes” it. |
| **ASSUME-S1-PUSH** | Local Codex workers push returns on branch **`codex/work`** (person can rename; document in `USING-WORKSTATION.md`). |
| **ASSUME-S1-NEXT** | Walk prints a short **Next:** line after each item so criterion 3 has a workstation analogue of wf’s “Next:” guidance. |
| **ASSUME-S1-BOARD** | `workstation board` (legacy page board) remains available; grammar-walk packs without a full page log show holder/step only via `.ws/folder-view.json` + face 05 pass log until page intake is seated. |

---

## Eleven criteria (workstation restatement)

Status key: **pass** = met for framing on workstation today · **partial** = usable path with named gaps · **deferred** = parked by assumption · **director** = only the Director may close.

### 1. Real pack through the core

| | |
| --- | --- |
| **Means now** | A tg-0.1 pack comes from the template the ws runs (`grammar_pack` in `.ws/config.json`). Worker runs `workstation walk`. Compute check is `check.py` (and optional face 05 `FF.return`). |
| **Status** | **partial** → treated **pass** for framing once pack + walk + checker OK on a real pack (bench `loop-01` / practice packs). Full `seqaddr validate` + `publish-pack` page seal still sit on the legacy page path. |
| **Evidence** | `src/grammar.rs` (walk); `docs/design/template-grammar/check.py`; `demo/workstation/templates/loop-01/pack.tg.json`; bench `tests/loop-01/`. |
| **Left** | Wire grammar intake to sealed page publish when Director wants 0498-style page law on the same loop. |

### 2. Compute validates as much as it can

| | |
| --- | --- |
| **Means now** | At least one refused/blocked return with reason + report (§2c), then a fixed retry that passes `check.py`. |
| **Status** | **pass** (framing) once bench `s1-c2-refuse-retry` (or equivalent) shows blocked+report then success retry. |
| **Evidence** | `check.py` report rules; `grammar.rs` report prompts; examples `return-blocked-report.tg.json`. |
| **Left** | Page-log `return-refused` kinds from wf remain on `work-legacy` until page intake merges. |

### 3. Worker follows the compute’s guidance

| | |
| --- | --- |
| **Means now** | Worker only follows the grammar walk prompts (and **Next:** lines). No extra Prima coaching required for a scripted pack. |
| **Status** | **pass** (framing) with ASSUME-S1-NEXT. |
| **Evidence** | `src/grammar.rs` prompts + `Next:` after each item; bench walk logs. |
| **Left** | Richer command menu (`help` / `show pack`) still optional (WS-O12 leftovers). |

### 4. Handoff recorded

| | |
| --- | --- |
| **Means now** | Filing a return appends face 05 `log.jsonl` kind `return`; sign-in appends `.ws/sign-in.log`; optional `report-override` lines on the pass log. |
| **Status** | **partial** → **pass** for framing handoff (walk → face 05 tail). Full claim/check/signoff/close chain remains on page/`work-legacy`. |
| **Evidence** | `grammar.rs` `file_face05_tail`; `report_override`; `.ws/sign-in.log`. |
| **Left** | Map builder→checker→prime roles onto page events when intake is seated. |

### 5. Work-order history kept across passes

| | |
| --- | --- |
| **Means now** | Each work order is `05.NN` under the page; a second pass uses `05.02` without rewriting `05.01`’s `FF.return` / log. |
| **Status** | **pass** (framing) via config `face05.pass` and separate pass folders. |
| **Evidence** | `face05_pass_dir` in `grammar.rs`; bench `s1-c5-two-pass`. |
| **Left** | Automatic counter bump from a page log (today: set `pass` in config). |

### 6. Board shows holder, step and next

| | |
| --- | --- |
| **Means now** | `.ws/folder-view.json` shows ready pack + worker; `workstation board` still reads page logs when a page exists. |
| **Status** | **partial** (ASSUME-S1-BOARD). |
| **Evidence** | `rebuild_folder_view`; `src/board.rs` via `workstation board`. |
| **Left** | Grammar-walk-native board line (holder/step/next) without requiring a full wf page. |

### 7. Records saved and searchable

| | |
| --- | --- |
| **Means now** | Returns live in git (`FF.return`, outbox, bench `results/`). Search with `git grep` / GitHub search. Push stub documents delivery (ASSUME-S1-PUSH → `codex/work`). |
| **Status** | **pass** (framing) when returns are committed on the worker branch. |
| **Evidence** | `.ws/outbox/PUSH-STUB.json`; bench `results/`; `USING-WORKSTATION.md`. |
| **Left** | Automated push from the binary (compute-owned; WS-D9). |

### 8. Fresh session finds the work and explains a decision

| | |
| --- | --- |
| **Means now** | New session: read `FF.return` + pass `log.jsonl` + pack; stop/resume via `.ws/sessions/`. |
| **Status** | **pass** (framing) for resume + cold read of filed return. |
| **Evidence** | bench `stop-resume`; `FF.return` + `log.jsonl`. |
| **Left** | One-command “explain decision” helper (not required for framing). |

### 9. One worker per page enforced

| | |
| --- | --- |
| **Means now** | Lock/refusal when a second worker touches an active face. |
| **Status** | **deferred** (ASSUME-S1-9 / t813u). |
| **Evidence** | Legacy tests under `tests/lab_0423.rs` (wf lockout)—not seated on grammar walk. |
| **Left** | Hardening pass after framing. |

### 10. Second-field trial

| | |
| --- | --- |
| **Means now** | After the rest of Stage 1 framing, one small non-code job through the same grammar. |
| **Status** | **deferred-until-rest** (ASSUME-S1-10)—still Stage 1, not run in this job. |
| **Evidence** | — |
| **Left** | Director picks the field/job; then pack + walk + bench row. |

### 11. Director’s go

| | |
| --- | --- |
| **Means now** | Director runs the walkthrough on his machine and says go / hold / redo. |
| **Status** | **director only** (ASSUME-S1-11). Agents do not run or claim this. |
| **Evidence** | — |
| **Left** | Director’s call after local use (`USING-WORKSTATION.md`). |

---

## Report format (§2c) — build status

| Piece | Status |
| --- | --- |
| Fields `attempted` / `verdict` / `body` on `items[wNN].report` | **Built** in walk + checker |
| Required when `kind: blocked` | **Built** |
| Forbidden on success | **Built** (checker) |
| `report-override` log line on face 05 pass | **Built** (`workstation report-override …`) |
| Locks around override | **Not built** (t813u) |

---

## Questions for the Director

1. Confirm ASSUME-S1-9 / S1-10 / S1-11 as written.
2. Confirm ASSUME-S1-PUSH (`codex/work` for local Codex returns) or name another branch.
3. When should grammar walk call into page `publish-pack` / `seqaddr validate` for criterion 1 “full core”?
4. Priority for a grammar-native board line (criterion 6) vs page intake?

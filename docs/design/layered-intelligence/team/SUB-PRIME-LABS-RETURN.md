# Sub-prime return — D156 layered intelligence labs (t867u)

**Date:** 2026-12-10  
**Branch:** `cursor/layered-intelligence-labs-2026-12-10`  
**Base:** `b45a79e6` (proof plan)  
**Authority:** Matthew t867u — researcher sub-prime for layered intelligence (D156)

---

## Scope delivered

1. **Core design v1.2** — Draft 02 proof hooks + lab board link (`docs/design/cores/layered-intelligence/`).  
2. **Lab board** — `docs/design/layered-intelligence/labs/LAB-BOARD.md`.  
3. **Labs run** — LI-LAB-01 … 05 (+04b) on existing `ws.py` and kernel/scratch; logs in `labs/results/`.  
4. **No wf** runs or edits. No product code. No PR.

---

## Related branches (read-only notes)

| Branch | SHA | Note |
| --- | --- | --- |
| `cursor/workshop-core-layered-2026-12-10` | `a52b9b42` | **Not edited.** Workshop Core labeled **v17** — **collides** with Matthew’s Dec 1 overview v17. Clay section still has **`FOLD (researcher)`** placeholder (candidate-address → search packet). |
| `cursor/layered-intelligence-combined-2026-12-10` | `7e165e6d` | v1.1 combined; labs branch carries **v1.2** forward. |
| `research/reference` | `44310f4f` | Draft 02 paper. |

**Workstation wf→ws rebuild** is a **separate sub-prime** — out of scope here.

**Checker** `bc-028c5c02` — not interrupted.

---

## Lab results

### LI-LAB-01 — Fresh worker, same pack, no chat relay

- **Claims:** D02-1-1, D02-3-1  
- **Result:** **Partial pass.** Sign-in + folder-view picks ready pack without naming page in chat. **9** stdin prompts for 2 jobs (`results/LI-LAB-01-metrics.txt`). Links listed in hand; worker not required to use `show pack` (gap vs true blind fresh model).  
- **Does not prove:** §7 “zero outside explanations” or L2 search packet.

### LI-LAB-02 — Stop, resume, restart, same record

- **Claims:** D02-3-5  
- **Result:** **Pass.** After `stop`, new process prints `Resume · … Jobs already answered: w01`. Session JSON retains `w01` why/status/did (`results/LI-LAB-02-restart-resume.log`).  
- **Does not prove:** model switch, manual view, or compute-pushed return.

### LI-LAB-03 — Missing field keeps accepted fields

- **Claims:** D02-3-3, D02-3-4  
- **Result:** **Fail (capability gap).** `ws.py` accepts at **job** granularity only; RETURN-TEMPLATE fields are hand-back labels, not per-field filing (`results/LI-LAB-03-field-granularity.txt`).  
- **Matches:** Draft 02 design scenario **not implemented** in min demo.

### LI-LAB-04 — Green check vs acceptance (scratch)

- **Claims:** D02-2-1, D02-6-2 (proxy), D02-4-4  
- **Result:** **Pass (proxy, not wf replay).**  
  - `node kernel/build.mjs --check` → `48 findings, 0 errors` — checks green while findings remain open (`results/LI-LAB-04-kernel-check.log`).  
  - `cargo test -p seqaddr-core s03_close_needs_outcome` → **ok** (close requires outcome — acceptance gate at L1/core).  
- **Does not prove:** wf scratch signoff refusal (LI-LAB-11 deferred).

### LI-LAB-04b — Guardian/hash withhold (scratch copy)

- **Claims:** D02-2-6, L1 shape  
- **Result:** **Pass.** Tampered `pack_hash` → `No ready pack` + `pack_hash mismatch` (`results/LI-LAB-04b-hash-withhold.log`).

### LI-LAB-05 — Later pass / rejection + why

- **Claims:** D02-4-3, D02-4-7  
- **Result:** **Mixed.** Isolated run records `w02: need — skipped ref field` with why in return (`results/LI-LAB-05-isolated-return.md`). New sign-in **does not** surface prior return or force reconsideration — full hand again (`results/LI-LAB-05-isolated-runB-auto.log`). **Manual** read of `.ws/outbox/*.return.md` is required today.  
- **Does not prove:** §7 paired-worker A/B or page-log inheritance.

---

## Proved / failed / still unproven

| Proved (narrow, tonight) | Failed / gap | Still unproven |
| --- | --- | --- |
| L3 session resume preserves answers | Field-level partial accept (LAB-03) | D02-H1, D02-C1 |
| L1 hash withhold on bad pack (LAB-04b) | Auto reload of rejection (LAB-05) | Search/guardian twin |
| Kernel green check coexists with open findings (LAB-04) | wf signoff vs need (not run) | Multi-view equivalence |
| `need` status + why in local return file | ~22-prompt wf practice UX | Education desks |
| Pack auto-pick from folder-view (LAB-01 partial) | Blind fresh model without stdin discipline | Institutional compounding |

---

## OPINION NEEDED (OP-LAB)

| ID | Assumption |
| --- | --- |
| OP-LAB-1 | **LI-LAB-04** kernel `0 errors` + open findings is an acceptable **proxy** for D02-6-2 until wf scratch is replayed. |
| OP-LAB-2 | **LI-LAB-01** “no chat relay” means no human/page-id relay; piped stdin simulates L4, not a blind model. |
| OP-LAB-3 | **LI-LAB-05** “reuse rejection” requires **explicit** outbox/read or future L2 packet `forks:` — not implied by sign-in. |
| OP-LAB-4 | **LI-LAB-11** (wf scratch) intentionally **skipped** per user wf ban; D02-6-2 stays citation-only. |
| OP-LAB-5 | Core **v1.2** on labs branch supersedes combined **v1.1** for proof wiring only; not seated law. |
| OP-LAB-6 | Workshop Core **v17** on `cursor/workshop-core-layered-2026-12-10` is a **parallel** deliverable; FOLD text remains until researcher vocabulary lands in that branch (not edited here). |

---

## Conflicts (recorded, not overridden)

| ID | Note |
| --- | --- |
| C-LAB1 | C-PR1–C-PR5 + C-LI1–C-LI8 still apply. |
| C-LAB2 | Labs use **ws.py**; Draft 02 §6 row 3 describes **wf** practice — same goal, different binary. |
| C-LAB3 | **v17** label collision: workshop-core-layered branch vs Matthew Dec 1 overview — do not merge filenames without Matthew. |
| C-LAB4 | Checker may contradict lab interpretation — researcher records raw logs; checker owns wf/core proposal review. |
| C-LAB5 | D156 authority does not include wf→ws rebuild sub-prime scope. |

---

## Files (this job)

- `docs/design/cores/layered-intelligence/README.md` (v1.2)  
- `docs/design/cores/layered-intelligence/Layered Intelligence Core Design.html` (§7 proof)  
- `docs/design/layered-intelligence/labs/LAB-BOARD.md`  
- `docs/design/layered-intelligence/labs/README.md`  
- `docs/design/layered-intelligence/labs/results/*`  
- This return

---

Model: Cursor (researcher)
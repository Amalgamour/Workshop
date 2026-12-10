# Lab board — Draft 02 × layered intelligence core

**Authority:** D156 (researcher sub-prime, t867u).  
**Draft 02:** `research/reference` @ `44310f4f` — `research/Workshop/Clay-of-Experience-and-Layered-Intelligence-02-2026-12-10.theory.paper.md`  
**Core design:** `docs/design/cores/layered-intelligence/` v1.2  
**Claim register:** `../CLAY-DRAFT-02-PROOF-PLAN.md` §1  
**Matthew center:** recognition = **candidate address** (L5 clay → L2 flags), not proof.

| Lab ID | Draft 02 claim(s) | §7 test | Core hook (LI / WS) | Runnable now | Log |
| --- | --- | --- | --- | --- | --- |
| **LI-LAB-01** | D02-1-1, D02-3-1, D02-H1 (locate) | Fresh worker, same pack | L2 LI-O1 folder-view; L3 hand; WS-P3 | **Yes** — `ws.py` + fixtures | `results/LI-LAB-01-*` |
| **LI-LAB-02** | D02-3-5 | View equivalence (partial) | L3 session `.ws/sessions/`; WS-P4 resume | **Yes** — stop/resume/restart | `results/LI-LAB-02-*` |
| **LI-LAB-03** | D02-3-3, D02-3-4 | Missing field keeps accepted | L3 fractal / LI-O2 guardian | **Probe only** — no field-level accept in ws | `results/LI-LAB-03-*` |
| **LI-LAB-04** | D02-2-1, D02-6-2, D02-4-4 | Green vs acceptance | L1 kernel check; L3 LI-O5 promotion off ws; seqaddr **S03** | **Yes** — kernel + scratch hash | `results/LI-LAB-04*` |
| **LI-LAB-05** | D02-4-3, D02-4-7 | Learning from failure | Record step; LI-O5; inherit hook | **Partial** — return records `need`; no auto reload | `results/LI-LAB-05-*` |
| LI-LAB-06 | D02-2-8 | Search/guardian twin | §2 twins; LI-O2 | **No** — no search model / packet file in demo | — |
| LI-LAB-07 | D02-3-2 | Full view equivalence | WS full vs manual view | **No** — single full-pack hand only | — |
| LI-LAB-08 | D02-H1, D02-C1 | Repeated improvement / inherit | Accumulation §4; LI-O5 | **No** — needs instrumented cycles + page log | — |
| LI-LAB-09 | D02-5-* | Attention & learning | LI-O4 out of scope | **No** | — |
| LI-LAB-10 | D02-6-1 | Hemi person redirect | L5 | **Doc only** — `docs/plan/HEMI-WARS-TRIAL-FINDINGS-2026-12-03.md` | — |
| LI-LAB-11 | D02-6-2 | wf scratch signoff | LI-O5 + wf compute | **No** — **do not run wf** (OP-LAB-4) | — |

## Level mapping (one pass)

```text
L5 clay (candidate address, not in ws)
 → L2 folder-view scan (LI-LAB-01, LI-LAB-04b)
 → L1 hash / shape (LI-LAB-04)
 → L3 ws hand / session / return (LI-LAB-01,02,05)
 → L4 whys in session answers
 → promotion / signoff off-loop (LI-LAB-04, LI-LAB-11 not run)
```

## Execution rule

Labs use **`demo/workstation/ws.py`** @ `2e18dd4f` (same bytes on labs branch). No wf. No product code changes. Scratch copies under `/tmp` only.

Model: Cursor (researcher)
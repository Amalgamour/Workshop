# Checker follow-up — designer fixes, labs, workstation v3.0

**Session:** Prima checker follow-up (one pass)  
**Date:** 2026-12-10  
**Checker branch:** `cursor/layered-labs-check-2026-12-10` (report only; no upstream edits)

| Subject | Branch | Tip SHA |
| --- | --- | --- |
| Workshop core (designer fixes) | `cursor/workshop-core-layered-2026-12-10` | `1534052cfce2a5b00f1fac57c126fb3fc43ca326` |
| Layered intelligence labs | `cursor/layered-intelligence-labs-2026-12-10` | `e0aa093fdc95a8c23288c7fdf384ce89be4a3fa1` |
| Workstation core v3.0 | `cursor/wstat-core-2026-12-10` | `3587315aa84bea9f5e3328c6ba57944b61eb8ab3` |

**Baseline for designer:** prior workshop tip `a52b9b422e0150240344b4d3812bae0ad5106d62` (checker pass-with-fixes W-F1…W-F3).  
**Read-only:** `research/reference` @ `44310f4f`; branch **wf** not inspected on wstat tip (design asserts unchanged).

---

## 1. Designer fixes (`1534052` vs `a52b9b42`)

**Verdict: pass**

### Scope

`git diff --stat a52b9b42..1534052` — **3 files only** (24 insertions / 25 deletions):

- `docs/design/cores/workshop/Workshop Core Design.html`
- `docs/design/cores/workshop/README.md`
- `docs/design/layered-intelligence/team/WORKSHOP-CORE-RETURN.md`

No `wf`, `prima/build`, `research/reference`, or `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.*`.

### W-F1 — v17 label → proposal

| Check | Result | Proof |
| --- | --- | --- |
| Eyebrow / titleblock | **fixed** | HTML L154, L160: *“Workshop core proposal, after v16”*; status *proposal, not seated* |
| README | **fixed** | README L8: Dec 1 overview is separate; label *proposal after v16* |
| Changelog | **fixed** | HTML L886: explicit *not v17 (Matthew’s Dec 1 overview)* |

### W-F2 — FOLD placeholder

| Check | Result | Proof |
| --- | --- | --- |
| Clay → packet text | **fixed** | HTML L618–619: *candidate address → search packet*; cites LI core §2 / LI-O7; proof plan `b45a79e6` — no `FOLD (researcher)` |

### W-F3 — stale proof-plan line

| Check | Result | Proof |
| --- | --- | --- |
| Proof hooks note | **fixed** | HTML L699: *Finished proof plan* on `cursor/clay-experience-research-2026-12-10` @ `b45a79e6`; navigation-only disclaimer retained |

### Nothing else

Diff contains no D-table, stage-core, or svg churn beyond the three prior nits.

---

## 2. Researcher labs (`e0aa093`)

**Verdict: pass with nits**

### Artifacts reviewed

- `docs/design/layered-intelligence/labs/LAB-BOARD.md`
- `docs/design/layered-intelligence/labs/README.md`
- `docs/design/layered-intelligence/labs/results/*`
- `docs/design/layered-intelligence/team/SUB-PRIME-LABS-RETURN.md`
- `docs/design/cores/layered-intelligence/Layered Intelligence Core Design.html` (v1.2)

### Log ↔ return alignment (spot-check)

| Lab | Return claim | Log evidence |
| --- | --- | --- |
| LI-LAB-01 | Partial — pack without relay; 9 prompts | `LI-LAB-01-metrics.txt` → `user_prompts=9`; full log present |
| LI-LAB-02 | Pass — Resume; `w01` preserved | `LI-LAB-02-restart-resume.log` shows `Resume` + completed `w01` |
| LI-LAB-03 | Fail (expected) — job-level only | `LI-LAB-03-field-granularity.txt` on branch |
| LI-LAB-04 | Pass (proxy) — kernel + seqaddr | `LI-LAB-04-kernel-check.log` tail: `48 findings, 0 errors`; `LI-LAB-04-seqaddr-s03.log`: `s03_close_needs_outcome ... ok` |
| LI-LAB-04b | Pass — hash withhold | `LI-LAB-04b-hash-withhold.log` on branch |
| LI-LAB-05 | Mixed — `need` + why; fail auto inheritance | `LI-LAB-05-isolated-return.md` + `LI-LAB-05-isolated-runB-auto.log` consistent (new sign-in, no prior carry) |

`labs/README.md` summary table matches return row labels (**Partial pass**, **Fail (expected)**, **Pass (proxy)**, **Mixed**).

### Honest ceilings

| Check | Result | Proof |
| --- | --- | --- |
| D02-H1 / D02-C1 not proved | **pass** | Return L74–78: *Still unproven* lists **D02-H1, D02-C1**; per-lab *Does not prove* lines (L39, L45, L59, L70) |
| Partial / fail / proxy | **pass** | Board + README + return use PARTIAL, FAIL, PROXY, MIXED; LI core §7 cards (e.g. LI-LAB-01 **PARTIAL**) |
| Clay center | **pass** | LI core L269, L296, L330, L354: *candidate address*, not proof; cites `CLAY-OF-EXPERIENCE-IMPROVED.md` |

### Nits (upstream docs; do not block labs tip)

| # | Path | Finding |
| --- | --- | --- |
| L-N1 | `team/SUB-PRIME-LABS-RETURN.md` L23, OP-LAB-6 L95 | Still describes workshop @ `a52b9b42` with **v17** label and **FOLD** — designer fixed at `1534052`; labs branch did not refresh cross-return text. |
| L-N2 | `labs/LAB-BOARD.md` | LI-LAB-01 row ties **D02-H1 (locate)** to the lab; honest in return body but table alone could be read as H1 evidence — keep *(locate / partial)* visible in board if Matthew wants zero ambiguity. |

**Not redo:** logs, ceilings, and LI core v1.2 §7 match the researcher’s honest framing.

---

## 3. Workstation core v3.0 (`3587315`)

**Verdict: pass with nits**

### Scope

Commit touches **3 paths** only:

- `docs/design/cores/workstation/Workstation Core Design.html`
- `docs/design/cores/workstation/README.md`
- `docs/design/cores/workstation/team/SUBPRIME-RETURN.md`

No edits to branch **wf**, `prima/build`, or v17 overview files on this tip.

### Required checks

| Check | Result | Proof |
| --- | --- | --- |
| §0 turn wf → ws | **pass** | HTML new §0: *TODAY · wf*, *ADDS · ws*, *SAME*, *STEPS · Turn*, *LAYERS · Draft 02*, *NAME · ws* |
| wstat open opinion only | **pass** | OP-WS-1 L51: Matthew **t867u** suggested **wstat** — recorded only; public name **ws** |
| wf unchanged (design) | **pass** | §0 *branch wf untouched*; OP-WS-2; SUBPRIME-RETURN *Not done: No wf rewrite* |
| v2.2 content kept | **pass** | Diff vs v2.2 tip `2e18dd4f`: prepends §0, extends opinions (OP-WS-1…3) and changelog; guided loop / WS-O1…WS-O8 body retained (WS-O6 wording updated, not removed) |
| Draft 02 proof ceiling | **pass** | §0 *not proved tonight*; C-WS-TURN-3; cites proof plan without claiming evidence |

### Nits

| # | Path | Finding |
| --- | --- | --- |
| WS-N1 | `Workstation Core Design.html` C-WS-TURN-1; `SUBPRIME-RETURN.md` read-only table | Still cites workshop-core-layered @ **`a52b9b42`** / v17 collision — correct *proposal-only* rule, but stale vs designer fix **`1534052`** (proposal-after-v16 + FOLD cleared). Update citation on a future wstat/docs pass only if Prima wants cross-SHAs aligned. |

**Not redo:** v3.0 delivers the ordered §0 turn and preserves v2.2 loop + demo beside wf.

---

## Summary verdicts

| # | Subject | Tip | Verdict |
| --- | --- | --- | --- |
| 1 | Designer W-F1…W-F3 | `1534052` | **pass** |
| 2 | Layered intelligence labs | `e0aa093` | **pass with nits** (L-N1, L-N2) |
| 3 | Workstation core v3.0 | `3587315` | **pass with nits** (WS-N1) |

---

Model: Cursor (checker)
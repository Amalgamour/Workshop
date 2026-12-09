# REVIEW-10 — Stage 6 batch 3 (`c75e1138`)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `c75e11386eadbb8f12730a2072046832abaae5ea`.  
Prior: `REVIEW-9.md` @ `8b586356` · `REVIEW-8.md` @ `5474df54`.  
Date: 2026-12-09.

---

## Summary

**Batch 3** closes **REVIEW-8/9 carryover**: **Menus** and **Copy Check** seat **R35** as **Decided** with **verbatim** Matthew quotes; **Elevation Desk v3** aligns **example A** (copy-check partial, **R35**), **example B** (**B9** / **K10** proposal), header, note, and table. **Depth pass** upgrades all seven batch-2 tool pages + **Stage 6 Labs v2** toward **Stage 6 batch 1** bar (steps, connect, extra screens/tables).

**Prima answers S6-A10, S6-A11, S6-A12** are indexed and on-page.

**Stage 6 framing:** **Complete enough to open Stage 7 design** (Overview **v3** pointer to **QD56** + **QD06**). Remaining work is **seating / passes** (**S6-A2**), open **K10** / **Q8**, and implementation — not missing core pages or roadmap built coverage.

---

## 1 · REVIEW-8 / REVIEW-9 carryover

| Item | Status | Evidence |
|------|--------|----------|
| **Menus** R35 item **2** Decided, verbatim | **done** | `Menus` v2 **Decided** card **R35 · 2** — inner quote matches `DIRECTOR-RULINGS.md` R35 item 2 (Matthew, t197u). |
| **Menus** **R35 note** Decided, verbatim | **done** | Same page **R35 note** card — Director’s words match R35 note (Jim / keyword → menus). *Not* confused with **S6-D4** unlock cite in the next card. |
| **Copy Check** R35 item **1** Decided, verbatim | **done** | `Copy Check` v2 **Decided** **R35 · 1** — inner quote matches R35 item 1; **Q8** remains **warn** only. |
| **Elevation** A/B labeling | **done** | v3 **On screen**: `# A — copy-check partial overlap (R35 ruled path)`; `# B — title mismatch on write (B9 example, K10-listed, proposal)`; table row **copy_check** = **Ruled (R35)**; **title_mismatch** = *proposal* (K10). |

Prima’s comparison with `DIRECTOR-RULINGS.md` **confirmed** by checker on inner quote strings.

---

## 2 · Prima batch 3 answers

| Answer | Status | Evidence |
|--------|--------|----------|
| **S6-A10** journal dial, no default | **done** | `STAGE6-ASSUMPTIONS.md`; Journal v2 dial note *no default marked* + **Answered** S6-A10. |
| **S6-A11** messages = face 09; export includes | **done** | Assumptions; Book Export v2 §1 + **Decided** S6-A11; export walk includes face 09 rows. |
| **S6-A12** Stage 7 pointer only | **done** | Assumptions; Overview **v3** **Related** — **QD56** + **QD06**, not Stage 6 scope. |

---

## 3 · Depth (batch 2 cores after batch 3)

Scale: **fits** ≈ batch 1 tools; **thin** = one diagram + one screen only.

| Page | Was (REVIEW-9) | Now | Notes |
|------|----------------|-----|-------|
| **Journal and Day View** | thin → fits | **fits** | Journal fields table; numbered steps; Stage 4 **K1** connect; dial **S6-A10**; day-view screen. |
| **WF Inside Compute** | thin | **fits** | Command table; worker/API; connect T8/T9; merge/bench screens. |
| **Preflight** | thin | **fits** | Spec checklist; **boot vs T8 vs gate** table (REVIEW-9 gap); R37.7 tie-in. |
| **Retire and Promote** | thin | **fits** | Link rules; promote/retire screens; copy-check re-run noted. |
| **Book Export** | thin | **fits** | S6-A11; numbered steps; **import queue-only** screen (REVIEW-9 gap). |
| **Handbacks** | thin → fits | **fits** | Steps + worked **R35-path** JSON refusal. |
| **Stage 6 Labs** | fits | **fits+** | N0→N7→N4 chain; lab A/B/C; worked preflight lab screen. |

Batch 1 cores (T3/T6/T7) unchanged depth from batch 1 — still **fits**.

---

## 4 · ROADMAP / fourteen cores

Overview **v3** + `STAGE6-CORE-LIST.md`: all Stage 6 **built** items still covered. **STAGE-PAGE-SPACES** 5000–5999 unchanged. No new compliance regressions on **NN01** Stage 6 unlock cite.

---

## 5 · Compliance (14 HTML cores)

| Check | Result |
|-------|--------|
| Matthew quotes verbatim (seated R35, S6-D1, S6-D2/4 plan) | **pass** |
| No overrides | **pass** |
| Proposals / assumptions marked | **pass** — K3/K10/Q8/C19/B12 warn; S6-A* answered/done cards |
| Unlock right stage | **pass** — S6-D4 Stage 6 only |
| Dark `rgb(18,22,20)` | **pass** |
| Flow labels ≥ 12.5px | **pass** |
| `aria-label` on flow SVGs | **pass** |
| Lines crossing box interiors | **pass** |

**Render:** `/opt/cursor/artifacts/stage6-b3-screens/`.

**Process:** No `REVIEW-*.md` on design branch — **good**.

---

## 6 · Stage 7 readiness

| Criterion | Verdict |
|-----------|---------|
| All roadmap **built** tools have a core page | **yes** (14) |
| Matthew carryover (R35 menus/copy, elevation examples) | **closed** |
| Tool depth sufficient for Matthew-oriented review | **yes** at design-framing level; **K10** still blocks *law* on non–copy-check elevation |
| Forward boundary documented | **yes** — **S6-A12** / Overview v3 |
| Blocking before Stage 7 **design** starts | **no** — start Stage 7 Overview / app thousand |

**Caveats (not blockers for Stage 7 design):** passes parked (**S6-A2**); seating; **Q8** face 09 on copy-check fires; full **K10** answer.

---

## 7 · Questions for Prima

| # | Topic |
|---|--------|
| 1 | Open Stage 7 core list HTML in same pass as Overview, or Overview-only first? |
| 2 | Any Stage 6 page still needing a **second screen** before Matthew read (optional polish)? |

---

Model: Cursor (checker)
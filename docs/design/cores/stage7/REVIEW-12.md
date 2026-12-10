# REVIEW-12 — Stage 7 batch 2 (`d17e46b7`)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `d17e46b75ffc750ff6515d28250efae0beae03e2`.  
Prior: `REVIEW-11.md` @ `352d0d79`.  
Date: 2026-12-09.

---

## Summary

**Batch 2** deepens **Status Strip**, **Question Inbox**, and **Work Board** (REVIEW-11 gaps **closed**); adds **Body-shop Portal**, **Workshop on Matthew's Machine**, and **Stage 7 Labs** (ten HTML cores total). **S7-A6–A9** indexed and on-page.

**Depth:** Batch-1 app trio now **fits** for Matthew framing. **Portal** and **Workshop on Matthew's Machine** are **thin** (Prima confirmed) — one figure or steps + one screen; **Labs** ≈ **fits** (Stage 6 labs pattern).

**Quotes / U7:** **t259u 2.5** verbatim in HTML source; **t212u** on Workshop core with **Request (not ruling)**; **U7** only as **roadmap later note / proposal**, not Matthew law.

**Stage 7 framing:** **Complete enough to start Stage 8 design** (whole-Workshop thousand). Remaining: **QD56**, **QD06** detail, Matthew screen review, **S7-A2** parked passes — same class as Stage 6→7 handoff.

---

## 1 · REVIEW-11 carryover

| REVIEW-11 gap | Status | Evidence |
|---------------|--------|----------|
| Status Strip depth (fields, drill-down, second screen) | **done** | v2: strip field table, reader-app screen with panes, S7-D4 tie-in |
| Question Inbox sources + answer booking | **done** | v2: source list (K4, observer, T7, grant); `POST /inbox.answer` screen |
| Work Board book vs pass + refused drag | **done** | v2: two-board prose, book/pass screen, 403 handback; **U4** proposal labeled |
| Portal / body-shop framing | **done** | New **Body-shop Portal** core |
| t212u home page | **done** | **Workshop on Matthew's Machine** (Work Board connect only cites request) |

---

## 2 · Prima answers (batch 2)

| Answer | Status | Evidence |
|--------|--------|----------|
| **S7-A6** day view + message log **pointers**; reader **displays** only | **done** | Overview v2 §3; Status Strip §4 links; STAGE7-CORE-LIST |
| **S7-A7** **QD06** order strip → inbox → board | **done** | Assumptions; Overview; Status Strip **Answered**; inbox/board titleblocks |
| **S7-A8** **R2 / WF-T3** prose only, no N4/N7 passes | **done** | Overview v2 **Answered**; Labs connect; Work Board connect |
| **S7-A9** labs strip / inbox / portal drag | **done** | Stage 7 Labs cards A/B/C |

---

## 3 · Per-page depth (Matthew)

| Page | Was (REVIEW-11) | Now | Notes |
|------|-----------------|-----|-------|
| **Stage 7 Overview** | fits | **fits+** | v2: S7-A6–A8, batch-2 core list, reader section |
| **Status Strip** | thin | **fits** | Fields table + reader shell screen + t259u |
| **Question Inbox** | thin | **fits** | Sources + answer notify screen |
| **Work Board** | thin | **fits** | Dual boards + refused drag; portal link |
| **Body-shop Portal** | — | **thin** | U7 steps + assign/refuse screens **good**; missing login/grant screen, QD56 wiring diagram |
| **Workshop on Matthew's Machine** | — | **thin** | t212u quotes (2 blocks); minimal local shell screen; agents.md noted open |
| **Stage 7 Labs** | — | **fits** | N7 band + A/B/C + lab C screen |
| **NN00 / NN01 / Band Open** | fits | **fits** | unchanged batch 1 |

Prima: three app pages **better**; portal + local machine **thin** — **confirmed**.

---

## 4 · Quotes and U7 labeling

| Item | Verdict |
|------|---------|
| **t259u 2.5** | HTML **byte-matches** `DIRECTOR-WORDS-t259u.md` (incl. double spaces in source). Render collapse → still **verbatim** per REVIEW-11 policy. |
| **t212u** | **Workshop** core: h4 **Request (not ruling)**; two quote blocks match source lines; lead cites **request, not ruling**. Work Board no longer seats t212u as law — **good**. Second card `pa` could repeat “request” (optional polish). |
| **U7 portal** | Lead + §1: **ROADMAP U7 later note**; **Body-shop Portal** **U7 warn**: “Roadmap later note … not seated as Matthew ruling”; Overview figcaption **later note**. **Not** overridden as Decided Matthew — **pass**. |

---

## 5 · ROADMAP Stage 7 coverage (batch 2)

| Built item | Where |
|------------|--------|
| status strip (t259u 2.5) | Status Strip v2 |
| question inbox | Question Inbox v2 |
| day view | Pointer → Stage 6 T9 (**S7-A6**) |
| bots' message log | Pointer → Stage 5 (**S7-A6**) |
| work board | Work Board v2 |
| kernel R2 / WF-T3 | Overview prose (**S7-A8**) |
| Workshop t212u | Workshop on Matthew's Machine |
| U7 portal | Body-shop Portal + board connect |

**STAGE-PAGE-SPACES** `6000–6999` unchanged **good**.

---

## 6 · Compliance (10 HTML cores)

| Check | Result |
|-------|--------|
| Matthew quotes verbatim / request labeled | **pass** |
| No overrides | **pass** |
| Proposals / assumptions | **pass** — U7, QD06, QD56, U4, S7-A*, parked S7-A2 |
| Unlock right stage | **pass** — **S7-D4** Stage 7 |
| Dark / 12.5px / aria-label | **pass** |
| Lines crossing boxes | **pass** |

**Render:** `/opt/cursor/artifacts/stage7-b2-screens/`.

**Process:** No `REVIEW-*.md` on design branch — **good**.

---

## 7 · Stage 8 readiness

| Criterion | Verdict |
|-----------|---------|
| Stage 7 roadmap **built** items have a core or explicit pointer | **yes** |
| App + portal + local shell + labs framed | **yes** (10 pages) |
| REVIEW-11 depth carryover | **closed** |
| Forward needs documented | **QD56**, **QD06**, Matthew screens |
| Block Stage 8 **design** kickoff | **no** |

**Caveats:** Seat/unpark still blocked on **S7-A2**; portal/local cores may need a **batch 3 depth** pass before Matthew reads **QD06** screens.

---

## 8 · Questions for Prima

| # | Topic |
|---|--------|
| 1 | Batch 3 depth on **Portal** + **Workshop on Matthew's Machine** before Stage 8 Overview? |
| 2 | Restore Overview **U7 warn** card or keep U7 only on Portal core? |

---

Model: Cursor (checker)
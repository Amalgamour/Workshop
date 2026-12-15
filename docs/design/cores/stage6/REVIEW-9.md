# REVIEW-9 — Stage 6 batch 2 (`1ab4fa1d`)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `1ab4fa1db9482a36c5275bb4c24d9fe1b84b12ad`.  
Prior: `REVIEW-8.md` @ `5474df54` (on review branch; designer noted it was missing at batch 2 commit time).  
Date: 2026-12-09.

---

## Summary

**Batch 2** adds seven cores (T9, WF in compute, T8, T12, T11, B12, Stage 6 Labs), extends **Overview v2**, and **Elevation Desk v2** (K10 example table). **Prima answers S6-A6, S6-A7, S6-A8** are on assumptions and the right pages. **S5-A5** on Stage 5 Labs is **fixed**.

**Depth:** Batch 2 tool pages are **thin** — closer to **Stage 5 batch 1** than **Stage 6 batch 1**: typically §1 lead, one small figure, one screen; **Journal and Day View** and **Handbacks** are slightly richer; **Book Export**, **Retire and Promote**, **Preflight** are the shallowest.

**REVIEW-8 carryover (unchanged on design):** **Menus** still has no verbatim **R35 item 2** / **R35 note**; **Copy Check** still puts **R35** in a **warn** card; **Elevation** v2 adds K10 table and prose but the **On screen** block still labels **title_mismatch** while the route note says **copy-check overlap (R35)** — **confusing**.

Fourteen Stage 6 cores total; roadmap built list on Overview **v2** matches Stage 6 built line.

---

## 1 · Stage 5 fix (REVIEW-7/8)

| Item | Status | Evidence |
|------|--------|----------|
| **S5-A5** Labs Decided | **done** | `Stage 5 Labs` v3: grant refuse / chain replay / deliver round-trip — no power-cut line. |

---

## 2 · Prima batch 2 answers (Stage 6)

| Answer | Status | Evidence |
|--------|--------|----------|
| **S6-A6** day view = all booked that day, projection only | **done** | `STAGE6-ASSUMPTIONS.md`; Journal §1–2 + **Answered** S6-A6; screen lists write/message/copy_chk/elevation/journal rows; cites **S5-A6**. |
| **S6-A7** WF inside compute ≠ T8 preflight | **done** | Assumptions; **WF Inside Compute** §1 + **Answered** S6-A7; **Preflight** §1 cites split. |
| **S6-A8** K10 example table = proposal | **done** | Elevation **§4** table; rows marked *proposal* vs **Ruled (R35)**; **K10 warn** “waiting for Matthew”; S6-A8 in assumptions. |

---

## 3 · REVIEW-8 carryover

| Item | Status | Evidence |
|------|--------|----------|
| Menus verbatim **R35 item 2** + **R35 note** | **not done** | `Menus` Decided still **S6-D4** partial unlock only; no Matthew quote cards. |
| Copy Check **R35** in **warn** | **not done** | `Copy Check` unchanged warn card “R35 Copy check ruling”. |
| Elevation example labeling | **partly** | v2 §1 separates R35 (copy check) vs K10; **§4** table **good**. **On screen** header *title mismatch (B9)* vs dim *(copy-check overlap — R35)* — **inconsistent**; table says title_mismatch is **K10 proposal**, not R35 path. |

Designer note in `QUESTIONS-FOR-PRIMA.md`: REVIEW-8 not on review branch at batch 2 commit — explains unchanged Menus/Copy Check.

---

## 4 · Stage 6 batch 2 vs ROADMAP / spec

| Built (roadmap) | Core | On page? |
|---------------|------|----------|
| journal and day view (T9) | Journal and Day View | **yes** — best batch-2 depth |
| WF in compute (t268u:5) | WF Inside Compute | **yes** — S6-D1 verbatim |
| preflight (T8) | Preflight | **yes** — thin |
| retire and promote (T12) | Retire and Promote | **yes** — thin |
| book export (T11) | Book Export | **yes** — thin |
| handbacks (B12) | Handbacks | **yes** — JSON screen helps |
| (labs framing) | Stage 6 Labs | **yes** — S6-A9, T6/T7/T8 cards |

**Not duplicated as mistake:** batch 1 tools remain (T3/T6/T7). **STAGE-PAGE-SPACES** 5000–5999 — Overview + NN00 unchanged **good**.

**K7 / B14** on T9 — **warn** proposals **good**. **C19** on T12 — **warn** **good**.

---

## 5 · Depth for Matthew

Scale: **fits** ≈ batch 1 tools (steps + connect + worked example); **thin** ≈ Stage 5 batch 1 (one diagram + one screen).

| Page | Verdict | What is missing (for Matthew) |
|------|---------|--------------------------------|
| **Journal and Day View (T9)** | **thin → fits** | S6-A6 prose + row types + multi-event screen **good**; missing journal vs page-log authority split (Stage 4 Journal K1), rebuild algorithm one-liner, link to inbox projection (Stage 5). |
| **WF Inside Compute** | **thin** | S6-A7 split clear; missing enumerated wf subcommands that move in-core, relation to Stage 1 halted/merge/bench goals in one worked merge example. |
| **Preflight (T8)** | **thin** | Four-step diagram + preflight screen **OK**; missing contrast table boot vs T8 vs tool-run; R37 item 7 quote optional. |
| **Retire and Promote (T12)** | **thin** | Retire/promote diagram + one screen; missing promote copy both-way face 08 walkthrough, copy-check re-run on promote (spec). |
| **Book Export (T11)** | **thin** | Export path clear; missing queue-only import path screen, R26 cross-link to Small Files. |
| **Handbacks (B12)** | **thin → fits** | JSON handback example **strong**; missing tie to every tool (T6 refuse already similar). |
| **Stage 6 Labs** | **fits** | 5000/5400/5701 band; T6/T7/T8 labs — matches S6-A9. |
| **Elevation Desk v2** | **fits** (batch 1 + table) | K10 table **good**; fix screen example (§3). |
| **Overview v2** | **fits** | Full stack prose + fourteen-core list in figcaption. |

**Prima’s read confirmed:** seven **new** pages skew **thin** except T9 / Handbacks partial exceptions.

---

## 6 · R35 / K3 / K10 (batch 1 + v2)

| Check | Verdict |
|-------|---------|
| R35 not stretched as universal model-settle law | **good** — Elevation §1 + K10 table; copy_check row **Ruled (R35)** only. |
| K3 menu-on-deep-link not seated as Matthew | **good** — Menus **K3 warn** unchanged. |
| K10 table not seated | **good** — S6-A8 + warn card. |
| Menus Matthew general-query / long-page quotes | **gap** — unchanged from REVIEW-8. |

---

## 7 · Compliance (14 pages)

| Check | Result |
|-------|--------|
| Matthew quotes | **S6-D1 t268u:5 verbatim** on Overview + WF. **R35** not quoted on Menus/Copy Check. |
| No overrides | **pass** |
| Proposals / assumptions | **pass** — S6-A6–A9; S5-A6 carried on T9. |
| Unlock right stage | **pass** — S6-D4 Stage 6 only. |
| Dark / 12.5px / aria-label | **pass** (Playwright, 14 pages). |
| Markup | **pass** |

**Render:** `/opt/cursor/artifacts/stage6-b2-screens/`.

**Process:** No `REVIEW-*.md` on design branch under `stage6/` — **good**.

---

## 8 · Recommended next pass (design)

1. **Menus / Copy Check:** REVIEW-8 verbatim R35 + Decided/warn split.  
2. **Elevation:** Second screen for **copy_check · partial overlap** (R35) or retitle B9 example; align header, dim, and table.  
3. **Batch 2 tools:** Stage 6 batch 1 depth pass — §2 numbered steps + connect + second screen on T8/T11/T12/WF.  
4. **Handoffs:** Point T9 journal lines to Stage 4 Journal K1/K2 when batch 2 seated.

---

## 9 · Questions for Prima

| # | Topic |
|---|--------|
| 1 | Prioritize **R35 quote cards** vs **batch 2 depth** in next HTML batch? |
| 2 | Accept **Elevation** dual worked examples (R35 copy vs B9/K10) on one page? |

---

Model: Cursor (checker)
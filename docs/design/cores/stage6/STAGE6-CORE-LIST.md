# Stage 6 core design list (draft)

Status: proposal, not seated.  
Branch: `cursor/stage2-cores-2026-12-09`.  
Updated: 2026-12-09 (batch 3).

Roadmap: **The tools** (`ROADMAP-2026-11-18.md` §3 Stage 6).  
Page space: **5000–5999** (`STAGE-PAGE-SPACES.md` §4).  
Assumptions: `STAGE6-ASSUMPTIONS.md`.

REVIEW markdown: **`cursor/stage2-cores-review-2026-12-09` only** — not on design branch.

---

## Spec / roadmap ids (needs)

| Id | Topic | Primary source |
|----|--------|----------------|
| **K10** | Which cases a model may settle | `CORE-AND-TOOLS-SPEC.md` §K10 — **waiting for Matthew** (example table on Elevation Desk only) |
| **K6** | Elevated case when nobody available | §K6 |
| **K3** | Menu first even on deep link | §K3 |
| **K12** | Face 03 menu stored vs projected | §K12 |
| **K7** | Tool version on every journal run | §K7 |

| Tool / build | Id | Core page |
|--------------|-----|-----------|
| Elevation desk | **T7** | Elevation Desk |
| Menus | **T3** | Menus |
| Copy check | **T6** | Copy Check |
| WF in compute | **t268u:5** | WF Inside Compute |
| Preflight | **T8** | Preflight |
| Journal & day view | **T9** | Journal and Day View |
| Book export | **T11** | Book Export |
| Retire & promote | **T12** | Retire and Promote |
| Handbacks | **B12** | Handbacks |

**Ruled (not K10):** copy-check elevation order — **R35**.

---

## Core pages (read order)

| # | Core page | Built item |
|---|-----------|------------|
| 1 | [Stage 6 Overview Core Design.html](Stage%206%20Overview%20Core%20Design.html) | Thousand + t268u · **v3** Stage 7 pointer |
| 2 | [Menus Core Design.html](Menus%20Core%20Design.html) | T3 |
| 3 | [Copy Check Core Design.html](Copy%20Check%20Core%20Design.html) | T6 |
| 4 | [Elevation Desk Core Design.html](Elevation%20Desk%20Core%20Design.html) | T7 · K10 example |
| 5 | [WF Inside Compute Core Design.html](WF%20Inside%20Compute%20Core%20Design.html) | WF + wf bench |
| 6 | [Preflight Core Design.html](Preflight%20Core%20Design.html) | T8 |
| 7 | [Journal and Day View Core Design.html](Journal%20and%20Day%20View%20Core%20Design.html) | T9 · S5-A6 |
| 8 | [Retire and Promote Core Design.html](Retire%20and%20Promote%20Core%20Design.html) | T12 |
| 9 | [Book Export Core Design.html](Book%20Export%20Core%20Design.html) | T11 |
| 10 | [Handbacks Core Design.html](Handbacks%20Core%20Design.html) | B12 |
| 11 | [NN00 Register Core Design.html](NN00%20Register%20Core%20Design.html) | 5000 / 5400 / 5700 |
| 12 | [NN01 Master Core Design.html](NN01%20Master%20Core%20Design.html) | 5001 / 5401 / 5701 |
| 13 | [Band Open Core Design.html](Band%20Open%20Core%20Design.html) | N0 **5000** first |
| 14 | [Stage 6 Labs Core Design.html](Stage%206%20Labs%20Core%20Design.html) | N7 `5700–5799` |

---

## Left out

| Topic | Why |
|-------|-----|
| Seated pass bodies | Stage 6 `05.NN` parked (S6-A2) |
| K10 seated case table | Waiting for Matthew (S6-A8) |
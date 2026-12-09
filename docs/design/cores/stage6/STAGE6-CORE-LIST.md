# Stage 6 core design list (draft)

Status: proposal, not seated.  
Branch: `cursor/stage2-cores-2026-12-09`.  
Updated: 2026-12-09 (batch 1).

Roadmap: **The tools** (`ROADMAP-2026-11-18.md` §3 Stage 6).  
Page space: **5000–5999** (`STAGE-PAGE-SPACES.md` §4).  
Assumptions: `STAGE6-ASSUMPTIONS.md`.

---

## Spec / roadmap ids (needs)

| Id | Topic | Primary source |
|----|--------|----------------|
| **K10** | Which cases a model may settle | `CORE-AND-TOOLS-SPEC.md` §K10 |
| **K6** | Elevated case when nobody available | §K6 |
| **K3** | Menu first even on deep link | §K3 |
| **K12** | Face 03 menu stored vs projected | §K12 |
| **K7** | Tool version on every journal run | §K7 |

| Tool | Id | Batch |
|------|-----|-------|
| Elevation desk | **T7** | 1 |
| Menus | **T3** | 1 |
| Copy check | **T6** | 1 |
| Journal & day view | **T9** | 2 (cite **S5-A6**) |
| Preflight | **T8** | 2 |
| Retire & promote | **T12** | 2 |
| Book export | **T11** | 2 |
| Handbacks | **B12** | 2 |

---

## Core pages (read order)

| # | Core page | Built item | Source |
|---|-----------|------------|--------|
| 1 | [Stage 6 Overview Core Design.html](Stage%206%20Overview%20Core%20Design.html) | Thousand + t268u | ROADMAP §3 |
| 2 | [Elevation Desk Core Design.html](Elevation%20Desk%20Core%20Design.html) | T7 | ROADMAP built |
| 3 | [Menus Core Design.html](Menus%20Core%20Design.html) | T3 | ROADMAP built; R35 |
| 4 | [Copy Check Core Design.html](Copy%20Check%20Core%20Design.html) | T6 | ROADMAP built; R35 |
| 5 | [NN00 Register Core Design.html](NN00%20Register%20Core%20Design.html) | 5000 / 5400 / 5700 | §4 |
| 6 | [NN01 Master Core Design.html](NN01%20Master%20Core%20Design.html) | 5001 / 5401 / 5701 | §4 |
| 7 | [Band Open Core Design.html](Band%20Open%20Core%20Design.html) | N0 **5000** first | S6-A1 |

---

## Left out (batch 2)

| Topic | Why |
|-------|-----|
| T9 journal / day view | Batch 2; views cite **S5-A6** |
| T8, T12, T11, B12 | Batch 2 |
| Seated pass bodies | Stage 6 `05.NN` parked (S6-A2) |

REVIEW markdown lives on `cursor/stage2-cores-review-2026-12-09` only.
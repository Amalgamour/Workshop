# Stage 4 core design list (draft)

Status: proposal, not seated.  
Branch: `cursor/stage2-cores-2026-12-09`.  
Updated: 2026-12-09 (batch 2).

Roadmap: **Safe storage** (`ROADMAP-2026-11-18.md` §3).  
Page space: **3000–3999** (`STAGE-PAGE-SPACES.md` §4 table).  
Assumptions: `STAGE4-ASSUMPTIONS.md`.

---

## Spec ids (where they live)

| Id | Topic | Primary source |
|----|--------|----------------|
| **R26** | Small files stored; book export | `docs/spec/DIRECTOR-RULINGS.md` |
| **R27** | Face 04 human-readable; other faces code | `docs/spec/DIRECTOR-RULINGS.md` |
| **R36** | Face 00 locked vs open fields | `docs/spec/DIRECTOR-RULINGS.md` |
| **B5** | Page index (signposts) + chain hash | `docs/design/CORE-AND-TOOLS-SPEC.md` §B5 |
| **B6** | Five-step write + commit + recovery | `docs/design/CORE-AND-TOOLS-SPEC.md` §B6 |
| **K1** | Journal location | `docs/design/CORE-AND-TOOLS-SPEC.md` §K1 (proposal on Journal core) |
| **K2** | Journal min floor | `docs/design/CORE-AND-TOOLS-SPEC.md` §K2 (proposal on Journal core) |
| **K5** | Start-up check vs reads/writes | `docs/design/CORE-AND-TOOLS-SPEC.md` §K5 |
| **C28** | Locked vs open field list on face 00 | `docs/design/CORE-AND-TOOLS-SPEC.md` §B7 / C28 (proposal on Locked Face 00) |

---

## Core pages (read order)

| # | Core page | Built item | Source |
|---|-----------|------------|--------|
| 1 | [Stage 4 Overview Core Design.html](Stage%204%20Overview%20Core%20Design.html) | Thousand + roadmap strip + stack | §4; ROADMAP Stage 4 |
| 2 | [Small Files Core Design.html](Small%20Files%20Core%20Design.html) | R26, R27 | DIRECTOR-RULINGS |
| 3 | [Five-Step Write Core Design.html](Five%20Step%20Write%20Core%20Design.html) | B6 | CORE-AND-TOOLS-SPEC §B6; R37 |
| 4 | [Recovery and Power-Cut Test Core Design.html](Recovery%20and%20Power-Cut%20Test%20Core%20Design.html) | Recovery + power-cut | §B6; ROADMAP (S4-D8) |
| 5 | [Page Index and Chain Hash Core Design.html](Page%20Index%20and%20Chain%20Hash%20Core%20Design.html) | B5 | CORE-AND-TOOLS-SPEC §B5; R32 |
| 6 | [Locked Face 00 Core Design.html](Locked%20Face%2000%20Core%20Design.html) | R36; C28 proposal | DIRECTOR-RULINGS; spec C28 |
| 7 | [Start-up Check Core Design.html](Start-up%20Check%20Core%20Design.html) | K5 | CORE-AND-TOOLS-SPEC §K5 |
| 8 | [Journal Core Design.html](Journal%20Core%20Design.html) | K1, K2 | CORE-AND-TOOLS-SPEC §K1 §K2 |
| 9 | [NN00 Register Core Design.html](NN00%20Register%20Core%20Design.html) | 3000 / 3400 / 3700 | §4; Note 1–2 |
| 10 | [NN01 Master Core Design.html](NN01%20Master%20Core%20Design.html) | 3001 / 3401 / 3701 | §4 |
| 11 | [Band Open Core Design.html](Band%20Open%20Core%20Design.html) | N0 **3000** first | S4-A1 |
| 12 | [Stage 4 Labs Core Design.html](Stage%204%20Labs%20Core%20Design.html) | N7 `3700–3799` | S4-A8 |

---

## Left out

| Topic | Why |
|-------|-----|
| Seated pass bodies | Stage 4 `05.NN` parked (S4-A2) |
| Full B6 crash table in spec prose | Summarized on Recovery core; spec holds detail |
| K4 / K9 / other open spec questions | Named on Five-Step or Recovery as proposal cards only |
# Stage 5 core design list (draft)

Status: proposal, not seated.  
Branch: `cursor/stage2-cores-2026-12-09`.  
Updated: 2026-12-09 (batch 2 + Prima answers S5-A8/A9).

Roadmap: **Talk through the compute** (`ROADMAP-2026-11-18.md` §3 Stage 5).  
Page space: **4000–4999** (`STAGE-PAGE-SPACES.md` §4).  
Assumptions: `STAGE5-ASSUMPTIONS.md`.

---

## Spec / roadmap ids

| Id | Topic | Primary source |
|----|--------|----------------|
| **K14** | Relayed instruction recorded verbatim | `CORE-AND-TOOLS-SPEC.md` §K14 |
| **Ax.1** | Grants for messaging (authority granted) | `docs/spec/Axioms.md` 1 |
| **QD56** | HTTP one way in (framing; detail Stage 7) | `WORKING-PATH-QD53-QD57.md` D426 |
| **S5-P1** | Pass messages on page log | ROADMAP Stage 5 built (Prima proposal) |
| **S5-A6** | Page log authoritative; inbox projects | Assumptions; Message/Pass/Bots cores |
| **S5-A7** | Grant storage TBD | Who May Message |

---

## Core pages (read order)

| # | Core page | Built item | Source |
|---|-----------|------------|--------|
| 1 | [Stage 5 Overview Core Design.html](Stage%205%20Overview%20Core%20Design.html) | Thousand + Matthew t288u | ROADMAP §3 |
| 2 | [Message as Log Entry Core Design.html](Message%20as%20Log%20Entry%20Core%20Design.html) | Chained log line | ROADMAP built |
| 3 | [Pass Messages on Page Log Core Design.html](Pass%20Messages%20on%20Page%20Log%20Core%20Design.html) | S5-P1 proposal | ROADMAP Prima proposal |
| 4 | [Who May Message Whom Core Design.html](Who%20May%20Message%20Whom%20Core%20Design.html) | Grants | ROADMAP needs; Ax.1 |
| 5 | [Bots Read from Compute Core Design.html](Bots%20Read%20from%20Compute%20Core%20Design.html) | No peer reads | ROADMAP built |
| 6 | [NN00 Register Core Design.html](NN00%20Register%20Core%20Design.html) | 4000 / 4400 / 4700 | §4 |
| 7 | [NN01 Master Core Design.html](NN01%20Master%20Core%20Design.html) | 4001 / 4401 / 4701 | §4 |
| 8 | [Band Open Core Design.html](Band%20Open%20Core%20Design.html) | N0 **4000** first | S5-A1 |
| 9 | [Stage 5 Labs Core Design.html](Stage%205%20Labs%20Core%20Design.html) | N7 `4700–4799` | S5-A5 |

---

## Left out

| Topic | Why |
|-------|-----|
| Seated pass bodies | Stage 5 `05.NN` parked (S5-A2) |
| Message/grant on-disk file split | Framing only until seated |
| Journal on-disk path (Stage 4 K1) | Stay abstract (Prima 2026-12-09) |
| MCP adapter build | QD56 — Stage 7 apps scope |
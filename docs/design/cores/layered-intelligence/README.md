# Layered intelligence core (Workshop-wide levels design)

Design only. Matthew t858u–t861u. Extends the current [Workstation Core Design](../workstation/Workstation%20Core%20Design.html) (combined **v3.2**, official · seated 2026-12-23) loop without settling **WS-O1…WS-O8**.

**Version:** combined **v2.1**, official · seated on `prima/build` 2026-12-23 after Checker **PASS** ([check report](https://github.com/Amalgamour/Workshop/blob/7a72da5becc91e2e8e45af274b646e3aa00839c2/jobs/2026-12-23-li-combine/CHECK-REPORT.md)) against both parents: job v2 @ `792daf2b` and seated v1.3 @ `9c56d30d`. Earlier: v1.2 (Draft 02 proof + labs — t864u/t867u).

Main drawing: [Layered Intelligence Core Design.html](./Layered%20Intelligence%20Core%20Design.html) (v2.1)

Earlier versions, kept byte-preserved: [v1.3](../archive/layered-intelligence/Layered%20Intelligence%20Core%20Design%20-%20v1.3.html) · [v1.2](../archive/layered-intelligence/Layered%20Intelligence%20Core%20Design%20-%20v1.2.html)

Supplements: Parent A Supplement 01 (consumed into job v2) and Supplement 02 (advisory backlog) stay at `jobs/2026-12-16-li-update/` on `work/cursor` @ `792daf2b`; they are not beside this design on `prima/build`.

Clay of experience folder (copied from `prima/recovery` to `prima/build`, Matthew approved 2026-12-23): [docs/design/layered-intelligence/](../../layered-intelligence/)

Clay concept (Matthew center): [CLAY-OF-EXPERIENCE-IMPROVED.md](../../layered-intelligence/CLAY-OF-EXPERIENCE-IMPROVED.md)

Draft 02 paper (do not edit): `research/reference` @ `44310f4f` — `research/Workshop/Clay-of-Experience-and-Layered-Intelligence-02-2026-12-10.theory.paper.md`

Proof plan: [CLAY-DRAFT-02-PROOF-PLAN.md](../../layered-intelligence/CLAY-DRAFT-02-PROOF-PLAN.md)

**Lab board:** [labs/LAB-BOARD.md](../../layered-intelligence/labs/LAB-BOARD.md) · logs: [labs/results/](../../layered-intelligence/labs/results/)

Older research mirror (do not edit): `research/reference` @ `719aa97`, folder `research/`.

## Five levels in ws

Seated scale in v2.1 (§0, LI-P1): Director `L0`–`L4`, no hyphen, no `L5`. **Level 0 (the Director) holds authority and responsibility (accountability) for outcomes.** The right column keeps the v1.2 README rows (legacy paper `L1`–`L5` labels).

| Level (seated L0–L4) | Role | Paper (Draft 01) label · v1.2 README role |
| --- | --- | --- |
| L0 Person · Director | Purpose, grant, override, promotion judgment, goal change | L5 Person · Clay / recognition; config; confirm; grant; override; goal change |
| L1 LLM | Larger language model: exploration, tradeoffs, interpretation, evidence in grant; intelligent curation at stage closeout | L4 Larger AI · Builder: whys, work, evidence in grant |
| L2 Refined deterministic compute | Clerk validation; Workstation procedures: scan, guide, template walk, session, outbox | L3 Refined compute · ws guide: view, sign-in shell, hand, session, file |
| L3 SLM | Specialized language model: SeqAddr search (example), guardian shape checks, or assistant to L2; read-only for search twin | L2 SeqAddr search · Find pack, links, rulings; read-only packet |
| L4 Basic compute | Hashes, compares, records events | L1 Basic compute · Hashes, JSON scan, log lines, field fill |

## Search + guardian twins

| Twin | Question | In ws |
| --- | --- | --- |
| Search (L3 SLM; was L2) | Where does this belong? | Before hand; `.ws/search-packet.json` when seated |
| Guardian (L3 SLM; was L1/L3) | Does shape/law pass? | Before hand; not creative grading |

Clay recognition = **candidate address** → packet flags; not verified SeqAddr (LI-O7).

## OPINION NEEDED (LI-O)

| ID | Assumption |
| --- | --- |
| LI-O1 | Degraded L3: folder-view until search model (v1.2 README: “Degraded L2”) |
| LI-O2 | Guardian twin is L3 SLM plus L2 ws rules and L4 hash checks, in-process (v1.2 README: “Guardian in-process with ws rules”) |
| LI-O3 | Flexible level order; default Search→Guardian→hand |
| LI-O4 | Classical Study Desk out of builder ws |
| LI-O5 | Promotion off interactive ws loop |
| LI-O6 | HALT_* naming fork vs t813u |
| LI-O7 | Clay→candidate address via packet flags (clay v2 folded) |

## Clay opinions (OP-CE) — not settled

See improved clay doc: **OP-CE-1…OP-CE-6**.

## Workstation OPINION marks

See workstation README (**WS-O1–WS-O8**). WS-O1–WS-O5, WS-O7 and WS-O8 stay open; **WS-O6** is settled in Workstation v3.2 (product is the `workstation` binary on branch `workstation`, M09).

## Conflicts recorded (not overridden)

| ID | Source | Note |
| --- | --- | --- |
| C-LI1 | Researcher | Five intelligence levels vs five SeqAddr levels |
| C-LI2 | Researcher | Axiom 3 three leads vs five layers |
| C-LI3 | Researcher | Clerk/Librarian vs seated wf compute |
| C-LI4 | Researcher | Punch / Stage 2 vs t849u ws |
| C-LI5 | Researcher | Guardian shape-only vs grading meaning |
| C-LI6 | Researcher | Governed-dance Lock vs Stage 2 lock-the-door |
| C-LI7 | Designer (was C-LI1) | HALT_* vs framing-first (WS-O4) |
| C-LI8 | Designer (was C-LI2) | WS-O2 / Stage 2 (no page edits) |

## Draft 02 proof hooks (from v1.2)

| Core part | Draft 02 | Lab |
| --- | --- | --- |
| L0 candidate address (LI-O7; was L5) | §1 recognition | LI-LAB-01 **partial** (walk pack; not proof) |
| L3 folder-view (LI-O1; was L2) | §3 locate | LI-LAB-01, LI-LAB-04b |
| L4 hash / kernel check (was L1) | §2 L1; §6 row 2 | LI-LAB-04, LI-LAB-04b |
| L2 session / return (was L3) | §3–§4 record | LI-LAB-02, LI-LAB-05 |
| Fractal field accept | §3 partial field | LI-LAB-03 **partial** (v2.1 §7; v1.2 README: “fail” today) |
| Promotion off ws (LI-O5) | §4 promote | LI-LAB-11 **not run** (no wf) |

Sub-prime return: [SUB-PRIME-LABS-RETURN.md](../../layered-intelligence/team/SUB-PRIME-LABS-RETURN.md)

No wf rename. Gemini advisory only (t861u).

Model: Cursor (researcher)

README updated 2026-12-23 by redraft for the seated combined v2.1 and the clay folder copy.


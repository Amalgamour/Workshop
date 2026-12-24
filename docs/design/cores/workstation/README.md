# Workstation core design

Combined **v3.2**, official · seated on `prima/build` 2026-12-23 after Checker **PASS** ([check report](https://github.com/Amalgamour/Workshop/blob/df87511c2907ee359dce0e0090a4c0a835ab0203/jobs/2026-12-23-ws-combine/CHECK-REPORT.md)) against both parents: merged draft 02 @ `3e31c717` and seated v3.1 @ `9c56d30d`. **workstation** is the product name; `ws` is the short command (M01/M02). It is an interactive guided TUI, not the PR #66 full-screen board (M06). Earlier: **v3.0** finished the **turn from wf → ws** as a design proposal (t867u / t849u), on top of the v2.2 guided loop.

Main drawing: [Workstation Core Design.html](./Workstation%20Core%20Design.html) (v3.2)

Earlier versions, kept byte-preserved: [v3.1](../archive/workstation/Workstation%20Core%20Design%20-%20v3.1.html) · [v3.0](../archive/workstation/Workstation%20Core%20Design%20-%20v3.0.html)

Layered intelligence beside it: [Layered Intelligence Core Design.html](../layered-intelligence/Layered%20Intelligence%20Core%20Design.html) (combined v2.1)

| File | Purpose |
| --- | --- |
| DEMO-NOTES.md | Demo vs design status |
| DEMO-TRANSCRIPT.txt | Practice loop |
| team/SUBPRIME-RETURN.md | This project return (t867u) |

## v3.2 (short)

| Topic | Seated v3.2 says |
| --- | --- |
| Name | **workstation** is the name; `ws` is the short command (M01/M02; OP-WS-1 settled) |
| Shape | Queue after sign-in; the whole pack is handed at once with an empty return built from that pack’s own items; the worker fills the return and the computer verifies it (M03–M05, M04, M07). Interactive guided plain-text TUI (M06) |
| Turn | §0b is the pre-gate Dec 10 turn design; §0a holds the Dec 15 conflict rulings and the Dec 16–21 gate book |
| Layers | `L0`–`L4` (Dec 16); aligns with Layered Intelligence core §0 |
| Product | `workstation` binary on branch `workstation` (M09; WS-O6 and OP-WS-2 settled) |

## v3.0 (short, earlier)

| Topic | Design now says |
| --- | --- |
| Name | Public design name stays **ws**; **wstat** is OP-WS-1 only (t867u) |
| Turn | §0: what wf does today, what ws adds, what stays, turn steps |
| Layers | Cites layered-intelligence core + Draft 02; station as meeting place |
| Product | Branch **wf** untouched until OP-WS-2 rebuild |

## OPINION NEEDED

### Keep (WS-O1…WS-O8)

v3.2 also carries WS-O9…WS-O16 (report and grammar assumptions); see the design.

| ID | Assumed |
| --- | --- |
| WS-O1 | No paste bypass; worker completes the fillable return (M05) (v3.0 README: “Job-by-job; no paste skip”) |
| WS-O2 | `.ws/sign-in.log`; no Stage 2 / 0427 edits |
| WS-O3 | Station metadata under `.ws/` |
| WS-O4 | Hash mismatch withholds pack locally |
| WS-O5 | Full pack in demo; 40k split later |
| WS-O6 | **Settled** (M09): product is the `workstation` binary on branch `workstation` (v3.0 README: “Demo beside wf until product turn”) |
| WS-O7 | PUSH-STUB; no live push in loop |
| WS-O8 | Confirm sign-in every run |

### New (OP-WS)

| ID | Assumed |
| --- | --- |
| OP-WS-1 | **Settled** (M01/M02): “workstation” is the name; “ws” is the short command; **wstat** not seated (v3.0 README: “Keep name **ws** in design; **wstat** suggestion only”) |
| OP-WS-2 | **Settled** (M09): `workstation` binary on branch `workstation` is the product (v3.0 README: “Product binary turn waits on Matthew; wf branch unchanged tonight”) |
| OP-WS-3 | Do not redraw Stage 2–9 cores tonight (t865u) |

## Conflicts recorded

| ID | Note |
| --- | --- |
| C-WS-TURN-1 | workshop-core-layered “v17” label vs Dec 1 v17 — proposal only |
| C-WS-TURN-2 | Punch / Stage 2 vs t849u — hold WS-O2 |
| C-WS-TURN-3 | Draft 02 proof ceiling — design ≠ proof |

## t851u / turn steps

| Step | Status |
| --- | --- |
| 1 Core design | **v3.2** (this drawing; earlier v3.0) |
| 2 Demo beside wf | Done (min demo); keep proving |
| 3 Rebuild product | OP-WS-2 settled (M09): product is the `workstation` binary on branch `workstation` (v3.0 README: “Not tonight (OP-WS-2)”) |

No PR. Branch `wf` untouched. No stage-core updates (t865u).

Model: Cursor (sub-lead/planner/checker)

README updated 2026-12-23 by redraft for the seated combined v3.2.


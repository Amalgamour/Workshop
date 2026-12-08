# 0424 book-board plan

## Why and recommendation

Matthew picked 0424 first in D134 and D147. The 0498 walkthrough needs a board that shows who has each page, what step it is on, and what comes next. The 0427 track follows 0424. [Stage 1 goal G3](https://github.com/Amalgamour/Workshop/blob/9857c91e0d2a20ad29d682ddc5bbb1596902a5ae/docs/plan/STAGE-1-GOALS-AND-ASSESSMENT-2026-12-07.md)

**Use the existing 05.02 return.** Prima should reconcile the logs, then run the marked Linux check. I ran the five Git checks on the exact return. All exited 0. A follow-up makes sense if the check finds a specific gap. A new pack would repeat work already in the return. Axioms 4, 6 and 9. [Issued pack](https://github.com/Amalgamour/Workshop/blob/7346621b57c391bc72a77b1552d0e4a6f948005f/pages/90.50.10.0424/05.02/PACK.md)

## Grant

- My report grant covers this plan and the draft check under `reports/codex-2/0424-01/`.
- The 05.02 builder grant covers `src/board.rs`, `tests/page_0424.rs`, `reports/cloud/2026-11-29/P3-0424-05.02-DRAFT.txt`, `reports/cloud/2026-11-29/P3-0424-BOOK-BOARD-RETURN.md`, and `.workshop/returns/90.50.10.0424.05.02.md`. The return diff contains those five paths. The later branch tip adds only the wf log change.

## Done test

Matthew opens `wf board` during the 0498 walkthrough. Each readable page row shows **holder**, **step**, and **next**. A claimed pass shows the builder, `open`, and `wf return` as the next move. A page with only closed or withdrawn passes shows no holder and points to a new draft. An unreadable page still shows its error. [Board tests](https://github.com/Amalgamour/Workshop/blob/1034432b5b4375c0b3af3cd69ccdce386fc06f01/tests/page_0424.rs)

## What is open

I did not run Cargo or reproduce the live board. Grok-5 reported the same six Windows failures at start and tip and left Linux w09 as `need`. Prima's earlier review names one known Linux failure and ten passing board tests. The fresh Linux result, the intake state on Prima's machine, and builder availability are UNKNOWN. [Grok-5 return](https://github.com/Amalgamour/Workshop/blob/1034432b5b4375c0b3af3cd69ccdce386fc06f01/.workshop/returns/90.50.10.0424.05.02.md) · [Prior Linux review](https://github.com/Amalgamour/Workshop/blob/c05774a9de35220e62d95215c492f40c9bbfd30d/docs/checks/0424.05.02-PRIME-REVIEW.md#4-checks-and-suite-run-by-prima)

## Three questions for Prima

1. **How should we reconcile the return?**

   **Proposed answer.** Confirm the intake path. Preserve the prior check and close already on `packs`.

   **Why.** `returns` ends at 22. The builder branch adds the return at 27. `packs` extends that same log through close at 39. The history is linked. Axioms 1, 6 and 8.

2. **Who should record the Linux check?**

   **Proposed answer.** Prima runs it on Linux and labels it as a scaffold step. Record the start and return commits and the failure names from each.

   **Why.** Prima did not build the pass. A named rerun fills the open evidence for w09. Axioms 3, 7 and 9.

3. **What should Matthew read as “holder” after a return?**

   **Proposed answer.** Show him the existing test case. It keeps the builder's name on a returned pass and points to the checker. Confirm what that label should mean for G3 if the face lock is already released.

   **Why.** The board's claimant and the face lock are separate records. The walkthrough should make clear which one Matthew is seeing. Axioms 1, 5 and 8.

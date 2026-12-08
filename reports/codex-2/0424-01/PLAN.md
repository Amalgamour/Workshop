# 0424 book-board plan

## Why and recommendation

Matthew picked 0424 first in D134 and D147. The 0498 walkthrough needs a board that shows who has each page, what step it is on, and what comes next. The 0427 track follows 0424. [Stage 1 goal G3](https://github.com/Amalgamour/Workshop/blob/9857c91e0d2a20ad29d682ddc5bbb1596902a5ae/docs/plan/STAGE-1-GOALS-AND-ASSESSMENT-2026-12-07.md)

**0424.05.02 passed and is closed.** The `packs` log records the check at 31, Prima's Linux answer at 35, signoff at 38, and close at 39. The logs agree through entry 22. `returns` ends there. The builder branch ends at 28. Prima confirmed that no intake is needed. This supersedes the Dec 7 prompt's status. [Published log](https://github.com/Amalgamour/Workshop/blob/7346621b57c391bc72a77b1552d0e4a6f948005f/pages/90.50.10.0424/log.jsonl#L31-L40)

**Next decision.** The book-board code is in the checked return at `1034432b`. The live `workflow` pin is `3a88c649` and still lacks that code. I recommend using the checked return for the board work when Matthew approves a pin move. [Live board source](https://github.com/Amalgamour/Workshop/blob/3a88c649a3a83b3612286597b095be50fa5fa5c8/src/board.rs) · [Returned board source](https://github.com/Amalgamour/Workshop/blob/1034432b5b4375c0b3af3cd69ccdce386fc06f01/src/board.rs)

## Grant

- My report grant covers this plan and the draft check under `reports/codex-2/0424-01/`.
- The 05.02 builder grant covered `src/board.rs`, `tests/page_0424.rs`, `reports/cloud/2026-11-29/P3-0424-05.02-DRAFT.txt`, `reports/cloud/2026-11-29/P3-0424-BOOK-BOARD-RETURN.md`, and `.workshop/returns/90.50.10.0424.05.02.md`. The returned commit diff contains those five paths. The later branch tip adds only the wf log change. [Issued pack](https://github.com/Amalgamour/Workshop/blob/7346621b57c391bc72a77b1552d0e4a6f948005f/pages/90.50.10.0424/05.02/PACK.md)

## What Matthew can test

During the 0498 walkthrough, each readable row in `wf board` should show who has the pass, its current step, and what comes next. The checked return labels the first field **holder**. A claimed pass shows the builder, `open`, and `wf return` as the next move. A page with only closed or withdrawn passes points to a new draft. An unreadable page still shows its error. [Board tests](https://github.com/Amalgamour/Workshop/blob/1034432b5b4375c0b3af3cd69ccdce386fc06f01/tests/page_0424.rs)

Prima proposes **claimed by** for the claimant and **lock held by** when a lock exists. The tested row can name the builder after return, so the two labels answer different questions. Matthew's ruling is pending. Axioms 1 and 8.

## Check evidence

I ran five Git checks on the exact return. All exited 0. Grok-5 reported the same six Windows failures at start and tip. Prima reported ten passing Linux board tests, exit 0, on `1034432b`. The Linux full suite exited 101 with one failure, `old_override_survives_succession_and_failed_build_does_not`. The same test failed at the baseline. I did not run Cargo or reproduce the live board. [Grok-5 return](https://github.com/Amalgamour/Workshop/blob/1034432b5b4375c0b3af3cd69ccdce386fc06f01/.workshop/returns/90.50.10.0424.05.02.md) · [Prima's Linux record](https://github.com/Amalgamour/Workshop/blob/c05774a9de35220e62d95215c492f40c9bbfd30d/docs/checks/0424.05.02-PRIME-REVIEW.md#4-checks-and-suite-run-by-prima)

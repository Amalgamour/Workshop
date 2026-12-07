# Speed goal: a later-stage target

**Recorded, not seated.** Prima, Mon Dec 7, 2026, CST. Matthew said yes on Dec 7, 2026, about 1:50 PM CST (card t776s3502): "yes, but we aim for functional first, speed is second on the list." Recorded as D136.

## The target

- Each retrieval (finding a page or entry in the record) takes **under 10 ms**.
- The system handles **dozens of retrievals per second**.

## Priority

**Functional first. Speed second.**
- Stage 1 does not wait for speed and is not judged on it.
- No design choice gives up correctness, the record, or the axioms for speed.
- Speed work starts only after the functional stage goals pass.

## Where it sits

A later-stage target. It is not one of the 7 Stage 1 goals (`docs/plan/STAGE-1-GOALS-AND-ASSESSMENT-2026-12-07.md`).

## What is unconfirmed

- The exact numbers ("under 10 ms", "dozens per second") come from Matthew's earlier words as relayed to me. I could not find them written in any repo document before today. Matthew confirmed the goal on Dec 7. Whether the numbers are exact limits or rough aims is not stated. Proposed: treat them as aims, to be measured on his PC first.
- Related bench numbers exist in `docs/design/SEQ-FILE-PLAN-TEST.md` (for example a 0.010 ms row). They test file layouts, not this goal. They are not a measurement of it.

Model: Grok Bot (Prima)

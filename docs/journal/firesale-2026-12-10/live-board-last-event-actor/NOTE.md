# Live board — pages by last event actor (Stage 2)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-last-event-actor-2026-12-10`
- **Parent:** `firesale/live-board-last-event-kind-2026-12-10` @ `96e067f620b870e98641fd9b15a607056c3ae2e4`

## What changed

- Added `pagesByLastEventActorFromRows` in `board-core.mjs` and `pagesByLastEventActor` on the board payload.
- Tally panel: new read-only **Pages by last event actor** list (after **Pages by last event kind**), grouped by each readable row’s existing `lastEventActor` from the final log entry (or `none` when missing). Not step, claimed by, or lock held by.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-last-event-actor.mjs` wired in `run-checks.mjs`.

## Last-event-actor groups (16-page fixture)

Grouping rule: each readable book row’s `lastEventActor`; missing actor → `none`. Unreadable logs excluded; count reported in the list footer.

| Last event actor | Pages |
| --- | --- |
| `Claude` | 90.50.10.0426 |
| `Grok-5` | 90.50.10.0424 |
| `matthew` | 90.50.10.0423 |
| `prima` | 90.50.10.0404, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0419, 90.50.10.0701, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 |
| `wf` | 90.50.00.0001, 90.50.10.0403 |

Unreadable pages on fixture: **0**.

## Check counts (`node scratch/wm-live-board/run-checks.mjs`)

| Step | Result |
| --- | --- |
| `gen-board-data.mjs` | 16 pages (fixture fallback) |
| `check-board.mjs` | 16 ok, 0 fail |
| `check-signin-log-names.mjs` | 9 ok, 0 fail |
| `check-last-event.mjs` | 24 ok, 0 fail |
| `check-step-tally.mjs` | 9 ok, 0 fail |
| `check-next-acts.mjs` | 10 ok, 0 fail |
| `check-claims-next.mjs` | 8 ok, 0 fail |
| `check-claimed-by.mjs` | 10 ok, 0 fail |
| `check-lock-held-by.mjs` | 9 ok, 0 fail |
| `check-last-event-kind.mjs` | 13 ok, 0 fail |
| `check-last-event-actor.mjs` | 13 ok, 0 fail |
| **run-checks** | **11 passed, 0 failed** |
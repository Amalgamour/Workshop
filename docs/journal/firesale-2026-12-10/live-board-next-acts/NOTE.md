# Live board — pages by next act (Stage 2)

- **Branch:** `firesale/live-board-next-acts-2026-12-10`
- **Parent:** `firesale/live-board-step-tally-2026-12-10` @ `0ae4cb31af395e121d7633e0c2118fb352e2cc4b`

## Next-act groups (16-page fixture)

Grouping rule: each readable book row’s `Next` string, with page address (`NN.NN.NN.NNNN`) and pass number after `wf` subcommands removed. No invented acts.

| Kind (normalized) | Pages |
| --- | --- |
| `a checker (not the builder) runs wf check` | 90.50.00.0001, 90.50.10.0403, 90.50.10.0424 |
| `Prime issues it: wf issue --as Claude` | 90.50.10.0426 |
| `Prime writes a 06 note, then wf draft` | 90.50.10.0404, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0419, 90.50.10.0423, 90.50.10.0701, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 |

Unreadable pages on fixture: **0** (excluded from groups; counted in the next-acts footer).

## Check counts (`node run-checks.mjs`)

| Step | Result |
| --- | --- |
| `gen-board-data.mjs` | 16 pages (fixture fallback) |
| `check-board.mjs` | 16 ok, 0 fail |
| `check-signin-log-names.mjs` | 9 ok, 0 fail |
| `check-last-event.mjs` | 24 ok, 0 fail |
| `check-step-tally.mjs` | 9 ok, 0 fail |
| `check-next-acts.mjs` | 10 ok, 0 fail |
| **run-checks** | **6 passed, 0 failed** |
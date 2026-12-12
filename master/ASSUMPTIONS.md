# Bench assumptions (kept building)

| ID | Assumption |
| --- | --- |
| ASSUME-BENCH-NS-1 | Top-level `tests/` already holds Rust integration tests and `labs/` holds historical workshop labs. Bench pages use the same top-level folders (`tests/loop-01/`, templates at `tests/TEMPLATE*`, `labs/TEMPLATE*`) so cargo still only picks `tests/*.rs`. Historical `labs/0702` etc. are not bench labs and are not pass/fail proof. |
| ASSUME-BENCH-README-1 | Root `README.md` on `bench` is the short bench rules page (this branch never merges into `workstation`). |
| ASSUME-BENCH-DATE-1 | Loop-1 result date is **2026-12-12 ~12:21 PM CST**, from return `filed_at` `2026-12-12T18:21:44Z`. |
| ASSUME-BENCH-CHECK-1 | `tests/loop-01/check.py` is a copy of `docs/design/template-grammar/check.py` at the cut tip so the test folder is self-contained for repeatable runs. |
| ASSUME-BENCH-REMOTE-1 | Remote `bench` previously pointed at an unrelated wf-era tip (`5cc2a931`, nested `bench/` harness). Director ordered a cut from `workstation` @ `5856684d`. Without force-push, the stale remote ref was **deleted** and the new tip pushed as a new branch (not `--force`). |
| ASSUME-BENCH-RUN-1 | Bench tip may lag workstation; runs use a build of the named workstation SHA (here `123d6e3a`), not necessarily the bench tree's own binary. |
| ASSUME-FACE05-2 | Real face 05 tail = `FF.return` under `05.NN/` plus `log.jsonl` kind `return` (replaces ASSUME-FACE05-1 path copy). |
| ASSUME-FAIL-1 | The failure test is the same walk path as `blocked`, with report text in the response/request; no separate "report" file format yet. |

# ROUND 3 LOOP 2 — checks on the pin, and a regression sample

SCAFFOLDING. Tester notes. Not a wf page.

- Run: CURSOR-WF-TEST-01, round 3, loop 2
- Start (CST): 2026-12-08 14:09:14 CST
- End (CST): 2026-12-08 14:10:04 CST
- Fetch: tip unchanged `be842383ccffd3e6a2a92020b20bfb2005bf8ff7`
- Pin: `/tmp/wf-pin` at `1034432b`
- Each pack `checks:` field was run as one shell command.
- Log: `/opt/cursor/artifacts/round3-checks-on-pin.log`

## Checks table

| Pack | Exit | What the pin did |
|---|---|---|
| 0445-05.01 | 2 | `ROLLOUT-CHECKLIST.md` is absent. `rg` fails. The field fails. That is correct. |
| 0447-05.01 | 0 | Several names ran 0 tests. The last name, `builder_cannot_check_own_work`, ran 1 test and passed. The field exits 0. |
| 0447-05.02 | 1 | `may_touch_outside_grant_is_refused` ran 1 and passed. The last name ran 0 tests, so the field fails. |
| 0447-05.03 | 1 | Every name ran 0 tests. Field fails. |
| 0447-05.04 | 1 | Every name ran 0 tests. Field fails. |
| 0447-05.05 | 1 | `no test target named page_set`. Field fails. |
| 0447-05.06 | 1 | Same missing `page_set`. Field fails. |
| 0447-05.07 | 1 | `no test target named page_issue_session`. Field fails. |
| 0447-05.08 | 1 | `no test target named page_check_tier`. Field fails. |
| 0447-05.09 | 1 | `page_unclaim` missing, then `halt_refuses_while_pass_open` ran 0 tests. Field fails. |
| 0447-05.10 | 1 | Both names ran 0 tests (`page_0424` has no test by that exact name). Field fails. |
| 0448-05.01 | 1 | Every name ran 0 tests. Field fails. |
| 0448-05.02 | 0 | Three names ran 0 tests. The last name, `v4_return_in_the_old_shape_is_accepted`, ran 1 and passed. The field exits 0. |
| 0448-05.03 | 1 | Every name ran 0 tests. Field fails. |
| 0448-05.04 | 1 | Every name ran 0 tests. Field fails. |

A single wrapper does fail on 0 tests. The proof is any row whose last command ran 0 tests: exit 1.
The field does not fail when an earlier command ran 0 tests and the last command passed. That is `;`, not `&&`. Two packs go green on the pin today: `0447-05.01` and `0448-05.02`.

## Situation sample

No regression in the walks that Phase E rewrote.

| Situation | Result |
|---|---|
| Sub-lead claims inside the set | Holds. `DESIGN.md:40` says no exception inside the set. Pack `0447-05.06` w01 matches. |
| Failed check | Holds. `WALKTHROUGH.md:61` keeps the claim name and leaves the tail at review. |
| Stranger publishes | Holds. Still Prime or the set sub-lead only. |
| Light check on `src/` | Holds. Pack `0447-05.08` still refuses it. |
| Raise with only smoke | Holds. `DESIGN.md:190` refuses raise unless `full-checks:` is named, and raise does not run smoke. |
| Builder claims and stops | Holds as a design. Halt and withdraw are stated as not the rescue (`DESIGN.md:211`). The rescue is Prime `unclaim`, which Matthew may reject (Q8). |
| Build order | Holds. One list. `0448-05.01` still comes before `0447-05.03`. `0447-05.10` owns the board line after `0447-05.09`. |

## Finding

T31 stays not fixed. The wrapper is the right idea. The `checks:` field joins wrappers with `;`, so exit code is the last command. On this pin, `0447-05.01` and `0448-05.02` exit 0 while earlier named tests ran 0 times.

Fix: join with `&&`. Put the same wrapper in `_gen_packs_loop3.py`. That file still emits the old `cargo test` lines with several bare names and no zero-test fail.

Model: Cursor (tester)

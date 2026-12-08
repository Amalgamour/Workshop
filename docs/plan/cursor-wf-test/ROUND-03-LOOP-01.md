# ROUND 3 LOOP 1 — leftovers, the clash, and zero-test

SCAFFOLDING. Tester notes. Not a wf page.

- Run: CURSOR-WF-TEST-01, round 3, loop 1
- Start (CST): 2026-12-08 14:08:03 CST
- End (CST): 2026-12-08 14:08:54 CST
- Fetch: `git fetch origin gbtest/wf-rewrite-2026-12-08`
- Tip read, not merged: `be842383ccffd3e6a2a92020b20bfb2005bf8ff7`
- Tip time: 2026-12-08 14:06:56 CST
- Settled this round: no claim inside the set, and no Prime-grant exception. A check command fails when its named test is missing or runs 0 tests.
- Their Phase E table was opened after the lines. It is not the evidence.

## What was opened

Every line they cite in REPORT.md Phase E, plus the pack text those lines point at, plus the pin lines.

- `WALKTHROUGH.md:61`
- `_gen_packs_loop3.py:112` and the `checks=` strings at lines 128, 188, 233, 284
- `CHANGE-PLAN.md:177` and C35 at 363–370 and C36 at 372–379
- `DESIGN.md:40`, `:96`, `:112`, `:190–197`, `:211`, `:315`
- `PAGE-0449.md:64`
- Packs `0447-05.04` w06, `0447-05.06` w01, `0447-05.08` w03, `0447-05.09`, `0447-05.10`
- Pin `cmd.rs:92–93` and `cmd.rs:494`

## Finding table

| Id | Result | What the line says |
|---|---|---|
| T12 | fixed | `WALKTHROUGH.md:61` says tail stays review and the claim name remains. `_gen_packs_loop3.py:112` says the same. A search of the tip finds no "claim stays gone". |
| T13 | fixed | `CHANGE-PLAN.md:177` says locks do not expire today and do not invent a timeout. The old "Idle timeout still applies" is gone. |
| T17 | fixed | `DESIGN.md:190` says raise runs `full-checks:` and never falls back to smoke. Pack `0447-05.08` done-when 3 and test `raise_without_full_suite_refused` say the same. `DESIGN.md:96` refuses raise when no full suite is named. |
| T19 | fixed | `DESIGN.md:211` says halt and withdraw are not a rescue, and cites the pin. Pin `cmd.rs:92–93` refuses halt while a pass is open. Pin `cmd.rs:494` refuses withdraw once a claim exists. The new rescue is Prime-only `unclaim` (`DESIGN.md:112`, C35, pack `0447-05.09`). Q8 says Matthew may reject it. Safe default is yes. |
| T28 | fixed | Pack `0447-05.04` w06 says do not edit `board.rs` and names `0447-05.10` as the owner. Pack `0447-05.10` may-touch is `src/board.rs` and `tests/page_0424.rs`. Job w01 edits the Ready next line only after the D152 tip. Must-not keeps the D152 words. |
| T30 | fixed | `DESIGN.md:40` says no exception inside the set. Pack `0447-05.06` w01 says the same. A search finds no "grants it as a worker" and no "did not issue". Outside the set, the person is just a worker. That matches the settle. |
| T31 | not fixed | Each `bash -lc` wrapper greps for `test result: ok. [1-9]… passed`, so one missing name fails that wrapper. The pack field joins those wrappers with `;`. A shell's exit code is the last command only. On pack `0447-05.01` the last name is `builder_cannot_check_own_work`, which exists on the pin. Earlier missing names do not fail the field. The generator still emits the old `cargo test` lines (line 128 and the later `checks=` strings) with no zero-test fail. Regenerating the packs would drop the wrappers. |

## Notes that are not a fail

Q8 is a real open question. The design does not pretend halt works. Matthew may reject `unclaim`. That is the right shape for a question he has not answered.

Pack `0447-05.10` may-touch includes `tests/page_0424.rs`, which is Codex-2's test file. The job says not to rewrite D152 words. A builder should add `tests/page_board_ready.rs` if the rebase would fight `page_0424.rs`. The ownership of `board.rs:27` is still clear.

## Files opened

DESIGN.md, CHANGE-PLAN.md, WALKTHROUGH.md, PAGE-0449.md, `_gen_packs_loop3.py`, packs 0447-05.04, 05.06, 05.08, 05.09, 05.10, and the pin `cmd.rs` lines above.

Model: Cursor (tester)

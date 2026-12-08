# ROUND 2 LOOP 3 — packs and the checks commands

SCAFFOLDING. Tester notes. Not a wf page.

- Run: CURSOR-WF-TEST-01, round 2, loop 3
- Start (CST): 2026-12-08 14:01:48 CST
- End (CST): 2026-12-08 14:03:06 CST
- Fetch: tip unchanged `6360c823512a1fa5c0e2ad4392b54579b835d022`
- Pin: `/tmp/wf-pin` at `1034432b`
- Log: `/opt/cursor/artifacts/round2-checks-on-pin.log`
- Every `checks:` line from the 13 packs was run there. Cargo was `--offline` because the crates were already downloaded.

## What a builder sees

The packs are still the Phase D drafts. Jobs, may-touch, and done-when match what loop 1 of this round recorded. The new question is whether `checks:` proves the rule on today's pin.

It does not, for almost every line.

Cargo exits 0 when the filter matches no test. A checker who only looks at the exit code would accept a pass that never ran the new test.

## Command table

| Pack | Command | On the pin | What ran |
|---|---|---|---|
| 0445-05.01 | `test -f` ROLLOUT-CHECKLIST.md and `rg` | exit 1 | The file is not on the pin and not in tip 6360c823. The command is the right shape. It cannot pass until that pack writes the file. |
| 0447-05.01 | `cargo test --test wf close_` | exit 0 | 5 old tests passed (`close_escapes_…`, `non_prime_cannot_sign_off_and_close_needs_signoff`, `observe_escapes_…`, two `close_passed_…`). None is "non-Prime close is refused". |
| 0447-05.01 | `publish_pack_` | exit 0 | 0 tests |
| 0447-05.01 | `failed_check_leaves_claim_name` | exit 0 | 0 tests |
| 0447-05.01 | `second_failed_check_elevates` | exit 0 | 0 tests |
| 0447-05.01 | `builder_cannot_check_own_work` | exit 0 | 1 existing test passed. That is today's builder-cannot-check rule. |
| 0447-05.02 | `pack_return_file_listed_outside_grant_ok` | exit 0 | 0 tests. The new F1 case is not on the pin. |
| 0447-05.02 | `may_touch_outside_grant_is_refused` | exit 0 | 1 existing test passed. Foreign paths are still refused. |
| 0447-05.02 | `return_file_still_exempt_at_return` | exit 0 | 0 tests |
| 0447-05.03 | `pack_done_when_`, `sealed_done_when_`, `empty_done_when_refused` | exit 0 | 0 tests each |
| 0447-05.04 | `cargo test --test page_issue` | exit 101 | `error: no test target named page_issue`. The file is not on the pin. |
| 0447-05.04 | `claim_refuses_before_issue`, `claim_ok_after_issue`, `status_next_` | exit 0 | 0 tests each |
| 0447-05.05 | `cargo test --test page_set` | exit 101 | no test target `page_set` |
| 0447-05.06 | `cargo test --test page_set sublead_` | exit 101 | same missing target. The filter never runs. |
| 0447-05.07 | `cargo test --test page_issue_session` | exit 101 | no test target |
| 0447-05.08 | `cargo test --test page_check_tier` | exit 101 | no test target |
| 0448-05.01 | `pack_print_`, `pack_records_wf_pin`, `prompt_omits_prime_recipe` | exit 0 | 0 tests each |
| 0448-05.02 | `plain_draft_packs_as_5`, `draft_naming_4`, `override_decline_` | exit 0 | 0 tests each |
| 0448-05.02 | `v4_return` | exit 0 | 2 old tests passed (`v4_return_in_the_old_shape_is_accepted`, `v4_return_without_pack_review_uses_the_v4_rule`). They do not prove a plain draft packs as 5. |
| 0448-05.03 | `builder_prompt_` | exit 0 | 0 tests |
| 0448-05.04 | `pack_typo_`, `no_repack_command`, `pack_print_includes_pack_mistakes` | exit 0 | 0 tests each |

## Count

- 31 commands
- 5 missing test targets (exit 101): `page_issue`, `page_set`, `page_set sublead_`, `page_issue_session`, `page_check_tier`
- 1 missing file (exit 1): the rollout checklist
- 4 commands ran real pin tests and passed: `close_` (5 old tests), `builder_cannot_check_own_work` (1), `may_touch_outside_grant_is_refused` (1), `v4_return` (2 old tests)
- 21 commands exited 0 after running 0 tests

The four real runs do not prove the new rules, except `builder_cannot_check_own_work` and `may_touch_outside_grant_is_refused`, which are today's rules the packs correctly keep.

## Finding

### T31 — major

A green `checks:` line can mean no test ran.

What is wrong: On the pin, `cargo test --test wf failed_check_leaves_claim_name` prints `running 0 tests` and exits 0. The same is true for the other new names. `cargo test --test wf close_` exits 0 because five older tests contain the letters `close_`. A checker who treats exit 0 as done will accept packs whose new tests were never written. Missing files (`page_issue` and the rest) do fail, with exit 101. The zero-test case does not.

Evidence: `/opt/cursor/artifacts/round2-checks-on-pin.log`. Pin `1034432b`. Pack checks lines at tip 6360c823.

Tip: 6360c823.

Fix: Each checks line must say the run fails unless the named test is in the "running N tests" list and N is at least 1. Do not use a short prefix (`close_`, `v4_return`) that matches older tests. Prefer the full new name, and say exit 0 with 0 tests is a fail.

## Builder note

A builder can still read the jobs. They cannot treat today's `checks:` exit code as proof. The tests that would prove issue, page-set, the session lock, and the light tier have no test file yet, and cargo says so. The tests that would prove the claim name, the return-file exemption, and templates 5 are names only, and cargo says ok.

Model: Cursor (tester)

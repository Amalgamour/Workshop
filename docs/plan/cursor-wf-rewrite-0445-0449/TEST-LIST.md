# TEST-LIST — every DESIGN.md rule has a failing test if broken

SCAFFOLDING. Not a wf page.
Pin today: `1034432b` (unchanged).
Maps DESIGN.md sections → named tests (also listed on issue-ready packs).
A builder implementing a change must land the tests named here (or an equivalent that fails the same way).

Convention: snake_case names match Workshop wf tests style (`tests/wf.rs`, `tests/page_*.rs`).

---

## How to read

| Column | Meaning |
|---|---|
| Rule | DESIGN.md section + short rule |
| Test | function name that must fail if the rule breaks |
| Pack | which draft owns landing it |
| Proves | one line |

---

## §1 What wf is

| Rule | Test | Pack | Proves |
|---|---|---|---|
| Log is only truth; no hand-edit page files | `verify_refuses_hand_edited_views` (keep/extend existing verify path) | regression via 0447-05.01 checks | Hand-edited views still refused |
| wf stays authority (no clerk move) | `claim_and_return_still_on_wf` (doc+code: no clerk dispatch) | 0445-05.01 + regression | Claim/return still wf commands |

## §2 Roles and rights

| Rule | Test | Pack | Proves |
|---|---|---|---|
| Prime closes; non-Prime refused | `close_refuses_non_prime` | 0447-05.01 | D141 |
| Prime close after signoff ok | `prime_close_after_signoff_ok` | 0447-05.01 | Happy close |
| Sub-lead never closes | `close_still_prime_only` | 0447-05.05 | D156 |
| Sub-lead never signoffs | covered by existing `non_prime_cannot_sign_off` + set actor | 0447-05.05 | D156 |
| Builder cannot check own work | `builder_cannot_check_own_work` | 0447-05.01 | axiom |
| Set sub-lead cannot claim in own set | `sublead_cannot_claim_in_own_set` | 0447-05.06 | DESIGN §2 / Prime settle |
| Issuing sub-lead cannot check | `sublead_cannot_check_own_issue` | 0447-05.06 | DESIGN §2 |
| Other checker ok | `other_checker_still_ok` | 0447-05.06 | Not over-blocked |
| Ordinary builder claim ok | `ordinary_builder_claim_ok` | 0447-05.06 | Not over-blocked |
| Person/Prime set-prime only | existing set-prime refuse (keep) | regression | DESIGN §4.1 |
| Claude no Workshop code | process/doc (0445 checklist names t724u) | 0445-05.01 | Out of band |

## §3 States of a pass

| Rule | Test | Pack | Proves |
|---|---|---|---|
| pack not issued → next is issue | `status_next_pack_not_issued` | 0447-05.04 | Replaces status.rs:33 habit |
| pack issued → next is claim | `status_next_issued` | 0447-05.04 | After issue |
| draft → pack | `status_next_draft` (extend pass_next draft arm) | 0447-05.04 | Unchanged arm kept honest |
| Failed check leaves claim name; tail review | `failed_check_leaves_claim_name` | 0447-05.01 | C18 / D144 / T21 |
| Second fail elevates | `second_failed_check_elevates` | 0447-05.01 | cmd.rs:1065–1066 |
| withdrawn is final; next is new draft | existing withdraw tests + `withdraw_unissued_still_works` | 0447-05.04 | DESIGN §3 |

## §4 Commands

| Rule | Test | Pack | Proves |
|---|---|---|---|
| draft Prime or set sub-lead only | `sublead_draft_outside_set_refused` / `sublead_draft_pack_issue_inside_ok` | 0447-05.05 | D153/D156 |
| pack may_may_pack + set sub-lead | `sublead_draft_pack_issue_inside_ok` | 0447-05.05 | §4.2 |
| pack logs delegate role for sub-lead | `sublead_pack_logs_delegate_role` | 0447-05.05 | §11 / C31 |
| claim needs issue | `claim_refuses_before_issue` / `claim_ok_after_issue` | 0447-05.04 | FC9 |
| return why-first when templates 5 | existing v5 tests + keep | 0448-05.02 | §7 |
| check refuses builder | `builder_cannot_check_own_work` | 0447-05.01 | §4.2 |
| check honors tier | `light_refused_on_src_may_touch` etc. | 0447-05.08 | §8 |
| signoff Prime only | existing `non_prime_cannot_sign_off` | regression | §4.2 |
| publish Prime or set sub-lead | `publish_pack_refuses_non_prime` / `publish_pack_set_sublead_ok` / `publish_pack_outside_set_refused` | 0447-05.01 + 05.05 | D156 |
| lockout --session issue | `issue_session_full_sequence` | 0447-05.07 | D158 |
| release --session issue | `issue_session_release_ends` | 0447-05.07 | D158 |
| assign-set / revoke | `assign_set_and_revoke` | 0447-05.05 | §4.3 |
| init-blank listed only | `init_blank_listed_ok` / `init_blank_unlisted_refused` | 0447-05.05 | §4.3 |
| issue log only (no publish) | `issue_appends_without_publish` | 0447-05.04 | FC8 |
| builder-prompt read-only | `builder_prompt_prints_sealed` / `builder_prompt_is_readonly` | 0448-05.03 | §4.3 |
| override-decline seated | `override_decline_seated_in_kinds` / `override_decline_does_not_rewrite_job` | 0448-05.02 | §4.3 |

## §5 Pass loop

| Rule | Test | Pack | Proves |
|---|---|---|---|
| Full happy path under new gates | integration: issue_session → issue → claim → return → check → signoff → close (compose existing + new) | 0447-05.04 + 05.07 | §5 |
| Catch 64 note before step inside session | `catch64_note_before_step_inside_session` | 0447-05.07 | §5 / §9 |

## §6 Pack template

| Rule | Test | Pack | Proves |
|---|---|---|---|
| Done-when from pack field | `pack_done_when_from_pack_field` | 0447-05.03 | F2 |
| Sealed done-when stable | `sealed_done_when_ignores_later_face01` | 0447-05.03 | F2 |
| Return file listed outside grant still packs | `pack_return_file_listed_outside_grant_ok` | 0447-05.02 | F1 / T27 |
| Other out-of-grant still refused | `may_touch_outside_grant_is_refused` | 0447-05.02 | §6 |
| Default templates 5 | `plain_draft_packs_as_5` | 0448-05.02 | Q3 |
| Print new fields | `pack_print_includes_new_fields` | 0448-05.01 | §6 |
| Record wf pin | `pack_records_wf_pin` | 0448-05.01 | §6 / §14 |
| No Prime recipe in overview | `prompt_omits_prime_recipe` | 0448-05.01 | catch 39 |
| pack-mistakes printed | `pack_print_includes_pack_mistakes` | 0448-05.04 | D157 |

## §7 Return template / typo

| Rule | Test | Pack | Proves |
|---|---|---|---|
| why-first order templates 5 | existing `v5_return_with_why_status_did_issues_and_pack_review_is_accepted` | regression / 0448-05.02 | §7 |
| pack-typo blocking=no continues | `pack_typo_nonblocking_accepted` | 0448-05.04 | D157 |
| pack-typo blocking=yes not done | `pack_typo_blocking_not_done` | 0448-05.04 | D157 |
| No re-pack command | `no_repack_command` | 0448-05.04 | D157 |
| Checker sees typo notes | `checker_sees_pack_typo_in_return` | 0448-05.04 | §7 |

## §8 Check tiers

| Rule | Test | Pack | Proves |
|---|---|---|---|
| Never zero check | `never_zero_check` | 0447-05.08 | axiom 9 |
| Light refused on src/ | `light_refused_on_src_may_touch` | 0447-05.08 | D159 |
| Light ok docs-only | `light_ok_docs_only` | 0447-05.08 | D159 |
| Light ok one non-runtime (Q6) | `light_ok_one_non_runtime_file` | 0447-05.08 | Q6 |
| Raise to full; cannot lower | `checker_raise_light_to_full` | 0447-05.08 | §8 |

## §9 Lock

| Rule | Test | Pack | Proves |
|---|---|---|---|
| One session covers issue sequence | `issue_session_full_sequence` | 0447-05.07 | D158 |
| Foreign refused | `issue_session_foreign_refused` | 0447-05.07 | §9 |
| Release ends session | `issue_session_release_ends` | 0447-05.07 | §9 |

## §10 Board and next steps

| Rule | Test | Pack | Proves |
|---|---|---|---|
| Next strings for issued vs not | `status_next_pack_not_issued` / `status_next_issued` | 0447-05.04 | §10 |
| Board label words (claimed by / lock held by) | neighbour Codex-2 D152 — not this rewrite’s code test; checklist names it | 0445-05.01 | §15 leave alone |

## §11 Logs

| Rule | Test | Pack | Proves |
|---|---|---|---|
| New kinds in KINDS | `issue` via `issue_appends_without_publish`; `page-set` via `assign_set_and_revoke`; `override-decline` via seated test | 0447-05.04/05 + 0448-05.02 | §11 |
| issue ≠ publish | `issue_appends_without_publish` | 0447-05.04 | FC8 |
| Delegate role not fake prime | `sublead_pack_logs_delegate_role` | 0447-05.05 | C31 |

## §12 Page-set

| Rule | Test | Pack | Proves |
|---|---|---|---|
| All §12 behaviors | see §4 assign-set / init-blank / sub-lead / publish set tests | 0447-05.05 | D153/D156 |

## §13 Typo handling

| Rule | Test | Pack | Proves |
|---|---|---|---|
| Same as §7 typo tests | `pack_typo_*` / `no_repack_command` | 0448-05.04 | D157 |

## §14 Rollout and rollback

| Rule | Test | Pack | Proves |
|---|---|---|---|
| Trial before pin move | `rollout_checklist_names_trial_before_pin` (doc assertion / checker rubric) | 0445-05.01 | §14 |
| Rollback names 1034432b | `rollout_rollback_names_1034432b` | 0445-05.01 | §14 |
| No live Stage 1 issue before pin accept | `rollout_forbids_live_stage1_issue` | 0445-05.01 | §14 |
| This design does not move the pin | checklist + pack stop-if; no code test moves pin | 0445-05.01 | §14 |

## §15 Neighbours

| Rule | Test | Pack | Proves |
|---|---|---|---|
| Leave Codex-2 / 0427 / v17 alone | `rollout_leaves_codex2_alone` | 0445-05.01 | §15 |

## §16 Build order

One serial order only (DESIGN §16 / CHANGE-PLAN): `0447-05.01` → `0447-05.02` → `0448-05.01` → `0447-05.03` → `0448-05.02` → `0447-05.04` → `0447-05.05` → `0447-05.06` → `0448-05.03` → `0448-05.04` → `0447-05.07` → `0447-05.08` → `0445-05.01`. Pack predecessors must match. Doc check: every pack predecessor equals the previous id in this list (`pack_predecessors_match_serial_order`).

## §17 Open questions (safe defaults)

| Rule | Test | Pack | Proves |
|---|---|---|---|
| Q3 default templates 5 | `plain_draft_packs_as_5` | 0448-05.02 | §17 |
| Q6 one non-runtime file | `light_ok_one_non_runtime_file` | 0447-05.08 | §17 |
| Q7 no idle timeout invented | `issue_session_full_sequence` asserts no new lock-expiry constant | 0447-05.07 | §17 / T13 |
| Rollout checklist file (not DESIGN/REPORT) | `rollout_checklist_file_exists` | 0445-05.01 | §14 / T29 |
| Old pin cannot load issue logs | `rollout_rollback_cannot_load_issue` | 0445-05.01 | §14 / T20 |
| Blocking typo closes before redraft | walk C-alt steps + pack 0448-05.04 w05 | 0448-05.04 | §13 / T18 |

---

## Coverage check (Phase C item 4)

Every DESIGN.md section §1–§17 appears above with ≥1 test (or an explicit doc/rubric test for process-only rules).
§16 is the pack order itself.
Process rules use the 0445 light-check rubric tests named above.

Model: Cursor (sub-prime)

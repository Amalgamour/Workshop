# Builder A — Requirements-matrix gap audit (F-017)

**Audit pin:** `work/cursor` @ `cb72758b3abd053d8b01a9ed2ce01179116dbfff`  
**Lead:** Cursor (builder A) · **Read-only** (no edits to `src/`, `tests/`, matrix sources, or `BUILD-PLAN`)  
**Codex list:** `jobs/2026-12-16-worldcraft-mvp/CODEX-REQUIREMENTS.md` (BUILD-PLAN pin `c5a64569…`)  
**De-facto matrix consulted:** `jobs/2026-12-16-worldcraft-mvp/BUILD-PLAN.md` closure lines + Pass 11–20 test module docs (no standalone `REQUIREMENTS-MATRIX.md`)

## Method

1. Located Codex requirements doc and BUILD-PLAN as the only in-repo mapping from Prima’s **174** row inventory to proving work.
2. For each numeric ID cited in BUILD-PLAN closures (**65** unique IDs), identified the named integration test and **read** the test body (not just the name).
3. Ran proving suites on the audit pin (all green):

```bash
export CARGO_TARGET_DIR=/tmp/fs-matrix-audit-target
cargo test --test stage05_gate_acceptance --test project_init \
  --test pass11_bugs --test pass12_cli --test pass13_lifecycle --test pass14_returns \
  --test pass15_accept --test pass16_isolation --test pass17_oversight \
  --test pass17b_rulings --test pass18_director_tui --test pass19_residual --test pass20_defects
```

**Result:** 75 integration tests, **0 failed** (~68s; `stage05_gate_acceptance_twice_clean` + slow lifecycle tests dominate).

## Verdict counts (this report)

| Verdict | Count | Meaning |
| --- | ---: | --- |
| **proved** | 58 | Named test exercises the requirement; suite passed on pin. |
| **weak_proof** | 9 | Test exists but does not fully match the Codex/BUILD-PLAN claim (incl. aggregate `stage05` row). |
| **trivial_pass** | 1 | Test passes but only checks superficial markers (e.g. help text substrings). |
| **no_proving_test** | 8 | No requirement→test row in repo (`missing_from_matrix` + formal matrix absent). |
| **ruled_deferred** | 1 | Director ruling: correct to prove “not built” / negative guarantee (`10.16`). |
| **matrix_absent** | 1 | F-017 artifact missing (meta row). |

*Note:* Prima’s full **174** row table is **not** checked in at this SHA; **~109** Codex rows have **no** numeric ID in BUILD-PLAN closure prose — summarized in one inventory row below, not expanded line-by-line without the Director matrix file.

## Audit table

| Requirement | Named test | Verdict | Why |
| --- | --- | --- | --- |
| F-017 formal matrix | `(absent in repo)` | **matrix_absent** | No `REQUIREMENTS-MATRIX.md` (or equivalent 174-row table) at cb72758; BUILD-PLAN `Matrix status` covers only Director rulings (3.13/10.9/10.16). |
| Stage 0.5 gate loop (aggregate Pass 2–10) | `stage05_gate_acceptance: stage05_gate_acceptance_twice_clean` | **weak_proof** | Single long acceptance trial; does not map 1:1 to Prima 174 IDs; passed. |
| ws init / project bootstrap | `project_init: (suite)` | **proved** | init smoke tests; passed with gate suites. |
| 0.5 | `stage05_gate_acceptance: stage05_gate_acceptance_twice_clean` | **proved** | Meta acceptance of Stage 0.5; passed. |
| 1.3 | `pass15_accept: prime_accept_then_integrate_reaches_states_and_baseline + return_does_not_auto_accept` | **proved** | Exercises accept/integrate CLI, state transitions, and no auto-accept on return; passed. |
| 1.4 | `pass16_isolation: non_prime_cannot_create_pack + checker_without_builder_cap_cannot_pull + builder_without_checker_cap_cannot_be_named_checker` | **proved** | Role/cap enforcement on create/issue/pull; passed. |
| 1.5 | `pass13_lifecycle: launch_passes_prompt_and_pack_env` | **proved** | Asserts prompt/pack env in worker process; Pass 20 fixed race; passed. |
| 2.4 | `pass12_cli: workers_capabilities_lists_registered_caps` | **proved** | CLI lists capabilities from registry; passed. |
| 2.8 | `pass12_cli: packs_validate_ok_and_invalid` | **proved** | Validates pack structure and refusal paths; passed. |
| 2.12 | `pass13_lifecycle: launch_passes_prompt_and_pack_env` | **proved** | Same test covers pack handoff into launch env; passed. |
| 2.14 | `pass12_cli: workers_pause_with_why_is_idempotent_6` | **proved** | Pause with why + idempotent exit 6; passed. |
| 2.21 | `pass12_cli: blockers_list_includes_unanswered_question` | **proved** | Open questions surface in blockers list; passed. |
| 2.32 | `pass14_returns: submit_collects_evidence_and_process_output` | **proved** | Evidence dir and process stdout/stderr on submit; passed. |
| 2.33 | `pass11_bugs: packs_inspect_missing_exits_2_ok_false (implicit toward)` | **weak_proof** | BUILD-PLAN ties 2.33 to Pass 11 cluster; no test names 2.33 or full inspect contract; only missing-pack exit 2. |
| 3.4 | `pass13_lifecycle: issue_sets_assigned_without_set_state` | **proved** | Assigned state from issue event not manual set-state; passed. |
| 3.9 | `pass11_bugs: quick_exit_script_records_worker_exit_and_leaves_running` | **weak_proof** | BUILD-PLAN cites toward 3.9; test covers exit event + running state, not full §3 lifecycle matrix. |
| 3.10 | `pass13_lifecycle: launch + issue event state paths` | **proved** | Lifecycle events in launch/issue tests; passed. |
| 3.13 | `pass17b_rulings: usage_hook_exists_and_is_called_on_workers_status` | **weak_proof** | Proves empty hook + marker per Director ruling; does not prove provider usage recording (explicitly deferred). Passed. |
| 3.14 | `pass13_lifecycle: resume_continues_same_session_not_fresh_identity` | **proved** | Same session_id on resume; passed. |
| 3.15 | `pass13_lifecycle: question_and_answer_drive_waiting_and_wake` | **proved** | Waiting state and wake on answer; passed. |
| 3.16 | `pass11_bugs: refused_return_exits_3 + other_worker_claim refusals` | **weak_proof** | Partial exit-code honesty; not a dedicated 3.16 matrix row. |
| 3.18 | `pass19_residual: needs_human_set_on_waiting_and_shown` | **proved** | Waiting sets needs_human; clears on answer; TUI/status; passed. |
| 4.2 | `pass16_isolation + pass20_defects: concurrent_both_submit_*` | **proved** | Cross-worker refusal + concurrent peer activity attribution; passed. |
| 4.3 | `pass16_isolation: live_write_into_peer_worker_tree_is_refused_on_return` | **proved** | Live peer tree write refused; passed. |
| 4.4 | `pass16_isolation: files_changed_under_peer_worker_is_refused` | **proved** | files_changed attribution; passed. |
| 4.5 | `pass16_isolation: file_permissions_allow_granted_paths` | **proved** | Grant-scoped writes allowed; passed. |
| 4.10 | `pass16_isolation: sparse_checkout_survives_gate_ops_without_worktree` | **proved** | Sparse checkout without worktrees; passed. |
| 5.10 | `pass16_isolation: file_permissions_refuse_paths_outside_grant` | **proved** | May-touch beyond protected-path only; passed. |
| 5.12 | `pass19_residual: packs_validate_requires_reason` | **proved** | validate requires non-empty reason; passed. |
| 5.22 | `pass12_cli: packs_versions_lists_create_and_issue` | **proved** | Version history on packs; passed. |
| 5.25 | `pass13_lifecycle: supersede_notifies_builder_inbox` | **proved** | Supersede + worker notice; passed. |
| 6.2 | `pass13_lifecycle: launch_passes_prompt_and_pack_env` | **proved** | Pack content in launch hand; passed. |
| 6.7 | `pass17_oversight: escalate_creates_open_decision_director_resolves` | **proved** | Escalation → decision record; passed. |
| 6.9 | `pass13_lifecycle: question_and_answer_drive_waiting_and_wake` | **proved** | Answer wake inbox; passed. |
| 7.3 | `pass14_returns: did_git_checks_commits_and_files_changed` | **proved** | starting_commit in git check; passed. |
| 7.4 | `pass14_returns: did_git_checks_commits_and_files_changed` | **proved** | returning_commit; passed. |
| 7.5 | `pass14_returns: did_git_checks_commits_and_files_changed` | **proved** | files_changed list; passed. |
| 7.6 | `pass19_residual: did_requires_explanation_and_why_approach` | **proved** | Did requires explanation; passed. |
| 7.7 | `pass19_residual: did_requires_explanation_and_why_approach` | **proved** | Did requires why_approach; passed. |
| 7.14 | `pass14_returns: did_missing_performance_is_invalid_4` | **proved** | performance field required; passed. |
| 7.21 | `pass15_accept: return_does_not_auto_accept + accept states` | **proved** | Accepted/Integrated only via Prime commands; passed. |
| 7.26 | `pass14_returns: txt_return_file_is_invalid_4` | **proved** | JSON-only return; passed. |
| 9.2 | `pass15_accept: replacement_prime_sees_accepted_baseline_via_status_and_handoff` | **proved** | Baseline visible after Prime swap; passed. |
| 9.3 | `pass17_oversight: project_objective_on_status_and_handoff` | **proved** | Objective on status/handoff; passed. |
| 9.8 | `pass17_oversight: escalate_creates_open_decision_director_resolves` | **proved** | Decision records via escalate/resolve; passed. |
| 9.9 | `pass14_returns: did_git_checks_commits_and_files_changed` | **proved** | Git-check on return; passed. |
| 9.12 | `pass11_bugs: elevate_retry_is_already_done_6_no_duplicate` | **weak_proof** | Only idempotent elevate; BUILD-PLAN said toward built, not closed with dedicated 9.12 proof. |
| 9.15 | `pass14_returns: did_with_every_item_done_false_is_refused_3` | **proved** | Refuse all-false Did; passed. |
| 10.1 | `pass18_director_tui: show_projects_lists_active_project_and_workers` | **proved** | Director view reads store; passed. |
| 10.2 | `pass18_director_tui: show_workers_is_director_active_workers_view` | **proved** | Active workers view; passed. |
| 10.3 | `pass18_director_tui: show_assignment_inspects_pack + show_questions_and_returns` | **proved** | Assignment/questions/returns inspection; passed. |
| 10.4 | `pass18_director_tui: show_decisions_reviews_open_escalations` | **proved** | Decisions review; passed. |
| 10.1–10.4 help smoke | `pass18_director_tui: help_lists_director_views` | **trivial_pass** | Asserts help text contains substrings only; weak vs `show_*` integration tests. Passed. |
| 10.5 | `pass12_cli: workers_pause_with_why_is_idempotent_6` | **proved** | Director pause with why; passed. |
| 10.6 | `pass19_residual: tui_pause_and_resume_entire_project` | **proved** | Guided TUI project pause/resume; passed. |
| 10.7 | `pass19_residual: tui_change_pack_priority` | **proved** | Guided TUI priority; passed. |
| 10.8 | `pass17_oversight: revoke_strips_builder_capability` | **proved** | Revoke capability; passed. |
| 10.9 | `pass17b_rulings: cost_ledger_records_manual_and_worker_report` | **proved** | Ledger + rebuild + TUI totals; passed. |
| 10.10 | `pass17_oversight: approval_required_blocks_launch_until_granted` | **proved** | Approval gate on launch; passed. |
| 10.11 | `pass17_oversight: max_workers_counts_running_not_registered` | **proved** | Running-only max workers; passed. |
| 10.12 | `pass19_residual: max_failed_attempts_refuses_checks_assign` | **proved** | Refuse after max failures + Director surface; passed. |
| 10.13 | `pass17_oversight: max_auto_retries_refuses_further_launch_after_failures` | **proved** | Auto-retry cap; passed. |
| 10.14 | `pass17_oversight: worker_cannot_register_another_worker` | **proved** | No recursive worker register; passed. |
| 10.15 | `pass17_oversight: max_events_refuses_further_mutations` | **proved** | Resource max_events; passed. |
| 10.16 | `pass17b_rulings: high_recorded_cost_never_refuses_work` | **ruled_deferred** | Proves negative (no refuse on cost) per Director Dec 16; paid limit not built — correctly not closed as built. |
| 10.17 | `pass16_isolation + pass20_defects concurrent suite` | **proved** | Isolation enforcement under concurrency; passed. |
| 10.18 | `pass19_residual: worker_launch_does_not_inherit_parent_secrets` | **proved** | env_clear scrub; passed. |
| 10.20 | `(doc trap only)` | **no_proving_test** | Page-engine pass limit trap in BUILD-PLAN; not a Codex closure row with proving test. |
| 30.1201 | `(doc trap only)` | **no_proving_test** | IP-style trap reference; not in Codex §1–10 inventory. |
| Codex §2 CLI: workers list | `(none named)` | **no_proving_test** | Illustrative command in CODEX-REQUIREMENTS §2; no BUILD-PLAN ID row; covered only indirectly by stage05. |
| Codex §2 CLI: workers register | `(none named)` | **no_proving_test** | No per-requirement proving row; every integration test calls register ad hoc. |
| Codex §2 CLI: packs pull (RETURN template) | `pass20_defects: repeat_pull_preserves_filled_return_byte_identical` | **weak_proof** | Pass 20 proves preserve-on-pull; not linked to a numbered matrix row. |
| Codex §8 knowledge records | `(none named)` | **no_proving_test** | Pass 6 / stage05 touch links; no dedicated pass12–20 test named for §8 compact records. |
| Codex §9 disposition vs outcome | `(none named)` | **no_proving_test** | LI/Codex field split not mapped in BUILD-PLAN closures. |
| Prima inventory ~109 Codex IDs (§1–10) | `(not in BUILD-PLAN 65-ID set)` | **no_proving_test** | BUILD-PLAN claims 174 rows @ CODEX pin; only 65 numeric IDs in closure prose; full matrix not in repo for row-by-row audit. |

## Worst five gaps (one line each)

1. **F-017 violation:** no authoritative 174-row requirements matrix file in the repo at the audit pin.  
2. **~109 Codex rows** have no BUILD-PLAN closure ID → no proving command per row (inventory blind spot).  
3. **3.13** “built” in BUILD-PLAN means empty hook only — test cannot prove real provider usage (Director deferred).  
4. **Pass 11 cluster IDs** (2.33, 3.9, 3.16, 9.12) lack tight ID-aligned tests despite “toward built” language.  
5. **`help_lists_director_views`** gives a false sense of coverage for Director TUI requirements vs `show_*` tests.

## Parked for Director (four-part)

**Question:** Should F-017’s requirements matrix live as a versioned repo file (`jobs/2026-12-16-worldcraft-mvp/REQUIREMENTS-MATRIX.md` or `tests/fixtures/…`) with one row per Prima ID, or remain Prima-held outside git with BUILD-PLAN as narrative only?

**Why it matters:** This audit could only fully verify **65** mapped IDs; without the 174-row artifact, “build done” under F-017 is not machine-auditable on `work/cursor`.

**Options:** (A) Check in full matrix + CI job that fails on orphan tests/IDs — high rigor, maintenance cost. (B) Keep matrix external — low repo noise, audits stay manual/subjective. (C) Generate matrix from Codex + BUILD-PLAN tool-side — medium rigor, needs generator ownership. (D) Collapse to pass-suite-only closure — fast, loses per-requirement traceability Prima asked for.

**Recommendation:** **(A)** for Worldcraft gate work: pin the 174-row table next to `CODEX-REQUIREMENTS.md` and require each row to name `cargo test --test …` or `ruled_out:<ruling-id>`.

## Five reflections

1. **Do not trust test names** — `usage_hook_exists_and_is_called` is accurate for a hook stub but overstated if read as “usage metering works.”  
2. **BUILD-PLAN closures ≠ F-017 matrix** — numeric IDs in prose helped, but they are not a complete or normative map.  
3. **Aggregate acceptance (`stage05`) hides holes** — greens on one marathon trial do not substitute for per-ID proof.  
4. **Director rulings must appear as matrix rows** — `10.16` correctly uses `ruled_deferred` rather than pretending “built.”  
5. **Pass 19 recount quality** — binding unnamed “partly” rows to IDs was necessary; without the recount table, eight requirements would still be invisible to builders.

---

Model: Cursor (builder A)
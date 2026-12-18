# DRAFT requirements matrix (F-017) — Director review

**Draft pin:** `work/cursor` @ `60c5991c8038b019b00e6d7e93450e4d9e7e2a6d`  
**Codex source:** `jobs/2026-12-16-worldcraft-mvp/CODEX-REQUIREMENTS.md @ c5a64569…`  
**Builder:** Cursor (builder A) — draft for review; not repo SoT until Director accepts.

174 rows = Codex §1–§10 atoms in document order. BUILD-PLAN closure IDs cited in gap notes where row numbers differ (notably §3 usage/resume).

`built` = proving test body read at draft pin. `partly` = weak or aggregate proof. `ruled deferred` = Director ruled not to close yet.

## Summary counts

| Status | Count |
| --- | ---: |
| built | 63 |
| partly | 98 |
| not built | 12 |
| ruled deferred | 1 |
| **total** | **174** |

## Matrix

| ID | Requirement (short) | Status | Proving test / command | Gap |
| --- | --- | --- | --- | --- |
| 1.1 | Director (Matthew): creative vision, design decisions, world rules, final human judgment | not built |  | Organizational/process; not gate software proof. |
| 1.2 | Worldcraft Prime (Codex): architecture, research, assignments, workers, review, verification, integration, … | not built |  | Organizational/process; not gate software proof. |
| 1.3 | Workers: Claude Code, Grok Build, additional Codex, future models | not built |  | Organizational/process; not gate software proof. |
| 1.4 | Workers may serve as builders, researchers, reviewers, or independent checkers | not built |  | Organizational/process; not gate software proof. |
| 1.5 | Minimize ordinary manual coordination for Matthew | not built |  | Organizational/process; not gate software proof. |
| 1.6 | Challenge assumptions; explain Workshop support vs gaps (review charter) | not built |  | Organizational/process; not gate software proof. |
| 1.7 | Base on new Workstation architecture (not obsolete wf.exe) | not built |  | Organizational/process; not gate software proof. |
| 1.8 | Hemi Wars lessons inform but Worldcraft operating model is distinct | not built |  | Organizational/process; not gate software proof. |
| 1.9 | Stage 0.5 prepares managed AI engineering before WorldLedger Rust work | not built |  | Organizational/process; not gate software proof. |
| 2.1 | workstation workers list | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.2 | workstation workers status | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.3 | workstation workers register | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.4 | workstation workers capabilities | built | `cargo test --test pass12_cli workers_capabilities_lists_registered_caps` |  |
| 2.5 | workstation projects open | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.6 | workstation projects status | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.7 | workstation packs create | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.8 | workstation packs validate | built | `cargo test --test pass12_cli packs_validate_ok_and_invalid` |  |
| 2.9 | workstation packs issue | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.10 | workstation packs inspect | partly | `cargo test --test pass11_bugs packs_inspect_missing_exits_2_ok_false` | Missing-pack path only. |
| 2.11 | workstation packs supersede | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.12 | workstation workers dispatch | built | `cargo test --test pass13_lifecycle launch_passes_prompt_and_pack_env` |  |
| 2.13 | workstation workers message | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.14 | workstation workers pause | built | `cargo test --test pass12_cli workers_pause_with_why_is_idempotent_6` |  |
| 2.15 | workstation workers resume | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.16 | workstation workers stop | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.17 | workstation returns list | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.18 | workstation returns inspect | partly | `cargo test --test pass11_bugs packs_inspect_missing_exits_2_ok_false` | Missing-pack path only. |
| 2.19 | workstation checks assign | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.20 | workstation checks inspect | partly | `cargo test --test pass11_bugs packs_inspect_missing_exits_2_ok_false` | Missing-pack path only. |
| 2.21 | workstation blockers list | built | `cargo test --test pass12_cli blockers_list_includes_unanswered_question` |  |
| 2.22 | workstation events list | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.23 | workstation handoff export | partly | `cargo test --test pass15_accept replacement_prime_sees_accepted_baseline_via_status_and_handoff` | Export path not fully asserted. |
| 2.24 | Structured JSON responses. | built | `cargo test --test pass11_bugs returns_submit_retry_is_already_done_6_no_duplicate` |  |
| 2.25 | Predictable exit codes. | built | `cargo test --test pass11_bugs refused_return_exits_3` |  |
| 2.26 | Non-interactive operation. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.27 | Stable worker and assignment identities. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.28 | Persistent operation records. | built | `cargo test --test pass15_accept accept_integrate_survive_gate_rebuild_from_log` |  |
| 2.29 | Commands that can safely be retried. | built | `cargo test --test pass11_bugs returns_submit_retry_is_already_done_6_no_duplicate` |  |
| 2.30 | A way to retrieve events since a known checkpoint. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | No `events since checkpoint` test read at pin. |
| 2.31 | Access to the actual worker output, questions and evidence. | built | `cargo test --test pass14_returns submit_collects_evidence_and_process_output` |  |
| 2.32 | Clear distinction between a requested action and a successfully completed action. | built | `cargo test --test pass14_returns submit_collects_evidence_and_process_output` |  |
| 2.33 | No screen scraping / simulated keyboard / fragile terminal state | not built |  | No row id 2.33 in this 174 enum; inspect gap tracked under §2 packs inspect command. |
| 3.1 | Worker identity. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 3.2 | Model and actual provider. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 3.3 | Executable and verified version. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 3.4 | Available capabilities. | built | `cargo test --test pass13_lifecycle issue_sets_assigned_without_set_state` |  |
| 3.5 | Current working directory. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 3.6 | Assigned Git branch or worktree. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 3.7 | Currently assigned pack. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 3.8 | Current operational state. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 3.9 | Last meaningful activity. | partly | `cargo test --test pass11_bugs quick_exit_script_records_worker_exit_and_leaves_running` | Partial last-activity/process-death coverage (BUILD-PLAN 3.9 cluster). |
| 3.10 | Outstanding questions. | built | `cargo test --test pass13_lifecycle question_and_answer_drive_waiting_and_wake` |  |
| 3.11 | Return location. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 3.12 | Usage or availability information where the provider exposes it. | partly | `cargo test --test pass17b_rulings usage_hook_exists_and_is_called_on_workers_status` | Usage hook stub + marker; provider metering deferred (BUILD-PLAN.md Director ruling (Matthew, Dec 16 2026, 8:46 AM CST); BUILD-PLAN closure id 3.13). |
| 3.13 | Whether the worker can resume an existing session. | built | `cargo test --test pass13_lifecycle resume_continues_same_session_not_fresh_identity` | BUILD-PLAN closure cites 3.14 for resume; row text is §3.13 field. |
| 3.14 | Whether the worker requires human intervention. | built | `cargo test --test pass19_residual needs_human_set_on_waiting_and_shown` |  |
| 3.15 | Worker operational state machine (Available → Unavailable) | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 3.16 | Distinguish active work vs waiting for permission/auth/input/usage reset | built | `cargo test --test pass19_residual needs_human_set_on_waiting_and_shown` |  |
| 3.17 | Explain reliable observability per supported CLI | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 4.1 | Workers cannot accidentally overwrite one another. | built | `cargo test --test pass20b_busy_peer busy_peer_uncommitted_write_a_into_b_refused` |  |
| 4.2 | Workers cannot silently change shared world rules. | built | `cargo test --test pass20b_busy_peer busy_peer_uncommitted_write_a_into_b_refused` |  |
| 4.3 | Workers cannot silently change independent acceptance fixtures. | built | `cargo test --test pass16_isolation live_write_into_peer_worker_tree_is_refused_on_return` |  |
| 4.4 | Experimental code remains separate from integrated engineering. | built | `cargo test --test pass16_isolation files_changed_under_peer_worker_is_refused` |  |
| 4.5 | Workers can read the exact sources necessary for their assignments. | built | `cargo test --test pass16_isolation file_permissions_allow_granted_paths` |  |
| 4.6 | Every returned artifact has identifiable provenance. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 4.7 | Failed experiments remain recoverable when useful. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 4.8 | Worker cleanup cannot destroy accepted work. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 4.9 | Software-enforced permissions vs voluntary model compliance | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 4.10 | Sparse-checkout / archive compatibility without silent checkout expansion | built | `cargo test --test pass16_isolation sparse_checkout_survives_gate_ops_without_worktree` |  |
| 5.1 | Project | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.2 | Assignment ID | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.3 | Issuer | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.4 | Builder | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.5 | Independent checker | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.6 | Priority | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.7 | Starting revision | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.8 | Required predecessor | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.9 | Branch or worktree | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.10 | File permissions | built | `cargo test --test pass16_isolation file_permissions_refuse_paths_outside_grant` |  |
| 5.11 | Objective | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.12 | Reason for the objective | built | `cargo test --test pass19_residual packs_validate_requires_reason` |  |
| 5.13 | Relevant core designs | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.14 | Governing rules | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.15 | Required reference fixtures | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.16 | Required outputs | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.17 | Acceptance conditions | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.18 | Known failure cases | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.19 | Stop conditions | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.20 | Return route | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.21 | Current state | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.22 | Revision history | built | `cargo test --test pass12_cli packs_versions_lists_create_and_issue` |  |
| 5.23 | Assignment states why we investigate, not only what to build | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.24 | Identity retained across usage limits, session end, workstation restart | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.25 | Detect superseded instructions after dispatch | built | `cargo test --test pass13_lifecycle supersede_notifies_builder_inbox` |  |
| 6.1 | I issue a pack to Grok-01. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 6.2 | Workstation starts or resumes the authorized worker. | built | `cargo test --test pass13_lifecycle launch_passes_prompt_and_pack_env` |  |
| 6.3 | Grok-01 reads its assignment and begins working. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 6.4 | Grok-01 discovers an ambiguity. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 6.5 | It submits a structured question against the relevant assignment card. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 6.6 | I can discover and read the question through Workstation. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 6.7 | I provide an answer or escalate a creative decision to Matthew. | built | `cargo test --test pass17_oversight escalate_creates_open_decision_director_resolves` |  |
| 6.8 | The answer becomes part of the persistent assignment record. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 6.9 | Grok-01 receives the answer and continues. | built | `cargo test --test pass13_lifecycle question_and_answer_drive_waiting_and_wake` |  |
| 6.10 | The worker returns its results. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 6.11 | Async worker→Prime messages when Prime inactive | partly | `cargo test --test pass13_lifecycle question_and_answer_drive_waiting_and_wake` | Wake on answer read; async Prime-idle behavior not isolated. |
| 6.12 | State provider/app limits; queued messages acceptable fallback | not built |  | Provider/app limitation catalog not proven in tests read. |
| 7.1 | Worker return leads with Did / Blocked / Need | partly | `cargo test --test pass14_returns did_with_every_item_done_false_is_refused_3` | Refuse empty-all-false Did read; Blocked/Need lead not separately asserted. |
| 7.2 | Assignment ID and revision. | built | `cargo test --test pass14_returns txt_return_file_is_invalid_4` |  |
| 7.3 | Starting Git commit. | built | `cargo test --test pass14_returns did_git_checks_commits_and_files_changed` |  |
| 7.4 | Returning Git commit. | built | `cargo test --test pass14_returns did_git_checks_commits_and_files_changed` |  |
| 7.5 | Files changed. | built | `cargo test --test pass14_returns did_git_checks_commits_and_files_changed` |  |
| 7.6 | Implementation explanation. | built | `cargo test --test pass19_residual did_requires_explanation_and_why_approach` |  |
| 7.7 | Why the worker selected its approach. | built | `cargo test --test pass19_residual did_requires_explanation_and_why_approach` |  |
| 7.8 | Tests performed. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.9 | Exact commands used. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.10 | Expected results. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.11 | Observed results. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.12 | Failed tests. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.13 | Negative controls. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.14 | Performance measurements where relevant. | built | `cargo test --test pass14_returns did_missing_performance_is_invalid_4` |  |
| 7.15 | Evidence paths. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.16 | Limitations. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.17 | Discoveries outside the original assignment. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.18 | Recommendations. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.19 | Programmatic retrieval of returned work | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.20 | Independent verification phase (checker reproduces on returned revision) | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.21 | Assignment lifecycle states (14 states: Draft…Superseded) | built | `cargo test --test pass15_accept return_does_not_auto_accept` |  |
| 7.22 | Return does not auto-accept or auto-integrate | built | `cargo test --test pass15_accept return_does_not_auto_accept` |  |
| 7.23 | Separate issuer, builder, checker, decision-maker, integrator authority | built | `cargo test --test pass16_isolation builder_without_checker_cap_cannot_be_named_checker` |  |
| 7.24 | Checker≠builder rules and reasoning | built | `cargo test --test pass16_isolation builder_without_checker_cap_cannot_be_named_checker` |  |
| 8.1 | Knowledge record field: Question | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.2 | Knowledge record field: Hypothesis | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.3 | Knowledge record field: Experiment | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.4 | Knowledge record field: Finding | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.5 | Knowledge record field: Counterexample | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.6 | Knowledge record field: Evidence | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.7 | Knowledge record field: Limitations | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.8 | Knowledge record field: Reusable engineering | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.9 | Knowledge record field: Remaining questions | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.10 | Link assignments to core designs and returned discoveries | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.11 | Durable discoverable relationships without authoring all design docs in WS | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 9.1 | Continuity across usage/context limits, restarts, crashes, CLI updates, direction changes | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 9.2 | Replacement Prime must answer: What project am I managing? | built | `cargo test --test pass15_accept replacement_prime_sees_accepted_baseline_via_status_and_handoff` |  |
| 9.3 | Replacement Prime must answer: Accepted baseline? | built | `cargo test --test pass17_oversight project_objective_on_status_and_handoff` |  |
| 9.4 | Replacement Prime must answer: Current objective? | built | `cargo test --test pass17_oversight project_objective_on_status_and_handoff` |  |
| 9.5 | Replacement Prime must answer: Who is working? | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 9.6 | Replacement Prime must answer: Each worker's assignment? | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 9.7 | Replacement Prime must answer: Returned work? | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 9.8 | Replacement Prime must answer: Independent verification status? | built | `cargo test --test pass17_oversight escalate_creates_open_decision_director_resolves` |  |
| 9.9 | Replacement Prime must answer: Open decisions? | built | `cargo test --test pass14_returns did_git_checks_commits_and_files_changed` |  |
| 9.10 | Replacement Prime must answer: Relevant files/commits? | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 9.11 | Replacement Prime must answer: What must happen next? | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 9.12 | Prefer one structured continuity command plus drill-down | partly | `cargo test --test pass11_bugs elevate_retry_is_already_done_6_no_duplicate` | Idempotent elevate only (BUILD-PLAN 9.12 cluster). |
| 9.13 | Policy for abandoned processes, stale locks, duplicate assignments, incomplete returns | not built |  | No stale-lock/duplicate-assign dedicated test read. |
| 10.1 | See active projects and workers. | built | `cargo test --test pass18_director_tui show_projects_lists_active_project_and_workers` |  |
| 10.2 | Inspect assignments. | built | `cargo test --test pass18_director_tui show_workers_is_director_active_workers_view` |  |
| 10.3 | Read worker questions and returns. | built | `cargo test --test pass18_director_tui show_assignment_inspects_pack` |  |
| 10.4 | Review decisions. | built | `cargo test --test pass18_director_tui show_decisions_reviews_open_escalations` |  |
| 10.5 | Pause individual workers. | built | `cargo test --test pass12_cli workers_pause_with_why_is_idempotent_6` |  |
| 10.6 | Pause the entire project. | built | `cargo test --test pass19_residual tui_pause_and_resume_entire_project` |  |
| 10.7 | Change priorities. | built | `cargo test --test pass19_residual tui_change_pack_priority` |  |
| 10.8 | Revoke permissions. | built | `cargo test --test pass17_oversight revoke_strips_builder_capability` |  |
| 10.9 | Inspect resource consumption where available. | built | `cargo test --test pass17b_rulings cost_ledger_records_manual_and_worker_report` |  |
| 10.10 | Approve operations that require his authority. | built | `cargo test --test pass17_oversight approval_required_blocks_launch_until_granted` |  |
| 10.11 | Limit: Concurrent workers. | built | `cargo test --test pass17_oversight max_workers_counts_running_not_registered` |  |
| 10.12 | Limit: Repeated failed attempts. | built | `cargo test --test pass19_residual max_failed_attempts_refuses_checks_assign` |  |
| 10.13 | Limit: Automatic retries. | built | `cargo test --test pass17_oversight max_auto_retries_refuses_further_launch_after_failures` |  |
| 10.14 | Limit: Recursive worker creation. | built | `cargo test --test pass17_oversight worker_cannot_register_another_worker` |  |
| 10.15 | Limit: Resource consumption. | built | `cargo test --test pass17_oversight max_events_refuses_further_mutations` |  |
| 10.16 | Limit: Paid API usage. | ruled deferred | `cargo test --test pass17b_rulings high_recorded_cost_never_refuses_work` | BUILD-PLAN.md Director ruling (Matthew, Dec 16 2026, 8:46 AM CST): no paid limit; no refuse on cost. |
| 10.17 | Limit: Operations outside assigned directories. | built | `cargo test --test pass20b_busy_peer busy_peer_uncommitted_write_a_into_b_refused` |  |
| 10.18 | Subscriptions do not automatically imply API access or concurrent workers | built | `cargo test --test pass19_residual worker_launch_does_not_inherit_parent_secrets` |  |
| 10.19 | Authentication/credentials remain protected; supported auth only | built | `cargo test --test pass19_residual worker_launch_does_not_inherit_parent_secrets` |  |
| 10.20 | Document safe automation vs Matthew direct involvement | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |

## Parked for Director (check-in)

**Question:** Promote this draft to `jobs/2026-12-16-worldcraft-mvp/REQUIREMENTS-MATRIX.md` after ID alignment review, or keep journal-only?

**Why it matters:** F-017 requires one auditable row-per-requirement map to a proving command.

**Options:** (A) Promote as SoT + CI orphan check. (B) Renumber §3 to match BUILD-PLAN closures then promote. (C) Journal-only draft. (D) External spreadsheet canonical.

**Recommendation:** (B) then (A).

## Proving suites referenced (pin)

Primary: `stage05_gate_acceptance`, `pass11_bugs`–`pass20b_busy_peer`, `project_init`. Pass 20b strengthens rows **4.2**, **4.10**, **10.17** (busy-peer path fence).

Model: Cursor (builder A)

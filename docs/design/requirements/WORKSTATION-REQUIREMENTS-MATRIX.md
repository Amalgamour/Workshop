# Workstation requirements matrix (F-017)

**Official path:** `docs/design/requirements/WORKSTATION-REQUIREMENTS-MATRIX.md`  
**Promoted from:** `docs/journal/fire-sale-2026-12-17/DRAFT-REQUIREMENTS-MATRIX.md` (redraft §3 renumber; Matthew approval 2026-12-23 18:31 CST)  
**Codex source:** `jobs/2026-12-16-worldcraft-mvp/CODEX-REQUIREMENTS.md`  
**BUILD-PLAN:** `jobs/2026-12-16-worldcraft-mvp/BUILD-PLAN.md`  
**CI check:** `python3 scripts/requirements_matrix_check.py`

174 Codex §1–§10 atoms + 11 Phase 4 rows + 14 Stage 1 lock-up / worker-stop rows = **199** total.

## Section 3 ID renumber (draft → official)

| Draft ID | Official ID | Notes |
| --- | --- | --- |
| 3.12 | 3.13 | Usage hook (BUILD-PLAN 3.13) |
| 3.13 | 3.14 | Resume session (BUILD-PLAN 3.14) |
| 3.14 | 3.15 | Human intervention field |
| 3.15 | 3.16 | State machine (BUILD-PLAN 3.15 lifecycle) |
| 3.16 | 3.17 | Distinguish active/waiting; BP also **3.18** needs_human |
| 3.17 | 3.18 | CLI observability |

No official row **3.12** (gap): Codex field 12 maps to row **3.13** via **Codex** column.

## Builder B weak-row review (Dec 2026)

Per `checker-matrix-tests-review.md`: **2.6, 2.17, 2.19, 2.20, 5.2** tests strengthened on `work/cursor` — keep **`built`**. **3.1** remains narrow (`built`; gap note). **3.2** → **`partly`**: requirement says “actual provider” but proof only echoes registration metadata (gap note).

## Summary counts

| Status | Count |
| --- | ---: |
| built | 109 |
| partly | 79 |
| not built | 10 |
| ruled deferred | 1 |
| **total** | **199** |

## Practice proving (branch `practice/fire-sale-2026-12-17-matrix-tests`)

24 rows upgraded from `partly` → `built` via `tests/practice_matrix_rows.rs` (job 3). Base Codex table remains **87 built / 74 partly / 12 not built / 1 ruled deferred / 174**. Phase 4 adds **11 built** rows (P4.1–P4.11); **3.2** is **`partly`** (Dec 2026 review). Practice `fire-sale-2026-12-24-matrix-gaps` proves **2.33** (built). **`fire_sale_2026_12_24_partly_proofs`** proves **2.11, 4.7, 4.8** → built. **9.13** is **partly** (four dedicated tests; quiet-worker policy still open). Row corrections **9.2, 9.3, 10.3** per Matthew Dec 24 → **99 / 75 / 10 / 1 / 185**. Stage 1 lock-up / worker-stop (Matthew merge yes, Dec 24) adds 14 rows: **10 built / 4 partly**. Combined **C-STOP-4** with **C-GAP-3** (same foreign-pid requirement). Totals **109 / 79 / 10 / 1 / 199**.

## Matrix

| ID | Codex | BP | Requirement (short) | Status | Proving test / command | Gap |
| --- | --- | --- | --- | --- | --- | --- |
| 1.1 | 1.1 | 1.1 | Director (Matthew): creative vision, design decisions, world rules, final human judgment | not built |  | Organizational/process; not gate software proof. |
| 1.2 | 1.2 | 1.2 | Worldcraft Prime (Codex): architecture, research, assignments, workers, review, verification, integration, … | not built |  | Organizational/process; not gate software proof. |
| 1.3 | 1.3 | 1.3 | Workers: Claude Code, Grok Build, additional Codex, future models | not built |  | Organizational/process; not gate software proof. |
| 1.4 | 1.4 | 1.4 | Workers may serve as builders, researchers, reviewers, or independent checkers | not built |  | Organizational/process; not gate software proof. |
| 1.5 | 1.5 | 1.5 | Minimize ordinary manual coordination for Matthew | not built |  | Organizational/process; not gate software proof. |
| 1.6 | 1.6 | 1.6 | Challenge assumptions; explain Workshop support vs gaps (review charter) | not built |  | Organizational/process; not gate software proof. |
| 1.7 | 1.7 | 1.7 | Base on new Workstation architecture (not obsolete wf.exe) | not built |  | Organizational/process; not gate software proof. |
| 1.8 | 1.8 | 1.8 | Hemi Wars lessons inform but Worldcraft operating model is distinct | not built |  | Organizational/process; not gate software proof. |
| 1.9 | 1.9 | 1.9 | Stage 0.5 prepares managed AI engineering before WorldLedger Rust work | not built |  | Organizational/process; not gate software proof. |
| 2.1 | 2.1 | 2.1 | workstation workers list | built | `cargo test --test practice_matrix_rows row_2_1_workers_list_json` | practice_matrix_rows (fire sale job 3). |
| 2.2 | 2.2 | 2.2 | workstation workers status | built | `cargo test --test practice_matrix_rows row_2_2_workers_status_fields` | practice_matrix_rows (fire sale job 3). |
| 2.3 | 2.3 | 2.3 | workstation workers register | built | `cargo test --test practice_matrix_rows row_2_3_workers_register_then_listed` | practice_matrix_rows (fire sale job 3). |
| 2.4 | 2.4 | 2.4 | workstation workers capabilities | built | `cargo test --test pass12_cli workers_capabilities_lists_registered_caps` |  |
| 2.5 | 2.5 | 2.5 | workstation projects open | built | `cargo test --test practice_matrix_rows row_2_5_projects_open_returns_status` | practice_matrix_rows (fire sale job 3). |
| 2.6 | 2.6 | 2.6 | workstation projects status | built | `cargo test --test practice_matrix_rows row_2_6_projects_status_has_name` | practice_matrix_rows (fire sale job 3). |
| 2.7 | 2.7 | 2.7 | workstation packs create | built | `cargo test --test practice_matrix_rows row_2_7_packs_create_json` | practice_matrix_rows (fire sale job 3). |
| 2.8 | 2.8 | 2.8 | workstation packs validate | built | `cargo test --test pass12_cli packs_validate_ok_and_invalid` |  |
| 2.9 | 2.9 | 2.9 | workstation packs issue | built | `cargo test --test practice_matrix_rows row_2_9_packs_issue_sets_issued` | practice_matrix_rows (fire sale job 3). |
| 2.10 | 2.10 | 2.10 | workstation packs inspect | built | `cargo test --test practice_matrix_rows row_2_10_packs_inspect_happy_path` | practice_matrix_rows (fire sale job 3). |
| 2.11 | 2.11 | 2.11 | workstation packs supersede | built | `cargo test --test fire_sale_2026_12_24_partly_proofs row_2_11_packs_supersede_notifies_and_blocks_stale_pull` | Dedicated supersede notice, stale pull refuse, inbox survives rebuild (`fire_sale_2026_12_24_partly_proofs`). |
| 2.12 | 2.12 | 2.12 | workstation workers dispatch | built | `cargo test --test pass13_lifecycle launch_passes_prompt_and_pack_env` |  |
| 2.13 | 2.13 | 2.13 | workstation workers message | built | `cargo test --test practice_matrix_rows row_2_13_workers_message_in_events_and_status` | practice_matrix_rows (fire sale job 3). |
| 2.14 | 2.14 | 2.14 | workstation workers pause | built | `cargo test --test pass12_cli workers_pause_with_why_is_idempotent_6` |  |
| 2.15 | 2.15 | 2.15 | workstation workers resume | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.16 | 2.16 | 2.16 | workstation workers stop | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.17 | 2.17 | 2.17 | workstation returns list | built | `cargo test --test practice_matrix_rows row_2_17_returns_list_json` | practice_matrix_rows (fire sale job 3). |
| 2.18 | 2.18 | 2.18 | workstation returns inspect | built | `cargo test --test practice_matrix_rows row_2_18_returns_inspect_after_submit` | practice_matrix_rows (fire sale job 3). |
| 2.19 | 2.19 | 2.19 | workstation checks assign | built | `cargo test --test practice_matrix_rows row_2_19_checks_assign_after_return` | practice_matrix_rows (fire sale job 3). |
| 2.20 | 2.20 | 2.20 | workstation checks inspect | built | `cargo test --test practice_matrix_rows row_2_20_checks_inspect_after_assign` | practice_matrix_rows (fire sale job 3). |
| 2.21 | 2.21 | 2.21 | workstation blockers list | built | `cargo test --test pass12_cli blockers_list_includes_unanswered_question` |  |
| 2.22 | 2.22 | 2.22 | workstation events list | built | `cargo test --test practice_matrix_rows row_2_22_events_list_json` | practice_matrix_rows (fire sale job 3). |
| 2.23 | 2.23 | 2.23 | workstation handoff export | built | `cargo test --test practice_matrix_rows row_2_23_handoff_export_snapshot` | practice_matrix_rows (fire sale job 3). |
| 2.24 | 2.24 | 2.24 | Structured JSON responses. | built | `cargo test --test pass11_bugs returns_submit_retry_is_already_done_6_no_duplicate` |  |
| 2.25 | 2.25 | 2.25 | Predictable exit codes. | built | `cargo test --test pass11_bugs refused_return_exits_3` |  |
| 2.26 | 2.26 | 2.26 | Non-interactive operation. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 2.27 | 2.27 | 2.27 | Stable worker and assignment identities. | built | `cargo test --test practice_matrix_rows row_2_27_register_duplicate_is_already_done_6` | practice_matrix_rows (fire sale job 3). |
| 2.28 | 2.28 | 2.28 | Persistent operation records. | built | `cargo test --test pass15_accept accept_integrate_survive_gate_rebuild_from_log` |  |
| 2.29 | 2.29 | 2.29 | Commands that can safely be retried. | built | `cargo test --test pass11_bugs returns_submit_retry_is_already_done_6_no_duplicate` |  |
| 2.30 | 2.30 | 2.30 | A way to retrieve events since a known checkpoint. | built | `cargo test --test practice_matrix_rows row_2_30_events_list_since_checkpoint` | practice_matrix_rows (fire sale job 3). |
| 2.31 | 2.31 | 2.31 | Access to the actual worker output, questions and evidence. | built | `cargo test --test pass14_returns submit_collects_evidence_and_process_output` |  |
| 2.32 | 2.32 | 2.32 | Clear distinction between a requested action and a successfully completed action. | built | `cargo test --test pass14_returns submit_collects_evidence_and_process_output` |  |
| 2.33 | 2.33 | 2.33 | No screen scraping / simulated keyboard / fragile terminal state | built | `cargo test --test fire_sale_2026_12_24_matrix_gaps row_2_33_json_cli_works_without_tty_or_stdin` · `cargo test --test fire_sale_2026_12_24_matrix_gaps row_2_33_piped_empty_stdin_does_not_hang` · `cargo test --test fire_sale_2026_12_24_matrix_gaps row_2_33_json_shape_stable_across_two_invocations` | Project commands (`projects`/`packs`/…) proved with closed stdin + `--json`; `ws init --json` still responds in plain sentences, not a structured JSON shape. |
| 3.1 | 3.1 | 3.1 | Worker identity. | built | `cargo test --test practice_matrix_rows row_3_1_worker_identity_on_status` | practice_matrix_rows (fire sale job 3). |
| 3.2 | 3.2 | 3.2 | Model and actual provider. | partly | `cargo test --test practice_matrix_rows row_3_2_model_and_provider_on_status` | practice_matrix_rows (fire sale job 3). Echoes registered model/provider only — not a live “actual provider” check (Codex wording). |
| 3.3 | 3.3 | 3.3 | Executable and verified version. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 3.4 | 3.4 | 3.4 | Available capabilities. | built | `cargo test --test pass13_lifecycle issue_sets_assigned_without_set_state` |  |
| 3.5 | 3.5 | 3.5 | Current working directory. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 3.6 | 3.6 | 3.6 | Assigned Git branch or worktree. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 3.7 | 3.7 | 3.7 | Currently assigned pack. | built | `cargo test --test practice_matrix_rows row_3_7_current_pack_after_pull` | practice_matrix_rows (fire sale job 3). |
| 3.8 | 3.8 | 3.8 | Current operational state. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 3.9 | 3.9 | 3.9 | Last meaningful activity. | partly | `cargo test --test pass11_bugs quick_exit_script_records_worker_exit_and_leaves_running` | Partial last-activity/process-death coverage (BUILD-PLAN 3.9 cluster). |
| 3.10 | 3.10 | 3.10 | Outstanding questions. | built | `cargo test --test pass13_lifecycle question_and_answer_drive_waiting_and_wake` |  |
| 3.11 | 3.11 | 3.11 | Return location. | built | `cargo test --test practice_matrix_rows row_3_11_return_location_on_pull` | practice_matrix_rows (fire sale job 3). |
| 3.13 | 3.12 | 3.13 | Usage or availability information where the provider exposes it. | partly | `cargo test --test pass17b_rulings usage_hook_exists_and_is_called_on_workers_status` | Usage hook stub + marker; provider metering deferred (BUILD-PLAN.md Director ruling (Matthew, Dec 16 2026, 8:46 AM CST); BUILD-PLAN closure 3.13; official ID matches). |
| 3.14 | 3.13 | 3.14 | Whether the worker can resume an existing session. | built | `cargo test --test pass13_lifecycle resume_continues_same_session_not_fresh_identity` | Codex §3 field 13 (resume); BUILD-PLAN closure 3.14. |
| 3.15 | 3.14 | 3.15 | Whether the worker requires human intervention. | built | `cargo test --test pass19_residual needs_human_set_on_waiting_and_shown` |  |
| 3.16 | 3.15 | 3.15 | Worker operational state machine (Available → Unavailable) | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 3.17 | 3.16 | 3.16, 3.18 | Distinguish active work vs waiting for permission/auth/input/usage reset | built | `cargo test --test pass19_residual needs_human_set_on_waiting_and_shown` | BUILD-PLAN 3.18 needs_human live (draft 3.16) shares proof. |
| 3.18 | 3.17 | 3.17 | Explain reliable observability per supported CLI | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 4.1 | 4.1 | 4.1 | Workers cannot accidentally overwrite one another. | built | `cargo test --test pass20b_busy_peer busy_peer_uncommitted_write_a_into_b_refused` |  |
| 4.2 | 4.2 | 4.2 | Workers cannot silently change shared world rules. | built | `cargo test --test pass20b_busy_peer busy_peer_uncommitted_write_a_into_b_refused` |  |
| 4.3 | 4.3 | 4.3 | Workers cannot silently change independent acceptance fixtures. | built | `cargo test --test pass16_isolation live_write_into_peer_worker_tree_is_refused_on_return` |  |
| 4.4 | 4.4 | 4.4 | Experimental code remains separate from integrated engineering. | built | `cargo test --test pass16_isolation files_changed_under_peer_worker_is_refused` |  |
| 4.5 | 4.5 | 4.5 | Workers can read the exact sources necessary for their assignments. | built | `cargo test --test pass16_isolation file_permissions_allow_granted_paths` |  |
| 4.6 | 4.6 | 4.6 | Every returned artifact has identifiable provenance. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 4.7 | 4.7 | 4.7 | Failed experiments remain recoverable when useful. | built | `cargo test --test fire_sale_2026_12_24_partly_proofs row_4_7_failed_experiment_stays_recoverable_in_archive` | Blocked return + `workers cleanup` archives build artifacts under `.ws/gate/archive/…`. |
| 4.8 | 4.8 | 4.8 | Worker cleanup cannot destroy accepted work. | built | `cargo test --test fire_sale_2026_12_24_partly_proofs row_4_8_cleanup_cannot_destroy_accepted_work` | Accepted pack + baseline survive cleanup and gate rebuild. |
| 4.9 | 4.9 | 4.9 | Software-enforced permissions vs voluntary model compliance | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 4.10 | 4.10 | 4.10 | Sparse-checkout / archive compatibility without silent checkout expansion | built | `cargo test --test pass16_isolation sparse_checkout_survives_gate_ops_without_worktree` |  |
| 5.1 | 5.1 | 5.1 | Project | built | `cargo test --test practice_matrix_rows row_5_1_project_field_on_pack` | practice_matrix_rows (fire sale job 3). |
| 5.2 | 5.2 | 5.2 | Assignment ID | built | `cargo test --test practice_matrix_rows row_5_2_assignment_id_on_pack` | practice_matrix_rows (fire sale job 3). |
| 5.3 | 5.3 | 5.3 | Issuer | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.4 | 5.4 | 5.4 | Builder | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.5 | 5.5 | 5.5 | Independent checker | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.6 | 5.6 | 5.6 | Priority | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.7 | 5.7 | 5.7 | Starting revision | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.8 | 5.8 | 5.8 | Required predecessor | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.9 | 5.9 | 5.9 | Branch or worktree | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.10 | 5.10 | 5.10 | File permissions | built | `cargo test --test pass16_isolation file_permissions_refuse_paths_outside_grant` |  |
| 5.11 | 5.11 | 5.11 | Objective | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.12 | 5.12 | 5.12 | Reason for the objective | built | `cargo test --test pass19_residual packs_validate_requires_reason` |  |
| 5.13 | 5.13 | 5.13 | Relevant core designs | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.14 | 5.14 | 5.14 | Governing rules | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.15 | 5.15 | 5.15 | Required reference fixtures | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.16 | 5.16 | 5.16 | Required outputs | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.17 | 5.17 | 5.17 | Acceptance conditions | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.18 | 5.18 | 5.18 | Known failure cases | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.19 | 5.19 | 5.19 | Stop conditions | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.20 | 5.20 | 5.20 | Return route | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.21 | 5.21 | 5.21 | Current state | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.22 | 5.22 | 5.22 | Revision history | built | `cargo test --test pass12_cli packs_versions_lists_create_and_issue` |  |
| 5.23 | 5.23 | 5.23 | Assignment states why we investigate, not only what to build | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.24 | 5.24 | 5.24 | Identity retained across usage limits, session end, workstation restart | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 5.25 | 5.25 | 5.25 | Detect superseded instructions after dispatch | built | `cargo test --test pass13_lifecycle supersede_notifies_builder_inbox` |  |
| 6.1 | 6.1 | 6.1 | I issue a pack to Grok-01. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 6.2 | 6.2 | 6.2 | Workstation starts or resumes the authorized worker. | built | `cargo test --test pass13_lifecycle launch_passes_prompt_and_pack_env` |  |
| 6.3 | 6.3 | 6.3 | Grok-01 reads its assignment and begins working. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 6.4 | 6.4 | 6.4 | Grok-01 discovers an ambiguity. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 6.5 | 6.5 | 6.5 | It submits a structured question against the relevant assignment card. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 6.6 | 6.6 | 6.6 | I can discover and read the question through Workstation. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 6.7 | 6.7 | 6.7 | I provide an answer or escalate a creative decision to Matthew. | built | `cargo test --test pass17_oversight escalate_creates_open_decision_director_resolves` |  |
| 6.8 | 6.8 | 6.8 | The answer becomes part of the persistent assignment record. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 6.9 | 6.9 | 6.9 | Grok-01 receives the answer and continues. | built | `cargo test --test pass13_lifecycle question_and_answer_drive_waiting_and_wake` |  |
| 6.10 | 6.10 | 6.10 | The worker returns its results. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 6.11 | 6.11 | 6.11 | Async worker→Prime messages when Prime inactive | partly | `cargo test --test pass13_lifecycle question_and_answer_drive_waiting_and_wake` | Wake on answer read; async Prime-idle behavior not isolated. |
| 6.12 | 6.12 | 6.12 | State provider/app limits; queued messages acceptable fallback | not built |  | Provider/app limitation catalog not proven in tests read. |
| 7.1 | 7.1 | 7.1 | Worker return leads with Did / Blocked / Need | built | `cargo test --test practice_matrix_rows row_7_1_return_leads_did_blocked_need` | practice_matrix_rows (fire sale job 3). |
| 7.2 | 7.2 | 7.2 | Assignment ID and revision. | built | `cargo test --test pass14_returns txt_return_file_is_invalid_4` |  |
| 7.3 | 7.3 | 7.3 | Starting Git commit. | built | `cargo test --test pass14_returns did_git_checks_commits_and_files_changed` |  |
| 7.4 | 7.4 | 7.4 | Returning Git commit. | built | `cargo test --test pass14_returns did_git_checks_commits_and_files_changed` |  |
| 7.5 | 7.5 | 7.5 | Files changed. | built | `cargo test --test pass14_returns did_git_checks_commits_and_files_changed` |  |
| 7.6 | 7.6 | 7.6 | Implementation explanation. | built | `cargo test --test pass19_residual did_requires_explanation_and_why_approach` |  |
| 7.7 | 7.7 | 7.7 | Why the worker selected its approach. | built | `cargo test --test pass19_residual did_requires_explanation_and_why_approach` |  |
| 7.8 | 7.8 | 7.8 | Tests performed. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.9 | 7.9 | 7.9 | Exact commands used. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.10 | 7.10 | 7.10 | Expected results. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.11 | 7.11 | 7.11 | Observed results. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.12 | 7.12 | 7.12 | Failed tests. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.13 | 7.13 | 7.13 | Negative controls. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.14 | 7.14 | 7.14 | Performance measurements where relevant. | built | `cargo test --test pass14_returns did_missing_performance_is_invalid_4` |  |
| 7.15 | 7.15 | 7.15 | Evidence paths. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.16 | 7.16 | 7.16 | Limitations. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.17 | 7.17 | 7.17 | Discoveries outside the original assignment. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.18 | 7.18 | 7.18 | Recommendations. | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.19 | 7.19 | 7.19 | Programmatic retrieval of returned work | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.20 | 7.20 | 7.20 | Independent verification phase (checker reproduces on returned revision) | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 7.21 | 7.21 | 7.21 | Assignment lifecycle states (14 states: Draft…Superseded) | built | `cargo test --test pass15_accept return_does_not_auto_accept` |  |
| 7.22 | 7.22 | 7.22 | Return does not auto-accept or auto-integrate | built | `cargo test --test pass15_accept return_does_not_auto_accept` |  |
| 7.23 | 7.23 | 7.23 | Separate issuer, builder, checker, decision-maker, integrator authority | built | `cargo test --test pass16_isolation builder_without_checker_cap_cannot_be_named_checker` |  |
| 7.24 | 7.24 | 7.24 | Checker≠builder rules and reasoning | built | `cargo test --test pass16_isolation builder_without_checker_cap_cannot_be_named_checker` |  |
| 8.1 | 8.1 | 8.1 | Knowledge record field: Question | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.2 | 8.2 | 8.2 | Knowledge record field: Hypothesis | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.3 | 8.3 | 8.3 | Knowledge record field: Experiment | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.4 | 8.4 | 8.4 | Knowledge record field: Finding | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.5 | 8.5 | 8.5 | Knowledge record field: Counterexample | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.6 | 8.6 | 8.6 | Knowledge record field: Evidence | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.7 | 8.7 | 8.7 | Knowledge record field: Limitations | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.8 | 8.8 | 8.8 | Knowledge record field: Reusable engineering | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.9 | 8.9 | 8.9 | Knowledge record field: Remaining questions | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.10 | 8.10 | 8.10 | Link assignments to core designs and returned discoveries | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 8.11 | 8.11 | 8.11 | Durable discoverable relationships without authoring all design docs in WS | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | §8 compact knowledge records not covered by dedicated pass12–20 test read. |
| 9.1 | 9.1 | 9.1 | Continuity across usage/context limits, restarts, crashes, CLI updates, direction changes | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 9.2 | 9.2 | 9.2 | Replacement Prime must answer: What project am I managing? | partly | `cargo test --test practice_matrix_rows row_2_5_projects_open_returns_status` · `cargo test --test practice_matrix_rows row_2_23_handoff_export_snapshot` | `project_name` on open/status/handoff only; mis-typed row had pointed at accepted-baseline test (Pass 15). No end-to-end “replacement Prime” scenario. `pass17_oversight project_objective_on_status_and_handoff` proves **objective** (Codex §9.3 wording), not which project is managed. |
| 9.3 | 9.3 | 9.3 | Replacement Prime must answer: Accepted baseline? | built | `cargo test --test pass15_accept replacement_prime_sees_accepted_baseline_via_status_and_handoff` | Status + handoff carry `accepted_baseline` after accept (was wrongly named on row 9.2). |
| 9.4 | 9.4 | 9.4 | Replacement Prime must answer: Current objective? | built | `cargo test --test pass17_oversight project_objective_on_status_and_handoff` |  |
| 9.5 | 9.5 | 9.5 | Replacement Prime must answer: Who is working? | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 9.6 | 9.6 | 9.6 | Replacement Prime must answer: Each worker's assignment? | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 9.7 | 9.7 | 9.7 | Replacement Prime must answer: Returned work? | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 9.8 | 9.8 | 9.8 | Replacement Prime must answer: Independent verification status? | built | `cargo test --test pass17_oversight escalate_creates_open_decision_director_resolves` |  |
| 9.9 | 9.9 | 9.9 | Replacement Prime must answer: Open decisions? | built | `cargo test --test pass14_returns did_git_checks_commits_and_files_changed` |  |
| 9.10 | 9.10 | 9.10 | Replacement Prime must answer: Relevant files/commits? | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 9.11 | 9.11 | 9.11 | Replacement Prime must answer: What must happen next? | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |
| 9.12 | 9.12 | 9.12 | Prefer one structured continuity command plus drill-down | partly | `cargo test --test pass11_bugs elevate_retry_is_already_done_6_no_duplicate` | Idempotent elevate only (BUILD-PLAN 9.12 cluster). |
| 9.13 | 9.13 | 9.13 | Policy for abandoned processes, stale locks, duplicate assignments, incomplete returns | partly | `cargo test --test fire_sale_2026_12_24_matrix_gaps row_9_13_abandoned_process_reconciled_on_status` · `cargo test --test fire_sale_2026_12_24_matrix_gaps row_9_13_stale_lock_files_do_not_block_gate` · `cargo test --test fire_sale_2026_12_24_matrix_gaps row_9_13_duplicate_assignment_refused_for_non_builder` · `cargo test --test fire_sale_2026_12_24_matrix_gaps row_9_13_incomplete_return_refused_and_truncated_log_fail_closed` | Four dedicated proofs (abandoned pid, stale lock debris, non-builder duplicate pull refuse, incomplete return). Still missing: policy when a **worker has gone quiet** (no heartbeat / stale “running” without a dead pid). Builder re-pull / double-pull recording not settled (Prima Dec 24). |
| 10.1 | 10.1 | 10.1 | See active projects and workers. | built | `cargo test --test pass18_director_tui show_projects_lists_active_project_and_workers` |  |
| 10.2 | 10.2 | 10.2 | Inspect assignments. | built | `cargo test --test pass18_director_tui show_workers_is_director_active_workers_view` |  |
| 10.3 | 10.3 | 10.3 | Read worker questions and returns. | partly | `cargo test --test pass18_director_tui show_questions_and_returns` | TUI `show questions` surfaces Q text; `show returns` renders a returns view but proof only asserts the word “return” appears, not returned artifacts before a Did. |
| 10.4 | 10.4 | 10.4 | Review decisions. | built | `cargo test --test pass18_director_tui show_decisions_reviews_open_escalations` |  |
| 10.5 | 10.5 | 10.5 | Pause individual workers. | built | `cargo test --test pass12_cli workers_pause_with_why_is_idempotent_6` |  |
| 10.6 | 10.6 | 10.6 | Pause the entire project. | built | `cargo test --test pass19_residual tui_pause_and_resume_entire_project` |  |
| 10.7 | 10.7 | 10.7 | Change priorities. | built | `cargo test --test pass19_residual tui_change_pack_priority` |  |
| 10.8 | 10.8 | 10.8 | Revoke permissions. | built | `cargo test --test pass17_oversight revoke_strips_builder_capability` |  |
| 10.9 | 10.9 | 10.9 | Inspect resource consumption where available. | built | `cargo test --test pass17b_rulings cost_ledger_records_manual_and_worker_report` |  |
| 10.10 | 10.10 | 10.10 | Approve operations that require his authority. | built | `cargo test --test pass17_oversight approval_required_blocks_launch_until_granted` |  |
| 10.11 | 10.11 | 10.11 | Limit: Concurrent workers. | built | `cargo test --test pass17_oversight max_workers_counts_running_not_registered` |  |
| 10.12 | 10.12 | 10.12 | Limit: Repeated failed attempts. | built | `cargo test --test pass19_residual max_failed_attempts_refuses_checks_assign` |  |
| 10.13 | 10.13 | 10.13 | Limit: Automatic retries. | built | `cargo test --test pass17_oversight max_auto_retries_refuses_further_launch_after_failures` |  |
| 10.14 | 10.14 | 10.14 | Limit: Recursive worker creation. | built | `cargo test --test pass17_oversight worker_cannot_register_another_worker` |  |
| 10.15 | 10.15 | 10.15 | Limit: Resource consumption. | built | `cargo test --test pass17_oversight max_events_refuses_further_mutations` |  |
| 10.16 | 10.16 | 10.16 | Limit: Paid API usage. | ruled deferred | `cargo test --test pass17b_rulings high_recorded_cost_never_refuses_work` | BUILD-PLAN.md Director ruling (Matthew, Dec 16 2026, 8:46 AM CST): no paid limit; no refuse on cost. |
| 10.17 | 10.17 | 10.17 | Limit: Operations outside assigned directories. | built | `cargo test --test pass20b_busy_peer busy_peer_uncommitted_write_a_into_b_refused` |  |
| 10.18 | 10.18 | 10.18 | Subscriptions do not automatically imply API access or concurrent workers | built | `cargo test --test pass19_residual worker_launch_does_not_inherit_parent_secrets` |  |
| 10.19 | 10.19 | 10.19 | Authentication/credentials remain protected; supported auth only | built | `cargo test --test pass19_residual worker_launch_does_not_inherit_parent_secrets` |  |
| 10.20 | 10.20 | 10.20 | Document safe automation vs Matthew direct involvement | partly | `cargo test --test stage05_gate_acceptance stage05_gate_acceptance_twice_clean` | Only inside aggregate gate acceptance; no dedicated test read for this row. |

## Phase 4 (WS01/WS02) — ready-for-check, research baseline, W4b, discovery

| ID | Codex | BP | Requirement (short) | Status | Proving test / command | Gap |
| --- | --- | --- | --- | --- | --- | --- |
| P4.1 | P4.1 |  | Research packs (`--research` / `kind=research`) never move `project.accepted_baseline` on accept | built | `cargo test --test phase4_ready_research_closeout catch1_research_accept_retained_preserves_code_baseline` | Catch 1 / WS02 §8 Director Dec 21. |
| P4.2 | P4.2 |  | Research accept + `Retained` preserve prior code baseline across `gate rebuild` and `handoff export` | built | `cargo test --test phase4_ready_research_closeout catch1_research_accept_retained_preserves_code_baseline` |  |
| P4.3 | P4.3 |  | Read-only `packs ready-for-check` lists ready packs with next role/actor (reuses `next_actions` wording) | built | `cargo test --test phase4_ready_research_closeout ready_for_check_and_checking_before_review` |  |
| P4.4 | P4.4 |  | `Returned` packs must enter `Checking` before a review verdict can be submitted | built | `cargo test --test phase4_ready_research_closeout ready_for_check_and_checking_before_review` |  |
| P4.5 | P4.5 |  | Named checker discovers ready pack via `ready-for-check` without hand-holding | built | `cargo test --test phase4_checker_discovery discovery1_ready_for_check_names_checker_and_pack` | WS01-CHECKER-DISCOVERY. |
| P4.6 | P4.6 |  | Named checker self-assigns; stranger assign refused with `refusals.jsonl` | built | `cargo test --test phase4_checker_discovery discovery2_named_checker_self_assigns` + `discovery3_stranger_assign_refused_with_receipt` |  |
| P4.7 | P4.7 |  | Named checker submits linked verdict end-to-end; handoff `next_actions` guides checker | built | `cargo test --test phase4_checker_discovery discovery4_checker_submits_linked_verdict` + `discovery5_handoff_next_actions_guides_checker` |  |
| P4.8 | P4.8 |  | Ready-for-check + self-assign survive `gate rebuild` (WS-D6) | built | `cargo test --test phase4_checker_discovery discovery6_ready_survives_gate_rebuild` |  |
| P4.9 | P4.9 |  | W4b closeout manifest (tested revisions, scoped verdicts, counterexamples, workbook route) + worktree/branch cleanliness | built | `cargo test --test phase4_ready_research_closeout w4b_closeout_manifest_and_cleanliness` |  |
| P4.10 | P4.10 |  | `packs integrate --non-git` refused inside a real Git workspace | built | `cargo test --test phase4_ready_research_closeout nongit_integrate_refused_in_git_workspace` |  |
| P4.11 | P4.11 |  | `packs integrate` refused on research packs (exit 3 + receipt → `close-evidence`); baseline unchanged across rebuild | built | `cargo test --test phase4_ready_research_closeout catch1_research_integrate_refused_points_to_close_evidence` | Catch 1 side-door closed after live probe on `ada0f9ac`. |

## Stage 1 — lock-up recovery and worker stop (PR #74)

Matthew merge yes, 24 Dec 2026. Records are asked to flush; no test cuts real power.

| ID | Codex | BP | Requirement (short) | Status | Proving test / command | Gap |
| --- | --- | --- | --- | --- | --- | --- |
| A-LOCK-1 |  |  | On open/rebuild: exact one-behind with a whole last `events.jsonl` line recovers and appends `gate.meta_recovered`; ahead, ≥2 behind, torn last line, empty/unreadable meta refuse | built | `cargo test --test pass_a_lockup_recovery passa_index_one_behind_whole_line_recovers_with_record` · `cargo test --test pass_a_lockup_recovery passa_refuses_meta_two_or_more_behind` · `cargo test --test pass_a_lockup_recovery passa_refuses_meta_ahead_of_log` · `cargo test --test pass_a_lockup_recovery passa_refuses_torn_last_line_and_does_not_drop_it` · `cargo test --test pass_a_lockup_recovery passa_refuses_empty_or_unreadable_meta` |  |
| A-LOCK-2 |  |  | Write `meta.json` only via same-folder temp + rename; leftover `meta.json.tmp` is never source of truth | partly | `cargo test --test pass_a_lockup_recovery passa_meta_tmp_is_not_source_of_truth` · `cargo test --test pass_a_lockup_recovery passa_kill_during_index_write_leaves_openable_project` | Tests prove leftover tmp is ignored and empty live meta refuses. No test inspects that the writer never truncates live `meta.json` in place. |
| A-LOCK-3 |  |  | After log append, ask the OS to flush the log and gate folder before updating meta; meta temp is flushed, renamed, then the folder is flushed again | partly | `cargo test --test pass_a_lockup_recovery passa_kill_during_index_write_leaves_openable_project` | Code calls `sync_all` / `sync_dir`. Kill-window sim opens after a planted one-behind. No test observes the flush calls, and no test cuts real power. |
| A-LOCK-4 |  |  | Before append: if the last line is whole JSON without `\n`, add the newline; if the last line is incomplete, refuse and leave every byte | built | `cargo test --test pass_a_lockup_recovery passa_a21_missing_trailing_newline_recovers_without_joining` · `cargo test --test pass_a_lockup_recovery passa_a21_incomplete_last_line_no_newline_refuses_unchanged` |  |
| A-LOCK-5 |  |  | On recover, append `gate.meta_recovered` and leave meta aligned with the log; never leave a recovered open without that record | built | `cargo test --test pass_a_lockup_recovery passa_index_one_behind_whole_line_recovers_with_record` · `cargo test --test pass_a_lockup_recovery passa_kill_during_index_write_leaves_openable_project` | Tests check the record and aligned meta after open. No test kills between the recovery append and the meta write. |
| C-GAP-1 |  |  | Stop ends workers launched without process-group leadership (descendant + environ sweep) | built | `cargo test --test pass_c_worker_stop passc_stop_old_style_launch_without_setpgid` | Linux only (`#[cfg(not(windows))]`). Windows is not proven for this case. |
| C-GAP-2 |  |  | Wrapper dead with live worker orphans: stop kills the orphans; no Paused while they still write; resume leaves one copy | built | `cargo test --test pass_c_worker_stop passc_stop_when_wrapper_dead_but_orphan_worker_alive` | Linux only (`#[cfg(not(windows))]`). Windows is not proven for this case. |
| C-GAP-4 |  |  | Windows ownership fail-closed: spawn ownership file + process create-time within 2 seconds; no wmic fail-open | built | `cargo test --test pass_c_worker_stop passc_refuse_stop_when_pid_reused_by_foreign_process` | Windows job ran this test. Proof is foreign-pid refuse, not a missing-ownership-file case. |
| C-STOP-1 |  |  | `workers stop` ends the whole worker tree (wrapper + real worker + children); OS probes show them gone | built | `cargo test --test pass_c_worker_stop passc_stop_kills_real_worker_and_resume_is_single` | Windows ran this test (2 of 4 Pass C tests). |
| C-STOP-2 |  |  | After stop, the worker’s output file does not keep growing | built | `cargo test --test pass_c_worker_stop passc_stop_kills_real_worker_and_resume_is_single` | Same harness as C-STOP-1. |
| C-STOP-3 |  |  | Resume after stop leaves exactly one live worker copy (old pid gone) | built | `cargo test --test pass_c_worker_stop passc_stop_kills_real_worker_and_resume_is_single` | Same harness as C-STOP-1. |
| C-STOP-4 |  |  | Saved pid reused by another program: refuse to kill it; foreign process survives; no `worker.stop`; stale pid cleared; worker not left Running. Combines proposed C-STOP-4 and C-GAP-3 | built | `cargo test --test pass_c_worker_stop passc_refuse_stop_when_pid_reused_by_foreign_process` | Current code records Paused via `worker.stale_pid` so the worker is not stuck Running. Older C-STOP-4 wording “Paused is not recorded” is superseded by that gap fix. |
| C-STOP-5 |  |  | If the OS stop cannot complete, do not record Paused | partly |  | Code refuses Paused while processes remain live (`workers_stop`). No test forces an incomplete OS stop. |
| C-STOP-6 |  |  | OS-level Pass C harness fails on pre-fix tip `60662a29` and passes on the Pass C tip | partly | `cargo test --test pass_c_worker_stop passc_stop_kills_real_worker_and_resume_is_single` | Pass-on-fixed is a live test. Fail-on-old was shown on the comparison branch; this tip has no automated fail-on-old run. |

## Proving suites referenced (pin)

Primary: `stage05_gate_acceptance`, `pass11_bugs`–`pass20b_busy_peer`, `project_init`, `w1_scoped_verdicts_and_integrate`, `phase4_ready_research_closeout`, `phase4_checker_discovery`. Pass 20b strengthens rows **4.2**, **4.10**, **10.17** (busy-peer path fence). Phase 4 strengthens Catch 1 / ready-for-check / W4b / checker discovery / integrate `--non-git` lockdown. Stage 1 adds `pass_a_lockup_recovery`, `pass_b_windows_forced_stop`, `pass_c_worker_stop`.

Model: Cursor (Builder B) promotion; matrix drafted by builder A.
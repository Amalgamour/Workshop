# WORK-ORDER 90.50.10.0424.05.03
View printed by wf from log.jsonl. Do not edit.

## 1 authority
words: not quoted; grant ref only
grant: src/board.rs, tests/page_0424.rs, reports/cloud/2026-11-29/P3-0424-05.02-DRAFT.txt, reports/cloud/2026-11-29/P3-0424-BOOK-BOARD-RETURN.md, .workshop/returns/90.50.10.0424.05.02.md (t541u, proxy for Matthew t641u, P3 pass t713u and t717u (3:29 PM EST Nov 30), under construction)
prime: prima  person: matthew

## 2 frame
pack entry 51  hash bfa166a0b2b2  locked at pack
outcome: 
overview: 
done when: The focused board tests pass. The full suite adds no failing test name against the baseline on the same OS. A checker can reproduce the before-release and after-release rows from the returned commit.
checks: cargo test --offline --test page_0424; cargo test --offline --no-fail-fast
PACK.md and PROMPT.md: see 05.03/; agents_hash 1a1bd10063f9 prompt_hash cf5d655d2ee9

## 3 claim
builder: Grok-5 (claim recorded)

## 4 return
file: .workshop/returns/90.50.10.0424.05.03.md  commit: 96a639bd032beec2472202bd6c64246066f42935  hash: d86160f18fe9
```
# Return 90.50.10.0424.05.03
pack: bfa166a0b2b227b38e242278b6808d2dd52b7159191f07f6a74947813cbcfbda
done: The book row now says claimed by for the current pass claimant. It says lock held by only while a page lock holds. The bare holder label is gone. A returned pass keeps the claimant after the lock is released.
changed: Modified src/board.rs and tests/page_0424.rs. Added this return file.
noticed: The full suite still fails the same six test names it failed at the start. No new failing name. Linux was not run. The 0408 board change was not merged. This start already skips a withdrawn pass on the book row.
w01: done - Read the book row and tests/page_0424.rs at the start commit and recorded the page_0424 run.
  why: The start run exists so a failure that was already there is not blamed on this pass. It serves axiom 9, measure before the change, and axiom 6, the named start is the before picture.
  status: done
  did: Start 1034432b5b4375c0b3af3cd69ccdce386fc06f01. On Windows 10.0.19045, Central Standard Time, at 2026-12-08 11:07:43 CST, cargo test --offline --test page_0424 exited 0. 10 passed, 0 failed. Failing test names: none.
  issues: none
w02: done - The book row labels the claimant and shows the lock worker only while a lock holds.
  why: A returned pass still has a claimant after the lock is released. One holder label cannot say both facts. D152 asks for claimed by, and for lock held by only while the page hold is set. It serves axiom 5, the row shows the next facts, and axiom 8, the claim and the lock stay two records.
  status: done
  did: src/board.rs book row. Claim text comes from the current pass claim, or none. Lock text comes from the unreleased page hold. The row prefix, step, next, counts, attention, and unreadable-page lines are unchanged.
  issues: none
w03: done - The book tests cover a returned pass before and after lock release.
  why: The checker has to see the claim stay and the lock field go on the same pass. A test that only looks after release cannot show the lock field. It serves axiom 9.
  status: done
  did: tests/page_0424.rs. Existing step and next assertions stay. returned_pass_shows_lock_then_claim_only_after_release locks face 05, returns, checks claimed by bob and lock held by bob, releases, then checks claimed by bob with no lock field and no holder label.
  issues: none
w04: done - Ran both packed checks at the start and on this commit. The full suite added no failing name.
  why: The checker needs the same commands, exit codes, and failing names at both commits. It serves axiom 9 and axiom 6.
  status: done
  did: Same OS and CARGO_TARGET_DIR C:\Users\misg\AppData\Local\Temp\target-grok5-0424-labels-2026-12-08. Start full suite at 2026-12-08 11:09:04 CST, cargo test --offline --no-fail-fast exited 101. Tip page_0424 at 2026-12-08 11:09:18 CST exited 0, 11 passed, 0 failed. Tip full suite at 2026-12-08 11:10:31 CST exited 101. Failing names at both full runs: board_escapes_hostile_log_text_everywhere, check_escapes_ansi_cursor_codes_so_a_fail_cannot_repaint_the_screen, check_stores_at_most_last_40_lines_of_output, draft_refuses_a_99th_pass, planted_file_names_are_escaped_in_views, return_accepts_git_paths_with_spaces_tabs_newlines_and_non_ascii.
  issues: none
proof: Start commit 1034432b5b4375c0b3af3cd69ccdce386fc06f01. Pack hash bfa166a0b2b227b38e242278b6808d2dd52b7159191f07f6a74947813cbcfbda. Branch grok5/0424-board-labels-2026-12-08. wf.exe built from that start pin, D:\Git\grok5\wf-bin-1034432b\bin\wf.exe. Claim used lockout, claim, then release, all exit 0. Commands and exits are in w01 and w04. The new test passed inside page_0424.
design review: Compared kit docs/AXIOMS.md sha256 552014964d27ddc2ca055dec5036b57ec81a9d8afa80fab91e0c765f5cf93151 and docs/DESIGN.md sha256 46be27fa22a75c624268e28ef48789e0760c37f90656cc3ba6d30481edacce1d at the start pin.
  DESIGN.md section 3 says the log is the truth and a view is printed from it. The book row still only reads the log.
  DESIGN.md section 5 says a builder claims, then returns. The row keeps that claimant after return.
  DESIGN.md does not name these row words. D152 does. No sentence in DESIGN.md was contradicted.
  Axioms used: 1 the grant, 4 the why on each job, 5 stop at the book row, 6 the start commit, 8 claim and lock stay separate, 9 the tests are not the checker's trial.
not done: Linux was not run. This pass did not check, sign off, or close. The six existing failures were left. They are outside the grant.
unprompted: none
overflow: The page card still says held by for a claim. That line is not the book row. A page with no current pass and a live lock would show claimed by none and the lock worker. The new test does not cover that empty-pass case.
```

## 5 check
checker: Grok-Check  verdict: fail
  check ok: cargo test --offline --test page_0424
    running 11 tests
    test prefix_still_starts_with_addr_title_entries_4 ... ok
    test ready_page_with_no_pass_shows_holder_step_none_and_draft_next ... ok
    test unreadable_page_line_is_unchanged ... ok
    test board_writes_nothing ... ok
    test halted_page_next_is_halt_sentence ... ok
    test after_pack_before_claim_holder_none_step_pack ... ok
    test withdrawn_pass_is_not_current ... ok
    test after_claim_holder_bob_step_open ... ok
    test returned_pass_shows_lock_then_claim_only_after_release ... ok
    test after_return_holder_still_bob_step_return ... ok
    test after_close_holder_and_step_none_next_draft ... ok
    
    test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.88s
    
       Compiling version_check v0.9.5
       Compiling typenum v1.20.1
       Compiling serde_core v1.0.229
       Compiling zmij v1.0.23
       Compiling serde_json v1.0.154
       Compiling cpufeatures v0.2.17
       Compiling itoa v1.0.19
       Compiling cfg-if v1.0.5
       Compiling memchr v2.8.3
       Compiling generic-array v0.14.7
       Compiling block-buffer v0.10.4
       Compiling crypto-common v0.1.7
       Compiling digest v0.10.7
       Compiling sha2 v0.10.9
       Compiling wf v0.1.0 (C:\Users\misg\AppData\Local\Temp\wf-check-18768-96a639bd)
        Finished `test` profile [unoptimized + debuginfo] target(s) in 5.50s
         Running tests\page_0424.rs (target\debug\deps\page_0424-5f135c654d77c51e.exe)
  check FAIL: cargo test --offline --no-fail-fast
    running 71 tests
    test addr::tests::classifiers_match_seqaddr_core ... ok
    test addr::tests::work_pages_pass ... ok
    test addr::tests::each_rule_has_its_own_message ... ok
    test board::tests::card_takes_nn_or_05_nn ... ok
    test board::tests::clip_cuts_after_escape_and_never_inside_an_escape ... ok
    test board::tests::short_values_are_cut_before_escaping ... ok
    test chars::tests::categories_and_fillers_match_the_table ... ok
    test board::tests::check_on_another_commit_names_which_commit ... ok
    test chars::tests::escape_uses_rust_style_hex_and_keeps_newlines_in_text ... ok
    test chars::tests::escape_is_identity_without_an_unsafe_char ... ok
    test cmd::tests::check_text_refuses_each_class_and_keeps_newlines_only_when_asked ... ok
    test board::tests::missing_time_is_unknown_and_never_stale ... ok
    test cmd::tests::fields_join_indented_lines ... ok
    test board::tests::open_pass_is_stale_after_the_stall_hours ... ok
    test cmd::tests::pack_templates_defaults_to_4_and_refuses_an_unknown_value ... ok
    test cmd::tests::pass_number_ok_allows_01_to_98_and_refuses_0_and_99 ... ok
    test board::tests::card_says_unknown_for_fields_not_in_the_log ... ok
    test cmd::tests::pin_text_pads_pass_number ... ok
    test board::tests::attention_order_and_none_found ... ok
    test board::tests::each_tail_shows_in_its_column ... ok
    test cmd::tests::why_ref_needs_a_reason_and_parenthetical ... ok
    test cmd::tests::v4_return_needs_a_filled_design_review_and_v3_does_not ... ok
    test cmd::why_first::tests::draft_reason_is_optional ... ok
    test cmd::why_first::tests::legacy_job_line_is_not_a_why_block ... ok
    test cmd::tests::v5_why_block_is_parsed_and_a_legacy_line_is_refused ... ok
    test cmd::why_first::tests::pack_review_must_be_filled ... ok
    test cmd::why_first::tests::missing_or_placeholder_why_is_refused ... ok
    test cmd::why_first::tests::status_must_be_one_of_the_five ... ok
    test cmd::why_first::tests::why_block_requires_why_status_did_and_issues ... ok
    test cmd::tests::override_decline_is_refused_until_the_kind_is_seated ... ok
    test git::tests::clip_check_out_keeps_short_output ... ok
    test git::tests::clip_check_out_keeps_last_40_and_notes_the_cut ... ok
    test git::tests::parse_name_status_keeps_letters_and_splits_a_rename ... ok
    test git::tests::parse_name_status_rejects_a_bad_line ... ok
    test board::tests::hostile_log_text_is_escaped_on_board_and_card ... ok
    test git::tests::parse_name_status_z_keeps_spaces_tabs_newlines_and_non_ascii ... ok
    test cmd::tests::write_commands_refuse_missing_parts_without_a_panic ... ok
    test board::tests::small_cap_cuts_cards_but_stays_within_40_lines ... ok
    test lock_tests::board_is_read_only ... ok
    test log::tests::iso_known_dates ... ok
    test log::tests::write_record_sends_the_line_and_newline_in_one_write ... ok
    test log::tests::sync_dir_source_keeps_unix_fsync_and_windows_does_not_use_file_open ... ok
    test lock_tests::acquire_succeeds_when_free ... ok
    test board::tests::cap_never_cuts_person_questions_or_the_halt ... ok
    test lock_tests::acquire_refuses_after_the_wait ... ok
    test lock_tests::acquire_waits_then_succeeds ... ok
    test pack_delegate_help_tests::help_says_a_pack_delegate_may_pack_and_may_not_close ... ok
    test page::tests::done_when_lines_reads_face_01 ... ok
    test page::tests::face01_drift_compares_pack_source_to_current_face ... ok
    test page::tests::inside_scope ... ok
    test page::tests::open_tails_hold_files ... ok
    test page::tests::paths_overlap_file_and_folder ... ok
    test render::tests::connections_table_cells_cannot_add_a_column ... ok
    test render::tests::missing_or_v1_selects_the_8eb1fdb_text ... ok
    test render::tests::unknown_version_names_the_page_and_entry ... ok
    test render::tests::v2_selects_the_current_text ... ok
    test render::tests::v3_agents_has_nothing_pass_specific ... ok
    test render::tests::v4_uses_the_v3_agents_and_prompt_and_the_v4_return ... ok
    test render::tests::v5_return_template_prints_the_four_part_stub_and_v4_keeps_the_old_line ... ok
    test render::tests::v5_selects_the_why_first_return_and_template_ver_is_5 ... ok
    test log::tests::append_syncs_the_page_folder_when_it_creates_the_log ... ok
    test log::tests::read_names_a_last_line_with_no_newline_and_leaves_the_file ... ok
    test pack_delegate::tests::delegate_is_refused_for_signoff_close_set_prime_withdraw_grant_and_publish_pack ... ok
    test log::tests::read_names_a_torn_last_line_and_leaves_the_file ... ok
    test pack_delegate::tests::prime_may_pack_and_a_stranger_may_not ... ok
    test pack_delegate::tests::a_forged_delegate_by_a_stranger_does_not_load ... ok
    test pack_delegate::tests::grant_lets_the_delegate_pack_and_prime_stays_prime ... ok
    test pack_delegate::tests::stranger_cannot_grant_or_revoke ... ok
    test pack_delegate::tests::grant_reloads_and_a_page_with_no_entry_still_loads ... ok
    test pack_delegate::tests::revoke_ends_the_delegate_and_keeps_the_grant_line ... ok
    test git::tests::bracket_hash_git_grep_matches_a_heading_through_run ... ok
    
    test result: ok. 71 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.04s
    
    
    running 0 tests
    
    test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
    
    
    running 2 tests
    test template_4_return_without_a_design_review_is_refused_and_a_filled_line_is_accepted ... ok
    test templates_1_2_and_3_print_no_design_review_line_and_accept_a_return_without_one ... ok
    
    test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.96s
    
    
    running 1 test
    test packed_unclaimed_pass_withdrawn_by_prime_refuses_a_later_claim ... ok
    
    test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.27s
    
    
    running 1 test
    test creating_a_page_log_succeeds_and_sync_dir_keeps_both_branches ... ok
    
    test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s
    
    
    running 1 test
    test safe_git_grep_form_holds_outside_page_0419 ... ok
    
    test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
    
    
    running 4 tests
    test held_page_stays_readable_and_excludes_a_second_writer ... ok
    test old_override_survives_succession_and_failed_build_does_not ... ok
    test fresh_checker_sees_the_published_release ... ok
    test divergent_push_is_refused_and_a_valid_extension_is_accepted ... ok
    
    test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.08s
    
    
    running 1 test
    test a_band_door_lists_each_page_with_its_log_state_and_a_non_door_has_no_list ... ok
    
    test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
    
    
    running 9 tests
    test old_withdraw_log_without_why_still_replays ... ok
    test withdraw_writes_why_in_the_log_entry ... ok
    test withdraw_why_without_ref_is_refused ... ok
    test withdraw_without_why_is_refused_and_log_unchanged ... ok
    test withdraw_at_pack_with_no_claim_keeps_the_pass ... ok
    test a_later_claim_is_refused ... ok
    test packed_pass_still_blocks_draft ... ok
    test after_withdraw_draft_and_pack_next_pass_works ... ok
    test withdraw_is_refused_at_open_or_later ... ok
    
    test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.38s
    
    
    running 4 tests
    test git_rs_documents_the_bare_form_and_the_safe_form ... ok
    test bare_hash_form_is_a_sh_comment_with_no_pattern ... ok
    test bracket_form_matches_a_heading_under_sh_c ... ok
    test bracket_form_matches_a_heading_under_cmd ... ok
    
    test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
    
    
    running 17 tests
    test push_log_does_not_pull_merge ... ok
    test post_lockout_replay_checks_lifecycle ... ok
    test help_names_lockout_try_out_and_release ... ok
    test missing_book_lets_only_the_person_override ... ok
    test legacy_page_takes_its_first_lock_and_release_does_not_restore_the_exemption ... ok
    test pre_lockout_order_loads_and_a_new_write_still_needs_a_lock ... ok
    test published_0408_and_0423_logs_load_without_changing_bytes ... ok
    test lockout_on_01_lasts_across_two_face_writes_until_release ... ok
    test old_shape_override_reloads_after_succession_and_a_new_one_needs_live_authority ... ok
    test override_accepts_the_book_prime_or_the_person ... ok
    test override_basis_survives_book_prime_succession ... ok
    test withdraw_still_runs_without_a_lockout ... ok
    test work_refuses_with_no_lock_and_under_another_workers_lock ... ok
    test second_claim_is_refused_while_one_claim_is_open ... ok
    test session_05_returns_under_the_lock_and_checks_after_release ... ok
    test push_refuses_when_the_published_log_is_not_a_prefix ... ok
    test push_accepts_a_prefix_extension ... ok
    
    test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.38s
    
    
    running 11 tests
    test prefix_still_starts_with_addr_title_entries_4 ... ok
    test ready_page_with_no_pass_shows_holder_step_none_and_draft_next ... ok
    test unreadable_page_line_is_unchanged ... ok
    test board_writes_nothing ... ok
    test halted_page_next_is_halt_sentence ... ok
    test after_pack_before_claim_holder_none_step_pack ... ok
    test withdrawn_pass_is_not_current ... ok
    test after_claim_holder_bob_step_open ... ok
    test returned_pass_shows_lock_then_claim_only_after_release ... ok
    test after_return_holder_still_bob_step_return ... ok
    test after_close_holder_and_step_none_next_draft ... ok
    
    test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.54s
    
    
    running 6 tests
    test help_names_pack_delegate_and_says_no_close ... ok
    test page_0701_prima_stays_prime_codex_may_pack_and_cannot_close ... ok
    test a_page_with_no_delegate_entry_still_loads ... ok
    test grant_revoke_and_stranger_refused ... ok
    test prime_still_packs ... ok
    test delegate_may_pack_and_cannot_signoff_close_set_prime_withdraw_grant_or_publish_pack ... ok
    
    test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.11s
    
    
    running 7 tests
    test a_hand_edit_of_a_withdrawn_agents_file_is_still_a_fault ... ok
    test stripped_hash_on_a_withdrawn_pack_is_still_a_fault ... ok
    test withdrawn_pass_is_not_rule_locked ... ok
    test rule_change_after_withdraw_is_not_a_fault ... ok
    test withdrawn_hash_note_does_not_say_closed ... ok
    test a_live_pass_is_still_rule_locked ... ok
    test folder_state_skips_withdrawn_and_keeps_closed_live_and_halted ... ok
    
    test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.18s
    
    
    running 5 tests
    test withdrawn_pass_is_not_listed_as_active ... ok
    test a_withdrawn_only_page_does_not_stall ... ok
    test next_after_withdraw_asks_for_a_new_draft_not_signoff ... ok
    test drift_ignores_a_withdrawn_pass ... ok
    test a_new_draft_is_active_while_the_withdrawn_pass_stays_final ... ok
    
    test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.38s
    
    
    running 11 tests
    test v4_return_without_pack_review_uses_the_v4_rule ... ok
    test v4_return_in_the_old_shape_is_accepted ... ok
    test v5_return_missing_why_is_refused_and_logged ... ok
    test v5_return_with_why_status_did_issues_and_pack_review_is_accepted ... ok
    test pack_review_missing_refuses_the_return ... ok
    test v5_return_with_one_legacy_line_is_refused_and_logged ... ok
    test after_a_declined_job_the_next_job_can_still_be_done ... ok
    test declined_job_is_not_done_and_blocks_passed_signoff ... ok
    test plain_draft_packs_as_4_and_a_draft_naming_5_packs_as_5 ... ok
    test passed_signoff_of_a_declined_job_allows_cards_and_note ... ok
    test partly_done_job_is_not_done_and_passed_signoff_needs_cards_and_note ... ok
    
    test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.34s
    
    
    running 133 tests
    test agents_overlap_line_cites_t262u ... ok
    test board_on_real_pages_is_read_only_and_short ... ok
    test board_handles_a_log_without_times_and_an_empty_log ... ok
    test board_escapes_hostile_log_text_everywhere ... FAILED
    test board_marks_a_waiting_pass_and_drift_as_stale ... ok
    test board_refuses_unknown_flags_and_extra_arguments ... ok
    test book_board_lists_pages_and_shows_an_unreadable_one ... ok
    test board_card_shows_full_commits_on_return_and_check ... ok
    test board_cap_never_cuts_person_questions_or_the_halt ... ok
    test board_prints_from_the_log_over_a_hand_edit ... ok
    test board_card_with_all_is_refused_and_bad_addresses_are_escaped ... ok
    test answer_text_must_be_nonblank ... ok
    test board_attention_puts_person_questions_first_and_the_halt_second ... ok
    test board_puts_each_tail_in_its_column ... ok
    test board_card_names_evidence_paths_that_exist ... ok
    test a_stray_agents_md_on_a_reusing_pass_is_warned_and_kept ... ok
    test board_writes_nothing ... ok
    test builder_cannot_check_own_work ... ok
    test check_escapes_ansi_cursor_codes_so_a_fail_cannot_repaint_the_screen ... FAILED
    test check_dry_run_prints_full_output_and_writes_nothing ... ok
    test check_with_no_verdict_makes_the_page_unreadable ... ok
    test check_after_a_signoff_says_signed_off_and_next_close ... ok
    test board_marks_a_check_on_another_commit_and_an_old_signoff ... ok
    test check_lists_jobs_not_done_apart_from_checks_ok ... ok
    test claim_refusals_escape_a_forged_holder ... ok
    test check_reads_done_when_from_the_pack_and_notes_drift ... ok
    test draft_needs_a_06_note_after_the_last_close ... ok
    test check_stores_at_most_last_40_lines_of_output ... FAILED
    test draft_field_keys_are_checked ... ok
    test check_commands_run_without_holding_the_page_lock ... ok
    test check_refuses_if_another_check_is_filed_first ... ok
    test eight_init_page_runs_leave_one_init ... ok
    test draft_refuses_pass_0 ... ok
    test entry_for_a_missing_pass_is_unreadable_not_a_panic ... ok
    test draft_waits_while_a_pass_is_open_so_files_cannot_overlap ... ok
    test check_report_includes_drift_that_happens_during_the_check ... ok
    test face_writes_follow_roles ... ok
    test close_escapes_forged_record_fields_and_the_signer_refusal ... ok
    test eight_claim_runs_leave_one_claim ... ok
    test grant_ref_must_be_nonblank ... ok
    test close_passed_refuses_face_01_change_after_signoff_even_with_a_stored_note ... ok
    test halt_note_refuses_a_newline ... ok
    test halt_and_resume_need_prime_or_person_and_a_note_with_ref ... ok
    test help_lists_overlap_ok_and_check_flags ... ok
    test close_passed_reruns_signoff_refusals ... ok
    test first_claim_wins_and_only_holder_returns ... ok
    test init_page_address_accepts_a_work_page ... ok
    test halted_refusal_escapes_forged_halt_name_and_note ... ok
    test job_agents_template_has_clean_and_touch ... ok
    test init_page_address_refuses_each_rule ... ok
    test init_page_address_system_without_a_ref_is_refused ... ok
    test log_append_source_writes_one_record_and_syncs_new_dir ... ok
    test hand_edited_face_is_refused_then_reprinted ... ok
    test init_page_address_system_records_the_ref_and_the_page_still_reads ... ok
    test log_tamper_is_detected ... ok
    test last_line_tamper_shows_in_the_stamp ... ok
    test log_without_trailing_newline_is_named_and_left_alone ... ok
    test halted_page_shows_in_status_and_stops_draft_pack_claim ... ok
    test full_pass_closes_with_a_record ... ok
    test job_box_names_axioms_in_the_kit_folder ... ok
    test failed_check_twice_goes_up_and_blocks_passed_signoff ... ok
    test may_touch_outside_grant_is_refused ... ok
    test draft_is_refused_while_an_earlier_pass_is_not_closed ... ok
    test observe_escapes_a_forged_job_key_in_the_same_blocker_line ... ok
    test observe_escapes_a_forged_prime_and_elevation_target ... ok
    test observe_escapes_forged_close_outcomes_in_the_loop_line ... ok
    test new_pack_records_template_version_4 ... ok
    test only_prime_drafts_and_packs ... ok
    test draft_overlap_ok_lets_prime_draft_while_a_pass_is_open ... ok
    test halt_is_refused_while_a_pass_is_open ... ok
    test overlap_ok_error_for_pass_100_does_not_print_05_100 ... ok
    test observer_reports_and_files_but_prime_cannot ... ok
    test need_item_goes_up_to_prime_and_prime_answers ... ok
    test pack_prints_prompt_and_pins_axioms_and_design ... ok
    test page_needs_its_person_to_start_it ... ok
    test pack_reads_inline_done_when_from_real_face_01 ... ok
    test past_packed_pages_still_verify ... ok
    test pack_warns_on_stderr_when_face_01_has_no_done_when ... ok
    test out_of_frame_return_is_refused_and_recorded ... ok
    test non_prime_cannot_sign_off_and_close_needs_signoff ... ok
    test pass_100_is_not_printed_as_05_100 ... ok
    test pack_allows_overlap_with_flag ... ok
    test pass_numbers_outside_01_98_are_refused_not_wrapped ... ok
    test pack_refuses_overlapping_may_touch ... ok
    test recheck_only_after_a_failed_check_and_resignoff_still_loads ... ok
    test plus_one_is_not_read_as_pass_1 ... ok
    test planted_file_names_are_escaped_in_views ... FAILED
    test read_only_commands_run_while_a_lock_file_exists ... ok
    test pack_allows_overlap_after_other_closes ... ok
    test refused_append_says_nothing_was_written_and_why ... ok
    test reprint_failure_when_temp_path_is_a_directory_says_logged_as ... ok
    test planted_return_job_line_is_escaped_on_status_observe_and_views ... ok
    test overlap_ok_needs_why_and_set_prime_needs_ref ... ok
    test printed_fields_refuse_every_unsafe_char_class ... ok
    test overlap_ok_refuses_a_pass_that_is_not_open ... ok
    test return_and_check_commits_must_be_40_or_64_hex ... ok
    test return_accepts_git_paths_with_spaces_tabs_newlines_and_non_ascii ... FAILED
    test return_refusals_escape_forged_pack_branch_and_file ... ok
    test role_refusals_escape_a_forged_prime_and_person ... ok
    test signed_off_refusal_escapes_log_text ... ok
    test prime_change_is_kept_and_old_prime_cannot_sign ... ok
    test signoff_outcome_must_be_one_wf_accepts ... ok
    test pin_text_in_pack_is_05_01 ... ok
    test return_escapes_a_hostile_commit_in_its_error ... ok
    test return_refusal_escapes_a_forged_job_key ... ok
    test return_with_missing_parts_is_refused ... ok
    test return_refuses_a_rename_out_of_scope ... ok
    test status_escapes_a_forged_signer_name ... ok
    test t373u_changed_template_with_fix_is_refused ... ok
    test return_keeps_git_letters_and_prints_them_as_evidence ... ok
    test stale_pin_is_refused_until_redrafted ... ok
    test t373u_hand_edited_agents_md_is_invalid ... ok
    test t373u_old_page_without_a_hash_still_verifies ... ok
    test sha256_repo_runs_a_full_pass_and_loads ... ok
    test stripped_hashes_with_a_rechained_log_stay_invalid_after_fix ... ok
    test t379u_edited_link_target_is_invalid ... ok
    test t379u_forged_link_is_escaped_and_refused ... ok
    test t379u_missing_link_target_is_invalid ... ok
    test t379u_valid_links_pass ... ok
    test write_atomic_source_opens_temp_with_create_new ... ok
    test signoff_passed_refuses_unanswered_person_elevation_and_drift ... ok
    test signoff_passed_refuses_unfinished_jobs_until_named ... ok
    test t381u_lock_shows_in_status_and_observe_still_runs ... ok
    test torn_last_log_line_is_named_and_left_alone ... ok
    test write_commands_on_forged_logs_refuse_without_a_panic ... ok
    test t401u_pack_on_the_shared_branch_prints_one_builder_prompt ... ok
    test t381u_rule_file_changed_mid_pass_locks_the_pass ... ok
    test wrong_order_entries_make_the_page_unreadable ... ok
    test draft_refuses_a_99th_pass ... FAILED
    test t378u_hand_edit_of_a_reused_agents_md_is_invalid ... ok
    test t378u_changed_agents_text_prints_a_new_hashed_file ... ok
    test t378u_unchanged_agents_md_is_reused ... ok
    test t381u_rule_file_change_is_history_for_a_closed_pass_and_the_next_pass_records_it ... ok
    
    failures:
    
    ---- board_escapes_hostile_log_text_everywhere stdout ----
    
    thread 'board_escapes_hostile_log_text_everywhere' (3948) panicked at tests\wf.rs:1804:74:
    called `Result::unwrap()` on an `Err` value: Os { code: 123, kind: InvalidFilename, message: "The filename, directory name, or volume label syntax is incorrect." }
    note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
    
    ---- check_escapes_ansi_cursor_codes_so_a_fail_cannot_repaint_the_screen stdout ----
    
    thread 'check_escapes_ansi_cursor_codes_so_a_fail_cannot_repaint_the_screen' (11212) panicked at tests\wf.rs:425:9:
    check 05.01: fail (dry-run: nothing written)
      check FAIL: sh src/chk.sh
        'sh' is not recognized as an internal or external command,
        operable program or batch file.
      frame ok: changed A .workshop/returns/10.10.10.0401.05.01.md, M src/a.rs, A src/chk.sh
      job w01: done - a
      done when (01): checks pass. -> not met
    
    
    ---- check_stores_at_most_last_40_lines_of_output stdout ----
    
    thread 'check_stores_at_most_last_40_lines_of_output' (12788) panicked at tests\wf.rs:393:5:
    printed report should keep full output: check 05.01: fail
      check FAIL: seq -f L%03g 1 50
        'seq' is not recognized as an internal or external command,
        operable program or batch file.
      frame ok: changed A .workshop/returns/10.10.10.0401.05.01.md, M src/a.rs
      job w01: done - a
      done when (01): checks pass. -> not met
    
    
    ---- planted_file_names_are_escaped_in_views stdout ----
    
    thread 'planted_file_names_are_escaped_in_views' (25808) panicked at tests\wf.rs:1580:44:
    called `Result::unwrap()` on an `Err` value: Os { code: 123, kind: InvalidFilename, message: "The filename, directory name, or volume label syntax is incorrect." }
    
    ---- return_accepts_git_paths_with_spaces_tabs_newlines_and_non_ascii stdout ----
    
    thread 'return_accepts_git_paths_with_spaces_tabs_newlines_and_non_ascii' (13228) panicked at tests\wf.rs:959:50:
    called `Result::unwrap()` on an `Err` value: Os { code: 123, kind: InvalidFilename, message: "The filename, directory name, or volume label syntax is incorrect." }
    
    ---- draft_refuses_a_99th_pass stdout ----
    
    thread 'draft_refuses_a_99th_pass' (13060) panicked at tests\wf.rs:1073:5:
    99-pass test took 18.680114s, want under 10 s
    
    
    failures:
        board_escapes_hostile_log_text_everywhere
        check_escapes_ansi_cursor_codes_so_a_fail_cannot_repaint_the_screen
        check_stores_at_most_last_40_lines_of_output
        draft_refuses_a_99th_pass
        planted_file_names_are_escaped_in_views
        return_accepts_git_paths_with_spaces_tabs_newlines_and_non_ascii
    
    test result: FAILED. 127 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out; finished in 27.87s
    
    
    running 0 tests
    
    test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
    
       Compiling wf v0.1.0 (C:\Users\misg\AppData\Local\Temp\wf-check-18768-96a639bd)
        Finished `test` profile [unoptimized + debuginfo] target(s) in 3.25s
         Running unittests src\lib.rs (target\debug\deps\wf-6f6048d9c6267a7e.exe)
         Running unittests src\main.rs (target\debug\deps\wf-900e32a801e04186.exe)
         Running tests\lab_0404.rs (target\debug\deps\lab_0404-e7c91bf9fa4e5712.exe)
         Running tests\lab_0408.rs (target\debug\deps\lab_0408-4539508266c35895.exe)
         Running tests\lab_0415.rs (target\debug\deps\lab_0415-c17d06aadbcff957.exe)
         Running tests\lab_0419.rs (target\debug\deps\lab_0419-8c9ed2fd87bda803.exe)
         Running tests\lab_0423.rs (target\debug\deps\lab_0423-81339c9ccd2389f6.exe)
         Running tests\page_0407.rs (target\debug\deps\page_0407-c8e836d454a6733a.exe)
         Running tests\page_0408.rs (target\debug\deps\page_0408-1b8e9997ca55673c.exe)
         Running tests\page_0419.rs (target\debug\deps\page_0419-5a2f72fed3971458.exe)
         Running tests\page_0423.rs (target\debug\deps\page_0423-f4887d3a68fbf93b.exe)
         Running tests\page_0424.rs (target\debug\deps\page_0424-5f135c654d77c51e.exe)
         Running tests\page_pack_delegate.rs (target\debug\deps\page_pack_delegate-266f0a94a33db596.exe)
         Running tests\page_render_withdrawn.rs (target\debug\deps\page_render_withdrawn-d5400ee347f59f94.exe)
         Running tests\page_status_withdrawn.rs (target\debug\deps\page_status_withdrawn-96d9833d14e53b9b.exe)
         Running tests\page_why_first.rs (target\debug\deps\page_why_first-1f496b116e105fc9.exe)
         Running tests\wf.rs (target\debug\deps\wf-f6419a392b27fab9.exe)
    error: test failed, to rerun pass `--test wf`
       Doc-tests wf
    error: 1 target failed:
        `--test wf`
  frame ok: changed A .workshop/returns/90.50.10.0424.05.03.md, M src/board.rs, M tests/page_0424.rs
  job w01: done - Read the book row and tests/page_0424.rs at the start commit and recorded the page_0424 run.\u{a}why: The start run exists so a failure that was already there is not blamed on this pass. It serves axiom 9, measure before the change, and axiom 6, the named start is the before picture.\u{a}status: done\u{a}did: Start 1034432b5b4375c0b3af3cd69ccdce386fc06f01. On Windows 10.0.19045, Central Standard Time, at 2026-12-08 11:07:43 CST, cargo test --offline --test page_0424 exited 0. 10 passed, 0 failed. Failing test names: none.\u{a}issues: none
  job w02: done - The book row labels the claimant and shows the lock worker only while a lock holds.\u{a}why: A returned pass still has a claimant after the lock is released. One holder label cannot say both facts. D152 asks for claimed by, and for lock held by only while the page hold is set. It serves axiom 5, the row shows the next facts, and axiom 8, the claim and the lock stay two records.\u{a}status: done\u{a}did: src/board.rs book row. Claim text comes from the current pass claim, or none. Lock text comes from the unreleased page hold. The row prefix, step, next, counts, attention, and unreadable-page lines are unchanged.\u{a}issues: none
  job w03: done - The book tests cover a returned pass before and after lock release.\u{a}why: The checker has to see the claim stay and the lock field go on the same pass. A test that only looks after release cannot show the lock field. It serves axiom 9.\u{a}status: done\u{a}did: tests/page_0424.rs. Existing step and next assertions stay. returned_pass_shows_lock_then_claim_only_after_release locks face 05, returns, checks claimed by bob and lock held by bob, releases, then checks claimed by bob with no lock field and no holder label.\u{a}issues: none
  job w04: done - Ran both packed checks at the start and on this commit. The full suite added no failing name.\u{a}why: The checker needs the same commands, exit codes, and failing names at both commits. It serves axiom 9 and axiom 6.\u{a}status: done\u{a}did: Same OS and CARGO_TARGET_DIR C:\Users\misg\AppData\Local\Temp\target-grok5-0424-labels-2026-12-08. Start full suite at 2026-12-08 11:09:04 CST, cargo test --offline --no-fail-fast exited 101. Tip page_0424 at 2026-12-08 11:09:18 CST exited 0, 11 passed, 0 failed. Tip full suite at 2026-12-08 11:10:31 CST exited 101. Failing names at both full runs: board_escapes_hostile_log_text_everywhere, check_escapes_ansi_cursor_codes_so_a_fail_cannot_repaint_the_screen, check_stores_at_most_last_40_lines_of_output, draft_refuses_a_99th_pass, planted_file_names_are_escaped_in_views, return_accepts_git_paths_with_spaces_tabs_newlines_and_non_ascii.\u{a}issues: none
  done when (01): The focused board tests pass. The full suite adds no failing test name against the baseline on the same OS. A checker can reproduce the before-release and after-release rows from the returned commit. -> not met
  checker note: Baseline on this Windows host, CARGO_TARGET_DIR unset. Start 1034432b5b4375c0b3af3cd69ccdce386fc06f01: cargo test --offline --test page_0424 exit 0, 10 passed, 0 failed. cargo test --offline --no-fail-fast exit 101. Failing names: board_escapes_hostile_log_text_everywhere, check_escapes_ansi_cursor_codes_so_a_fail_cannot_repaint_the_screen, check_stores_at_most_last_40_lines_of_output, draft_refuses_a_99th_pass, planted_file_names_are_escaped_in_views, return_accepts_git_paths_with_spaces_tabs_newlines_and_non_ascii. Return 96a639bd032beec2472202bd6c64246066f42935: cargo test --offline --test page_0424 exit 0, 11 passed, 0 failed. cargo test --offline --no-fail-fast exit 101. Same six names. No new failing name. Returned commit board row while face 05 is held: claimed by bob, lock held by bob, step return, next is the wf check sentence. After release: claimed by bob remains, lock held by is absent, step return and the next sentence remain. The row has no bare holder label.


## 6 signoff
signed off: prima at entry 68  outcome: blocked

## 7 close
```
close record 90.50.10.0424.05.03
pack:       bfa166a0b2b227b38e242278b6808d2dd52b7159191f07f6a74947813cbcfbda
return:     d86160f18fe9e7954c18a935f796e6e118a093d54c81edd19e6b49427503cfe7
commit:     96a639bd032beec2472202bd6c64246066f42935 on grok5/0424-board-labels-2026-12-08 (not merged by wf v0)
check:      by Grok-Check: fail (cargo test --offline --test page_0424 ok; cargo test --offline --no-fail-fast FAIL)
signed off: prima, face 00 prime at entry 68
outcome:    blocked
cards:      w01 accepted, w02 accepted, w03 accepted, w04 accepted
note:       Check seq 60 failed only because the packed full suite exits 101; Grok-Check's own note at seq 60 confirms D152 rows and the same six Windows baseline failures at start 1034432b and return 96a639bd, no new failing name. Prima repeated on Linux: start and return fail the same four names. Done-when met; formal verdict blocked by exit-code check. Carry forward in 05.04 verification (checks: focused page_0424 only).
git: A .workshop/returns/90.50.10.0424.05.03.md, M src/board.rs, M tests/page_0424.rs
```

## 8 notes
entry 45 face 06 (prima): Prime step run by Prima (proxy for sub-lead Codex-2; under construction, sub-lead issue not yet in wf). Read before draft 05.03: face 01 is rewritten for 05.03 (entry 42) with Codex-2's done-when word for word from draft entry 53; the old face 01 (entry 14) was the 05.02 text and its done-when was printed into an earlier local 05.03 pack that was never published. Face 01 had no MVP section; none added. 0408.05.05 also touches src/board.rs; resolve order at pin move. Pack text: pack2.txt (Codex-2 text, return-file path dropped from may-touch). Builder: Grok-5. Branch: grok5/0424-board-labels-2026-12-08. Start: 1034432b (D151). D152.
entry 63 face 06 (prima): proxy for Prime under D156 (under construction): Codex-2 verified the 05.03 return at 96a639bd and Grok-Check entry 60 for publication to packs. Focused tests passed 11; the full suite had the same six failures as the baseline. The official check failed. Signoff and close are for Prime.


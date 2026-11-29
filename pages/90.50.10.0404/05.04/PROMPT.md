=== WORKSHOP JOB 90.50.10.0404.05.04 ===
Pack hash: fb3dfda1f1e5f3c978e2cc6a3a32153675223b6765b59ca6bc8868c2e48bfc0c (log entry 35, 2026-11-29T20:49:33Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0404 04 --as <your-name>
Repo: work   Branch: grok3/wf-v5-strict-why-2026-11-29   Start: 2d2885325184a2cd8053811e15480f5e001c2354
Read first: pages/90.50.10.0404/05.04/AGENTS.md (sha256 a2b14b63db5a), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Close the two holes 05.03 left in template 5: a v5 return must refuse any job with no why block, and new packs must still record template 4 unless a draft names 5, so v5 stays a candidate and the live kit stays v4. This follows 05.03 (checked PASS WITH FIXES, catch rows 41-42). This is not a promotion of v5. Band door: 90.50.10.0400.
Builder: Grok-3. Work branch: grok3/wf-v5-strict-why-2026-11-29, from start 2d2885325184a2cd8053811e15480f5e001c2354 (05.03 tip). Checker: prima-check.
Done when: a v5 return with any one-line job (no why block) or an empty why is refused and the log has return-refused; v1-v4 returns still parse the old way.
Done when: a plain draft packs as template 4 and a draft naming 5 packs as 5; tests/wf.rs new_pack_records_template_version_4 and return_with_missing_parts_is_refused pass without editing tests/wf.rs.
Done when: cargo test --lib, cargo test --test page_why_first and cargo test --test page_0408 pass, and the full suite has no new failure against the start.
Done when: the wf return is filled in the why-first form and pushed on the work branch.

Jobs:
  w01: SETUP. Create grok3/wf-v5-strict-why-2026-11-29 from 2d2885325184a2cd8053811e15480f5e001c2354 and push it. Confirm cargo build succeeds with your own CARGO_TARGET_DIR. The return records the local folder, the start SHA, the target dir, cargo --version and git --version.
  w02: Read, read-only, at the start commit: your 05.03 return (w07, issues found, authority needed next); catch rows 41 and 42 in docs/quality/CATCH-LOG.md on origin/prima/build; src/cmd.rs parse_return and the pack() line that records templates; src/why_first.rs; src/render.rs TEMPLATE_VER, packed_templates and return_template (read only); tests/common/mod.rs where the harness writes a return (read only); tests/wf.rs new_pack_records_template_version_4 and return_with_missing_parts_is_refused (read only). Cite each spot with file:line and say in one line why each hole happened.
  w03: Baseline. At the start commit run cargo test --lib, cargo test --test page_why_first, cargo test --test page_0408, cargo test --test wf new_pack_records_template_version_4, cargo test --test wf return_with_missing_parts_is_refused, and cargo test --no-fail-fast. Put the result lines and the full list of failing test names in the return. Expect the two wf tests to fail.
  w04: Live default stays 4. In src/cmd.rs make pack() record templates "4" unless the draft names template 5 (and refuse an unknown template value with a clear message). Old pages and old packs load and print exactly as before. A test in tests/page_why_first.rs shows a plain draft packs as "4" and a draft naming 5 packs as "5".
  w05: Strict v5. In src/why_first.rs and parse_return, a v5 pack's return is refused (return-refused recorded) when any job is an old one-line job with no why block, or any job block has an empty or placeholder why. v1-v4 keep the first-word rule unchanged. Tests: a v5 return with one legacy line is refused and logged; a v5 return with all why blocks is accepted; a v4 return in the old shape is accepted.
  w06: Pack review stays required only for v5. Confirm a v4 return with no pack review line is still judged by the v4 rules (so return_with_missing_parts_is_refused sees the v4 refusal it expects). A test in tests/page_why_first.rs shows it.
  w07: Decline and partly-done still work under the strict rule: a v5 job with status declined or partly-done and a real why is accepted, is not-done, and a passed signoff still needs --cards plus --note. Re-run your 05.03 decline tests and add one for partly-done if missing.
  w08: The two wf tests. Run cargo test --test wf new_pack_records_template_version_4 and cargo test --test wf return_with_missing_parts_is_refused on your tip. Both pass without any edit to tests/wf.rs. If either still fails, end this job need with the reason and the exact lines a tests/wf.rs owner would change; do not edit tests/wf.rs.
  w09: Fail as designed. Put only your new and changed tests/page_why_first.rs on a worktree of the start commit (no src changes) and run cargo test --test page_why_first there. Remove that worktree after. The return shows which new tests fail at the start and why each fails.
  w10: Full suite. Run cargo test --no-fail-fast at your tip with your own target dir. List every failing test name, and compare to the w03 list: fixed, still failing, new. There must be no new failure. Name OS-only failures (Windows paths, seq, sh) as OS-only with the reason.
  w11: Read-only leftovers for other owners. Write a short table: src/render.rs hashed_label (still lists 2, 3, 4 only; Grok-5 owns render.rs this round), src/board.rs v2/v3 missing-hash sentence (P3), any line in tests/common/mod.rs or tests/wf.rs that would help v5 trials later (Grok-4 owns them). For each: file:line, today, why it matters, who should take it.
  w12: Look back over every why, then write and push the official wf return file this pack names, in the why-first form. Commit by path, trailer Builder: Grok-3, push only grok3/wf-v5-strict-why-2026-11-29.
May touch: src/cmd.rs, src/why_first.rs, tests/page_why_first.rs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test --lib; cargo test --test page_why_first; cargo test --test page_0408; cargo test --test wf new_pack_records_template_version_4; cargo test --test wf return_with_missing_parts_is_refused
Done when (face 01): Done when: a v5 return with any one-line job (no why block) or an empty why is refused and the log has return-refused; v1-v4 returns still parse the old way.
Done when: a plain draft packs as template 4 and a draft naming 5 packs as 5; tests/wf.rs new_pack_records_template_version_4 and return_with_missing_parts_is_refused pass without editing tests/wf.rs.
Done when: cargo test --lib, cargo test --test page_why_first and cargo test --test page_0408 pass, and the full suite has no new failure against the start.
Done when: the wf return is filled in the why-first form and pushed on the work branch.
Stop if: a file outside may touch must change to make a check pass (including src/render.rs, tests/wf.rs, tests/common/mod.rs, templates/); the only way forward makes v5 the live default, weakens P1 withdraw --why, or deletes, skips, ignores or loosens a test; you would edit a file another pack owns this round; you would need to run wf on a real page, or touch .workshop/ or pages/ except the official return file this pack names (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0404/05.04/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0404.05.04.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0404 04 --branch grok3/wf-v5-strict-why-2026-11-29 --commit <sha> --file .workshop/returns/90.50.10.0404.05.04.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

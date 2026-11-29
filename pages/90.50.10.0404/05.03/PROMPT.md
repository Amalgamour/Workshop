=== WORKSHOP JOB 90.50.10.0404.05.03 ===
Pack hash: 5b1c9221a1fdffff067ae0d9a86204d120d0c334113fc1d0b2ba984dab75dec0 (log entry 27, 2026-11-29T19:23:53Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0404 03 --as <your-name>
Repo: work   Branch: pass/90.50.10.0404.05.03   Start: b382c7c5debf274502d1d1f9371815f37915eb96
Read first: pages/90.50.10.0404/05.03/AGENTS.md (sha256 1c15d98bff49), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Implement the why-first trial and the decline outlet in the wf Rust code as a candidate, using the Q1-Q8 defaults in WF-WHY-FIRST.md, with tests. This is not a promotion. Only a later close can promote it. Band door: 90.50.10.0400.
Builder: Grok-3. Work branch already created: grok3/wf-why-first-impl-2026-11-29. Checker: Grok-Check.
Start: b382c7c5debf274502d1d1f9371815f37915eb96 (P1 tip, cloud/wf-withdraw-why-2026-11-29). Build on P1's withdraw code. Stay out of withdraw itself.
Done when: New template version 5 prints a why / status / did / issues block per job, plus pack review, and wf return refuses a missing why (return-refused), on the work branch.
Done when: The Q1-Q8 defaults are in the code. Tests cover the new parse, a decline, pack review, and old v1-v4 packs still parse the old way.
Done when: cargo test --lib and cargo test --test page_why_first and cargo test --test page_0408 pass on the work branch. Existing withdraw tests stay green.
Done when: the wf return file is filled in the why-first form (each job: Why, Did, Issues; then look-back) and pushed.

Jobs:
  w01: SETUP. Confirm you are on grok3/wf-why-first-impl-2026-11-29 at b382c7c5debf274502d1d1f9371815f37915eb96, the branch is pushed, cargo build succeeds, and the return records the local folder, the start SHA, and cargo --version.
  w02: Read, read-only: WF-WHY-FIRST.md sections 1-6 and 9; the cite index; src/cmd.rs parse_return, RETURN_KEYS, jobs_not_done, ret, refuse_passed, signoff; src/render.rs TEMPLATE_VER and packed_templates, at the start commit. The return's task 2 cites each spot with file and line and restates Q1-Q8 in one short list.
  w03: Baseline. Run cargo test --lib and cargo test --test page_0408 at the start commit. Save the result lines. Expect lib 52 passed and page_0408 9 passed (P1 tip). Both result lines go in the return.
  w04: Add src/why_first.rs with the parse helpers: multi-line job blocks; required non-empty why:; status in the Q1 set of five (done, partly-done, declined, need, blocked); required did: and issues:; pack review required and non-placeholder. Unit-test these helpers. cargo test --lib must pass and the new helper tests are named in the return.
  w05: Add template version 5. Bump TEMPLATE_VER to 5. Teach packed_templates to accept 5 and refuse unknown versions as today. Keep v1-v4 byte-for-byte in behaviour. Put the why-first return stub in templates/v5/return.txt (or the path packed_templates uses). A unit test in render.rs shows v5 selects the new return text, v4 is unchanged, and TEMPLATE_VER is 5.
  w06: Change return_template so a v5 pack prints the four-part job stub (why, status, did, issues), not the old first-word line. Old versions keep the old line. A test shows the v5 stub text, and a v4 (or v2) pack still gets the old job line.
  w07: Wire parse_return in src/cmd.rs to use the why_first helpers when the pack's template version is 5 (and only then). A missing why refuses the return and records return-refused. Keep the first-word done|need|blocked rule for v1-v4. Tests in tests/page_why_first.rs prove: a good v5 return is accepted; a v5 return with no why is refused and the log has return-refused; a v4 return in the old shape is still accepted.
  w08: Wire jobs_not_done, ret() elevate, and refuse_passed / signoff for declined and partly-done (Q1, Q8). Elevate those statuses. A passed signoff with a declined job and no --cards + --note is refused. With --cards naming the job carried (or the pack's card word) plus --note why (ref), it may pass. Tests cover both the refuse and the --cards + --note path.
  w09: Update templates/prompt.txt and templates/agents.txt (and v5 copies if you added them) so a new pack tells the builder: write why first, decline is allowed with a report, pack review is required after all jobs, no fake why. Prefer putting why-first wording in the v5 files and leaving the shared templates/prompt.txt and agents.txt safe for older versions if those files are also used by v2.
  w10: Tests in tests/page_why_first.rs, Windows-safe: no std::os::unix; no checks that are only true, grep, or test. Include at least: missing why refuses; declined job is not-done; pack review missing refuses; old v4 still works; after a declined job, signoff passed needs --cards + --note. cargo test --test page_why_first and cargo test --test page_0408 and cargo test --lib all pass, and each new test name is in the return.
  w11: Fail as designed. Put only your new tests/page_why_first.rs on a worktree of the start commit (no src or template changes) and run cargo test --test page_why_first there. Remove that worktree after. The return shows that the new tests fail at the start, and the reason each fails.
  w12: If override-decline needs src/page.rs (KINDS is there), write the exact hook lines in the return (do not edit page.rs). If you found you could finish without a new kind, say why in the return.
  w13: Look back over every why, then write and push the official wf return file this pack names, with the why-first form in the overview. Commit by path, trailer Builder: Grok-3, push only grok3/wf-why-first-impl-2026-11-29.
May touch: src/why_first.rs, src/cmd.rs, src/render.rs, templates/pack.txt, templates/return.txt, templates/prompt.txt, templates/agents.txt, templates/v5/return.txt, templates/v5/agents.txt, templates/v5/prompt.txt, tests/page_why_first.rs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test --lib; cargo test --test page_why_first; cargo test --test page_0408
Done when (face 01): Done when: New template version 5 prints a why / status / did / issues block per job, plus pack review, and wf return refuses a missing why (return-refused), on the work branch.
Done when: The Q1-Q8 defaults are in the code. Tests cover the new parse, a decline, pack review, and old v1-v4 packs still parse the old way.
Done when: cargo test --lib and cargo test --test page_why_first and cargo test --test page_0408 pass on the work branch. Existing withdraw tests stay green.
Done when: the wf return file is filled in the why-first form (each job: Why, Did, Issues; then look-back) and pushed.
Stop if: a file outside may touch must change to make a test pass, except you may write a page.rs hook file in the return and decline or partly-do that one task; the only way forward weakens P1's withdraw --why or the draft withdrawn-skip, or deletes, skips or ignores a test; you would need to run wf on a real page, or touch .workshop/ or pages/ except the official return file this pack names (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0404/05.03/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0404.05.03.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0404 03 --branch pass/90.50.10.0404.05.03 --commit <sha> --file .workshop/returns/90.50.10.0404.05.03.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

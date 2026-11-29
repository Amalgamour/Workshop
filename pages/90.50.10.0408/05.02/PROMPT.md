=== WORKSHOP JOB 90.50.10.0408.05.02 ===
Pack hash: b4f937cc6b37d024c96c2082668b4b424c34ae6c935f587d6888323e8fc2f081 (log entry 16, 2026-11-29T19:23:56Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0408 02 --as <your-name>
Repo: work   Branch: pass/90.50.10.0408.05.02   Start: b382c7c5debf274502d1d1f9371815f37915eb96
Read first: pages/90.50.10.0408/05.02/AGENTS.md (sha256 015b86aab3b5), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Treat a withdrawn pass as final in wf status, and add the missing --why to the two known tests that still call withdraw with no why. This follows 05.01 (withdraw) and P1 (withdraw --why). This is not a promotion. Band door: 90.50.10.0400.
Builder: Grok-5. Work branch already created: grok5/withdrawn-status-and-lab-why-2026-11-29. Checker: Grok-Check.
Start: b382c7c5debf274502d1d1f9371815f37915eb96 (P1 tip, which already has withdraw --why). Do not edit src/cmd.rs, src/render.rs, or tests/page_0408.rs.
Done when: wf status no longer picks a withdrawn pass as the open, active, or next pass, with tests.
Done when: tests/page_0423.rs (the withdraw at the old line 235) and tests/lab_0408.rs (the withdraw at the old line 46, lab added from the Codex branch, then updated) call withdraw with a valid --why, and those tests pass on this branch.
Done when: cargo test --lib, cargo test --test page_0408, cargo test --test page_0423, cargo test --test lab_0408, and cargo test --test page_status_withdrawn all pass.
Done when: the wf return names the leftover src/render.rs gap (do not edit render.rs), and the return is filled in the why-first form and pushed.

Jobs:
  w01: SETUP. Confirm you are on grok5/withdrawn-status-and-lab-why-2026-11-29 at b382c7c5debf274502d1d1f9371815f37915eb96, the branch is pushed, cargo build succeeds, and the return records the local folder, the start SHA, and cargo --version.
  w02: Read, read-only: P1 return issues about status and leftover tests; src/status.rs at the start commit; src/render.rs only as a read (do not edit it); tests/page_0423.rs around the withdraw with no --why; the lab file from the Codex branch at the withdraw with no --why. The return's task 2 cites each spot at the start commit.
  w03: Baseline. Run cargo test --lib, cargo test --test page_0408, and cargo test --test page_0423 withdraw_still_runs_without_a_lockout at the start commit. Expect the last one to fail with missing --why. The three result lines go in the return.
  w04: In src/status.rs, treat withdrawn as final, like closed, everywhere a withdrawn pass is today mistaken for the open pass. Give withdrawn its own next-step sentence: the next act is a new 06 note then a new draft. No filter in src/status.rs treats withdrawn as an open pass.
  w05: Tests in tests/page_status_withdrawn.rs: after a withdraw, status does not list that pass as active, next_step does not ask for signoff, and a new draft can be described as the next act. Windows-safe. cargo test --test page_status_withdrawn passes, and each new test name is in the return.
  w06: In tests/page_0423.rs, add --why to the withdraw that still has none (old line 235; re-pin if the line moved). Keep the test about lockout. Do not change other tests in that file unless one of them also calls withdraw with no why; if you find another, fix it and say so. cargo test --test page_0423 passes on this branch, including withdraw_still_runs_without_a_lockout.
  w07: Add tests/lab_0408.rs from the Codex branch, then add --why at the withdraw (old line 46). Adapt to this tree's test helpers without editing tests/common/mod.rs. Keep the later-claim-refused check. cargo test --test lab_0408 passes on this branch, and the return shows the --why you added.
  w08: Fail as designed for the status tests: put only tests/page_status_withdrawn.rs on a worktree of the start commit (P1 status.rs, no your status change) and run cargo test --test page_status_withdrawn there. Remove that worktree after. The return shows those new tests fail at the start, and the reason each fails.
  w09: Run cargo test --lib, cargo test --test page_0408, cargo test --test page_0423, cargo test --test lab_0408, and cargo test --test page_status_withdrawn on your branch. All five result lines are in the return and all pass.
  w10: Read-only leftover: confirm src/render.rs still treats withdrawn as current. Do not edit render.rs. Put a short table in the return: file:line, today's behaviour, why it is still open, who should take it later.
  w11: Look back over every why, then write and push the official wf return file this pack names, with the why-first form in the overview. Commit by path, trailer Builder: Grok-5, push only grok5/withdrawn-status-and-lab-why-2026-11-29.
May touch: src/status.rs, tests/page_0423.rs, tests/lab_0408.rs, tests/page_status_withdrawn.rs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test --lib; cargo test --test page_0408; cargo test --test page_0423; cargo test --test lab_0408; cargo test --test page_status_withdrawn
Done when (face 01): Done when: wf status no longer picks a withdrawn pass as the open, active, or next pass, with tests.
Done when: tests/page_0423.rs (the withdraw at the old line 235) and tests/lab_0408.rs (the withdraw at the old line 46, lab added from the Codex branch, then updated) call withdraw with a valid --why, and those tests pass on this branch.
Done when: cargo test --lib, cargo test --test page_0408, cargo test --test page_0423, cargo test --test lab_0408, and cargo test --test page_status_withdrawn all pass.
Done when: the wf return names the leftover src/render.rs gap (do not edit render.rs), and the return is filled in the why-first form and pushed.
Stop if: a file outside may touch must change to make a test pass (including tests/common/mod.rs or src/render.rs); the only way forward weakens the lockout, or deletes, skips or ignores a test; you would touch P2 or P3 files, or Grok-3 or Grok-4 files; you would need to run wf on a real page, or touch .workshop/ or pages/ except the official return file this pack names (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0408/05.02/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0408.05.02.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0408 02 --branch pass/90.50.10.0408.05.02 --commit <sha> --file .workshop/returns/90.50.10.0408.05.02.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

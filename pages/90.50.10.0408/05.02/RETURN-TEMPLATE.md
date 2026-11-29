# Return 90.50.10.0408.05.02
pack: b4f937cc6b37d024c96c2082668b4b424c34ae6c935f587d6888323e8fc2f081
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - SETUP. Confirm you are on grok5/withdrawn-status-and-lab-why-2026-11-29 at b382c7c5debf274502d1d1f9371815f37915eb96, the branch is pushed, cargo build succeeds, and the return records the local folder, the start SHA, and cargo --version.
w02: <done | need | blocked> - Read, read-only: P1 return issues about status and leftover tests; src/status.rs at the start commit; src/render.rs only as a read (do not edit it); tests/page_0423.rs around the withdraw with no --why; the lab file from the Codex branch at the withdraw with no --why. The return's task 2 cites each spot at the start commit.
w03: <done | need | blocked> - Baseline. Run cargo test --lib, cargo test --test page_0408, and cargo test --test page_0423 withdraw_still_runs_without_a_lockout at the start commit. Expect the last one to fail with missing --why. The three result lines go in the return.
w04: <done | need | blocked> - In src/status.rs, treat withdrawn as final, like closed, everywhere a withdrawn pass is today mistaken for the open pass. Give withdrawn its own next-step sentence: the next act is a new 06 note then a new draft. No filter in src/status.rs treats withdrawn as an open pass.
w05: <done | need | blocked> - Tests in tests/page_status_withdrawn.rs: after a withdraw, status does not list that pass as active, next_step does not ask for signoff, and a new draft can be described as the next act. Windows-safe. cargo test --test page_status_withdrawn passes, and each new test name is in the return.
w06: <done | need | blocked> - In tests/page_0423.rs, add --why to the withdraw that still has none (old line 235; re-pin if the line moved). Keep the test about lockout. Do not change other tests in that file unless one of them also calls withdraw with no why; if you find another, fix it and say so. cargo test --test page_0423 passes on this branch, including withdraw_still_runs_without_a_lockout.
w07: <done | need | blocked> - Add tests/lab_0408.rs from the Codex branch, then add --why at the withdraw (old line 46). Adapt to this tree's test helpers without editing tests/common/mod.rs. Keep the later-claim-refused check. cargo test --test lab_0408 passes on this branch, and the return shows the --why you added.
w08: <done | need | blocked> - Fail as designed for the status tests: put only tests/page_status_withdrawn.rs on a worktree of the start commit (P1 status.rs, no your status change) and run cargo test --test page_status_withdrawn there. Remove that worktree after. The return shows those new tests fail at the start, and the reason each fails.
w09: <done | need | blocked> - Run cargo test --lib, cargo test --test page_0408, cargo test --test page_0423, cargo test --test lab_0408, and cargo test --test page_status_withdrawn on your branch. All five result lines are in the return and all pass.
w10: <done | need | blocked> - Read-only leftover: confirm src/render.rs still treats withdrawn as current. Do not edit render.rs. Put a short table in the return: file:line, today's behaviour, why it is still open, who should take it later.
w11: <done | need | blocked> - Look back over every why, then write and push the official wf return file this pack names, with the why-first form in the overview. Commit by path, trailer Builder: Grok-5, push only grok5/withdrawn-status-and-lab-why-2026-11-29.
proof: <commits, tests run and what they showed>
design review: <the design files you compared your work against (at least docs/AXIOMS.md and docs/DESIGN.md in the kit), what matched, and any place it differs; t416u>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

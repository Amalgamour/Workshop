WORKSHOP PACK 90.50.10.0408.05.02
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0408 (withdraw a packed pass nobody has claimed)
prime:       prima
predecessor: 05.01
repo:        work
start:       b382c7c5debf274502d1d1f9371815f37915eb96
branch:      pass/90.50.10.0408.05.02
return file: .workshop/returns/90.50.10.0408.05.02.md
grant:       src/cmd.rs, src/lib.rs, src/page.rs, tests/page_0408.rs, src/status.rs, tests/page_0423.rs, tests/lab_0408.rs, tests/page_status_withdrawn.rs (t461u, t651u (Director: issue packs via wf); run by Prima as Director proxy for Matthew t641u/t651u, under construction)
axioms:      1.6.7.9
outcome:     wf status no longer picks a withdrawn pass as the open, active, or next pass, with tests; tests/page_0423.rs and tests/lab_0408.rs call withdraw with a valid --why and those tests pass on this branch; cargo test --lib, cargo test --test page_0408, cargo test --test page_0423, cargo test --test lab_0408, and cargo test --test page_status_withdrawn all pass; the return names the leftover src/render.rs gap and you have not edited render.rs
overview:    Builder: Grok-5. Checker: Grok-Check. This wf pack (90.50.10.0408.05.02) replaces the hand-written G5 prompt on work page 2026-11-29b (t651u). Work branch already created, keep using it: grok5/withdrawn-status-and-lab-why-2026-11-29. wf will also print pass/90.50.10.0408.05.02 as the formal pack branch; do not create that pass/ branch, and push only the grok5 branch. Start is P1 tip b382c7c5, which already has withdraw --why. Do not edit src/cmd.rs, src/render.rs, or tests/page_0408.rs. P2 owns tests/common/mod.rs, tests/wf.rs and tests/page_0407.rs. P3 owns src/board.rs and tests/page_0424.rs. Leave all of those alone. Return format (why-first, t637u): each job in the return has, in order, Why (your why-first answer and the axioms it serves), Did (status first: done / partly done / declined, then what you did), and Issues (or none). After the jobs: not done, issues found, noticed, authority needed next, and a look-back on all the whys. The official return file is the one this pack prints. Keep any commits already on the grok5 branch that fit this pack; redo or drop the ones that do not, and say which in the return.
jobs:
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
may touch:   src/status.rs, tests/page_0423.rs, tests/lab_0408.rs, tests/page_status_withdrawn.rs
must not:    anything outside may touch (the return check refuses it)
checks:      cargo test --lib; cargo test --test page_0408; cargo test --test page_0423; cargo test --test lab_0408; cargo test --test page_status_withdrawn   (one command each, split by ;)
done when:   Done when: wf status no longer picks a withdrawn pass as the open, active, or next pass, with tests.
Done when: tests/page_0423.rs (the withdraw at the old line 235) and tests/lab_0408.rs (the withdraw at the old line 46, lab added from the Codex branch, then updated) call withdraw with a valid --why, and those tests pass on this branch.
Done when: cargo test --lib, cargo test --test page_0408, cargo test --test page_0423, cargo test --test lab_0408, and cargo test --test page_status_withdrawn all pass.
Done when: the wf return names the leftover src/render.rs gap (do not edit render.rs), and the return is filled in the why-first form and pushed.
stop if:     a file outside may touch must change to make a test pass (including tests/common/mod.rs or src/render.rs); the only way forward weakens the lockout, or deletes, skips or ignores a test; you would touch P2 or P3 files, or Grok-3 or Grok-4 files; you would need to run wf on a real page, or touch .workshop/ or pages/ except the official return file this pack names
pins (Prime read these before drafting; checked again at release):
  face 04:        none
  face 06:        entry 14, hash e18263979eb3
  last closed 05: 05.01 closed at entry 11
sources:
  face 01:        v2 entry 13 hash 49fb6c15cba1
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

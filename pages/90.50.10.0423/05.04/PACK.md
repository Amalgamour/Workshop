WORKSHOP PACK 90.50.10.0423.05.04
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0423 (one-worker)
prime:       prima
predecessor: 05.03
repo:        work
start:       b382c7c5debf274502d1d1f9371815f37915eb96
branch:      pass/90.50.10.0423.05.04
return file: .workshop/returns/90.50.10.0423.05.04.md
grant:       src/cmd.rs, src/page.rs, src/lib.rs, tests/page_0423.rs, tests/common/mod.rs, tests/wf.rs, tests/page_0408.rs, tests/lab_0404.rs, tests/page_0407.rs, src/pack_delegate.rs, tests/page_pack_delegate.rs (t562u, t584s2361 typed by Prima for Matthew, t628u (Director approved the 0407 grant); run by Prima as Director proxy, under construction (t641u), t651u (Director: issue packs via wf); run by Prima as Director proxy for Matthew t641u/t651u, under construction)
axioms:      1.7.8.9
outcome:     may_pack(page, who) is true for the page Prime, or for a live pack-delegate on that page, and false for anyone else, with tests; a pack-delegate cannot signoff, close, set-prime, withdraw, grant, or publish-pack (tests, and help text); Prime stays Prime; cargo test --lib and cargo test --test page_pack_delegate pass, and cargo test --test page_0408 still passes; the exact cmd.rs hook for pack() is written in the return (do not edit src/cmd.rs)
overview:    Builder: Grok-4. Checker: Grok-Check. This wf pack (90.50.10.0423.05.04) replaces the hand-written G4 prompt on work page 2026-11-29b (t651u). Work branch already created, keep using it: grok4/wf-pack-only-role-2026-11-29. wf will also print pass/90.50.10.0423.05.04 as the formal pack branch; do not create that pass/ branch, and push only the grok4 branch. Start is P1 tip b382c7c5. Do not edit src/cmd.rs; write the exact pack() hook in the return. Return format (why-first, t637u): each job in the return has, in order, Why (your why-first answer and the axioms it serves), Did (status first: done / partly done / declined, then what you did), and Issues (or none). After the jobs: not done, issues found, noticed, authority needed next, and a look-back on all the whys. The official return file is the one this pack prints. Keep any commits already on the grok4 branch that fit this pack; redo or drop the ones that do not, and say which in the return.
jobs:
  w01: SETUP. Confirm you are on grok4/wf-pack-only-role-2026-11-29 at b382c7c5debf274502d1d1f9371815f37915eb96, the branch is pushed, cargo build succeeds, and the return records the local folder, the start SHA, and cargo --version.
  w02: Read, read-only: the pyramid of roles, SUB-LEADS.md Codex section, the 0701 frame, set_prime and pack() at the start commit, KINDS in page.rs, and lib.rs help and dispatch. The return's task 2 cites those spots and names why set-prime is the wrong fix.
  w03: Baseline. Run cargo test --lib and cargo test --test page_0408 at the start commit. Save the result lines in the return.
  w04: Add src/pack_delegate.rs with may_pack, the grant and revoke rules, and unit tests for those rules. cargo test --lib passes and the new unit tests are named in the return.
  w05: Add the pack-delegate log kind in src/page.rs, with replay so a later load still sees the live delegate. Old logs without that kind still load. A test writes a pack-delegate entry, reloads the page, and may_pack agrees; a page with no such entry still loads.
  w06: Add the wf set-pack-delegate command in src/lib.rs (help + dispatch) calling pack_delegate.rs, not cmd.rs. Require --ref. Only the person or the current Prime may grant or revoke. wf help shows the new line (a test asserts it), and tests cover grant, revoke, and refusal by a stranger.
  w07: Write the exact cmd.rs change to call may_pack from pack() in the return, with start-commit line numbers and the replacement lines. No other cmd.rs edits in the hook. Do not edit src/cmd.rs.
  w08: Tests in tests/page_pack_delegate.rs, Windows-safe, including a 0701-shaped case: a sub-lead can be a pack-delegate and still cannot signoff or close. cargo test --test page_pack_delegate and cargo test --lib and cargo test --test page_0408 all pass, and each new test name is in the return.
  w09: Fail as designed. Put only your new tests/page_pack_delegate.rs on a worktree of the start commit (no src changes) and run cargo test --test page_pack_delegate there. Remove that worktree after. The return shows that the new tests fail at the start, and the reason each fails.
  w10: Confirm, read-only, that src/cmd.rs pack() still has only the Prime check. Do not edit it. Note in the return that end-to-end wf pack as a delegate waits on the hook being applied in a later pass (t643u). Cite pack() at your tip.
  w11: Look back over every why, then write and push the official wf return file this pack names, with the why-first form in the overview. Commit by path, trailer Builder: Grok-4, push only grok4/wf-pack-only-role-2026-11-29.
may touch:   src/pack_delegate.rs, src/lib.rs, src/page.rs, tests/page_pack_delegate.rs
must not:    anything outside may touch (the return check refuses it)
checks:      cargo test --lib; cargo test --test page_pack_delegate; cargo test --test page_0408   (one command each, split by ;)
done when:   Done when: may_pack(page, who) is true for the page Prime, or for a live pack-delegate on that page, and false for anyone else, with tests.
Done when: a pack-delegate cannot signoff, close, set-prime, withdraw, grant, or publish-pack (tests, and help text).
Done when: cargo test --lib and cargo test --test page_pack_delegate pass, and cargo test --test page_0408 still passes.
Done when: the exact cmd.rs hook for pack() is written, and the wf return file is filled in the why-first form and pushed.
stop if:     a file outside may touch must change to make a test pass, except you may put that change in the hook text in the return and partly-do or decline that task; you would make the sub-lead Prime, or allow the delegate to close or sign off; you would edit src/cmd.rs, or weaken P1 withdraw tests, or delete, skip or ignore a test; you would need to run wf on a real page, or touch .workshop/ or pages/ except the official return file this pack names
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 14, hash 6d65da52f668
  face 06:        entry 37, hash 811e3f693379
  last closed 05: 05.03 closed at entry 33
sources:
  face 01:        v4 entry 36 hash 9091bbd21240
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

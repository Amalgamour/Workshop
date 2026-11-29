# Return 90.50.10.0423.05.04
pack: 5aab27a806301a3ddeea1a8f23ffb3a448f3522fc395147bf39b554f2d8e7f1d
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - SETUP. Confirm you are on grok4/wf-pack-only-role-2026-11-29 at b382c7c5debf274502d1d1f9371815f37915eb96, the branch is pushed, cargo build succeeds, and the return records the local folder, the start SHA, and cargo --version.
w02: <done | need | blocked> - Read, read-only: the pyramid of roles, SUB-LEADS.md Codex section, the 0701 frame, set_prime and pack() at the start commit, KINDS in page.rs, and lib.rs help and dispatch. The return's task 2 cites those spots and names why set-prime is the wrong fix.
w03: <done | need | blocked> - Baseline. Run cargo test --lib and cargo test --test page_0408 at the start commit. Save the result lines in the return.
w04: <done | need | blocked> - Add src/pack_delegate.rs with may_pack, the grant and revoke rules, and unit tests for those rules. cargo test --lib passes and the new unit tests are named in the return.
w05: <done | need | blocked> - Add the pack-delegate log kind in src/page.rs, with replay so a later load still sees the live delegate. Old logs without that kind still load. A test writes a pack-delegate entry, reloads the page, and may_pack agrees; a page with no such entry still loads.
w06: <done | need | blocked> - Add the wf set-pack-delegate command in src/lib.rs (help + dispatch) calling pack_delegate.rs, not cmd.rs. Require --ref. Only the person or the current Prime may grant or revoke. wf help shows the new line (a test asserts it), and tests cover grant, revoke, and refusal by a stranger.
w07: <done | need | blocked> - Write the exact cmd.rs change to call may_pack from pack() in the return, with start-commit line numbers and the replacement lines. No other cmd.rs edits in the hook. Do not edit src/cmd.rs.
w08: <done | need | blocked> - Tests in tests/page_pack_delegate.rs, Windows-safe, including a 0701-shaped case: a sub-lead can be a pack-delegate and still cannot signoff or close. cargo test --test page_pack_delegate and cargo test --lib and cargo test --test page_0408 all pass, and each new test name is in the return.
w09: <done | need | blocked> - Fail as designed. Put only your new tests/page_pack_delegate.rs on a worktree of the start commit (no src changes) and run cargo test --test page_pack_delegate there. Remove that worktree after. The return shows that the new tests fail at the start, and the reason each fails.
w10: <done | need | blocked> - Confirm, read-only, that src/cmd.rs pack() still has only the Prime check. Do not edit it. Note in the return that end-to-end wf pack as a delegate waits on the hook being applied in a later pass (t643u). Cite pack() at your tip.
w11: <done | need | blocked> - Look back over every why, then write and push the official wf return file this pack names, with the why-first form in the overview. Commit by path, trailer Builder: Grok-4, push only grok4/wf-pack-only-role-2026-11-29.
proof: <commits, tests run and what they showed>
design review: <the design files you compared your work against (at least docs/AXIOMS.md and docs/DESIGN.md in the kit), what matched, and any place it differs; t416u>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

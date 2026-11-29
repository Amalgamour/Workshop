=== WORKSHOP JOB 90.50.10.0423.05.04 ===
Pack hash: 5aab27a806301a3ddeea1a8f23ffb3a448f3522fc395147bf39b554f2d8e7f1d (log entry 39, 2026-11-29T19:23:56Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0423 04 --as <your-name>
Repo: work   Branch: pass/90.50.10.0423.05.04   Start: b382c7c5debf274502d1d1f9371815f37915eb96
Read first: pages/90.50.10.0423/05.04/AGENTS.md (sha256 3652edcfa2f5), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Implement the pack-only delegate role as a candidate, so a sub-lead such as Codex can pack a page without being made Prime. This fixes the set-prime scaffolding gap on 0701 (t640u, t643u). This is not a promotion. Prime stays Prime. Band door: 90.50.10.0400.
Builder: Grok-4. Work branch already created: grok4/wf-pack-only-role-2026-11-29. Checker: Grok-Check.
Start: b382c7c5debf274502d1d1f9371815f37915eb96 (P1 tip). Do not edit src/cmd.rs (that file belongs to Grok-3 / 0404.05.03). Write the exact pack() hook in the return instead.
Done when: may_pack(page, who) is true for the page Prime, or for a live pack-delegate on that page, and false for anyone else, with tests.
Done when: a pack-delegate cannot signoff, close, set-prime, withdraw, grant, or publish-pack (tests, and help text).
Done when: cargo test --lib and cargo test --test page_pack_delegate pass, and cargo test --test page_0408 still passes.
Done when: the exact cmd.rs hook for pack() is written, and the wf return file is filled in the why-first form and pushed.

Jobs:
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
May touch: src/pack_delegate.rs, src/lib.rs, src/page.rs, tests/page_pack_delegate.rs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test --lib; cargo test --test page_pack_delegate; cargo test --test page_0408
Done when (face 01): Done when: may_pack(page, who) is true for the page Prime, or for a live pack-delegate on that page, and false for anyone else, with tests.
Done when: a pack-delegate cannot signoff, close, set-prime, withdraw, grant, or publish-pack (tests, and help text).
Done when: cargo test --lib and cargo test --test page_pack_delegate pass, and cargo test --test page_0408 still passes.
Done when: the exact cmd.rs hook for pack() is written, and the wf return file is filled in the why-first form and pushed.
Stop if: a file outside may touch must change to make a test pass, except you may put that change in the hook text in the return and partly-do or decline that task; you would make the sub-lead Prime, or allow the delegate to close or sign off; you would edit src/cmd.rs, or weaken P1 withdraw tests, or delete, skip or ignore a test; you would need to run wf on a real page, or touch .workshop/ or pages/ except the official return file this pack names (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0423/05.04/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0423.05.04.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0423 04 --branch pass/90.50.10.0423.05.04 --commit <sha> --file .workshop/returns/90.50.10.0423.05.04.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

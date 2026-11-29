# Return 90.50.10.0423.05.06
pack: e6e19b8d2a012e632739e3c486fafd3b18ff2e5ec237a94ee55341baa7e5c1f5
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - SETUP. Create grok4/pack-hook-2026-11-29 from 14f8adbda322e1dfbc6a8b6c1fb962d1d526afbf and push it. Record the folder, the start SHA, the OS, and git --version. Use a CARGO_TARGET_DIR only this branch uses.
why: the hook has to land on the tree that already has must_may_pack. This start is that tree. 5d37e990 does not have the module.
w02: <done | need | blocked> - Read src/cmd.rs pack() at line 363 and the must_be at line 365. Read src/pack_delegate.rs must_may_pack at line 18. Read tests/page_pack_delegate.rs:65-84. Do not edit yet. Quote the must_be line and the comment at line 73 in the return.
why: the seat is one line, and the test currently does not call pack.
w03: <done | need | blocked> - Run the three checks at this start, before any edit, and paste each command and exit code. The two git greps exit non-zero here. cargo test --test page_pack_delegate exits 0 (6 passed on the 2026-11-29 Windows run).
why: a check that already passes on the broken tree is not the gate. The greps are the gates. The cargo line is keep-green.
w04: <done | need | blocked> - In pub fn pack, replace must_be(p, who, "prime")?; with crate::pack_delegate::must_may_pack(p, who)?;. No other edit in src/cmd.rs. No new use line.
why: that is the carried w10 line. Close and publish-pack stay as they are until Matthew picks.
w05: <done | need | blocked> - In delegate_may_pack_and_cannot_signoff_close_set_prime_withdraw_grant_or_publish_pack, delete the comment that the pack call waits. After the delegate is set, pack as Codex with the same held pack call prime_still_packs uses, and assert a pack entry in the log. Keep the refusals for signoff, close, set-prime, withdraw, grant, and publish-pack. Bob in prime_still_packs still matches "only the prime", which the new refusal still contains.
why: may_pack is not pack(). The carried hole is the command.
w06: <done | need | blocked> - Run the three checks on the tip. Paste each command and exit code. All three exit 0. Paste git diff --name-only 14f8adbda322e1dfbc6a8b6c1fb962d1d526afbf..HEAD. Only src/cmd.rs, tests/page_pack_delegate.rs, and the return may appear.
why: the hook grep and the comment grep are the gates that failed at the start. The cargo run shows the Codex pack call holds.
w07: <done | need | blocked> - Write and push the official return on grok4/pack-hook-2026-11-29. Trailer Builder: Grok-4.
why: Prima files the page from that file.
proof: <commits, tests run and what they showed>
design review: <the design files you compared your work against (at least docs/AXIOMS.md and docs/DESIGN.md in the kit), what matched, and any place it differs; t416u>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

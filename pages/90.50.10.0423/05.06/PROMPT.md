=== WORKSHOP JOB 90.50.10.0423.05.06 ===
Pack hash: e6e19b8d2a012e632739e3c486fafd3b18ff2e5ec237a94ee55341baa7e5c1f5 (log entry 62, 2026-11-29T22:58:39Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0423 06 --as <your-name>
Repo: work   Branch: grok4/pack-hook-2026-11-29   Start: 14f8adbda322e1dfbc6a8b6c1fb962d1d526afbf
Read first: pages/90.50.10.0423/05.06/AGENTS.md (sha256 5a6d31d7948a), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: pack() calls crate::pack_delegate::must_may_pack, so the live pack-delegate can pack and a stranger still cannot; close and publish-pack are unchanged
Builder: Grok-4. Pack drafted by Checker-1 (0707.05.03, docs/checks/ at a1a1754e); reviewed and issued by Prima (t676u, t677u).
Done when: pack() uses must_may_pack, a stranger is still refused, and delegate_may_pack_and_cannot_signoff_close_set_prime_withdraw_grant_or_publish_pack packs as Codex and still refuses signoff, close, set-prime, withdraw, grant, and publish-pack.
Done when: the three checks pass on the tip, and the official return is on grok4/pack-hook-2026-11-29.

Jobs:
  w01: SETUP. Create grok4/pack-hook-2026-11-29 from 14f8adbda322e1dfbc6a8b6c1fb962d1d526afbf and push it. Record the folder, the start SHA, the OS, and git --version. Use a CARGO_TARGET_DIR only this branch uses.
why: the hook has to land on the tree that already has must_may_pack. This start is that tree. 5d37e990 does not have the module.
  w02: Read src/cmd.rs pack() at line 363 and the must_be at line 365. Read src/pack_delegate.rs must_may_pack at line 18. Read tests/page_pack_delegate.rs:65-84. Do not edit yet. Quote the must_be line and the comment at line 73 in the return.
why: the seat is one line, and the test currently does not call pack.
  w03: Run the three checks at this start, before any edit, and paste each command and exit code. The two git greps exit non-zero here. cargo test --test page_pack_delegate exits 0 (6 passed on the 2026-11-29 Windows run).
why: a check that already passes on the broken tree is not the gate. The greps are the gates. The cargo line is keep-green.
  w04: In pub fn pack, replace must_be(p, who, "prime")?; with crate::pack_delegate::must_may_pack(p, who)?;. No other edit in src/cmd.rs. No new use line.
why: that is the carried w10 line. Close and publish-pack stay as they are until Matthew picks.
  w05: In delegate_may_pack_and_cannot_signoff_close_set_prime_withdraw_grant_or_publish_pack, delete the comment that the pack call waits. After the delegate is set, pack as Codex with the same held pack call prime_still_packs uses, and assert a pack entry in the log. Keep the refusals for signoff, close, set-prime, withdraw, grant, and publish-pack. Bob in prime_still_packs still matches "only the prime", which the new refusal still contains.
why: may_pack is not pack(). The carried hole is the command.
  w06: Run the three checks on the tip. Paste each command and exit code. All three exit 0. Paste git diff --name-only 14f8adbda322e1dfbc6a8b6c1fb962d1d526afbf..HEAD. Only src/cmd.rs, tests/page_pack_delegate.rs, and the return may appear.
why: the hook grep and the comment grep are the gates that failed at the start. The cargo run shows the Codex pack call holds.
  w07: Write and push the official return on grok4/pack-hook-2026-11-29. Trailer Builder: Grok-4.
why: Prima files the page from that file.
May touch: src/cmd.rs, tests/page_pack_delegate.rs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: git grep -q -F -e "crate::pack_delegate::must_may_pack(p, who)?" -- src/cmd.rs; git grep -q -F -e "waits on the cmd.rs hook" -- tests/page_pack_delegate.rs && exit 1 || exit 0; cargo test --test page_pack_delegate --offline
Done when (face 01): Done when: pack() uses must_may_pack, a stranger is still refused, and delegate_may_pack_and_cannot_signoff_close_set_prime_withdraw_grant_or_publish_pack packs as Codex and still refuses signoff, close, set-prime, withdraw, grant, and publish-pack.
Done when: the three checks pass on the tip, and the official return is on grok4/pack-hook-2026-11-29.
Stop if: the must_be line inside pub fn pack is not the one at src/cmd.rs:365; the fix needs a file outside may touch; you would change close or publish-pack; you would weaken a test or delete the comment without adding the Codex pack call (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0423/05.06/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0423.05.06.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0423 06 --branch grok4/pack-hook-2026-11-29 --commit <sha> --file .workshop/returns/90.50.10.0423.05.06.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

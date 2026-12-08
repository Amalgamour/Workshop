WORKSHOP PACK 90.50.10.0423.05.06
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0423 (one-worker)
prime:       prima
predecessor: 05.05
repo:        work
start:       14f8adbda322e1dfbc6a8b6c1fb962d1d526afbf
branch:      grok4/pack-hook-2026-11-29
return file: .workshop/returns/90.50.10.0423.05.06.md
grant:       src/cmd.rs, src/page.rs, src/lib.rs, tests/page_0423.rs, tests/common/mod.rs, tests/wf.rs, tests/page_0408.rs, tests/lab_0404.rs, tests/page_0407.rs, src/pack_delegate.rs, tests/page_pack_delegate.rs (t562u, t584s2361 typed by Prima for Matthew, t628u (Director approved the 0407 grant); run by Prima as Director proxy, under construction (t641u), t651u (Director: issue packs via wf); run by Prima as Director proxy for Matthew t641u/t651u, under construction)
axioms:      1.4.6.7.9
outcome:     pack() calls crate::pack_delegate::must_may_pack, so the live pack-delegate can pack and a stranger still cannot; close and publish-pack are unchanged
overview:    Builder: Grok-4. Why this pass exists: 05.05 carried w10. must_may_pack already exists on this start (src/pack_delegate.rs:18) and pack() still calls must_be(p, who, "prime") at src/cmd.rs:365. The test at tests/page_pack_delegate.rs:73 says the real pack call waits on that hook. Seat the one line, and make that test pack as Codex. Do not add a who-check to close or publish-pack. That question is with Matthew. Work branch grok4/pack-hook-2026-11-29 from this start. Push only that branch. Trailer: Builder: Grok-4. If wf claim or wf return cannot be run, push the return file and say so. Why-first return: each job starts done, need, or blocked, then why, did, issues. A decline starts with need. Must not touch (from the draft): src/pack_delegate.rs, src/lib.rs, src/page.rs, src/render.rs, tests/wf.rs, templates/, docs/spec/template-fields/, close, publish-pack. Safety (verbatim): stage files by path only (never add -A/./commit -a); push only to the granted branch, never merge into main, never force push; never print, copy or commit a token/password/key; report where without its value.
jobs:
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
may touch:   src/cmd.rs, tests/page_pack_delegate.rs
must not:    anything outside may touch (the return check refuses it)
checks:      git grep -q -F -e "crate::pack_delegate::must_may_pack(p, who)?" -- src/cmd.rs; git grep -q -F -e "waits on the cmd.rs hook" -- tests/page_pack_delegate.rs && exit 1 || exit 0; cargo test --test page_pack_delegate --offline   (one command each, split by ;)
done when:   Done when: pack() uses must_may_pack, a stranger is still refused, and delegate_may_pack_and_cannot_signoff_close_set_prime_withdraw_grant_or_publish_pack packs as Codex and still refuses signoff, close, set-prime, withdraw, grant, and publish-pack.
Done when: the three checks pass on the tip, and the official return is on grok4/pack-hook-2026-11-29.
stop if:     the must_be line inside pub fn pack is not the one at src/cmd.rs:365; the fix needs a file outside may touch; you would change close or publish-pack; you would weaken a test or delete the comment without adding the Codex pack call
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 14, hash 6d65da52f668
  face 06:        entry 59, hash b7060cc0a6a5
  last closed 05: 05.05 closed at entry 58
sources:
  face 01:        v6 entry 60 hash 8ed74dbc684e
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

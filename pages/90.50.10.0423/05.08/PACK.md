WORKSHOP PACK 90.50.10.0423.05.08
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0423 (one-worker)
prime:       prima
predecessor: 05.07
repo:        work
start:       bc8308b8b398e001b561abf1fc4179d0ca8923a0
branch:      grok4/0423-close-who-2026-11-30
return file: .workshop/returns/90.50.10.0423.05.08.md
grant:       src/cmd.rs, src/page.rs, src/lib.rs, tests/page_0423.rs, tests/common/mod.rs, tests/wf.rs, tests/page_0408.rs, tests/lab_0404.rs, tests/page_0407.rs, src/pack_delegate.rs, tests/page_pack_delegate.rs, .workshop/returns/90.50.10.0404.05.03.md, .workshop/returns/90.50.10.0404.05.04.md, .workshop/returns/90.50.10.0404.05.05.md, .workshop/returns/90.50.10.0408.05.02.md, .workshop/returns/90.50.10.0408.05.03.md, .workshop/returns/90.50.10.0408.05.04.md, .workshop/returns/90.50.10.0423.05.05.md, reports/cloud/2026-11-29/P2-0423-05.04-DRAFT.txt, reports/cloud/2026-11-29/P2-0423-0504-RETURN.md, src/render.rs, src/status.rs, src/why_first.rs, templates/v5/agents.txt, templates/v5/prompt.txt, templates/v5/return.txt, tests/lab_0408.rs, tests/page_render_withdrawn.rs, tests/page_status_withdrawn.rs, tests/page_why_first.rs, .workshop/returns/90.50.10.0423.05.07.md, tests/page_close_who.rs, .workshop/returns/90.50.10.0423.05.08.md (t562u, t584s2361 typed by Prima for Matthew, t628u (Director approved the 0407 grant); run by Prima as Director proxy, under construction (t641u), t651u (Director: issue packs via wf); run by Prima as Director proxy for Matthew t641u/t651u, under construction, proxy for Matthew t641u, merge pass t690u and t699u (12:44 PM EST Nov 30), the paths git merge brings in for 0423.05.07, under construction, proxy for Matthew t641u, under construction; follow-on 90.50.10.0423.05.08 (t734u, t737u 5:21 PM EST, t738u 5:26 PM EST))
axioms:      1.4.6.9
outcome:     A non-prime cannot close a pass after a prime signoff, and a non-prime cannot publish-pack. The test lives in its own file so this pass does not share tests/wf.rs with the 0404 guard. The failure names are no newer than the start list.
overview:    Builder: Grok-4. Why this pass exists: Matthew ruled that only Prime closes and runs publish-pack (6:05 PM EST Nov 29). 0423.05.07 took the pass number this card used to carry, so this pass is 05.08. On this start, close at src/cmd.rs:1130 takes who, calls lock_block, and does not call must_be. signoff at src/cmd.rs:1074 does call must_be(p, who, "prime"). publish_pack at src/cmd.rs:857 has no who parameter. src/lib.rs:218 calls refuse_if_delegate and then publish_pack before need_who at line 242. Add the prime refusal on close. For publish-pack, pass who through from lib.rs if that is a signature change inside these two files. If the refusal cannot be made inside src/cmd.rs and src/lib.rs, this job is need and Matthew decides. Do not invent a signature in prose and call it done. The new test is tests/page_close_who.rs, not tests/wf.rs, so it does not collide with Grok-3's guard edit. The test name is fn non_prime_close_is_refused. It must refuse a stranger closing after a prime signoff, and it must refuse a non-prime publish-pack. Write your own why. This pack does not supply it. A decline starts with need, the reason, and who decides. This start is the closed P3 tip. P3 did not edit src/cmd.rs or src/lib.rs, so the lines named above are unchanged. Do not run wf check, signoff, close, grant, or publish-pack. Prima sets --branch when she issues. Push only that branch. Trailer: Builder: Grok-4. If you claim, wf lockout first, then the claim, then wf release. Must not touch (from the draft): src/board.rs, tests/wf.rs, tests/page_0424.rs, and the live pin. Safety (verbatim): stage files by path only (never add -A/./commit -a); push only to the granted branch, never merge into main, never force push; never print, copy or commit a token/password/key; report where without its value. Start retargeted by Prima to the closed 0424.05.02 (P3) tip bc8308b8 (scaffolding, t734u: Prima did it in place of Checker-1 to save Matthew's time). The live wf pin stays 3a88c649; build and run wf from the pin, not from this start. After wf return, run wf release too: the return takes a face 05 lockout, and on 0424 that lock was left held (entry 26) until Matthew's override (t737u, t738u).
jobs:
  w01: SETUP. Create the branch Prima names with --branch from bc8308b8b398e001b561abf1fc4179d0ca8923a0 and push it. Record the folder, the OS, git --version, cargo --version, and the clock time you start (EST). Use a CARGO_TARGET_DIR only this branch uses.
  w02: Read close, signoff, publish_pack, and the lib.rs publish-pack call at the lines named above. Write your own why for the prime check. Paste the function signatures you found. If a line has moved, say the new line and keep going.
  w03: Run the check at this start and paste the exit code. Checker-1 recorded exit 1. The name is absent.
  w04: After lock_block in close, refuse a who who is not prime, using the same refusal shape must_be already uses for signoff. Do not remove the check that the signoff signer was prime at that entry.
  w05: Make publish-pack refuse a non-prime. who is in scope in lib.rs before the call. If passing it into publish_pack stays inside src/cmd.rs and src/lib.rs, do that. If it does not, stop. This job is need. Matthew decides. Do not add a parameter in a file this pack does not name.
  w06: Add tests/page_close_who.rs. fn non_prime_close_is_refused covers both refusals. Use Env the way tests/page_0408.rs does, including lockout. Do not edit tests/wf.rs.
  w07: Show the new test can still fail. Run it once with the refusal taken out, on a throwaway copy, and paste the failure. Restore the refusal. The absent name at the start is the other half of that proof.
  w08: cargo test --offline --no-fail-fast at the tip. Paste every failure name beside the pin list in the 0707.05.05 notes. A new name makes this job need. Do not require the suite to exit 0.
  w09: Linux, if you can run it. Set a git identity only on that one cargo command. Do not export it (catch 62, catch 63). If you cannot, this job is need and Prima runs it. Do not invent a Linux result.
  w10: If you claim, wf lockout first, then the claim, then wf release. If you cannot run wf, skip claim and return and say so.
  w11: The return is its own commit. Each job has your own why, then did, then issues. A line starting Time spent gives the clock times (EST). Trailer: Builder: Grok-4. Commit by path. Push only the granted branch. No force.
may touch:   src/cmd.rs, src/lib.rs, tests/page_close_who.rs, .workshop/returns/90.50.10.0423.05.08.md
must not:    anything outside may touch (the return check refuses it)
checks:      git grep -q -F -e "fn non_prime_close_is_refused" -- tests/page_close_who.rs   (one command each, split by ;)
done when:   fn non_prime_close_is_refused in tests/page_close_who.rs refuses a stranger closing after a prime signoff and refuses a non-prime publish-pack, and it can still fail.
if publish-pack needs a file outside src/cmd.rs and src/lib.rs, the job stays need and Matthew decides.
the Windows and Linux failure names are no newer than the start list, and the official return is on grok4/0423-close-who-2026-11-30.
stop if:     publish-pack needs a file outside may touch; you edit tests/wf.rs or src/board.rs; a failure name is not on the start list; you move the pin; you run wf check, signoff, close, grant, or publish-pack
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 14, hash 6d65da52f668
  face 06:        entry 85, hash 36498f6c2bdd
  last closed 05: 05.07 closed at entry 83
sources:
  face 01:        v8 entry 86 hash 4981053af2a9
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

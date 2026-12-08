WORKSHOP PACK 90.50.10.0404.05.06
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0404 (wf: returns state a design review (t416u))
prime:       prima
predecessor: 05.05
repo:        work
start:       bc8308b8b398e001b561abf1fc4179d0ca8923a0
branch:      grok3/0404-guard-2026-11-30
return file: .workshop/returns/90.50.10.0404.05.06.md
grant:       src/, templates/, tests/wf.rs, tests/page_why_first.rs, .workshop/returns/90.50.10.0404.05.06.md (t461u, 0404 check entry 10, t651u (Director: issue packs via wf); run by Prima as Director proxy for Matthew t641u/t651u, under construction, proxy for Matthew t641u, under construction; follow-on 90.50.10.0404.05.06 (t734u, t737u 5:21 PM EST, t738u 5:26 PM EST))
axioms:      1.4.6.9
outcome:     The check report no longer treats the old face 01 body as a done-when label. The guard at tests/wf.rs that was line 517 on 9320ba1e, and is line 564 on this start, can still fail. No other assert changes. The failure names are no newer than the start list.
overview:    Builder: Grok-3. Why this pass exists: 0404.05.05 carried w05. The guard assert!(!out.contains("Done when: a is 3 and b is 9.")) can no longer fail once the report drops that label (catch 54). On this start the assert is tests/wf.rs:564 inside check_reads_done_when_from_the_pack_and_notes_drift. Change that assert to assert!(!out.contains("a is 3 and b is 9.")). Do not change the face-write text, the drift assert, or any other test. This pack starts at the closed P3 tip, not at 9320ba1e. P3 did not edit tests/wf.rs, so the guard is still line 564. Write your own why. This pack does not supply it. A decline starts with need, the reason, and who decides. Do not run wf check, signoff, close, grant, or publish-pack. Prima sets --branch when she issues. Push only that branch. Trailer: Builder: Grok-3. If you claim, wf lockout first, then the claim, then wf release. Must not touch (from the draft): src/, any assert but that one guard, and the live pin. Safety (verbatim): stage files by path only (never add -A/./commit -a); push only to the granted branch, never merge into main, never force push; never print, copy or commit a token/password/key; report where without its value. Start retargeted by Prima to the closed 0424.05.02 (P3) tip bc8308b8 (scaffolding, t734u: Prima did it in place of Checker-1 to save Matthew's time). The live wf pin stays 3a88c649; build and run wf from the pin, not from this start. After wf return, run wf release too: the return takes a face 05 lockout, and on 0424 that lock was left held (entry 26) until Matthew's override (t737u, t738u).
jobs:
  w01: SETUP. Create the branch Prima names with --branch from bc8308b8b398e001b561abf1fc4179d0ca8923a0 and push it. Record the folder, the OS, git --version, cargo --version, and the clock time you start (EST). Use a CARGO_TARGET_DIR only this branch uses.
  w02: Find the guard by its text, not only by a line number. On this start it is tests/wf.rs:564. Paste the line. Write your own why for changing it. If the text is already the short form, this job is need and Prima decides.
  w03: Run the two checks at this start and paste each exit code. Checker-1 recorded the short-form grep exit 1. The long-form grep exits 0, so the second check exits 1.
  w04: Change only that assert to the short form. Leave the face-write string "Done when: a is 3 and b is 9." in place. A grep for that face-write string still succeeds after the fix. The check looks for the assert, not the face-write.
  w05: Show the new assert can still fail. On a throwaway copy, assert!(out.contains("a is 3 and b is 9.")) inside the same test and run it. Checker-1's trial failed at tests/wf.rs:564. The output contained "done when (01): checks pass." and the drift line, and did not contain the body. Restore the short form after. Do not keep the positive assert.
  w06: cargo test --offline --no-fail-fast at the tip. Paste every failure name beside the pin list in the 0707.05.05 notes. A new name makes this job need. Do not require the suite to exit 0. check_reads_done_when_from_the_pack_and_notes_drift is not on that list. It passed at the pin.
  w07: Linux, if you can run it. Set a git identity only on that one cargo command. Do not export it (catch 62, catch 63). If you cannot, this job is need and Prima runs it. Do not invent a Linux result.
  w08: If you claim, wf lockout first, then the claim, then wf release. If you cannot run wf, skip claim and return and say so.
  w09: The return is its own commit. Each job has your own why, then did, then issues. A line starting Time spent gives the clock times (EST).
  w10: Commit by path. Trailer: Builder: Grok-3. Push only the granted branch. No force.
may touch:   tests/wf.rs, .workshop/returns/90.50.10.0404.05.06.md
must not:    anything outside may touch (the return check refuses it)
checks:      git grep -q -F -e "!out.contains(\"a is 3 and b is 9.\")" -- tests/wf.rs; git grep -q -F -e "!out.contains(\"Done when: a is 3 and b is 9.\")" -- tests/wf.rs && exit 1 || exit 0   (one command each, split by ;)
done when:   the guard assert is the short form, the long assert is gone, and that test can still fail.
the Windows and Linux failure names are no newer than the start list.
the official return is on grok3/0404-guard-2026-11-30.
stop if:     the edit is not that one assert; a failure name is not on the start list; you need a file outside may touch; you move the pin; you run wf check, signoff, close, grant, or publish-pack
pins (Prime read these before drafting; checked again at release):
  face 04:        none
  face 06:        entry 65, hash 4f54acf528a6
  last closed 05: 05.05 closed at entry 56
sources:
  face 01:        v6 entry 59 hash a8b18d9c6c12
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

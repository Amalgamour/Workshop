WORKSHOP PACK 90.50.10.0408.05.05
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0408 (withdraw a packed pass nobody has claimed)
prime:       prima
predecessor: 05.04
repo:        work
start:       bc8308b8b398e001b561abf1fc4179d0ca8923a0
branch:      grok5/0408-board-withdrawn-2026-11-30
return file: .workshop/returns/90.50.10.0408.05.05.md
grant:       src/cmd.rs, src/lib.rs, src/page.rs, tests/page_0408.rs, src/status.rs, tests/page_0423.rs, tests/lab_0408.rs, tests/page_status_withdrawn.rs, src/render.rs, tests/page_render_withdrawn.rs, src/board.rs, tests/page_board_withdrawn.rs, .workshop/returns/90.50.10.0408.05.05.md (t461u, t651u (Director: issue packs via wf); run by Prima as Director proxy for Matthew t641u/t651u, under construction, t641u (typed by Prima as proxy for Matthew, under construction; Prima ruling on the t666u review: 0408.05.03 withdrawn render), proxy for Matthew t641u, under construction; follow-on 90.50.10.0408.05.05 (t734u, t737u 5:21 PM EST, t738u 5:26 PM EST))
axioms:      1.2.4.7.8
outcome:     A withdrawn pass has its own board column and is not stale. It is not mapped onto Draft. P3's holder, step, and next on the book line stay. The failure names are no newer than the list at the real start, which is the closed 0424.05.02 tip.
overview:    Builder: Grok-5. Why this pass exists: face 01 says this board pack starts after P3 lands. At the closed P3 tip, as on the live pin, COLUMNS has six tails and no withdrawn. column_of uses unwrap_or(0), so an unknown tail, including withdrawn, is column 0 (Draft). stale returns immediately only when the tail is closed (src/board.rs:176). P3 does not add the column. Checker-1's merge of 57592276 still has no ("withdrawn", tuple. Prima retargeted this start to the closed 0424.05.02 tip and re-ran these two checks there (exit 1 and exit 1). If you begin while start is still 3a88c649, stop. Do not copy P3's book-line edit and do not revert it. Add a withdrawn column and make stale treat withdrawn the way it treats closed. The test file is tests/page_board_withdrawn.rs. The test name is fn withdrawn_is_its_own_column_and_is_not_stale. Write your own why. This pack does not supply it. A decline starts with need, the reason, and who decides. Do not run wf check, signoff, close, grant, or publish-pack. Prima sets --branch when she issues. Push only that branch. Trailer: Builder: Grok-5. If you claim, wf lockout first, then the claim, then wf release. Must not touch (from the draft): tests/page_0424.rs, tests/wf.rs, src/cmd.rs, and the live pin. Safety (verbatim): stage files by path only (never add -A/./commit -a); push only to the granted branch, never merge into main, never force push; never print, copy or commit a token/password/key; report where without its value. Start retargeted by Prima to the closed 0424.05.02 (P3) tip bc8308b8 (scaffolding, t734u: Prima did it in place of Checker-1 to save Matthew's time). The live wf pin stays 3a88c649; build and run wf from the pin, not from this start. After wf return, run wf release too: the return takes a face 05 lockout, and on 0424 that lock was left held (entry 26) until Matthew's override (t737u, t738u).
jobs:
  w01: SETUP. Stop if 90.50.10.0424.05.02 is not closed passed. Stop if HEAD is still 3a88c649a3a83b3612286597b095be50fa5fa5c8. The branch Prima names starts at the closed 05.02 tip. Record the folder, that SHA, the OS, git --version, cargo --version, and the clock time you start (EST).
  w02: Read COLUMNS, column_of, and stale at your start. Write your own why for a withdrawn column and for stale. If P3's tip already has the ("withdrawn", tuple, this job is need and Prima decides. Checker-1's trial merge did not have it (grep exit 1).
  w03: Run the two checks at your start and paste each exit code. On 3a88c649 Checker-1 recorded exit 1 and exit 1. Those exits are not a substitute for the exits at the 05.02 tip.
  w04: Add withdrawn to COLUMNS so column_of does not send it to Draft. Do not change the six existing tails. Keep P3's book-line holder, step, and next.
  w05: stale returns no reason for a withdrawn pass, the same early return it already uses for closed. Do not mark a withdrawn pass stale for age or drift.
  w06: Add tests/page_board_withdrawn.rs. fn withdrawn_is_its_own_column_and_is_not_stale shows the pass in its own column and shows it is not stale. Use Env, including lockout and --why on withdraw. Do not edit tests/page_0424.rs.
  w07: Show the new test can still fail. On a throwaway copy, map withdrawn back to column 0 and run the test. Paste the failure. Restore the column.
  w08: cargo test --offline --no-fail-fast at your start and at the tip. Paste every failure name. A name that was not on the start list makes this job need. Do not require the suite to exit 0. The pin's Windows list is in the 0707.05.05 notes. Your start list is the 05.02 tip, which may be that same list. Record the one you ran.
  w09: Linux, if you can run it. Set a git identity only on that one cargo command. Do not export it (catch 62, catch 63). If you cannot, this job is need and Prima runs it. Do not invent a Linux result.
  w10: If you claim, wf lockout first, then the claim, then wf release. If you cannot run wf, skip claim and return and say so.
  w11: The return is its own commit. Each job has your own why, then did, then issues. A line starting Time spent gives the clock times (EST). Trailer: Builder: Grok-5. Commit by path. Push only the granted branch. No force.
may touch:   src/board.rs, tests/page_board_withdrawn.rs, .workshop/returns/90.50.10.0408.05.05.md
must not:    anything outside may touch (the return check refuses it)
checks:      git grep -q -F -e "(\"withdrawn\"," -- src/board.rs; git grep -q -F -e "fn withdrawn_is_its_own_column_and_is_not_stale" -- tests/page_board_withdrawn.rs   (one command each, split by ;)
done when:   src/board.rs has a ("withdrawn", column, and fn withdrawn_is_its_own_column_and_is_not_stale in tests/page_board_withdrawn.rs passes and can still fail.
the start is the closed 0424.05.02 tip, and the Windows and Linux failure names are no newer than that start list.
the official return is on grok5/0408-board-withdrawn-2026-11-30.
stop if:     0424.05.02 is not closed passed; this start is still 3a88c649a3a83b3612286597b095be50fa5fa5c8 when you begin; you revert P3's holder, step, and next line; a test outside may touch fails for a new reason; a failure name is not on the start list at the 05.02 tip; you move the pin; you run wf check, signoff, close, grant, or publish-pack
pins (Prime read these before drafting; checked again at release):
  face 04:        none
  face 06:        entry 47, hash f6e13fb633c2
  last closed 05: 05.04 closed at entry 45
sources:
  face 01:        v5 entry 48 hash 659be1c20b8d
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

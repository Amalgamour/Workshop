=== WORKSHOP JOB 90.50.10.0408.05.05 ===
Pack hash: 7b831c1111d12f78d7e07b2280781f159744ea3176d586afba189c0d7a13d050 (log entry 55, 2026-11-30T22:28:41Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0408 05 --as <your-name>
Repo: work   Branch: grok5/0408-board-withdrawn-2026-11-30   Start: bc8308b8b398e001b561abf1fc4179d0ca8923a0
Read first: pages/90.50.10.0408/05.05/AGENTS.md (sha256 b723e4d6c1e6), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal (face 01 board pass after P3; t734u, t737u and t738u, 5:26 PM EST Nov 30): a withdrawn pass has its own board column and is not stale. It is not mapped onto Draft. P3's holder, step and next on the book line stay. The live pin does not move.
Builder: Grok-5. Pack drafted by Checker-1 (0707.05.05, docs/checks/ at f367bf2a); start retargeted to the closed 0424.05.02 tip bc8308b8 and issued by Prima (t734u, t738u). Branch: grok5/0408-board-withdrawn-2026-11-30, from bc8308b8.
Done when: src/board.rs has a ("withdrawn", column, and fn withdrawn_is_its_own_column_and_is_not_stale in tests/page_board_withdrawn.rs passes and can still fail.
Done when: the start is the closed 0424.05.02 tip, and the Windows and Linux failure names are no newer than that start list.
Done when: the official return is on grok5/0408-board-withdrawn-2026-11-30.
Jobs:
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
May touch: src/board.rs, tests/page_board_withdrawn.rs, .workshop/returns/90.50.10.0408.05.05.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: git grep -q -F -e "(\"withdrawn\"," -- src/board.rs; git grep -q -F -e "fn withdrawn_is_its_own_column_and_is_not_stale" -- tests/page_board_withdrawn.rs
Done when (face 01): src/board.rs has a ("withdrawn", column, and fn withdrawn_is_its_own_column_and_is_not_stale in tests/page_board_withdrawn.rs passes and can still fail.
the start is the closed 0424.05.02 tip, and the Windows and Linux failure names are no newer than that start list.
the official return is on grok5/0408-board-withdrawn-2026-11-30.
Stop if: 0424.05.02 is not closed passed; this start is still 3a88c649a3a83b3612286597b095be50fa5fa5c8 when you begin; you revert P3's holder, step, and next line; a test outside may touch fails for a new reason; a failure name is not on the start list at the 05.02 tip; you move the pin; you run wf check, signoff, close, grant, or publish-pack (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0408/05.05/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0408.05.05.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0408 05 --branch grok5/0408-board-withdrawn-2026-11-30 --commit <sha> --file .workshop/returns/90.50.10.0408.05.05.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

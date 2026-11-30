=== WORKSHOP JOB 90.50.10.0404.05.06 ===
Pack hash: a97566124d7c75f447f89df8604b100fa347aaa6c9915fbdc76e44e08eaab5a8 (log entry 69, 2026-11-30T22:28:30Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0404 06 --as <your-name>
Repo: work   Branch: grok3/0404-guard-2026-11-30   Start: bc8308b8b398e001b561abf1fc4179d0ca8923a0
Read first: pages/90.50.10.0404/05.06/AGENTS.md (sha256 629867e7e1b0), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal (Matthew t734u, t737u and t738u, 5:26 PM EST Nov 30; carried w05 from 0404.05.05, catch 54): the guard at tests/wf.rs:564 in check_reads_done_when_from_the_pack_and_notes_drift can fail again. It checks the short body text, not the old Done-when label. No other assert changes. The live pin does not move.
Builder: Grok-3. Pack drafted by Checker-1 (0707.05.05, docs/checks/ at f367bf2a); start retargeted to the closed 0424.05.02 tip bc8308b8 and issued by Prima (t734u, t738u). Branch: grok3/0404-guard-2026-11-30, from bc8308b8.
Done when: the guard assert is the short form, the long assert is gone, and that test can still fail.
Done when: the Windows and Linux failure names are no newer than the start list.
Done when: the official return is on grok3/0404-guard-2026-11-30.
Jobs:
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
May touch: tests/wf.rs, .workshop/returns/90.50.10.0404.05.06.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: git grep -q -F -e "!out.contains(\"a is 3 and b is 9.\")" -- tests/wf.rs; git grep -q -F -e "!out.contains(\"Done when: a is 3 and b is 9.\")" -- tests/wf.rs && exit 1 || exit 0
Done when (face 01): the guard assert is the short form, the long assert is gone, and that test can still fail.
the Windows and Linux failure names are no newer than the start list.
the official return is on grok3/0404-guard-2026-11-30.
Stop if: the edit is not that one assert; a failure name is not on the start list; you need a file outside may touch; you move the pin; you run wf check, signoff, close, grant, or publish-pack (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0404/05.06/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0404.05.06.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0404 06 --branch grok3/0404-guard-2026-11-30 --commit <sha> --file .workshop/returns/90.50.10.0404.05.06.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

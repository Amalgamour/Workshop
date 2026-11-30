=== WORKSHOP JOB 90.50.10.0424.05.02 ===
Pack hash: 3dcc9ec279ad63d84573a4449e483416092b9a712f8e1c7b4012bb3b3513427d (log entry 21, 2026-11-30T20:31:46Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0424 02 --as <your-name>
Repo: work   Branch: grok5/0424-book-board-2026-11-30   Start: 3a88c649a3a83b3612286597b095be50fa5fa5c8
Read first: pages/90.50.10.0424/05.02/AGENTS.md (sha256 12ca7764b163), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal (Matthew t713u, 3:05 PM EST Nov 30, and his 12:55 PM EST ruling that P3 runs as its own pass after the pin): land P3 (cloud/0424, 57592276) on the live wf pin 3a88c649 by a --no-ff merge, plus the one --why argument the pin needs in tests/page_0424.rs. The book line shows holder, step and next. No new failure names on Windows or Linux against the start list. The live pin does not move in this pass.
Builder: Grok-5. Pack designed and drafted by Checker-1 (0707.05.05, docs/checks/ at f367bf2a); reviewed and issued by Prima (t676u, t677u). Branch: grok5/0424-book-board-2026-11-30, from 3a88c649.
Done when: the tip has 57592276 as an ancestor, the book line prints holder, step and next, src/board.rs equals 57592276's, and the withdraw call in tests/page_0424.rs passes --why.
Done when: the Windows and Linux failure names are no newer than the start list.
Done when: the return is its own commit after the merge, on grok5/0424-book-board-2026-11-30.

Jobs:
  w01: SETUP. Create the branch Prima names with --branch from 3a88c649a3a83b3612286597b095be50fa5fa5c8 and push it before the merge. Record the folder, the start SHA, the OS, git --version, cargo --version, and the clock time you start (EST). Use a CARGO_TARGET_DIR only this branch uses. wf is the live pin build. Do not rebuild it and do not use a823.
  w02: Read 57592276 and reports/cloud/2026-11-29/P3-0424-BOOK-BOARD-RETURN.md. Quote the cloud return's own words for what the book line shows. Do not rewrite them. Write your own why for landing it by merge. If that why is not yours, this job is need.
  w03: At this start, before the merge, run the five checks and paste each command and exit code. Checker-1 recorded ancestor exit 1, cat-file exit 128, the holder grep exit 1, and the --why grep exit 1. Prima's Linux run adds the fifth: the src/board.rs diff against 57592276 exits 1 at this start and 0 after the merge. Then run cargo test --offline --no-fail-fast. Paste every failure name. The notes file has the Windows list from this same SHA. A name on that list is not new. Do not require the suite to exit 0.
  w04: git merge --no-ff 57592276d9408de815e78f4810a0c2501fa63db3. If git stops with a conflict, this job is need. Name the file. Do not resolve it by guessing. Write your own why in the merge message. The parents are this start and 57592276. Do not add the return file to this commit.
  w05: In tests/page_0424.rs, the withdraw call in withdrawn_pass_is_not_current must pass --why with a reason and a (ref). tests/page_0408.rs is the shape. Do not change an assert. Do not edit tests/common. If another test in this file fails only because a write now needs a lockout, take that lock the way Env::held does, inside this file only. If the fix needs any other file, this job is need.
  w06: Do not hand-edit src/board.rs. The merge is the whole board change. git diff 57592276 HEAD -- src/board.rs is empty after the merge and stays empty after w05. Paste that command and its exit code.
  w07: Show the new asserts can still fail. On a throwaway copy, put back the pin's src/board.rs and run cargo test --offline --test page_0424. Checker-1's trial failed 8 tests and left board_writes_nothing and unreadable_page_line_is_unchanged passing. Restore the merged board.rs after. Do not weaken an assert.
  w08: cargo test --offline --no-fail-fast at the tip, after w05. Paste every failure name beside the w03 list. A name that is not on the w03 list makes this job need, and Matthew decides whether the merge still stands. Do not require the suite to exit 0. Checker-1's Windows trial after the --why line had the same six names as the start, and page_0424 was 10 passed.
  w09: Linux. Run the same cargo command at this start and at the tip. Set a git identity only on that one command (GIT_AUTHOR_NAME, GIT_AUTHOR_EMAIL, GIT_COMMITTER_NAME, GIT_COMMITTER_EMAIL). Do not export those variables and do not leave them in the shell (catch 62, catch 63). Paste every failure name. A Windows-only name is not a Linux failure. The pin review names one Linux failure, old_override_survives_succession_and_failed_build_does_not, and calls it Windows-only. If you cannot run Linux, this job is need and Prima runs it. Do not invent a Linux result.
  w10: On this pin, claim only after wf lockout, then wf release. A face write uses the same order. If you cannot run wf, skip claim and return. Do not hand-edit the page log. Say which you did.
  w11: The return is a commit of its own after the merge. git merge-base --is-ancestor 57592276 HEAD still passes. Do not use HEAD^2 as proof. git rev-parse HEAD^2 on the return commit is the wrong check (catch 61). Paste git log --oneline -3.
  w12: Write and push the official return on the granted branch. Each job starts with done, need, or blocked, then your own why, then did, then issues. A line starting Time spent gives the clock times (EST). Trailer: Builder: Grok-5. Commit by path only. Push only the granted branch.
May touch: reports/cloud/2026-11-29/P3-0424-05.02-DRAFT.txt, reports/cloud/2026-11-29/P3-0424-BOOK-BOARD-RETURN.md, src/board.rs, tests/page_0424.rs, .workshop/returns/90.50.10.0424.05.02.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: git merge-base --is-ancestor 57592276d9408de815e78f4810a0c2501fa63db3 HEAD; git cat-file -e HEAD:tests/page_0424.rs; git grep -q -F -e "| holder {} |" -- src/board.rs; git grep -q -F -e "--why" -- tests/page_0424.rs; git diff --quiet 57592276d9408de815e78f4810a0c2501fa63db3 HEAD -- src/board.rs
Done when (face 01): the tip has 57592276 as an ancestor, the book line prints holder, step and next, src/board.rs equals 57592276's, and the withdraw call in tests/page_0424.rs passes --why.
the Windows and Linux failure names are no newer than the start list.
the return is its own commit after the merge, on grok5/0424-book-board-2026-11-30.
Stop if: the merge conflicts in any file; you hand-edit src/board.rs or any file but tests/page_0424.rs; the --why edit changes an assert; you rebase, squash, or force push; you put the return inside the merge commit; a failure name is not on the start list in the notes; you need a path outside may touch; you move the pin; you run wf check, signoff, close, grant, or publish-pack (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0424/05.02/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0424.05.02.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0424 02 --branch grok5/0424-book-board-2026-11-30 --commit <sha> --file .workshop/returns/90.50.10.0424.05.02.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

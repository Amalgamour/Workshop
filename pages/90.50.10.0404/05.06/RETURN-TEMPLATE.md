# Return 90.50.10.0404.05.06
pack: a97566124d7c75f447f89df8604b100fa347aaa6c9915fbdc76e44e08eaab5a8
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - SETUP. Create the branch Prima names with --branch from bc8308b8b398e001b561abf1fc4179d0ca8923a0 and push it. Record the folder, the OS, git --version, cargo --version, and the clock time you start (EST). Use a CARGO_TARGET_DIR only this branch uses.
w02: <done | need | blocked> - Find the guard by its text, not only by a line number. On this start it is tests/wf.rs:564. Paste the line. Write your own why for changing it. If the text is already the short form, this job is need and Prima decides.
w03: <done | need | blocked> - Run the two checks at this start and paste each exit code. Checker-1 recorded the short-form grep exit 1. The long-form grep exits 0, so the second check exits 1.
w04: <done | need | blocked> - Change only that assert to the short form. Leave the face-write string "Done when: a is 3 and b is 9." in place. A grep for that face-write string still succeeds after the fix. The check looks for the assert, not the face-write.
w05: <done | need | blocked> - Show the new assert can still fail. On a throwaway copy, assert!(out.contains("a is 3 and b is 9.")) inside the same test and run it. Checker-1's trial failed at tests/wf.rs:564. The output contained "done when (01): checks pass." and the drift line, and did not contain the body. Restore the short form after. Do not keep the positive assert.
w06: <done | need | blocked> - cargo test --offline --no-fail-fast at the tip. Paste every failure name beside the pin list in the 0707.05.05 notes. A new name makes this job need. Do not require the suite to exit 0. check_reads_done_when_from_the_pack_and_notes_drift is not on that list. It passed at the pin.
w07: <done | need | blocked> - Linux, if you can run it. Set a git identity only on that one cargo command. Do not export it (catch 62, catch 63). If you cannot, this job is need and Prima runs it. Do not invent a Linux result.
w08: <done | need | blocked> - If you claim, wf lockout first, then the claim, then wf release. If you cannot run wf, skip claim and return and say so.
w09: <done | need | blocked> - The return is its own commit. Each job has your own why, then did, then issues. A line starting Time spent gives the clock times (EST).
w10: <done | need | blocked> - Commit by path. Trailer: Builder: Grok-3. Push only the granted branch. No force.
proof: <commits, tests run and what they showed>
design review: <the design files you compared your work against (at least docs/AXIOMS.md and docs/DESIGN.md in the kit), what matched, and any place it differs; t416u>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

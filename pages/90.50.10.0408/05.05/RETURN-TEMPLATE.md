# Return 90.50.10.0408.05.05
pack: 7b831c1111d12f78d7e07b2280781f159744ea3176d586afba189c0d7a13d050
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - SETUP. Stop if 90.50.10.0424.05.02 is not closed passed. Stop if HEAD is still 3a88c649a3a83b3612286597b095be50fa5fa5c8. The branch Prima names starts at the closed 05.02 tip. Record the folder, that SHA, the OS, git --version, cargo --version, and the clock time you start (EST).
w02: <done | need | blocked> - Read COLUMNS, column_of, and stale at your start. Write your own why for a withdrawn column and for stale. If P3's tip already has the ("withdrawn", tuple, this job is need and Prima decides. Checker-1's trial merge did not have it (grep exit 1).
w03: <done | need | blocked> - Run the two checks at your start and paste each exit code. On 3a88c649 Checker-1 recorded exit 1 and exit 1. Those exits are not a substitute for the exits at the 05.02 tip.
w04: <done | need | blocked> - Add withdrawn to COLUMNS so column_of does not send it to Draft. Do not change the six existing tails. Keep P3's book-line holder, step, and next.
w05: <done | need | blocked> - stale returns no reason for a withdrawn pass, the same early return it already uses for closed. Do not mark a withdrawn pass stale for age or drift.
w06: <done | need | blocked> - Add tests/page_board_withdrawn.rs. fn withdrawn_is_its_own_column_and_is_not_stale shows the pass in its own column and shows it is not stale. Use Env, including lockout and --why on withdraw. Do not edit tests/page_0424.rs.
w07: <done | need | blocked> - Show the new test can still fail. On a throwaway copy, map withdrawn back to column 0 and run the test. Paste the failure. Restore the column.
w08: <done | need | blocked> - cargo test --offline --no-fail-fast at your start and at the tip. Paste every failure name. A name that was not on the start list makes this job need. Do not require the suite to exit 0. The pin's Windows list is in the 0707.05.05 notes. Your start list is the 05.02 tip, which may be that same list. Record the one you ran.
w09: <done | need | blocked> - Linux, if you can run it. Set a git identity only on that one cargo command. Do not export it (catch 62, catch 63). If you cannot, this job is need and Prima runs it. Do not invent a Linux result.
w10: <done | need | blocked> - If you claim, wf lockout first, then the claim, then wf release. If you cannot run wf, skip claim and return and say so.
w11: <done | need | blocked> - The return is its own commit. Each job has your own why, then did, then issues. A line starting Time spent gives the clock times (EST). Trailer: Builder: Grok-5. Commit by path. Push only the granted branch. No force.
proof: <commits, tests run and what they showed>
design review: <the design files you compared your work against (at least docs/AXIOMS.md and docs/DESIGN.md in the kit), what matched, and any place it differs; t416u>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

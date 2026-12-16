# Return 90.10.00.0001.05.07
pack: 31bd10863349444825156d57a3c20db8c88abf718cbf4c5302a1c818223c8cf9
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - render::edited returns missing, unreadable and changed views separately (render.rs:181-191); verify reports each kind; --fix reprints missing and changed; unreadable stays an error naming the file; write commands refuse on any of the three
w02: <done | need | blocked> - the "hand-edited" message becomes "differs from the log (hand edit or a failed reprint)", since a failed reprint after an append leaves the same state
w03: <done | need | blocked> - git::changed uses git diff --name-status --no-renames (git.rs:36-38), so a rename lists both the deleted and the added path; the return event keeps each path with its letter (A, M, D); every path is checked against may touch
w04: <done | need | blocked> - the builder's "changed:" line is kept as the builder's words; face 05 and the close record print the git list as the evidence; AGENTS.md:43-44 and templates/return.txt say the tool takes the list from git and the line is the builder's summary (create, modify, delete)
w05: <done | need | blocked> - log::append syncs the file after writing; log::read names a torn last line ("last line is half written: entry N; nothing was changed") and every command, verify --fix included, refuses and leaves the log as it is
w06: <done | need | blocked> - README: "Check nothing was tampered" (README.md:72) becomes "check the log chain and views"; Not-in-v0 says the chain shows the log is consistent, not that it was never rewritten: anyone who can write log.jsonl can rewrite and rehash it
w07: <done | need | blocked> - tests for w01, w03 (rename out of scope is refused), w05, w08
w08: <done | need | blocked> - Tester 05.06 follow-ups: close with outcome passed refuses if face 01 changed after the signoff entry (a note stored for something else does not cover it); grant --ref uses the same non-blank check as set-prime
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

# Return 90.50.10.0427.05.01
pack: e818e67f3a9e93e1b6f65f6e79dd2fe97786fb4e705aed2c4d527ab49b243fbb
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - Create the workstation service, the SQLite WAL store and the append-only clock events. Expose only a loopback listener. Use the existing workspace libraries where possible and lock the new package's dependencies with minimal lockfile changes. Prove restart after an interrupted transaction. Why: Matthew starts it locally and committed records must survive a restart.
w02: <done | need | blocked> - Implement reported sign-in and sign-out, registration against the exact wf pack, and start and stop. Start needs the matching wf claim. Verify one transaction records the event and retry result. Refuse a different payload for a used request ID. Why: the clock must show one real work action even when a request is retried.
w03: <done | need | blocked> - Read wf pack, claim, return, check and close from a configured local run folder. Print who is on the clock and what is done. Give worker stopped, return filed, and checker accepted separate evidence links. Include the close result, and show evidence unavailable when it cannot be read. Export one pass as redacted JSON Lines. Verify no changes to live wf files and no secrets or private machine paths in the export. Why: Matthew and a checker need the same record without chat.
w04: <done | need | blocked> - Prove duplicate start before and after restart, wrong pack hash, and wrong branch. In a throwaway wf run with a local Git remote, interrupt or reject a push after wf records a return, then recover the existing return. Show one return in the log and one in clock status. Confirm the checker can see the wf-generated release. Why: these are the first handoff failures this clock has to survive.
w05: <done | need | blocked> - Run the packed build and tests on Windows and Linux. Record each exit code and failure name. Write short run notes with the exact start, status and stop commands for Matthew. Show the status and export from a local walkthrough, and have a second reader follow the notes. Why: Matthew needs to be able to start and test the delivered service himself.
proof: <commits, tests run and what they showed>
design review: <the design files you compared your work against (at least docs/AXIOMS.md and docs/DESIGN.md in the kit), what matched, and any place it differs; t416u>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

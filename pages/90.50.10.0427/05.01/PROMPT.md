=== WORKSHOP JOB 90.50.10.0427.05.01 ===
Pack hash: e818e67f3a9e93e1b6f65f6e79dd2fe97786fb4e705aed2c4d527ab49b243fbb (log entry 12, 2026-12-08T19:30:40Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0427 01 --as <your-name>
Repo: work   Branch: grok3/0427-local-clock-2026-12-08   Start: 592da4e444e0b4943118d6e49e72757176772381
Read first: pages/90.50.10.0427/05.01/AGENTS.md (sha256 910f61467383), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
proxy for Prime under D156 (under construction)
Goal: Matthew can start a local punch clock and see who is off clock, in standby, or working. For each pass he can see worker stopped, return filed, checker accepted, and done from the actual wf close.
MVP: One loopback-only service with durable clock events, read-only work evidence from wf, and a redacted per-pass export.
Done when: Start, stop, and restart the local service on Matthew’s PC. The locked crate build and tests exit 0 on Windows and Linux. Show three on-clock states, the separate wf evidence lines, and a redacted export that a second reader can use. Prove duplicate start, interrupted return push, and wrong pack or branch with the tests in the pack.
Jobs:
  w01: Create the workstation service, the SQLite WAL store and the append-only clock events. Expose only a loopback listener. Use the existing workspace libraries where possible and lock the new package's dependencies with minimal lockfile changes. Prove restart after an interrupted transaction. Why: Matthew starts it locally and committed records must survive a restart.
  w02: Implement reported sign-in and sign-out, registration against the exact wf pack, and start and stop. Start needs the matching wf claim. Verify one transaction records the event and retry result. Refuse a different payload for a used request ID. Why: the clock must show one real work action even when a request is retried.
  w03: Read wf pack, claim, return, check and close from a configured local run folder. Print who is on the clock and what is done. Give worker stopped, return filed, and checker accepted separate evidence links. Include the close result, and show evidence unavailable when it cannot be read. Export one pass as redacted JSON Lines. Verify no changes to live wf files and no secrets or private machine paths in the export. Why: Matthew and a checker need the same record without chat.
  w04: Prove duplicate start before and after restart, wrong pack hash, and wrong branch. In a throwaway wf run with a local Git remote, interrupt or reject a push after wf records a return, then recover the existing return. Show one return in the log and one in clock status. Confirm the checker can see the wf-generated release. Why: these are the first handoff failures this clock has to survive.
  w05: Run the packed build and tests on Windows and Linux. Record each exit code and failure name. Write short run notes with the exact start, status and stop commands for Matthew. Show the status and export from a local walkthrough, and have a second reader follow the notes. Why: Matthew needs to be able to start and test the delivered service himself.
May touch: crates/signin/, docs/spec/drafts/punch-clock/, Cargo.lock
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test --locked -p workshop-signin; cargo build --locked -p workshop-signin
Done when (face 01): Start, stop, and restart the local service on Matthew’s PC. The locked crate build and tests exit 0 on Windows and Linux. Show three on-clock states, the separate wf evidence lines, and a redacted export that a second reader can use. Prove duplicate start, interrupted return push, and wrong pack or branch with the tests in the pack.
Stop if: The issued base or grant differs, Cargo.lock is outside the recorded grant, the build needs another path, the listener would reach beyond loopback, a wf source or tool pin cannot be verified, or a packed check fails. (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0427/05.01/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0427.05.01.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0427 01 --branch grok3/0427-local-clock-2026-12-08 --commit <sha> --file .workshop/returns/90.50.10.0427.05.01.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

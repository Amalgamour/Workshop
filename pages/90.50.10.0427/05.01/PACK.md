WORKSHOP PACK 90.50.10.0427.05.01
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0427 (sign-in and punch clock)
prime:       prima
predecessor: none
repo:        work
start:       592da4e444e0b4943118d6e49e72757176772381
branch:      grok3/0427-local-clock-2026-12-08
return file: .workshop/returns/90.50.10.0427.05.01.md
grant:       crates/signin/, docs/spec/drafts/punch-clock/, Cargo.lock (D146 D148 D150 D156, Matthew creates and grants 0427 on Dec 8 2026 CST)
axioms:      1.4.5.6.7.8.9
outcome:     A restartable local punch clock shows who is on the clock, the state of registered work, and where the evidence lives.
overview:    D145 and D146 put a local clock on Matthew’s PC. Read the design at https://github.com/Amalgamour/Workshop/blob/1a1b78c7be3e484a7047e0cd21aa1d73a87e3032/reports/codex-2/0427-01/DESIGN.md. The clock owns attendance and work-time events and reads wf for pack, claim, return, check, and close. Use wf kit 1034432b5b4375c0b3af3cd69ccdce386fc06f01 and a separate 0427 run folder with work/ as its code checkout. Set WF_ROOT to that run folder. Take the face 05 lock before claim and return, then release it after each. Use --as Grok-3 and a reason naming 0427.05.01 for each lock. If the sealed builder branch is absent on origin, establish it at the sealed start before you publish any work so wf return --push can fetch it. Push only that branch. Record your own why, status, did, and issues on every job. A job with no clear why may be declined. Stage only changed paths, use Builder: Grok-3 in your return commit, file with wf return --push, and keep the wf-generated release in the run folder for the independent checker.
jobs:
  w01: Create the workstation service, the SQLite WAL store and the append-only clock events. Expose only a loopback listener. Use the existing workspace libraries where possible and lock the new package's dependencies with minimal lockfile changes. Prove restart after an interrupted transaction. Why: Matthew starts it locally and committed records must survive a restart.
  w02: Implement reported sign-in and sign-out, registration against the exact wf pack, and start and stop. Start needs the matching wf claim. Verify one transaction records the event and retry result. Refuse a different payload for a used request ID. Why: the clock must show one real work action even when a request is retried.
  w03: Read wf pack, claim, return, check and close from a configured local run folder. Print who is on the clock and what is done. Give worker stopped, return filed, and checker accepted separate evidence links. Include the close result, and show evidence unavailable when it cannot be read. Export one pass as redacted JSON Lines. Verify no changes to live wf files and no secrets or private machine paths in the export. Why: Matthew and a checker need the same record without chat.
  w04: Prove duplicate start before and after restart, wrong pack hash, and wrong branch. In a throwaway wf run with a local Git remote, interrupt or reject a push after wf records a return, then recover the existing return. Show one return in the log and one in clock status. Confirm the checker can see the wf-generated release. Why: these are the first handoff failures this clock has to survive.
  w05: Run the packed build and tests on Windows and Linux. Record each exit code and failure name. Write short run notes with the exact start, status and stop commands for Matthew. Show the status and export from a local walkthrough, and have a second reader follow the notes. Why: Matthew needs to be able to start and test the delivered service himself.
may touch:   crates/signin/, docs/spec/drafts/punch-clock/, Cargo.lock
must not:    anything outside may touch (the return check refuses it)
checks:      cargo test --locked -p workshop-signin; cargo build --locked -p workshop-signin   (one command each, split by ;)
done when:   Start, stop, and restart the local service on Matthew’s PC. The locked crate build and tests exit 0 on Windows and Linux. Show three on-clock states, the separate wf evidence lines, and a redacted export that a second reader can use. Prove duplicate start, interrupted return push, and wrong pack or branch with the tests in the pack.
stop if:     The issued base or grant differs, Cargo.lock is outside the recorded grant, the build needs another path, the listener would reach beyond loopback, a wf source or tool pin cannot be verified, or a packed check fails.
pins (Prime read these before drafting; checked again at release):
  face 04:        none
  face 06:        entry 6, hash 029e71b8c512
  last closed 05: none
sources:
  face 01:        v1 entry 5 hash cfdc7df0d4a3
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

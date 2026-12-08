WORKSHOP PACK 90.50.10.0424.05.03
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0424 (book-board)
prime:       prima
predecessor: 05.02
repo:        work
start:       1034432b5b4375c0b3af3cd69ccdce386fc06f01
branch:      grok5/0424-board-labels-2026-12-08
return file: .workshop/returns/90.50.10.0424.05.03.md
grant:       src/board.rs, tests/page_0424.rs, reports/cloud/2026-11-29/P3-0424-05.02-DRAFT.txt, reports/cloud/2026-11-29/P3-0424-BOOK-BOARD-RETURN.md, .workshop/returns/90.50.10.0424.05.02.md (t541u, proxy for Matthew t641u, P3 pass t713u and t717u (3:29 PM EST Nov 30), under construction)
axioms:      1.4.5.6.8.9
outcome:     Book-board rows label the claimant and show the active lock worker when a lock exists. No bare holder label.
overview:    Why this pass exists: D152 gives a returned row two distinct facts. Use the current pass claim for "claimed by". Use the recorded page lock for "lock held by". Keep the existing row prefix, step, next move, counts, attention, and unreadable-page behavior. Write your own why before each job. You may decline a job if its why is unclear. Record why, status, did, and issues in the return.
jobs:
  w01: Read the book-board row and its tests at the start commit. Record the exact commit and the result of the existing page_0424 suite. Why: the start run separates a new defect from an existing one.
  w02: Apply D152 to the book-board row. Label the current pass claimant. Show the recorded lock worker only while a lock exists. Why: a claimant may still be named after return even when the lock has been released.
  w03: Update the existing book-board tests. Cover a returned pass with a lock, then the same pass after release. Verify the claim remains visible, the lock field disappears, and no bare holder label remains. Keep the existing step and next assertions. Why: this proves the row reports both facts at the right time.
  w04: Run the packed checks at the returned commit. Compare the full suite with the same commands at the start. File the official return with changed paths, commands, exit codes, failure names and the commit. Why: the checker needs repeatable evidence.
may touch:   src/board.rs, tests/page_0424.rs
must not:    anything outside may touch (the return check refuses it)
checks:      cargo test --offline --test page_0424; cargo test --offline --no-fail-fast   (one command each, split by ;)
done when:   The focused board tests pass. The full suite adds no failing test name against the baseline on the same OS. A checker can reproduce the before-release and after-release rows from the returned commit.
stop if:     The packed start differs from the granted start, a check needs edits beyond the granted paths, the 0408 board change has to be copied or merged, or a new failure appears.
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash d6276abdf644
  face 06:        entry 45, hash dda30974d6dd
  last closed 05: 05.02 closed at entry 39
sources:
  face 01:        v3 entry 42 hash 753449672891
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

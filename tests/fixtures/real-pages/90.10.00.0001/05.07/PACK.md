WORKSHOP PACK 90.10.00.0001.05.07
Printed by wf from templates/pack.txt. Do not edit.

page:        90.10.00.0001 (workflow kit)
prime:       prima
predecessor: 05.06
repo:        kit
start:       e1389b96045945cb463669fadeeaecc4c0bdc248
branch:      pass/90.10.00.0001.05.07
return file: .workshop/returns/90.10.00.0001.05.07.md
grant:       src/, tests/, templates/, docs/, examples/, README.md, AGENTS.md, Cargo.toml (t267u)
axioms:      6,7,8
outcome:     verify tells missing, unreadable and changed views apart; the changed-file list is git's full truth, renames and deletes included; a torn log line is named, not hidden
overview:    Codex review t275u P4, P5 and trust limits (triage CODEX-WF-REVIEW-t275u-TRIAGE.md). Repro: deleted 01.md and PACK.md -> verify "every view matches"; git mv of a file outside may touch was accepted because diff --name-only hid the old path.
jobs:
  w01: render::edited returns missing, unreadable and changed views separately (render.rs:181-191); verify reports each kind; --fix reprints missing and changed; unreadable stays an error naming the file; write commands refuse on any of the three
  w02: the "hand-edited" message becomes "differs from the log (hand edit or a failed reprint)", since a failed reprint after an append leaves the same state
  w03: git::changed uses git diff --name-status --no-renames (git.rs:36-38), so a rename lists both the deleted and the added path; the return event keeps each path with its letter (A, M, D); every path is checked against may touch
  w04: the builder's "changed:" line is kept as the builder's words; face 05 and the close record print the git list as the evidence; AGENTS.md:43-44 and templates/return.txt say the tool takes the list from git and the line is the builder's summary (create, modify, delete)
  w05: log::append syncs the file after writing; log::read names a torn last line ("last line is half written: entry N; nothing was changed") and every command, verify --fix included, refuses and leaves the log as it is
  w06: README: "Check nothing was tampered" (README.md:72) becomes "check the log chain and views"; Not-in-v0 says the chain shows the log is consistent, not that it was never rewritten: anyone who can write log.jsonl can rewrite and rehash it
  w07: tests for w01, w03 (rename out of scope is refused), w05, w08
  w08: Tester 05.06 follow-ups: close with outcome passed refuses if face 01 changed after the signoff entry (a note stored for something else does not cover it); grant --ref uses the same non-blank check as set-prime
may touch:   src/render.rs, src/git.rs, src/log.rs, src/cmd.rs, src/main.rs, templates/return.txt, tests/, README.md, AGENTS.md
must not:    anything outside may touch (the return check refuses it)
checks:      cargo test -q   (one command each, split by ;)
done when:   Done when: cargo test passes and the new behaviour has a test.
stop if:     repairing a torn line needs wf to rewrite or cut log.jsonl (that is Matthew's call, axiom 6)
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash 2941350ca526
  face 06:        entry 54, hash 599faaeef069
  last closed 05: 05.06 closed at entry 53
sources:
  face 01:        v2 entry 28 hash bc3d76bb491c
  docs/AXIOMS.md: hash 552014964d27
  docs/DESIGN.md: hash 010dd8b72a43

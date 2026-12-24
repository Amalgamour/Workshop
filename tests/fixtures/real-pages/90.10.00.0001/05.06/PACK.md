WORKSHOP PACK 90.10.00.0001.05.06
Printed by wf from templates/pack.txt. Do not edit.

page:        90.10.00.0001 (workflow kit)
prime:       prima
predecessor: 05.05
repo:        kit
start:       e12cfdcd8ce7f9255fbeb4580e3e48ad7170ae49
branch:      pass/90.10.00.0001.05.06
return file: .workshop/returns/90.10.00.0001.05.06.md
grant:       src/, tests/, templates/, docs/, examples/, README.md, AGENTS.md, Cargo.toml (t267u)
axioms:      1,4,7,9
outcome:     a reason, a ref, and an answer are real text; close and the filed check see the same state as signoff; the lock test proves check runs without the lock
overview:    fix-up of 05.05 (Tester FAIL, log entry 43); 05.05 cards w01-w03, w05 stand
jobs:
  w01: one helper decides a valid "<why> (ref)": the why and the ref must both have non-blank text after trimming; use it for --why, --note where required, and set-prime --ref (refuse blank or spaces)
  w02: answer --text must have non-blank text after trimming; a blank answer does not count as an answer
  w03: close re-runs the signoff refusals (unfinished jobs not named, unanswered person question on this pass, face 01 drift without a note) when the outcome is passed, so a question raised after signoff stops the close
  w04: check builds its report (including the drift line) after it takes the lock and reloads, so the filed check shows drift that happened during the check
  w05: replace the weak w06 lock test with one that fails on fbd8fd1: during a check whose command sleeps 2s, assert no .wf-lock exists and a writer finishes in well under 1s; tests for w01-w04
may touch:   src/, tests/, README.md, AGENTS.md
must not:    anything outside may touch (the return check refuses it)
checks:      cargo test -q   (one command each, split by ;)
done when:   Done when: cargo test passes and the new behaviour has a test.
stop if:     this needs a new log event kind or a change to old log entries
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash 2941350ca526
  face 06:        entry 46, hash 2eb68214118e
  last closed 05: 05.05 closed at entry 45
sources:
  face 01:        v2 entry 28 hash bc3d76bb491c
  docs/AXIOMS.md: hash 552014964d27
  docs/DESIGN.md: hash 010dd8b72a43

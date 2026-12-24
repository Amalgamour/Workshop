WORKSHOP PACK 90.10.00.0001.05.03
Printed by wf from templates/pack.txt. Do not edit.

page:        90.10.00.0001 (workflow kit)
prime:       prima
predecessor: 05.02
repo:        kit
start:       8a2c6eb9df3679902cf29a5d5daa69ab93727ec4
branch:      pass/90.10.00.0001.05.03
return file: .workshop/returns/90.10.00.0001.05.03.md
grant:       src/, tests/, templates/, docs/, examples/, README.md, AGENTS.md, Cargo.toml (t267u)
axioms:      9
outcome:     face 01 done-when reaches the pack on any page shape; builders cannot overwrite the tool that judges them; check log lines stay small
overview:    fix-up of 05.02 (Tester FAIL on w02) plus Tester's process finding; 05.02 accepted cards stand
jobs:
  w01: done_when_lines finds "done when:" anywhere in a line (case-insensitive) and takes the text from there to the end of that line; test with this page's real one-line face 01 text
  w02: pack warns on stderr when face 01 has no done-when (still packs); test it
  w03: AGENTS.md and README: the wf you run must be a pinned build of the last merged commit kept apart from where builders build; builders set their own CARGO_TARGET_DIR and never build into the pinned copy; README setup shows the two-step (build once, copy binary)
  w04: check stores at most the last 40 lines of each check command's output in the log entry (note how many lines were cut); test it
may touch:   src/, tests/, README.md, AGENTS.md, templates/
must not:    anything outside may touch (the return check refuses it)
checks:      cargo test -q   (one command each, split by ;)
done when:   none
stop if:     the change needs a new dependency or touches the log format beyond the check output field
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash 2941350ca526
  face 06:        entry 20, hash 66f1c28fe923
  last closed 05: 05.02 closed at entry 19
sources:
  face 01:        v1 entry 2 hash 987a50261a2b
  docs/AXIOMS.md: hash 552014964d27
  docs/DESIGN.md: hash 010dd8b72a43

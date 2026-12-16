WORKSHOP PACK 90.10.00.0001.05.09
Printed by wf from templates/pack.txt. Do not edit.

page:        90.10.00.0001 (workflow kit)
prime:       prima
predecessor: 05.08
repo:        kit
start:       6e364d1afec0fbabdaccbfed4da64d12f7b7210b
branch:      pass/90.10.00.0001.05.09
return file: .workshop/returns/90.10.00.0001.05.09.md
grant:       src/, tests/, templates/, docs/, examples/, README.md, AGENTS.md, Cargo.toml (t267u)
axioms:      6,7
outcome:     view checks and reprints never follow a link at any part of a view path, and a reprint never changes a file outside the page
overview:    fix-up of 05.08 (Tester FAIL, log entry 67); 05.08 cards other than w03 stand
jobs:
  w01: edited checks every part of each view path below the page folder with symlink_metadata; any link at any part counts as changed (verify names it); --fix and reprints refuse a linked folder by naming it, never writing through it
  w02: reprint writes each view to a temp file in the same folder, syncs it, then renames it over the view, so a hard-linked or symlinked view file is replaced, not written through
  w03: tests for w01 (05.NN folder linked to an outside folder) and w02 (hard-linked view), each shown to fail on 6e364d1
may touch:   src/, tests/
must not:    anything outside may touch (the return check refuses it)
checks:      cargo test -q   (one command each, split by ;)
done when:   Done when: cargo test passes and the new behaviour has a test.
stop if:     this needs a new dependency or touches log.jsonl handling
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash 2941350ca526
  face 06:        entry 70, hash 7b48991a9d9c
  last closed 05: 05.08 closed at entry 69
sources:
  face 01:        v2 entry 28 hash bc3d76bb491c
  docs/AXIOMS.md: hash 552014964d27
  docs/DESIGN.md: hash 010dd8b72a43

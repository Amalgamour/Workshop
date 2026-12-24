WORKSHOP PACK 90.10.00.0001.05.01
Printed by wf from templates/pack.txt. Do not edit.

page:        90.10.00.0001 (workflow kit)
prime:       prima
predecessor: none
repo:        kit
start:       3703d2ebdbdca695749db72c7f645bac90bbba5d
branch:      pass/90.10.00.0001.05.01
return file: .workshop/returns/90.10.00.0001.05.01.md
grant:       src/, tests/, templates/, docs/, examples/, README.md, AGENTS.md, Cargo.toml (t267u)
axioms:      
outcome:     wf pack refuses a pass whose may-touch overlaps another open pass, unless Prime passes --overlap-ok naming the other pass
overview:    
jobs:
  w01: in pack, find other open (packed, claimed or returned, not closed) passes on the page; refuse if any may-touch path overlaps (same file, or one is a folder prefix of the other); print the overlapping pass and paths
  w02: add --overlap-ok NN to pack; record it in the pack event; still refuse overlaps with any pass not named
  w03: tests in tests/ for refuse, allowed-with-flag, and no overlap after the other pass closes; update README command table line for pack
may touch:   src/, tests/, README.md
must not:    anything outside may touch (the return check refuses it)
checks:      cargo test -q   (one command each, split by ;)
stop if:     the change needs a new dependency or touches the log format
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash 2941350ca526
  face 06:        entry 4, hash 9f71da5255c5
  last closed 05: none
sources:
  face 01:        v1 entry 2 hash 987a50261a2b
  docs/AXIOMS.md: hash 552014964d27
  docs/DESIGN.md: hash 010dd8b72a43

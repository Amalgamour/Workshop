WORKSHOP PACK 90.10.00.0001.05.02
Printed by wf from templates/pack.txt. Do not edit.

page:        90.10.00.0001 (workflow kit)
prime:       prima
predecessor: 05.01
repo:        kit
start:       22f78db202d2137790003b146410577657e7328e
branch:      pass/90.10.00.0001.05.02
return file: .workshop/returns/90.10.00.0001.05.02.md
grant:       src/, tests/, templates/, docs/, examples/, README.md, AGENTS.md, Cargo.toml (t267u)
axioms:      
outcome:     a fresh model can run builder, checker or observer from the printed job and AGENTS.md without guessing
overview:    
jobs:
  w01: printed job and AGENTS.md: say "commit on your pass branch, created from the start commit; push only where your setup says"; say the return file under .workshop/returns/ is always allowed and must be listed in changed; say hashes are sha256 (12-char prefix); say pass numbers may be written 1 or 01
  w02: AGENTS.md fixes: remove or explain the "cold set 1.7.8" line; fix empty "Axioms named by this pack:" (name the axioms or drop the line); tell the checker to read the return file and the diff and where "done when" lives; carry the face 01 done-when lines into the pack and printed job
  w03: define open tails once in code and docs (pack, open/claimed, return, review all hold files); --overlap-ok refuses a pass that is not open; help text in main.rs and the README table list --overlap-ok, check --note/--fail
  w04: wf check --dry-run runs the checks and prints full output, writes nothing; check output keeps the full test summary (not only the last line)
  w05: pin text prints 05.01 not 05.1; stale-pin refusal says to write a new 06 note and redraft
  w06: tests for w03, w04, w05
may touch:   src/, tests/, README.md, AGENTS.md, templates/
must not:    anything outside may touch (the return check refuses it)
checks:      cargo test -q   (one command each, split by ;)
stop if:     the change needs a new dependency or changes the log line format
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash 2941350ca526
  face 06:        entry 12, hash 0c7db899a06e
  last closed 05: 05.1 closed at entry 11
sources:
  face 01:        v1 entry 2 hash 987a50261a2b
  docs/AXIOMS.md: hash 552014964d27
  docs/DESIGN.md: hash 010dd8b72a43

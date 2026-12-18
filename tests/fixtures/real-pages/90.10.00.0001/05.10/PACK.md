WORKSHOP PACK 90.10.00.0001.05.10
Printed by wf from templates/pack.txt. Do not edit.

page:        90.10.00.0001 (workflow kit)
prime:       prima
predecessor: 05.09
repo:        kit
start:       90b6c1bcbbce9b821464635a120a04ef3ca299e0
branch:      pass/90.10.00.0001.05.10
return file: .workshop/returns/90.10.00.0001.05.10.md
grant:       src/, tests/, templates/, docs/, examples/, README.md, AGENTS.md, Cargo.toml (t267u)
axioms:      6,8
outcome:     wf says plainly what its page ids are, and its pass numbers obey R9 (01-98)
overview:    Codex review t275u SeqAddr item. Matthew ruled (t275s1034, Q-SA): page ids temporary labels for v0; enforce R9 01-98 for passes now.
jobs:
  w01: draft refuses a new pass number above 98 with "counter 98 reached: after 98 is open (QD16); ask Prime"; refuses pass 0 (R9, DIRECTOR-RULINGS.md:38)
  w02: README Not-in-v0 and docs/DESIGN.md: wf v0 page ids are temporary labels, not checked as SeqAddr; a SeqAddr check comes later through seqaddr-core
  w03: tests: drafting a 99th pass is refused; a reprint failure after append gives the logged-as message
  w04: Tester 05.09 follow-ups: when the log append succeeded but a reprint failed, the error says "logged as entry N; views not reprinted; run wf verify --fix" instead of "nothing was changed"; write_atomic opens its temp file with create_new
may touch:   src/, tests/, README.md, docs/DESIGN.md
must not:    anything outside may touch (the return check refuses it)
checks:      cargo test -q   (one command each, split by ;)
done when:   Done when: cargo test passes and the new behaviour has a test.
stop if:     the work needs seqaddr-core as a dependency, or any change to SeqAddr docs or rulings
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash 2941350ca526
  face 06:        entry 78, hash 2ccf6ab615bc
  last closed 05: 05.09 closed at entry 77
sources:
  face 01:        v2 entry 28 hash bc3d76bb491c
  docs/AXIOMS.md: hash 552014964d27
  docs/DESIGN.md: hash 010dd8b72a43

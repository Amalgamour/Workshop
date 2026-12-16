WORKSHOP PACK 90.20.00.0001.05.02
Printed by wf from templates/pack.txt. Do not edit.

page:        90.20.00.0001 (core: write once)
prime:       prima
predecessor: 05.01
repo:        core
start:       f363e28123eda306e7b8e10067a45bd4f949f3b6
branch:      pass/90.20.00.0001.05.02
return file: .workshop/returns/90.20.00.0001.05.02.md
grant:       crates/compute/, crates/seqaddr-core/, docs/CONTRACT.md, docs/BUILD-LOG.md (t285u)
axioms:      
outcome:     the lost-reply case survives restart: a committed write whose reply was lost, resent after the compute restarts, adds no second edit and gets the original result
overview:    
jobs:
  w01: at start-up, rebuild the (writer, delivery id) index from the book log (the receipt is the id on the booked entry, written with the edit); the first entry wins if a book already holds duplicates from before; the replayed answer after restart must match the original answer's book, status and entries (any field that cannot be rebuilt is named in BUILD-LOG, marked 7)
  w02: lost-reply test: commit a write with an id, drop the reply, restart the compute on the same write dir, resend: the book has one edit and the retry returns the original result; also a restart test where the book holds two lines with the same writer and id (first wins); each new test fails on f3ed48d because a second edit is booked
  w03: auth first: a resend with a known id but a missing or wrong token gets the auth refusal, not the replay; another writer's same id is not a replay; a test for each
  w04: Tester 05.01 follow-ups: refuse a delivery id longer than 128 chars or holding control characters (400); refuse a proposal whose ops carry different delivery ids (400); BUILD-LOG lines say "draft choice, not a ruling; awaits Matthew's K4 ruling" and mark them 7
may touch:   crates/compute/, crates/seqaddr-core/, docs/BUILD-LOG.md
must not:    anything outside may touch (the return check refuses it)
checks:      CARGO_TARGET_DIR=/workspace/workshop-build/repo/target cargo test -q -p compute -p seqaddr-core   (one command each, split by ;)
done when:   Done when: the lost-reply case survives restart: a committed write whose reply was lost, resent after the compute restarts, adds no second edit and gets the original result; each new test fails on f3ed48d for the expected reason. Source: t285u, t292u (Codex), R37 item 2, K4.
stop if:     the rebuild needs a change to the book file format beyond the optional delivery id, a new file next to the books, or any change outside the grant; same id with other content stays booked as today (refusal is 05.03)
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash 0de4a798a1ba
  face 06:        entry 14, hash 9a659048f90d
  last closed 05: 05.01 closed at entry 12
sources:
  face 01:        v2 entry 13 hash cf96cb82bd98
  docs/AXIOMS.md: hash 552014964d27
  docs/DESIGN.md: hash 46be27fa22a7

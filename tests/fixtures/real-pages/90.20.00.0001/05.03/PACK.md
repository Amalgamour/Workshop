WORKSHOP PACK 90.20.00.0001.05.03
Printed by wf from templates/pack.txt. Do not edit.

page:        90.20.00.0001 (core: write once)
prime:       prima
predecessor: 05.02
repo:        core
start:       800ea5ecb0e2df1432c3014ec94cd45fd9f8d381
branch:      pass/90.20.00.0001.05.03
return file: .workshop/returns/90.20.00.0001.05.03.md
grant:       crates/compute/, crates/seqaddr-core/, docs/CONTRACT.md, docs/BUILD-LOG.md (t285u)
axioms:      
outcome:     the same delivery id cannot book two different writes: a resend with the same writer and id but other content is refused with the first write's fingerprint, and the first write always wins, even across books and restarts
overview:    
jobs:
  w01: same writer + same delivery id + different content is refused (409) and the answer names the first write's fingerprint (a hash of the first proposal's content) and its book; nothing new is booked; identical content still replays the original answer (+0); a test for each, before and after a restart
  w02: Tester 05.02 follow-up 1: when the same writer and id are in two different books, the rebuild keeps the entry written first (by commit order the compute can prove from what is on disk, e.g. timestamp then book order, named in BUILD-LOG), not the lowest book id; the first write's resend gets its original 200 after restart; a test that fails on 800ea5e
  w03: decide and record as draft choices in BUILD-LOG ("draft choice, not a ruling; awaits Matthew's K4 ruling", marked 7): (a) a proposal with an id on some ops and none on others; (b) whether a refused (non-200) answer is remembered for its id or the id stays free; add a test that pins each choice
  w04: rebuild queue_id after restart from .queue (store.rs keeps every record there) if it needs no new file and no format change; else name why in BUILD-LOG; findings may stay [] if they cannot be rebuilt, named in BUILD-LOG
may touch:   crates/compute/, crates/seqaddr-core/, docs/BUILD-LOG.md
must not:    anything outside may touch (the return check refuses it)
checks:      CARGO_TARGET_DIR=/workspace/workshop-build/repo/target cargo test -q -p compute -p seqaddr-core   (one command each, split by ;)
done when:   Done when: the lost-reply case survives restart: a committed write whose reply was lost, resent after the compute restarts, adds no second edit and gets the original result; each new test fails on f3ed48d for the expected reason. Source: t285u, t292u (Codex), R37 item 2, K4.
stop if:     any change to the book file format beyond the optional delivery id, a new file next to the books, a change outside the grant, or a change to how existing id-less writes are booked
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash 0de4a798a1ba
  face 06:        entry 22, hash 931c9bf92c92
  last closed 05: 05.02 closed at entry 21
sources:
  face 01:        v2 entry 13 hash cf96cb82bd98
  docs/AXIOMS.md: hash 552014964d27
  docs/DESIGN.md: hash 46be27fa22a7

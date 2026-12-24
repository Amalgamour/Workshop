WORKSHOP PACK 90.20.00.0001.05.01
Printed by wf from templates/pack.txt. Do not edit.

page:        90.20.00.0001 (core: write once)
prime:       prima
predecessor: none
repo:        core
start:       7f2b56b6e33df43d6f56949ae066eb02ea67f4c9
branch:      pass/90.20.00.0001.05.01
return file: .workshop/returns/90.20.00.0001.05.01.md
grant:       crates/compute/, crates/seqaddr-core/, docs/CONTRACT.md, docs/BUILD-LOG.md (t285u)
axioms:      
outcome:     /propose takes an optional delivery id, stored on the book entry; a resend with the same id, writer and content returns the first answer and writes nothing new
overview:    
jobs:
  w01: /propose request takes an optional delivery id field (seqaddr-core request shape, crates/seqaddr-core/src/validate.rs:16-43); the id is stored on the book entry; field name is a draft choice, marked 7 in BUILD-LOG
  w02: the compute gate (crates/compute) keeps an in-memory index of id+writer to the first answer; same id, writer and content returns the first answer with no new entry
  w03: tests: one write sent twice with one id grows the book by one change and both replies match; a write with no id behaves as today; each new test fails on f3ed48d
  w04: BUILD-LOG line for the pass with the draft choices marked 7
may touch:   crates/compute/, crates/seqaddr-core/, docs/BUILD-LOG.md
must not:    anything outside may touch (the return check refuses it)
checks:      CARGO_TARGET_DIR=/workspace/workshop-build/repo/target cargo test -q -p compute -p seqaddr-core   (one command each, split by ;)
done when:   Done when: the delivery-id tests pass, and each new test fails on f3ed48d. Source: t285u, plan docs/design/PLAN-2026-11-18-core-via-wf.md, R37 item 2, K4.
stop if:     the work needs a change outside the grant, a change to the book file format beyond one optional field, or a different refusal for mismatched content (that is 05.02)
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash 0de4a798a1ba
  face 06:        entry 4, hash f1bd6daf5db0
  last closed 05: none
sources:
  face 01:        v1 entry 2 hash 4fc986de7915
  docs/AXIOMS.md: hash 552014964d27
  docs/DESIGN.md: hash 46be27fa22a7

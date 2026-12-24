WORKSHOP PACK 90.30.00.0001.05.01
Printed by wf from templates/pack.txt. Do not edit.

page:        90.30.00.0001 (wf: ready for next week)
prime:       prima
predecessor: none
repo:        wfdev
start:       8eb1fdb6768e0924f494a6ddcb39b711de48fe4b
branch:      pass/90.30.00.0001.05.01
return file: .workshop/returns/90.30.00.0001.05.01.md
grant:       src/, tests/, templates/, README.md, AGENTS.md, examples/ (t267u)
axioms:      
outcome:     a halted page says so: status shows it is halted (by whom, why, when) and never says "next: draft", and wf refuses to start new work on it until the person or Prime resumes it; a draft is refused while any earlier pass on the page is not closed
overview:    
jobs:
  w01: add `wf halt <page> --note T` (prime or person) and `wf resume <page> --note T` (prime or person); both are log entries with a non-blank note and a (ref); halt is refused while a pass is open (pack, open, return or review)
  w02: on a halted page, status NOW shows "halted" with who, when and the note, and next says who can resume; draft, pack and claim are refused with a message that says the page is halted and how to resume; observe does not report a stall on a halted page
  w03: wf draft is refused while any earlier pass is drafted, packed, open, returned or in review and not yet closed, with a message naming that pass and the next step for it (today draft is accepted and the pack is later refused as a stale pin)
  w04: tests for each that run the wf binary on a temp page (no reading of source text); each fails on 8eb1fdb for the expected reason; README command table and AGENTS.md get the two commands in one line each
may touch:   src/, tests/, templates/, README.md, AGENTS.md
must not:    anything outside may touch (the return check refuses it)
checks:      CARGO_TARGET_DIR=/workspace/workshop-build/target-wf-dev cargo test -q   (one command each, split by ;)
done when:   Done when: each gap has a test that fails on 8eb1fdb for the expected reason, the full wf test suite passes, the README and AGENTS.md say how, and the pin is rebuilt from the merged tip. Source: t267u (authority on workflow), t285u Q3 (record WF gaps, get WF ready for next week), t301u (98%), t303u (spec and journal with the whys).
stop if:     the log entry format must change in a way that makes old logs fail wf verify, or a change outside the grant is needed
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash c4edd9995776
  face 06:        entry 4, hash e7a91661eab3
  last closed 05: none
sources:
  face 01:        v1 entry 2 hash 207811adc32e
  docs/AXIOMS.md: hash 552014964d27
  docs/DESIGN.md: hash 46be27fa22a7

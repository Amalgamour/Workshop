WORKSHOP PACK 90.30.00.0001.05.02
Printed by wf from templates/pack.txt. Do not edit.

page:        90.30.00.0001 (wf: ready for next week)
prime:       prima
predecessor: 05.01
repo:        wfdev
start:       8eb1fdb6768e0924f494a6ddcb39b711de48fe4b
branch:      pass/90.30.00.0001.05.02
return file: .workshop/returns/90.30.00.0001.05.02.md
grant:       src/, tests/, templates/, README.md, AGENTS.md, examples/ (t267u)
axioms:      
outcome:     several models can work one page on purpose (Matthew's ruling: sometimes multiple models sit at one page): a second pass may be drafted while another is open only when Prime names it with --overlap-ok and a why; error hints say the real cause and the page id; docs paths and the shared-target advice work from a run folder
overview:    
jobs:
  w01: `wf draft <page> --file F --overlap-ok NN --why T` lets Prime draft while pass NN is open (pack, open, return or review), logged with the why and a (ref); without the flag the 05.01 refusal stands; the pack overlap check on may-touch paths stays live and is tested from a fresh page (refused without --overlap-ok, allowed with it), bringing back the pack-overlap refusal and --overlap-ok success tests that 05.01's rewrite dropped (tests/wf.rs:206, :656 now end on a refusal; Tester entry 9); a draft is still refused while another pass sits at draft (not packed)
  w02: the "logged as" reprint hint names the real cause and the page id; fix the cosmetic "+1" and "05.100" outputs; a test for each that runs the binary
  w03: AGENTS.md and the job box: name where AXIOMS.md and DESIGN.md are as a path that works from the folder holding pages/ (the kit folder), not a bare docs/AXIOMS.md; add one line to AGENTS.md and README: when old and new builds share a CARGO_TARGET_DIR, clean the package and touch the sources between them
  w04: make the 99-pass test fast (under 10 s) without weakening it, e.g. by writing closed passes through the tool's own library calls instead of 98 process runs; no new crate
  w05: refuse control characters (newline, CR, tab, other C0) in halt and resume notes and every other one-line note field that status prints, so status can never show a fake line (Tester entry 9 found a newline in a halt note printed a fake 'next: draft' at src/status.rs:42); a binary test for halt with a newline
may touch:   src/, tests/, templates/, README.md, AGENTS.md
must not:    anything outside may touch (the return check refuses it)
checks:      CARGO_TARGET_DIR=/workspace/workshop-build/target-wf-dev cargo test -q   (one command each, split by ;)
done when:   Done when: each gap has a test that fails on 8eb1fdb for the expected reason, the full wf test suite passes, the README and AGENTS.md say how, and the pin is rebuilt from the merged tip. Source: t267u (authority on workflow), t285u Q3 (record WF gaps, get WF ready for next week), t301u (98%), t303u (spec and journal with the whys).
stop if:     the log entry format must change in a way that makes old logs fail wf verify, or a change outside the grant is needed
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash c4edd9995776
  face 06:        entry 12, hash 17e78498b5c7
  last closed 05: 05.01 closed at entry 11
sources:
  face 01:        v1 entry 2 hash 207811adc32e
  docs/AXIOMS.md: hash 552014964d27
  docs/DESIGN.md: hash 46be27fa22a7

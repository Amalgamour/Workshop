WORKSHOP PACK 90.30.00.0001.05.04
Printed by wf from templates/pack.txt. Do not edit.

page:        90.30.00.0001 (wf: ready for next week)
prime:       prima
predecessor: 05.03
repo:        wfdev
start:       5da98064ec76a89083fb652132868231145ed082
branch:      pass/90.30.00.0001.05.04
return file: .workshop/returns/90.30.00.0001.05.04.md
grant:       src/, tests/, templates/, README.md, AGENTS.md, examples/ (t267u)
axioms:      
outcome:     nothing anyone types, writes in a return file, or names in a commit can make a wf screen or view file show a fake line or hide text, and the docs say exactly what is checked
overview:    
jobs:
  w01: two layers, one place: (a) input: the shared check refuses every char whose Unicode general category is Cc, Cf, Zl, Zp, Co or Cn, plus U+3164 and U+115F/U+1160 fillers and a field that is only combining marks; written as a small table in the source, no new crate; CR refused everywhere, newline kept only in face and pack-field text; draft field keys checked too; (b) output: every text that came from a builder (return file job lines, notes, elevation items made from them, changed file names from git) is shown escaped (e.g. \u{1b}) wherever status, observe or the 05.NN views print it, so a hostile return can still be logged as evidence but never displayed raw; past views of real pages must still verify unchanged (escape only where the bytes contain an unsafe char, which no real page has; prove it with the existing real-page test)
  w02: the pack "templates" field: only a missing field or the string "1" mean v1, "2" means v2, any other value refuses with a clear message naming the page and entry
  w03: tests/wf.rs past_packed_pages_still_verify: if the box pages path is missing, skip with a printed note instead of panicking; AGENTS.md and README describe the checks exactly (input refuse list, builder text escaped on output, which text keeps newlines: face --file and --text, pack fields), no claim broader than the code
may touch:   src/, tests/, templates/, README.md, AGENTS.md
must not:    anything outside may touch (the return check refuses it)
checks:      CARGO_TARGET_DIR=/workspace/workshop-build/target-wf-dev cargo test -q   (one command each, split by ;)
done when:   Done when: each gap has a test that fails on 8eb1fdb for the expected reason, the full wf test suite passes, the README and AGENTS.md say how, and the pin is rebuilt from the merged tip. Source: t267u (authority on workflow), t285u Q3 (record WF gaps, get WF ready for next week), t301u (98%), t303u (spec and journal with the whys).
stop if:     a real page would need its log changed, or a past view's text would change, or a change outside the grant is needed
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash c4edd9995776
  face 06:        entry 29, hash 749852a38b32
  last closed 05: 05.03 closed at entry 28
sources:
  face 01:        v1 entry 2 hash 207811adc32e
  docs/AXIOMS.md: hash 552014964d27
  docs/DESIGN.md: hash 46be27fa22a7

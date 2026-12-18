WORKSHOP PACK 90.30.00.0001.05.03
Printed by wf from templates/pack.txt. Do not edit.

page:        90.30.00.0001 (wf: ready for next week)
prime:       prima
predecessor: 05.02
repo:        wfdev
start:       104ccc370ceafaeebf99238d82f7cdc746abdcdf
branch:      pass/90.30.00.0001.05.03
return file: .workshop/returns/90.30.00.0001.05.03.md
grant:       src/, tests/, templates/, README.md, AGENTS.md, examples/ (t267u)
axioms:      
outcome:     05.02's work lands without changing the past: every real page still verifies with the new binary, past job boxes are never rewritten, and nothing a person or model types can make status print a fake line
overview:    
jobs:
  w01: past views render exactly as they were packed: the template change from 05.02 (templates/agents.txt, templates/prompt.txt, AGENTS.md lines about the kit folder and clean+touch) applies only to packs made by the new binary; past packs re-render from the template text they were packed with (e.g. a template version recorded in the new pack entry, missing meaning v1 = the 8eb1fdb text kept verbatim in the binary). Test: copies of the three real pages (wf-run/pages 90.10, 90.20, 90.30, read-only; copy into a temp dir) give "ok: log chain holds" and every view matches with the new binary, and `verify --fix` changes no file on them. Old pinned wf verifying new-format pages is not required; say in the return what it does
  w02: one shared text check for every field that status, observe, close records or job boxes print, from any command (--as names, init-page --title, --person, --prime, set-prime name, notes, --why, --item, --record, --text, grant refs): refuse C0 controls, DEL, C1 (U+0080-U+009F), U+2028, U+2029, bidi controls (U+202A-U+202E, U+2066-U+2069), zero-width (U+200B-U+200D, U+2060, U+FEFF); multi-line face text from --file keeps newlines but refuses the rest; a binary test plants each class through --as, --title and a note and shows the refusal
  w03: AGENTS.md overlap line (now :34) names its authority: Director t262u ("sometimes multiple models can sit at this", docs/review/DIRECTOR-WORDS-t262u.md in the build repo); fix any test or text that cites t285u for it; the builder box in templates/agents.txt gains the clean+touch line AGENTS.md already has
may touch:   src/, tests/, templates/, README.md, AGENTS.md
must not:    anything outside may touch (the return check refuses it)
checks:      CARGO_TARGET_DIR=/workspace/workshop-build/target-wf-dev cargo test -q   (one command each, split by ;)
done when:   Done when: each gap has a test that fails on 8eb1fdb for the expected reason, the full wf test suite passes, the README and AGENTS.md say how, and the pin is rebuilt from the merged tip. Source: t267u (authority on workflow), t285u Q3 (record WF gaps, get WF ready for next week), t301u (98%), t303u (spec and journal with the whys).
stop if:     a real page would need its log changed, or a past view's text would change, or a change outside the grant is needed
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash c4edd9995776
  face 06:        entry 21, hash 6cd969eeb7d8
  last closed 05: 05.02 closed at entry 20
sources:
  face 01:        v1 entry 2 hash 207811adc32e
  docs/AXIOMS.md: hash 552014964d27
  docs/DESIGN.md: hash 46be27fa22a7

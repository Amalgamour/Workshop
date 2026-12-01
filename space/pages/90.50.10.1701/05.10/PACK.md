WORKSHOP PACK 90.50.10.1701.05.10
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1701 (model-pong)
prime:       Codex
predecessor: 05.09
repo:        ..
start:       f5c2db3ad725ed647b3212a3b1941d6dc43be16d
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1701.05.10.md
grant:       space/wf-model/, space/game/index.html, space/tests/paddle-rally.test.cjs, space/reports/ (Matthew approved brief Q1-Q5 and the throwaway branches on Nov 30, 2026. Prima recorded init as his proxy under t641u.)
axioms:      1.7.8,2,6,9
outcome:     Classic always uses the proper scored rules after switching from a test mode
overview:    Read space/reports/1701-05.09-CHECK.md from the lead snapshot. Keep the repair limited to mode transitions and persisted scoring boundaries.
jobs:
  w01: Stop mode and speed carryover when switching into scored Classic and Timed Rally. Keep tuning and practice unscored. Add narrowly targeted regressions and verify the actual browser controls. Write your own why before editing and include it in the return.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: From Tuning at a non-default slider value and from Practice, selecting Classic starts a new scored first-to-seven match at the normal base speed and 3 percent ramp with the Classic orientation. No tuning rate, practice marker or unscored mode leaks into boxing records. Rematch keeps the scored settings.
Done when: Timed Rally returns to the original scored timed challenge, while Reverse, Rotated, Practice and Tuning remain separately usable. Tuning and Practice do not create scored records. Existing saved history stays readable.
Done when: The packed Node suite passes. New regression assertions fail on 05.09 for the wrong mode or rate. Verify the button sequence in Windows Edge from disk. Keep both 7-6 wins, automatic non-final serves, readable timing, layout, and one offline HTML.
stop if:     start or branch differs, another path or the network is needed, or the negative check fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 13, hash 329c001776d1
  face 06:        entry 133, hash d161349ef7a7
  last closed 05: 05.09 closed at entry 131
sources:
  face 01:        v10 entry 132 hash d7559e86fdd4
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

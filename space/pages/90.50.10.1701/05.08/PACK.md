WORKSHOP PACK 90.50.10.1701.05.08
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1701 (model-pong)
prime:       Codex
predecessor: 05.07
repo:        ..
start:       cb7f33cf14302bc8cc29d2d3f33224e1d3e395f1
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1701.05.08.md
grant:       space/wf-model/, space/game/index.html, space/tests/paddle-rally.test.cjs, space/reports/ (Matthew approved brief Q1-Q5 and the throwaway branches on Nov 30, 2026. Prima recorded init as his proxy under t641u.)
axioms:      1.7.8,2,6,9
outcome:     Physical D/F controls, readable times and automatic scored and tuning rounds in the existing one-file game
overview:    Read space/reports/1701-05.08-DESIGN.md at the lead snapshot. Preserve the accepted modes and offline play.
jobs:
  w01: Replace physical KeyS with KeyD, format all player-facing durations to 0.1 seconds without rounding the scoring clock, and automatically start the countdown on each non-final miss in scored or tuning play. Write your own why before editing and include it in the return.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: Physical KeyD replaces KeyS in every challenge. Classic D down and F up, Reverse D up and F down, Rotated D left and F right. J/K retain their mappings. Update controls and verify mismatched typed letters and physical codes.
Done when: Game-facing durations use seconds with one decimal place. Keep exact internal timing and saved history. Displaying a rounded time does not change whether the target clears.
Done when: One deliberate start begins the first rally. Non-final misses in scored and tuning play start the next 3, 2, 1, START countdown automatically with the missed side serving. Each beat stays at 750 ms and launch needs no key. The seventh miss shows the summary. Practice stays manual.
Done when: The Node suite passes and three new tests fail as intended on 05.07. Windows Edge from disk verifies the controls, time labels and progress through all seven rallies without extra start presses.
stop if:     start or branch differs, another path or network is required, or a red control fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 13, hash 329c001776d1
  face 06:        entry 112, hash 40ee7599a4ff
  last closed 05: 05.07 closed at entry 110
sources:
  face 01:        v8 entry 111 hash 394dbc551373
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

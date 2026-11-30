WORKSHOP PACK 90.50.10.1701.05.07
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1701 (model-pong)
prime:       Codex
predecessor: 05.06
repo:        ..
start:       ff2f70fc9d8ec13f4d4f91717f51c3114fb2a612
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1701.05.07.md
grant:       space/wf-model/, space/game/index.html, space/tests/paddle-rally.test.cjs, space/reports/ (Matthew approved brief Q1-Q5 and the throwaway branches on Nov 30, 2026. Prima recorded init as his proxy under t641u.)
axioms:      1.7.8,2,6,9
outcome:     The existing offline challenge game with an explicit launch path and consistent Reverse controls
overview:    Read space/reports/1701-05.06-CHECK.md from the lead snapshot. Keep the fix small. Runner, monsters and boxing art are a separate design.
jobs:
  w01: Repair the path from selecting a mode to starting a rally. Make right-hand arrow aliases follow the active mode. Add targeted checks and prove the native browser interaction. Write your own why before editing and include it in the filed return.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: A player can select any challenge using mouse or keyboard and follow a visible Start or Serve action to enter the countdown. The action is keyboard reachable and works after choosing scored, practice or tuning. Preserve native activation on focused settings, correct Space on the game, and repeat suppression.
Done when: Right-hand arrow aliases, if retained in play, use the same directions as the physical right-hand keys in the active mode. Reverse cannot be bypassed through aliases. Arrows in focused controls keep their normal behavior. Held movement keys do not scroll or shift the court during play.
Done when: Existing 05.06 modes, physical bindings, duration, countdown, missed-side serve and history still work. The packed Node suite passes, new checks fail against 05.06 at their intended assertions, and Windows Edge from disk demonstrates trusted mouse and keyboard flows.
stop if:     the start or branch differs, another path or network is needed, or the red run fails before the intended assertions
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 13, hash 329c001776d1
  face 06:        entry 102, hash 21066a011a19
  last closed 05: 05.06 closed at entry 100
sources:
  face 01:        v7 entry 101 hash 838a8036f819
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

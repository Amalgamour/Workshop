WORKSHOP PACK 90.50.10.1701.05.12
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1701 (model-pong)
prime:       Codex
predecessor: 05.11
repo:        ..
start:       54c45790b707dac98adcb9903f30a368297b263e
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1701.05.12.md
grant:       space/wf-model/, space/game/index.html, space/tests/paddle-rally.test.cjs, space/reports/ (Matthew approved brief Q1-Q5 and the throwaway branches on Nov 30, 2026. Prima recorded init as his proxy under t641u.)
axioms:      1.7.8,2,6,9
outcome:     A single stable playable ring with winner text that follows the referee lift
overview:    Read space/reports/1701-05.11-CHECK.md at the lead snapshot. Keep the checked animation and scoring. Keep the repair limited to stage layout and winner presentation.
jobs:
  w01: Put the opening, play and result in one fixed stage. Bring Serve and the short instructions beside it. Gate all user-facing winner text on the decision reveal. Keep scoring locked at the final miss. Write your own why and file the browser and regression evidence.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: The intro, court, and animated decision use one fixed-position stage. After Skip and after Rematch, the entire court and visible keyboard-reachable Serve fit in the initial viewport at 480 by 720 and 900 by 720 in Windows Edge. The court and primary controls stay put through countdown, play and decision. Keep the original boxers, scores and ring design.
Done when: The game locks the final score immediately. No canvas, status, rally label, banner, or accessible live announcement names the winner until the final punch, bell, tally and referee lift have completed. At that point the correct text appears. Reduced motion and mute preserve the result and sequence.
Done when: Both 7-6 wins, contact, skip, rematch, automatic rounds, keyboard settings and other modes still work in one offline HTML. Run the packed Node suite and prove the prior build fails the new announcement or stage checks at the intended assertion. Measure and exercise both viewport sizes in Edge from disk.
stop if:     start or branch differs, another path or network is needed, or a negative control fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 13, hash 329c001776d1
  face 06:        entry 153, hash 48cb3681c6ed
  last closed 05: 05.11 closed at entry 151
sources:
  face 01:        v12 entry 152 hash 198b3e4c9704
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

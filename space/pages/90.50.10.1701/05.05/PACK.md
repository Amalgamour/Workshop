WORKSHOP PACK 90.50.10.1701.05.05
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1701 (model-pong)
prime:       Codex
predecessor: 05.04
repo:        ..
start:       c526873d16b42f6771d7d919e1d5389495c7fe9e
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1701.05.05.md
grant:       space/wf-model/, space/game/index.html, space/tests/paddle-rally.test.cjs, space/reports/ (Matthew approved brief Q1-Q5 and the throwaway branches on Nov 30, 2026. Prima recorded init as his proxy under t641u.)
axioms:      1.7.8,2,6,9
outcome:     A polished offline two-hand paddle game with brain-half scores, timed goals, a tuning control, and stable arrow-key play
overview:    Read space/reports/1701-05.05-DESIGN.md from the lead snapshot. Keep existing 05.04 results and offline delivery. Put Windows Edge evidence, green and intended red results, and hand steps in the sealed return.
jobs:
  w01: Build the original brain-themed court with side scores behind play. Add the seven timed targets and unscored speed tuning. Fix repeated ArrowUp and ArrowDown during play and preserve standard keys in focused controls. Choose the detailed art treatment. Write your own why before editing and include it in the return.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: The offline court has original, visible left and right brain halves. Each carries its side's large background saves score. The ball, paddles, goal, and controls remain easy to see. The artwork and scores fit a Windows browser at a compact viewport.
Done when: Seven live-time goals start at 5, 10, and 15 seconds then rise by five seconds per rally. Reaching a goal counts once and the rally continues. A miss advances to the next goal. The session summary shows goals cleared and keeps existing rally results and history.
Done when: The scored preset adds 3% of the base speed per hit. A labelled unscored tuning slider provides 0.5% through 10% in 0.5-point steps with the same targets and no entry in scored history. Apply the setting on the next serve. Keep older scored records readable and distinguish different preset versions.
Done when: Holding Up or Down on a short Edge viewport moves the right paddle without scrolling or shifting the court. Initial and repeated keydowns are covered. Focused controls keep their normal key behavior. The Node tests pass and deliberate break tests show evidence for timed goals, speed tuning, and repeat key scrolling.
stop if:     the start or branch differs, a change needs another path or the network, or a red run fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 13, hash 329c001776d1
  face 06:        entry 81, hash 227290e35dee
  last closed 05: 05.04 closed at entry 79
sources:
  face 01:        v5 entry 80 hash 6621807ca258
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

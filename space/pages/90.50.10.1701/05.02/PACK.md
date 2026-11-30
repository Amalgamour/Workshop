WORKSHOP PACK 90.50.10.1701.05.02
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1701 (model-pong)
prime:       Codex
predecessor: 05.01
repo:        ..
start:       9a8af272c90a4bf8d651b92c564dda43712dd35d
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1701.05.02.md
grant:       space/wf-model/, space/game/index.html, space/tests/paddle-rally.test.cjs, space/reports/ (Matthew approved brief Q1-Q5 and the throwaway branches on Nov 30, 2026. Prima recorded init as his proxy under t641u.)
axioms:      1.7.8,2,6,9
outcome:     a playable offline two-player paddle game in one HTML file
overview:    Follow space/packs/GROK-2.md and the model-specific handoff. Use only the model branch and the approved adapter. Put the green and expected-red results in the standard return.
jobs:
  w01: Build the original Paddle Rally game and its tests. Two paddles, one ball, visible scores, W/S, Up/Down, and Space to serve or restart. First to seven wins. Use one self-contained HTML file with inline CSS and JavaScript. Write your own why before editing and include it in the return.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: Two people can download and double-click the HTML on Windows with the network off, play using the listed keys, score on a miss, win at seven, and restart.
Done when: node --test space/tests/paddle-rally.test.cjs passes. Each of paddle hit, point on a miss, seventh point, and restart has an expected red run that reaches its intended assertion.
Done when: The filed return includes the builder's own why, full green and red outputs, and offline browser play-test evidence.
stop if:     another path must change, the sealed start or branch differs, the HTML needs network access, or a red run fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 13, hash 329c001776d1
  face 06:        entry 48, hash 3e74b9ced9e3
  last closed 05: 05.01 closed at entry 45
sources:
  face 01:        v2 entry 47 hash 031120fdb489
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

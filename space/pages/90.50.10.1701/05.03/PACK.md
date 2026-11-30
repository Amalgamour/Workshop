WORKSHOP PACK 90.50.10.1701.05.03
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1701 (model-pong)
prime:       Codex
predecessor: 05.02
repo:        ..
start:       d9df6e4fe94c8cc48c9efbe4e3aa299ad5fc5d5e
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1701.05.03.md
grant:       space/wf-model/, space/game/index.html, space/tests/paddle-rally.test.cjs, space/reports/ (Matthew approved brief Q1-Q5 and the throwaway branches on Nov 30, 2026. Prima recorded init as his proxy under t641u.)
axioms:      1.7.8,2,6,9
outcome:     A one-file offline solo paddle rally with actionable feedback and ten-session history
overview:    Follow space/reports/1701-05.03-DESIGN.md on the lead branch. Use the approved model adapter and this pack's return file.
jobs:
  w01: Build solo Paddle Rally from the returned game. Keep both paddle controls, count seven finished rallies per scored session, apply the additive speed ramp, show rally and left/right results, and retain ten sessions offline. Add slow practice, an optional practice landing marker and a miss cue. Write your own why before editing and include it in the return.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: One person plays both paddles in a self-contained Windows HTML file. A scored session is seven completed rallies. Each hit adds 0.5% of base speed within a rally. Results show hit counts, longest active rally, and left/right saves out of opportunities.
Done when: Mirrored serves, a slower practice with an optional landing marker, and a readable miss cue help the player learn. Scored runs use fixed settings and save the last ten completed sessions. Edge from disk retains history after reopen at the same location, and offline export/import restores it when browser storage is unavailable.
Done when: The packed Node check passes and deliberate breaks fail at intended assertions for acceleration, seven-rally completion, active time, left/right opportunities, and history. The wf return includes the builder's own why, green and red evidence, and a Windows Edge file-based run.
stop if:     the start or branch differs, another path must change, the game needs a network, or a red run fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 13, hash 329c001776d1
  face 06:        entry 61, hash 0584a5c2e2e8
  last closed 05: 05.02 closed at entry 57
sources:
  face 01:        v3 entry 60 hash 08e80bbd04f1
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

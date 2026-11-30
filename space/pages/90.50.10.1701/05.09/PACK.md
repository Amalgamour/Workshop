WORKSHOP PACK 90.50.10.1701.05.09
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1701 (model-pong)
prime:       Codex
predecessor: 05.08
repo:        ..
start:       fce27379fa88c5473e04e3cd7cfc0b0669325326
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1701.05.09.md
grant:       space/wf-model/, space/game/index.html, space/tests/paddle-rally.test.cjs, space/reports/ (Matthew approved brief Q1-Q5 and the throwaway branches on Nov 30, 2026. Prima recorded init as his proxy under t641u.)
axioms:      1.7.8,2,6,9
outcome:     A playable Classic brain boxing match with one landed punch per miss and a first-to-seven winner
overview:    Follow the rules and Done-when in space/reports/1701-05.09-CLASSIC-DRAFT.md. Full animation, audio, opening and referee are for the integration pack after the independent demo.
jobs:
  w01: Build the Classic scoring and match loop. Show the red and blue brains and punch totals behind play. Keep the timed challenge available separately. Add a brief scoring cue and last-rally time. Write your own why before editing and include it with green and red proof.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: In Classic, red on the left and blue on the right face off behind the court and each background shows its side's punch total. A save does not score. A confirmed miss awards one punch to the opposite side. First to seven wins, including either side winning from 6-6. Show the winner and require a rematch after the last point.
Done when: Start once. A non-final miss displays its rally duration to 0.1 seconds and starts the next four-beat countdown automatically. The missed side serves. The score and short punch cue update without moving the ring or controls. Rematch resets both scores.
Done when: Keep the accepted D/F and J/K physical inputs, offline HTML, pause and exact timing. Preserve timed and alternate challenges and their existing history. The packed Node suite passes, deliberate breaks hit the intended scoring and match-end assertions, and Edge from disk verifies both winners and rematch.
stop if:     start or branch differs, another path or the network is needed, or a red control fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 13, hash 329c001776d1
  face 06:        entry 123, hash 22b6d003feaf
  last closed 05: 05.08 closed at entry 121
sources:
  face 01:        v9 entry 122 hash 3f22fce20af9
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

WORKSHOP PACK 90.50.10.1704.05.04
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1704 (hemi-wars-polish)
prime:       Codex
predecessor: 05.03
repo:        ..
start:       ab9d46deefe1f921eb4f6193402e975a79ade30c
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1704.05.04.md
grant:       space/game/index.html, space/tests/paddle-rally.test.cjs (Matthew approved the separate Hemi Wars Classic polish page)
axioms:      1.7.8,2,6,9
outcome:     A bold round clock at the centered top of the painted ring
overview:    Read space/reports/1704-05.03-CHECK.md at the lead snapshot. Compare the returned Edge frame and Matthew's markup. Repair clock placement only.
jobs:
  w01: Move the single Classic clock into the painted ring-floor header above the court, in the slot marked by Matthew. Allow the result banner its own readable position, or share the slot without overlap. Keep the border, court and controls stationary and the countdown legible.
  w02: Add a regression that fails on the 05.03 location. Measure the clock, ring-floor and court boxes in offline Edge at 480 by 720 and 900 by 720. Check ready, countdown, active play, final result and rematch. Return your own why, Node green and expected red.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: At 480 by 720 and 900 by 720, the whole bold round and countdown readout fits in the painted ring-floor header shown in the markup. The clock and eventual verdict do not overlap. Ring, court and controls do not shift. Show the actual rendered positions after Skip, in live play, at the verdict and after Rematch.
Done when: The same single clock starts each round at 60.0 s and stops at 0.0 s. The old placement fails the new regression. Preserve the checked gameplay, clear court and offline release and dev builds.
stop if:     Start or branch differs, another write path is needed, or the old placement does not fail the new regression
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash e1c9fbe17af9
  face 06:        entry 32, hash 562d307f8919
  last closed 05: 05.03 closed at entry 30
sources:
  face 01:        v4 entry 31 hash 9fe9ed9c8d19
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

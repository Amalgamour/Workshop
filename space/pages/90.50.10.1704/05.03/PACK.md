WORKSHOP PACK 90.50.10.1704.05.03
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1704 (hemi-wars-polish)
prime:       Codex
predecessor: 05.02
repo:        ..
start:       f395e82a44a24d527e39b259dbdd5247ce30bb55
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1704.05.03.md
grant:       space/game/index.html, space/tests/paddle-rally.test.cjs (Matthew approved the separate Hemi Wars Classic polish page)
axioms:      1.7.8,2,6,9
outcome:     A clearer Classic court, responsive held paddle movement and testable round and hit pacing
overview:    Follow space/packs/HEMI-WARS-VISUAL-POLISH-DRAFT.md at the sealed lead snapshot. Bring the player's play-test notes into one offline HTML. Keep checked alternate modes. New pose, spirit and sound assets come later.
jobs:
  w01: Give the current round a single bold 60.0-second clock in the ring header. Hide the referee and all result elements until after the final horn, and clear them on Rematch.
  w02: Draw a subdued neuron and synapse network and make the paddles read as outlined red and blue gloves, matching the checked collision bounds. Give the ball a strong silhouette and keep the subtle hit and block cues distinct.
  w03: Implement and test independent hold acceleration for Classic paddles. Use base speed through 100 ms, ramp to 2x at 300 ms and cap there. Integrate elapsed hold time and clear it on interruption.
  w04: Set normal round launch speeds to 6, 9 and 12. Use one additive gain on saves and two on scoring walls, both based on original speed 6. Add the two dev-only sliders and speed readout. Preserve the explicit default-off release gate and horn boundary.
  w05: Write your own why before editing. Return tests, deliberate red controls and offline Edge evidence showing both layouts, both corner outcomes, draw, rematch and both build configurations.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: One bold per-round clock in the centered ring header counts from 60.0 to 0.0. The referee, its reach line and empty result boxes stay absent until the final decision. The court shows a subdued red and blue neuron network, clear glove paddles and a high-contrast ball. Check fixed layout at 480 by 720 and 900 by 720 in offline Edge.
Done when: Each Classic paddle moves at base speed through 100 ms and ramps linearly to 200 percent at 300 ms. Both hands, reversals and aliases work. The motion is frame-rate independent and release, pause, focus changes and rematch clear the boost.
Done when: Rounds launch at 100, 150 and 200 percent. At the standard 3 percent gain, a save adds 3 percent of original base speed and a scoring wall adds 6 percent once. Dev-only sliders cover 0 to 200 percent per additional round and 0 to 10 percent per save, with twice that save increment on scoring walls. Preserve the horn rule and record isolation.
Done when: Packed Node tests pass, targeted red controls fail as intended, and the offline browser check shows both layouts, the complete three-round flow, the clock and the dev and release configurations.
stop if:     Start or branch differs, a path outside the grant is needed, or a negative control fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash e1c9fbe17af9
  face 06:        entry 23, hash c0059ae86639
  last closed 05: 05.02 closed at entry 21
sources:
  face 01:        v3 entry 22 hash 72b17e91ae87
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

WORKSHOP PACK 90.50.10.1703.05.01
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1703 (classic-animation)
prime:       Codex
predecessor: none
repo:        ..
start:       9a8af272c90a4bf8d651b92c564dda43712dd35d
branch:      throwaway/model-pong/grok1
return file: space/.workshop/returns/90.50.10.1703.05.01.md
grant:       space/reports/classic-animation/index.html, space/reports/classic-animation/animation.test.cjs (Matthew approved the separate Classic animation page and Grok-1 pack)
axioms:      1.7.8,2,6,9
outcome:     An independently checkable ring animation and sound preview with an integration contract
overview:    Read space/packs/GROK-1-CLASSIC-ANIMATION-DRAFT.md and space/reports/BRAIN-BOXERS-ART.md at the released lead snapshot. The demo has its own page and code lane.
jobs:
  w01: Build the ring preview, bell, two punch cues, tally and both referee decisions. Keep artwork and sound offline. Verify reset, mute and reduced motion. Write your own why before editing. Put the event contract and proof in the return.
may touch:   space/reports/classic-animation/index.html,space/reports/classic-animation/animation.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/reports/classic-animation/animation.test.cjs   (one command each, split by ;)
done when:   Done when: Windows Edge from disk previews a start bell, each side's landed punch, and a 7-6 win for either boxer with no network resources. Use the approved red and blue boxer art. Keep the ring still and preview controls keyboard reachable.
Done when: Each landed punch produces one score increment, one reaction and one short sound. A decision counts both totals first, then the referee visibly raises the winning glove before the winner text. Replay and reset do not leave old cues running.
Done when: Muted and reduced-motion views preserve the score and result. Provide the event and reset contract, identify temporary art, and show intended red and green tests for punch count, tally order and both winners. File the Edge preview evidence and your own why in the return.
stop if:     start or branch differs, the work needs another path or the network, or a red control fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash ed8fa996bf1d
  face 06:        entry 5, hash d5bd1c42c9cd
  last closed 05: none
sources:
  face 01:        v1 entry 2 hash aa6cdc08310a
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

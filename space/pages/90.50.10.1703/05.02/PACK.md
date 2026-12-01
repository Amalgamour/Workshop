WORKSHOP PACK 90.50.10.1703.05.02
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1703 (classic-animation)
prime:       Codex
predecessor: 05.01
repo:        ..
start:       a47c13fe20652950ed71f572c0520aaf5e2ac3e8
branch:      throwaway/model-pong/grok1
return file: space/.workshop/returns/90.50.10.1703.05.02.md
grant:       space/reports/classic-animation/index.html, space/reports/classic-animation/animation.test.cjs (Matthew approved the separate Classic animation page and Grok-1 pack)
axioms:      1.7.8,2,6,9
outcome:     A visible connected referee glove lift for each winner at both test widths
overview:    Read space/reports/1703-05.01-CHECK.md and the approved storyboard on the lead snapshot.
jobs:
  w01: Repair the reach, contact and lift. Keep the checked tally and sound behavior. Give the checker visual frames or measurements for both sides and widths. Write your own why before editing and include it in the return.
may touch:   space/reports/classic-animation/index.html,space/reports/classic-animation/animation.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/reports/classic-animation/animation.test.cjs   (one command each, split by ;)
done when:   Done when: After both punch tallies finish, the referee reaches the winner, visibly contacts the inside glove, and raises it with the boxer. The referee hand and winning glove meet throughout the lift. No detached glove appears. The correct winner banner follows.
Done when: Verify both winner sides in Windows Edge from disk at 480 px and 900 px. Provide frames or measured hand and glove positions at contact and raised hold. The old demo must fail the contact check. Keep the approved standing sprites, offline single-file demo, sounds, still ring, mute, reduced motion, and reset behavior.
stop if:     start or branch differs, another path or the network is needed, or the negative check fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash ed8fa996bf1d
  face 06:        entry 15, hash 84fdd2fc4cd0
  last closed 05: 05.01 closed at entry 13
sources:
  face 01:        v2 entry 14 hash 11d21a182676
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

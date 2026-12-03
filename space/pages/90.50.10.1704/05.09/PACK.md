WORKSHOP PACK 90.50.10.1704.05.09
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1704 (hemi-wars-polish)
prime:       Codex
predecessor: 05.08
repo:        ..
start:       fe61348cb76af6f1247d77039677b5cf9295351c
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1704.05.09.md
grant:       space/game/index.html, space/tests/paddle-rally.test.cjs (Matthew approved the separate Hemi Wars Classic polish page)
axioms:      1.7.8,2,6,9
outcome:     Drawn reactions for both corners and readable Classic motion
overview:    Follow space/packs/HEMI-WARS-ANIMATION-ART-V2.md from the lead branch. Use its separate transparent Red and Blue assets and the listed timing targets.
jobs:
  w01: Embed the supplied frames in the offline game. Use Blue's native source with pink mouth pixels, and show drawn recoil and recovery. Update glove anchors to match the painted hands. Write your own why before building.
  w02: Double the motion beats as described in the art brief. Prove the timing with tests and verify the composited colors, recoil, transparency and referee contact in Edge. Include focused old-build failures and evidence for both corners.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: Use the supplied Red and Blue sprite sheets. Blue's open mouth has a pink tongue. Both hit frames are fully drawn recoils with a transparent surround. Show actual Edge frames for both corners at 480 by 720 and 900 by 720.
Done when: Jab lasts 560 ms. Uppercut lasts 840 ms. Recoil follows the impact and attack duration. Referee contact to result lasts 840 ms with a held victory pose. Show anticipation, contact and recovery. Verify both winners, reduced motion, rapid replacement and unchanged match logic. Run the packed suite and show a focused old-build failure.
stop if:     Start or branch differs, a path outside the grant is needed, or the visual evidence cannot show the fix.
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash e1c9fbe17af9
  face 06:        entry 80, hash 7645550b9d98
  last closed 05: 05.08 closed at entry 78
sources:
  face 01:        v9 entry 79 hash b442542c0023
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

WORKSHOP PACK 90.50.10.1704.05.06
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1704 (hemi-wars-polish)
prime:       Codex
predecessor: 05.05
repo:        ..
start:       03ea23f191473777abefb0bfebfd7c173c85ee7f
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1704.05.06.md
grant:       space/game/index.html, space/tests/paddle-rally.test.cjs (Matthew approved the separate Hemi Wars Classic polish page)
axioms:      1.7.8,2,6,9
outcome:     One offline Classic build with guard-driven boxer poses, a spirit verdict and checked sound cues
overview:    Read space/packs/HEMI-WARS-MEDIA-INTEGRATION-DRAFT.md at the lead snapshot. Use its four exact input pins. Port their useful parts without merging the worker branches or changing game rules.
jobs:
  w01: Connect the checked red and blue boxer pose work to typed punch and block events. Show one connected moving glove and the defender grimace. Clean visible cutout remnants.
  w02: Embed the approved v2 spirit, keep it absent until the final decision, and use a correct hand-to-glove lift and gentle hover with planted boxer feet. Keep the result and reduced-motion sequence.
  w03: Connect the four checked sound cues to real game events. Trigger the winner only after the actual visual lift. Preserve mute and reset cancellation and deduplicate replayed events.
  w04: Write your own why before editing. Return full tests and targeted red controls, offline Edge evidence for both widths and winners, draw and replay, plus input pins and match timing evidence.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: Guard chooses the matching jab or uppercut. Only the attacker and defender play the corresponding punch and grimace. Saves use the block cue. Motion and sound never change the game score or clock.
Done when: After the final horn, tally the hits, bring in the referee spirit and lift the winning inside glove without moving the boxer's feet. The hand tracks the glove and any hover. Winner text and audio wait for actual lift completion. Draw, mute, reduced motion and Space rematch preserve their rules.
Done when: Pin the checked inputs and produce one HTML that works from disk. Verify both winners, draw, guard transitions, rapid events, mute cancellation, resets and stable layout at 480 by 720 and 900 by 720. Return Node green, intended red, and Edge evidence.
stop if:     An input pin differs, another write path is needed, or a negative control fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash e1c9fbe17af9
  face 06:        entry 52, hash a68ea8b51435
  last closed 05: 05.05 closed at entry 50
sources:
  face 01:        v6 entry 51 hash 23c694f86a46
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

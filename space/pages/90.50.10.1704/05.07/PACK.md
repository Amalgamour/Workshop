WORKSHOP PACK 90.50.10.1704.05.07
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1704 (hemi-wars-polish)
prime:       Codex
predecessor: 05.06
repo:        ..
start:       7379f6b562c67a8e3b0a38e7145cfc73fca5742f
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1704.05.07.md
grant:       space/game/index.html, space/tests/paddle-rally.test.cjs (Matthew approved the separate Hemi Wars Classic polish page)
axioms:      1.7.8,2,6,9
outcome:     Clean sprite compositing and a final horn that does not invent a punch
overview:    Read space/reports/1704-05.06-CHECK.md and the two linked browser frames. Keep the media pins and existing match mechanics.
jobs:
  w01: Scope court paint and border to the court and make pose canvases transparent. Clean the remaining cutout flecks. Verify the actual painted glove, arm and surrounding court for both sides and both widths.
  w02: Remove the synthetic punch at the final horn. Separate result presentation from the typed punch path. A real pre-horn impact still produces one score, one punch event and its one cue. The horn itself produces only the result sequence.
  w03: Add both regressions and prove they fail on 05.06. Verify both winners, draw, muted lift, reduced motion, fixed stage and Space rematch in offline Edge. Write your own why before work and include it with the proof.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: The only court rectangle is the gameplay court. All boxer pose layers are transparent and borderless. Remove the visible cutout remnants without detaching the moving arm. Check both colors and both viewport sizes through jab, uppercut, grimace and both lifts.
Done when: The final horn with a stopped ball adds no punch event, score, guard change, punch animation or punch cue. A real hit just before the horn still counts once. Preserve the tally, spirit, actual lift completion, delayed winner text and cue, draw, mute, reduced motion and Space rematch.
Done when: The Node suite is green and the broken prior behavior fails the new checks. Return offline Edge evidence and actual pose frames at 480 by 720 and 900 by 720.
stop if:     Start or branch differs, another write path is needed, or a negative control fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash e1c9fbe17af9
  face 06:        entry 61, hash e592fd56f6db
  last closed 05: 05.06 closed at entry 59
sources:
  face 01:        v7 entry 60 hash 03c3bdbc8f5e
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

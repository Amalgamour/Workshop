WORKSHOP PACK 90.50.10.1703.05.04
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1703 (classic-animation)
prime:       Codex
predecessor: 05.03
repo:        ..
start:       1b14cd96976d86a33ea9abdb3f2d29463cc25a89
branch:      throwaway/model-pong/grok1
return file: space/.workshop/returns/90.50.10.1703.05.04.md
grant:       space/reports/classic-animation/index.html, space/reports/classic-animation/animation.test.cjs (Matthew approved the separate Classic animation page and Grok-1 pack)
axioms:      1.7.8,2,6,9
outcome:     A single connected moving glove and a clear held victory pose for either boxer
overview:    Read space/packs/GROK-1-BOXING-POSE-REPAIR.md and the 05.03 failure frames at the sealed lead snapshot.
jobs:
  w01: Replace the inside guard glove with a connected moving arm and glove on jab, uppercut and victory. Keep the other glove, pose identity, colors and planted feet.
  w02: Raise the winning glove above the brain silhouette and put its anchor on the painted glove. Verify both corners and both widths with rendered evidence and negative controls. Write your own why before editing.
may touch:   space/reports/classic-animation/index.html,space/reports/classic-animation/animation.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/reports/classic-animation/animation.test.cjs   (one command each, split by ;)
done when:   Done when: Jab, uppercut and victory show exactly two attached gloves, with one moving and one at guard. The victory glove reaches above the top of the head, its referee anchor lies on the visible glove, and the smile and planted feet hold. Both colors use the same mirrored poses.
Done when: Inspect guard, motion and peak frames in offline Edge at 480 px and 900 px for both corners. The packed tests pass and deliberate duplicate-glove, disconnected-arm and low or misplaced victory regressions fail. Preserve the grimace, reset, reduced motion and stable stage.
stop if:     Start or branch differs, another path is needed, or sound is already claimed or in progress
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash ed8fa996bf1d
  face 06:        entry 35, hash 798b2fcca804
  last closed 05: 05.03 closed at entry 32
sources:
  face 01:        v4 entry 34 hash bf983ed3be4e
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

WORKSHOP PACK 90.50.10.1704.05.05
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1704 (hemi-wars-polish)
prime:       Codex
predecessor: 05.04
repo:        ..
start:       f142c4e55274be627fecc94ab82b18b2da79fe15
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1704.05.05.md
grant:       space/game/index.html, space/tests/paddle-rally.test.cjs (Matthew approved the separate Hemi Wars Classic polish page)
axioms:      1.7.8,2,6,9
outcome:     Checked guard rules, softer round starts, capped test speed and keyboard rematch
overview:    Read space/packs/HEMI-WARS-GUARD-POLISH-DRAFT.md at the sealed lead snapshot. Use current media during this mechanics pass. Do not integrate new animation, spirit or sound.
jobs:
  w01: Put launch multipliers 100, 125 and 150 percent in one tuning block. Add the dev-only max speed slider and per-round save and miss evidence. Keep the other two sliders. Remove gain on wall punches and enforce the dev cap without changing ball direction.
  w02: Add independent guard and block streak state. Guarded hits are jabs. Later hits at zero guard are uppercuts. Three consecutive saves restore one guard. Expose the typed event for later integration and preserve scoring, phase and horn behavior.
  w03: Add fresh Space-to-Ready after either winner or a draw. Keep the mouse rematch. Require a release before Space can start the next match.
  w04: Write your own why before editing. Run tests and targeted red controls and check both builds in offline Edge. Include the tuning values and typed event contract in the return.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: Classic launches at 100, 125 and 150 percent from one named tuning block. Paddle saves add the checked gain up to a dev-only cap. Back-wall misses reflect at the same speed and score once. The cap respects launch and live speed, and release controls stay hidden.
Done when: Each boxer starts with three guard points. A miss costs one point and resets that defender's streak. A hit against zero guard is an uppercut. Three blocks by the same boxer restore one guard. Both punch types score once. Preserve guard through round breaks and reset it on rematch. The horn boundary still decides what counts.
Done when: One fresh Space press after the decision returns to Ready. A held key cannot also serve. Keep the mouse Rematch and normal settings controls. Edge from disk verifies both widths and both build configurations. Return Node green, expected red and the typed punch event contract.
stop if:     Start or branch differs, another path is needed, or a negative test fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash e1c9fbe17af9
  face 06:        entry 42, hash cc6fb3628fe9
  last closed 05: 05.04 closed at entry 40
sources:
  face 01:        v5 entry 41 hash fcb2e62c9574
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

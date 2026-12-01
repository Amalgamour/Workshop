WORKSHOP PACK 90.50.10.1704.05.01
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1704 (hemi-wars-polish)
prime:       Codex
predecessor: none
repo:        ..
start:       95ad5b4bd08fca096f140b75e94e98fcd8cca9d2
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1704.05.01.md
grant:       space/game/index.html, space/tests/paddle-rally.test.cjs (Matthew approved the separate Hemi Wars Classic polish page)
axioms:      1.7.8,2,6,9
outcome:     Playable offline Classic with continuous ball play, three timed rounds, and an isolated test speed slider
overview:    Read space/packs/HEMI-WARS-POLISH-INTAKE.md at the sealed lead snapshot. Follow the First pass boundary. Keep the checked other modes and use existing art and cues while new assets are independently checked.
jobs:
  w01: Implement continuous scoring-wall reflection, a three-round match clock, the final-only hits-landed totals, and both winner and draw results.
  w02: Implement the release-gated Dev Mode speed slider in the actual timed Classic game. Keep dev matches out of normal history and bests.
  w03: Update the tests and supply the offline browser evidence and intended red controls. Write your own why before editing and file it in the return.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: Three 60-second rounds run. Saves score zero. Scoring walls grant one punch to the opposite corner and bounce the live ball at its incoming speed. The clock excludes breaks, shows total match time left, and freezes scoring at the final horn. Totals stay hidden through play and surface only after the final horn.
Done when: Both winners and a draw resolve correctly. The normal build uses a 3 percent base-speed gain per save. Dev Mode can adjust the gain from the next save, stays out of normal records, and disappears when the release switch is off.
Done when: The offline game retains the fixed stage and physical controls. Return Node green and intended red checks, and Edge evidence at 480 by 720 and 900 by 720.
stop if:     Start or branch differs, a path outside the grant is needed, or a negative control fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash e1c9fbe17af9
  face 06:        entry 4, hash 294ab88d3200
  last closed 05: none
sources:
  face 01:        v1 entry 2 hash d825d5aaf9e6
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

WORKSHOP PACK 90.50.10.1704.05.02
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1704 (hemi-wars-polish)
prime:       Codex
predecessor: 05.01
repo:        ..
start:       5e4227605bc4c49339f7f444875bcf7c4113e006
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1704.05.02.md
grant:       space/game/index.html, space/tests/paddle-rally.test.cjs (Matthew approved the separate Hemi Wars Classic polish page)
axioms:      1.7.8,2,6,9
outcome:     Correct scoring at the clock boundary and an explicit Dev Mode build switch
overview:    Read space/reports/1704-05.01-CHECK.md at the lead snapshot. Fix only timing and the Dev Mode gate. Keep the 05.01 mechanics and player-facing flow.
jobs:
  w01: Fix the horn check to use one time origin. Test the 12 ms wall crossing with 16 ms left and with 20 ms left. Test equal and late crossings, left and right walls, and one tick versus split ticks. Test earlier round transitions as well as the final result.
  w02: Gate Dev Mode by an explicit setting in the single HTML, off by default. Remove address activation. Use an isolated dev copy with the setting on. Test normal release with #contest and ?test and stale dev settings. Verify normal history and test match isolation.
  w03: Run the packed tests, show both new tests fail on 05.01 at the intended assertions, and verify both builds from disk in Edge. Return instructions for building the dev copy. Write your own why before editing.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: A scoring wall reached before the horn awards exactly one punch and reflects the ball, including in a later collision substep. A hit exactly at or after the horn scores zero. Confirm mirror cases, split frames, final score and transitions into rounds two and three.
Done when: The release file uses an explicit default-off build setting, ignores address values and stale test settings, hides dev controls, keeps normal history and uses the standard 3 percent base-speed gain. An offline test variant enables the slider with a documented build toggle and keeps test matches out of ordinary records.
Done when: Packed Node tests pass and the prior candidate fails the two new regressions. Verify both configurations in Edge from disk and preserve the fixed stage, controls and existing alternate modes.
stop if:     Start or branch differs, another write path is needed, or a negative control fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash e1c9fbe17af9
  face 06:        entry 13, hash 04e71e03e57a
  last closed 05: 05.01 closed at entry 11
sources:
  face 01:        v2 entry 12 hash 7319aeacb500
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

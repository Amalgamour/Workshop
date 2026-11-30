WORKSHOP PACK 90.50.10.1701.05.06
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1701 (model-pong)
prime:       Codex
predecessor: 05.05
repo:        ..
start:       283acb9ba546a6ab6b5a9c79ac78d000017186d8
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1701.05.06.md
grant:       space/wf-model/, space/game/index.html, space/tests/paddle-rally.test.cjs, space/reports/ (Matthew approved brief Q1-Q5 and the throwaway branches on Nov 30, 2026. Prima recorded init as his proxy under t641u.)
axioms:      1.7.8,2,6,9
outcome:     One offline game with physical keys, Classic, Reverse and Rotated challenges, mode-specific bests and both 05.05 acceptance repairs
overview:    Follow space/reports/1701-05.06-DRAFT.md and space/reports/1701-05.05-CHECK.md from the lead snapshot.
jobs:
  w01: Implement the physical bindings and three challenge modes. Save personal bests by mode and rules preset. Repair focus ownership and the actual time of a miss within a frame. Keep the arcade court and other 05.05 work. Write your own why before editing and include it with full green and red proof in the return.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: The physical S/F and J/K positions work across keyboard layouts. Classic, Reverse and Rotated follow the action table in the lead brief. Show the positions and directions before serving. Keep normal keyboard behavior in focused controls and keep held arrows from scrolling during play.
Done when: Classic and Reverse keep side paddles. Rotated gives the left hand the top paddle and the right hand the bottom paddle. Each mode keeps the arcade court, goals, countdown and missed-side serve. A playable crossing and miss cue follow the active orientation.
Done when: Show targets cleared, longest active rally and best hit count against personal bests for the same mode and rules preset. Keep bests past the last ten sessions. Preserve readable old results and offline import and export. Tuning remains unscored.
Done when: Space on a focused button activates that control without serving. A miss just before the time target earns no clear. At or after the target earns exactly one. Pass the packed Node suite with intended red cases on the 05.05 candidate and verify controls, focus, timing and rotated play in Windows Edge from disk.
stop if:     the start or branch differs, another path or network is needed, or a red run fails before the intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 13, hash 329c001776d1
  face 06:        entry 92, hash ae12c2bd8d45
  last closed 05: 05.05 closed at entry 90
sources:
  face 01:        v6 entry 91 hash 231da8c523d9
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

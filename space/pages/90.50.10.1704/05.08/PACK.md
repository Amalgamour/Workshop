WORKSHOP PACK 90.50.10.1704.05.08
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1704 (hemi-wars-polish)
prime:       Codex
predecessor: 05.07
repo:        ..
start:       97def0407521d80dfb232bbfdbeba20541b3b27f
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1704.05.08.md
grant:       space/game/index.html, space/tests/paddle-rally.test.cjs (Matthew approved the separate Hemi Wars Classic polish page)
axioms:      1.7.8,2,6,9
outcome:     Clean victory sprite silhouettes for both corners
overview:    Read space/reports/1704-05.07-CHECK.md and inspect the two linked Edge frames. The remaining defect is sprite pixels, not the court box or the game rules.
jobs:
  w01: Fix the victory frame's source mask or draw a clean arm and glove layer. Remove detached fragments outside the intentional pose. Preserve the approved standing sprite, connected glove, arm, smile and feet. Mirror for either corner.
  w02: Verify actual composited pixels against the cited bad regions, not just CSS bounds or anchor data. Show new red and blue rendered frames at both widths. Include a focused old-art failure and keep the packed tests green. Write your own why first.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: Both held victory frames show a clean, connected shoulder, arm and glove silhouette. The background shows through the vacated guard-glove area and the space outside the drawn arm. Compare the exact regions in the supplied red and blue screenshots. Check both 480 by 720 and 900 by 720.
Done when: Keep the planted feet, painted glove contact, spirit hover and reset. Leave the checked horn, sound, rules and court handling intact. Run the packed tests, a targeted old-art failure and return the actual Edge frames.
stop if:     Start or branch differs, a path outside the grant is needed, or the capture cannot verify the painted area
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash e1c9fbe17af9
  face 06:        entry 70, hash 3dc54630b275
  last closed 05: 05.07 closed at entry 68
sources:
  face 01:        v8 entry 69 hash 8ee4d853c3ba
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

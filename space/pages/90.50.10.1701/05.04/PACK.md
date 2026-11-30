WORKSHOP PACK 90.50.10.1701.05.04
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1701 (model-pong)
prime:       Codex
predecessor: 05.03
repo:        ..
start:       630421739fb3073fc3174a9f6a54d7eb57eefe16
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1701.05.04.md
grant:       space/wf-model/, space/game/index.html, space/tests/paddle-rally.test.cjs, space/reports/ (Matthew approved brief Q1-Q5 and the throwaway branches on Nov 30, 2026. Prima recorded init as his proxy under t641u.)
axioms:      1.7.8,2,6,9
outcome:     Solo Paddle Rally keeps the correct ten scored sessions and explains misses at the paddle
overview:    Read space/reports/1701-05.03-CHECK.md and the solo design from the lead snapshot. Carry forward the accepted scope and test the three independent repros.
jobs:
  w01: Repair history identity and chronological retention, and capture the playable crossing for a miss cue. Preserve readable existing history, keep offline import and export, and verify deduplication by a stable session identity. Add regression checks for independent histories, stale import, and an angled miss with different crossing and exit positions. Write your own why before editing and include it in the return.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: Importing a backup from another install keeps distinct completed sessions even when local counters match. Reimporting the same session adds nothing. Importing an older backup cannot evict newer records. The most recent ten completed scored sessions display in chronological order.
Done when: A miss reports the ball and paddle positions at the playable paddle crossing. The cue agrees with the crossing when ball height or paddle position changes before the ball exits the court.
Done when: The original solo controls, seven-rally session, 0.5% of base speed per hit, practice and offline operation still work. The packed Node check passes, the three new regression cases fail against 05.03, and a Windows Edge file run confirms live miss feedback and history across reopen and import.
stop if:     the start or branch differs, the fix needs another path or network access, or a regression run fails before the intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 13, hash 329c001776d1
  face 06:        entry 71, hash fd2f8cee7f01
  last closed 05: 05.03 closed at entry 69
sources:
  face 01:        v4 entry 70 hash 273b7a4d905b
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

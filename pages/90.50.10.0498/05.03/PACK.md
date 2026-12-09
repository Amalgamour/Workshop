WORKSHOP PACK 90.50.10.0498.05.03
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0498 (stage1-framing-walkthrough)
prime:       Prima
predecessor: 05.02 closed passed
repo:        .
start:       f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
branch:      pass/90.50.10.0498.05.03
return file: .workshop/returns/90.50.10.0498.05.03.md
grant:       docs/, docs/plan/s1-framing-01/ (t812u, t812u-framing)
axioms:      
outcome:     CURSOR-S1-FRAMING-03 pass 05.03 closes open MVP §4 items 1,2,3,5 and completes partials 4,6,7,8 (G2, D131).
overview:    CURSOR-S1-FRAMING-03 pass 05.03 (G2): docs-only MVP evidence — seqaddr validate, refusal+retry, Next transcript, board, grep, cold session.
builder:     (set at issue)
checker:     Cursor-Checker-1
close:       Prime only (D141; D156)
jobs:
  w01: Under docs/plan/s1-framing-03/: write MVP-EVIDENCE-05.03.md and artifacts/ (seqaddr-validate-0498.txt from `seqaddr validate 90.50.10.0498` before claim; wf-board-snapshots.txt; run-transcript-next-lines.md listing each wf Next: followed; return-refused-excerpt.txt from log after intentional bad return; git-grep-hits.txt; cold-session-0498.md with file:line cites). Submit one intentional bad return (omit design review), then fixed return. No Director go line.
may touch:   docs/plan/s1-framing-03/
must not:    anything outside may touch (the return check refuses it; the official return file is always allowed)
checks:      test -f docs/plan/s1-framing-03/MVP-EVIDENCE-05.03.md; test -f docs/plan/s1-framing-03/artifacts/seqaddr-validate-0498.txt; grep -q '"ok": true' docs/plan/s1-framing-03/artifacts/seqaddr-validate-0498.txt; test -f docs/plan/s1-framing-03/artifacts/return-refused-excerpt.txt; grep -q return-refused docs/plan/s1-framing-03/artifacts/return-refused-excerpt.txt   (one command each, split by ;)
done-when:
MVP-EVIDENCE-05.03.md maps MVP section 4 criteria 1-8 to artifacts; artifacts hold real command output; builder ran seqaddr validate before claim; one return-refused then successful return in log; Next-line transcript included.
stop if:     none
wf pin used: unknown
issue:       (empty until issue)
templates:   5
check-tier:  light
pack-mistakes: If a sealed pack field is wrong: ask 'Does this stop work item N?' No → pack-typo note (blocking=no) and continue. Yes → mark that item not done; request a new pass. No wf re-pack (D157).
smoke:       none
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 9, hash c894ae0f91fa
  face 06:        entry 62, hash e0e2543bc207
  last closed 05: 05.02 closed at entry 57
sources:
  face 01:        v1 entry 5 hash 62f32b2aeeef
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7
WORKSHOP PACK 90.50.10.0498.05.06
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0498 (stage1-framing-walkthrough)
prime:       Prima
predecessor: 05.05 closed failed
repo:        .
start:       f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
branch:      pass/90.50.10.0498.05.06
return file: .workshop/returns/90.50.10.0498.05.06.md
grant:       docs/, docs/plan/s1-framing-01/ (t812u, t812u-framing)
axioms:      
outcome:     CURSOR-S1-FRAMING-05R pass 05.06 proves MVP section 4 criteria 3 and 7 after CHECK PR 23 failed 05.05.
overview:    05.06 redo: honest Next-chain wf transcript; grep snapshot with artifacts excluded from scope; return binds pushed commit only.
builder:     (set at issue)
checker:     Cursor-Checker-1
close:       Prime only (D141; D156)
jobs:
  w01: Create docs/plan/s1-framing-06/MVP-EVIDENCE-05.06.md and artifacts/wf-session-transcript.txt (exactly 16 wf blocks, wf binary only, each command is the prior wf Next: named command); artifacts/git-grep-full.txt byte-copy of git grep -nE '90.50.10.0498|stage1-framing|s1-framing-0' -- docs/plan/s1-framing-06/ ':!docs/plan/s1-framing-0*/artifacts' at return after push. Push pass branch first, then wf return with that commit only (no post-return evidence commits). Builder wf release immediately after return. No mat/Director actors. Crit 9 deferred.
may touch:   docs/plan/s1-framing-06/
must not:    anything outside may touch (the return check refuses it; the official return file is always allowed)
checks:      test -f docs/plan/s1-framing-06/artifacts/wf-session-transcript.txt; test $(grep -c '^=== \$ wf ' docs/plan/s1-framing-06/artifacts/wf-session-transcript.txt) -eq 16; test -f docs/plan/s1-framing-06/artifacts/git-grep-full.txt; git grep -nE '90.50.10.0498|stage1-framing|s1-framing-0' -- docs/plan/s1-framing-06/ ':!docs/plan/s1-framing-0*/artifacts' | cmp -s - docs/plan/s1-framing-06/artifacts/git-grep-full.txt   (one command each, split by ;)
done-when:
wf-session-transcript.txt has exactly 16 wf command blocks (wf only) at return commit, each matching the prior wf Next: line; git-grep-full.txt byte-identical to the scoped git grep at return (artifacts path excluded).
stop if:     none
wf pin used: unknown
issue:       (empty until issue)
templates:   5
check-tier:  light
pack-mistakes: If a sealed pack field is wrong: ask 'Does this stop work item N?' No → pack-typo note (blocking=no) and continue. Yes → mark that item not done; request a new pass. No wf re-pack (D157).
smoke:       none
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 9, hash c894ae0f91fa
  face 06:        entry 120, hash ae7842687542
  last closed 05: 05.05 closed at entry 117
sources:
  face 01:        v1 entry 5 hash 62f32b2aeeef
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7
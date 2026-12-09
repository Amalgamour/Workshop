WORKSHOP PACK 90.50.10.0498.05.08
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0498 (stage1-framing-walkthrough)
prime:       Prima
predecessor: 05.07 closed failed
repo:        .
start:       f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
branch:      pass/90.50.10.0498.05.08
return file: .workshop/returns/90.50.10.0498.05.08.md
grant:       docs/, docs/plan/s1-framing-01/ (t812u, t812u-framing)
axioms:      
outcome:     CURSOR-S1-FRAMING-08 pass 05.08 proves MVP section 4 criteria 3 and 7 (CHECK PR 25 / failed 05.07).
overview:    05.08: builder transcript from try-out through claim only; scoped non-empty grep snapshot; return binds pushed SHA; log proves return/release.
builder:     (set at issue)
checker:     Cursor-Checker-1
close:       Prime only (D141; D156)
jobs:
  w01: Create docs/plan/s1-framing-08/MVP-EVIDENCE-05.08.md and artifacts/wf-session-transcript.txt (exactly 2 wf blocks: first try-out after builder lockout through claim, no wf return/release lines, no hand-typed --commit); artifacts/git-grep-full.txt from git grep -nE '90.50.10.0498|stage1-framing|s1-framing-0' -- docs/plan/s1-framing-08/ ':!docs/plan/s1-framing-0*/artifacts' on the pushed commit (non-empty; cmp must pass). Run all checks: before commit; push; wf return --commit HEAD; builder wf release. No mat/Director actors. Crit 9 deferred.
may touch:   docs/plan/s1-framing-08/
must not:    anything outside may touch (the return check refuses it; the official return file is always allowed)
checks:      test -f docs/plan/s1-framing-08/artifacts/wf-session-transcript.txt; test $(grep -c '^=== \$ wf ' docs/plan/s1-framing-08/artifacts/wf-session-transcript.txt) -eq 2; test -f docs/plan/s1-framing-08/artifacts/git-grep-full.txt; test -s docs/plan/s1-framing-08/artifacts/git-grep-full.txt; git grep -nE '90.50.10.0498|stage1-framing|s1-framing-0' -- docs/plan/s1-framing-08/ ':!docs/plan/s1-framing-0*/artifacts' | cmp -s - docs/plan/s1-framing-08/artifacts/git-grep-full.txt   (one command each, split by ;)
done-when:
wf-session-transcript.txt has exactly 2 wf command blocks (try-out through claim; no return/release) at return commit; git-grep-full.txt non-empty and byte-identical to scoped git grep.
stop if:     none
wf pin used: unknown
issue:       (empty until issue)
templates:   5
check-tier:  light
pack-mistakes: If a sealed pack field is wrong: ask 'Does this stop work item N?' No → pack-typo note (blocking=no) and continue. Yes → mark that item not done; request a new pass. No wf re-pack (D157).
smoke:       none
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 9, hash c894ae0f91fa
  face 06:        entry 153, hash 33a4c930aad8
  last closed 05: 05.07 closed at entry 147
sources:
  face 01:        v1 entry 5 hash 62f32b2aeeef
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7
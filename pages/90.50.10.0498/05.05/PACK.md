WORKSHOP PACK 90.50.10.0498.05.05
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0498 (stage1-framing-walkthrough)
prime:       Prima
predecessor: 05.04 closed passed
repo:        .
start:       f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
branch:      pass/90.50.10.0498.05.05
return file: .workshop/returns/90.50.10.0498.05.05.md
grant:       docs/, docs/plan/s1-framing-01/ (t812u, t812u-framing)
axioms:      
outcome:     CURSOR-S1-FRAMING-05 pass 05.05 proves MVP section 4 criteria 3 and 7 (CHECK 05.04 partials).
overview:    CURSOR-S1-FRAMING-05 05.05: clean wf-only transcript at return SHA; exact git grep snapshot (G2).
builder:     (set at issue)
checker:     Cursor-Checker-1
close:       Prime only (D141; D156)
jobs:
  w01: Create docs/plan/s1-framing-05/MVP-EVIDENCE-05.05.md and artifacts/wf-session-transcript.txt (exactly 16 wf blocks, wf binary only, each command follows the prior wf Next: line); artifacts/git-grep-full.txt byte-copy of git grep -nE '90.50.10.0498|stage1-framing|s1-framing-0' docs/plan/s1-framing-05/ at return. Builder wf release immediately after return. No mat/Director actors.
may touch:   docs/plan/s1-framing-05/
must not:    anything outside may touch (the return check refuses it; the official return file is always allowed)
checks:      test -f docs/plan/s1-framing-05/artifacts/wf-session-transcript.txt; test $(grep -c '^=== \$ wf ' docs/plan/s1-framing-05/artifacts/wf-session-transcript.txt) -eq 16; test -f docs/plan/s1-framing-05/artifacts/git-grep-full.txt; git grep -nE '90.50.10.0498|stage1-framing|s1-framing-0' docs/plan/s1-framing-05/ | cmp -s - docs/plan/s1-framing-05/artifacts/git-grep-full.txt   (one command each, split by ;)
done-when:
wf-session-transcript.txt has exactly 16 wf command blocks (wf only) at return commit; git-grep-full.txt byte-identical to live git grep at return.
stop if:     none
wf pin used: unknown
issue:       (empty until issue)
templates:   5
check-tier:  light
pack-mistakes: If a sealed pack field is wrong: ask 'Does this stop work item N?' No → pack-typo note (blocking=no) and continue. Yes → mark that item not done; request a new pass. No wf re-pack (D157).
smoke:       none
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 9, hash c894ae0f91fa
  face 06:        entry 101, hash 7c0f6c258eac
  last closed 05: 05.04 closed at entry 98
sources:
  face 01:        v1 entry 5 hash 62f32b2aeeef
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7
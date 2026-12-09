WORKSHOP PACK 90.50.10.0498.05.10
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0498 (stage1-framing-walkthrough)
prime:       Prima
predecessor: 05.09 closed passed
repo:        .
start:       f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
branch:      pass/90.50.10.0498.05.10
return file: .workshop/returns/90.50.10.0498.05.10.md
grant:       docs/, docs/plan/s1-framing-01/ (t812u, t812u-framing)
axioms:      
outcome:     CURSOR-S1-FRAMING-10 pass 05.10 proves MVP section 4 criterion 9 (one worker per page; refusal on 0498 while 0413 advances).
overview:    05.10: second-worker refusal captured while 0498 claimed and 0413 log advances; live grep checks (no snapshot); WF-CHAIN on report branch after return.
builder:     (set at issue)
checker:     Cursor-Checker-1
close:       Prime only (D141; D156)
jobs:
  w01: Capture refusal text and 0413 parallel log excerpt in artifacts/; MVP-EVIDENCE-05.10.md cites seq ids 190+ on 0498 and the 0413 face step. While face 05 held via open claim, sub-lead advances 0413 one step without opening a new 0413 pass if possible. Attempt second claim on 0498 as a different actor; save wf stdout/stderr to refusal-excerpt.txt. Run all checks: before push; step-6 clean worktree gate before return. proof: only checks you ran. WF-CHAIN.md on report branch after return (not may touch).
may touch:   docs/plan/s1-framing-10/
must not:    anything outside may touch (the return check refuses it; the official return file is always allowed)
checks:      test -f docs/plan/s1-framing-10/MVP-EVIDENCE-05.10.md; test -f docs/plan/s1-framing-10/artifacts/refusal-excerpt.txt; test -f docs/plan/s1-framing-10/artifacts/parallel-0413-log-excerpt.txt; git grep -lF 'second claim is refused' -- docs/plan/s1-framing-10/artifacts/refusal-excerpt.txt | grep -q .; git grep -lF 'CURSOR-S1-FRAMING-10 parallel 0413' -- docs/plan/s1-framing-10/artifacts/parallel-0413-log-excerpt.txt | grep -q .; git grep -lF '"seq":' -- docs/plan/s1-framing-10/artifacts/parallel-0413-log-excerpt.txt | grep -q .; git grep -lF '90.50.10.0498' -- labs/stage1-route/ ':!docs/plan/s1-framing-*' | grep -q .; git grep -lF 'CURSOR-S1-FRAMING-10' -- docs/plan/s1-framing-10/MVP-EVIDENCE-05.10.md | grep -q .   (one command each, split by ;)
done-when:
MVP-EVIDENCE-05.10.md names refusal text, 0498 and 0413 log seq ids, and parallel 0413 lines; live checks pass at return; log binds return SHA; WF-CHAIN on report branch post-return.
stop if:     none
wf pin used: unknown
issue:       (empty until issue)
templates:   5
check-tier:  light
pack-mistakes: If a sealed pack field is wrong: ask 'Does this stop work item N?' No → pack-typo note (blocking=no) and continue. Yes → mark that item not done; request a new pass. No wf re-pack (D157).
smoke:       none
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 9, hash c894ae0f91fa
  face 06:        entry 191, hash 191c3188a066
  last closed 05: 05.09 closed at entry 188
sources:
  face 01:        v1 entry 5 hash 62f32b2aeeef
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7
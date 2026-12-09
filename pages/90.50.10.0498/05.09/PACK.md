WORKSHOP PACK 90.50.10.0498.05.09
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0498 (stage1-framing-walkthrough)
prime:       Prima
predecessor: 05.08 closed failed
repo:        .
start:       f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
branch:      pass/90.50.10.0498.05.09
return file: .workshop/returns/90.50.10.0498.05.09.md
grant:       docs/, docs/plan/s1-framing-01/ (t812u, t812u-framing)
axioms:      
outcome:     CURSOR-S1-FRAMING-09 pass 05.09 proves MVP section 4 criteria 3 and 7 (CHECK PR 27 / failed 05.08).
overview:    05.09: live named-record git grep checks (no snapshot); no pass-branch transcript; WF-CHAIN on report branch after return.
builder:     (set at issue)
checker:     Cursor-Checker-1
close:       Prime only (D141; D156)
jobs:
  w01: Create docs/plan/s1-framing-09/MVP-EVIDENCE-05.09.md naming three searchable records (path + title) present at return commit and why you chose them; no artifacts/git-grep-full.txt and no wf-session transcript on the pass branch. Run all checks: on the pushed commit before return; if step-5 re-run fails, STOP without return. Push then wf return --commit HEAD; builder wf release. proof: only checks you actually ran. Crit 9 deferred. WF-CHAIN.md is written on the report branch after return (not may touch).
may touch:   docs/plan/s1-framing-09/
must not:    anything outside may touch (the return check refuses it; the official return file is always allowed)
checks:      test -f docs/plan/s1-framing-09/MVP-EVIDENCE-05.09.md; git grep -lF '90.50.10.0498' -- labs/stage1-route/ | grep -q .; git grep -lF '90.50.10.0498' -- labs/mvp-plan/ | grep -q .; git grep -lF 'CURSOR-S1-FRAMING-09' -- docs/plan/s1-framing-09/ | grep -q .   (one command each, split by ;)
done-when:
MVP-EVIDENCE-05.09.md documents three named searchable records and passes live grep checks at return; log binds return SHA on origin; WF-CHAIN on report branch post-return (not sealed on pass).
stop if:     none
wf pin used: unknown
issue:       (empty until issue)
templates:   5
check-tier:  light
pack-mistakes: If a sealed pack field is wrong: ask 'Does this stop work item N?' No → pack-typo note (blocking=no) and continue. Yes → mark that item not done; request a new pass. No wf re-pack (D157).
smoke:       none
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 9, hash c894ae0f91fa
  face 06:        entry 172, hash ebc8c3550ee6
  last closed 05: 05.08 closed at entry 169
sources:
  face 01:        v1 entry 5 hash 62f32b2aeeef
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7
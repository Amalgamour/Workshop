WORKSHOP PACK 90.50.10.0498.05.04
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0498 (stage1-framing-walkthrough)
prime:       Prima
predecessor: 05.03 closed passed
repo:        .
start:       f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
branch:      pass/90.50.10.0498.05.04
return file: .workshop/returns/90.50.10.0498.05.04.md
grant:       docs/, docs/plan/s1-framing-01/ (t812u, t812u-framing)
axioms:      
outcome:     CURSOR-S1-FRAMING-04 pass 05.04 proves partial MVP section 4 criteria 3,4,7,8 after CHECK on 05.03.
overview:    CURSOR-S1-FRAMING-04 05.04: captured wf transcript, builder release after return, full git grep, fixed cold-session cites (G2).
builder:     (set at issue)
checker:     Cursor-Checker-1
close:       Prime only (D141; D156)
jobs:
  w01: Create docs/plan/s1-framing-04/ with MVP-EVIDENCE-05.04.md and artifacts/wf-session-transcript.txt (append every builder wf stdout from lockout through release after return); artifacts/git-grep-full.txt (full git grep on pass branch tip, record line count); artifacts/handoff-log-excerpt.txt (jsonl lines for this pass handoffs including builder release); artifacts/cold-session-0498.md (file:line cites at packs@1a6d4cb2 or pass tip). Builder MUST run wf release immediately after successful return. No person/mat/Director wf actors.
may touch:   docs/plan/s1-framing-04/
must not:    anything outside may touch (the return check refuses it; the official return file is always allowed)
checks:      test -f docs/plan/s1-framing-04/artifacts/wf-session-transcript.txt; grep -c '^=== \$ wf ' docs/plan/s1-framing-04/artifacts/wf-session-transcript.txt | awk '$1>=8'; test -f docs/plan/s1-framing-04/artifacts/git-grep-full.txt; test $(wc -l < docs/plan/s1-framing-04/artifacts/git-grep-full.txt) -ge 40; test -f docs/plan/s1-framing-04/artifacts/handoff-log-excerpt.txt; grep -q '"kind":"release"' docs/plan/s1-framing-04/artifacts/handoff-log-excerpt.txt   (one command each, split by ;)
done-when:
MVP-EVIDENCE-05.04.md maps criteria 3,4,7,8 to artifacts; wf-session-transcript.txt is raw stdout (Next: lines verbatim); builder release logged after return; git-grep-full is complete; cold-session cites use commit@path:line.
stop if:     none
wf pin used: unknown
issue:       (empty until issue)
templates:   5
check-tier:  light
pack-mistakes: If a sealed pack field is wrong: ask 'Does this stop work item N?' No → pack-typo note (blocking=no) and continue. Yes → mark that item not done; request a new pass. No wf re-pack (D157).
smoke:       none
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 9, hash c894ae0f91fa
  face 06:        entry 82, hash 523c016eef61
  last closed 05: 05.03 closed at entry 79
sources:
  face 01:        v1 entry 5 hash 62f32b2aeeef
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7
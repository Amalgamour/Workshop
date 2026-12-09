WORKSHOP PACK 90.50.10.0498.05.11
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0498 (stage1-framing-walkthrough)
prime:       Prima
predecessor: 05.10 closed failed
repo:        .
start:       f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
branch:      pass/90.50.10.0498.05.11
return file: .workshop/returns/90.50.10.0498.05.11.md
grant:       docs/, docs/plan/s1-framing-01/ (t812u, t812u-framing)
axioms:      
outcome:     CURSOR-S1-FRAMING-11 pass 05.11 proves MVP section 4 criterion 9 (one worker per page; durable refusal via face 06 on packs after wf stderr).
overview:    05.11: no artifacts/; refusal recorded in 0498 face 06 by Prima after parallel claim refuse; single 0413 parallel note; live checks grep evidence doc only.
builder:     (set at issue)
checker:     Cursor-Checker-1
close:       Prime only (D141; D156)
jobs:
  w01: While pass 11 claim stays open (no unclaim): one 0413 face 06 note; Cursor-Parallel-1 attempts wf claim; copy exact wf refusal stdout/stderr; Prima writes one 0498 face 06 note containing verbatim refusal line, refusing actor, date, and that wf does not log claim refusals (scaffolding). Create MVP-EVIDENCE-05.11.md naming refusal text and log seqs for checker to verify on packs. No artifacts/. Run checks: before return; step-6 clean worktree gate. proof: only checks you ran. WF-CHAIN.md on report branch after return.
may touch:   docs/plan/s1-framing-11/
must not:    anything outside may touch (the return check refuses it; the official return file is always allowed)
checks:      test -f docs/plan/s1-framing-11/MVP-EVIDENCE-05.11.md; git grep -lF 'first claim wins' -- docs/plan/s1-framing-11/MVP-EVIDENCE-05.11.md | grep -q .; git grep -lF 'CURSOR-S1-FRAMING-11' -- docs/plan/s1-framing-11/MVP-EVIDENCE-05.11.md | grep -q .   (one command each, split by ;)
done-when:
MVP-EVIDENCE-05.11.md cites verbatim refusal text, 0498 claim and face-06 seqs, 0413 face-06 seq; checker verifies seqs on packs log; return SHA on origin; WF-CHAIN on report branch post-return.
stop if:     none
wf pin used: unknown
issue:       (empty until issue)
templates:   5
check-tier:  light
pack-mistakes: If a sealed pack field is wrong: ask 'Does this stop work item N?' No → pack-typo note (blocking=no) and continue. Yes → mark that item not done; request a new pass. No wf re-pack (D157).
smoke:       none
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 9, hash c894ae0f91fa
  face 06:        entry 242, hash 2802806de758
  last closed 05: 05.10 closed at entry 233
sources:
  face 01:        v1 entry 5 hash 62f32b2aeeef
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7
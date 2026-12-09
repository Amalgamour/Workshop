WORKSHOP PACK 90.50.10.0405.05.01
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0405 (Cursor cloud agent setup SOP)
prime:       Prima
predecessor: none
repo:        .
start:       f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
branch:      pass/90.50.10.0405.05.01
return file: .workshop/returns/90.50.10.0405.05.01.md
grant:       docs/plan/s1-crit10-0405/ (t812u; MVP s4 crit 10; person step by Prima as proxy, under construction)
axioms:      
outcome:     CURSOR-S1-CRIT10-01 pass 05.01 proves MVP section 4 criterion 10 (second-field trial: non-code SOP through page grammar).
overview:    05.01: Cursor cloud agent setup SOP; live checks on SOP headings and labs route row; no artifacts; packs seqs verified by checker on packs branch.
builder:     (set at issue)
checker:     Cursor-Checker-1
close:       Prime only (D141; D156)
jobs:
  w01: Write docs/plan/s1-crit10-0405/CURSOR-CLOUD-AGENT-SETUP-SOP.md (clone, build wf pin f8ae3863, GIT_CONFIG_GLOBAL=/dev/null, packs refspec, stage by path, granted branches only, no force, no merge main, secret scan, stop at return). Write MVP-EVIDENCE-05.01.md naming packs log seqs (draft/pack/issue/claim/return) and board verification command. Return must include misfit list (grammar gaps or none). Run all checks: before push; step-6 gate. proof: only checks you ran.
may touch:   docs/plan/s1-crit10-0405/
must not:    anything outside may touch (the return check refuses it; the official return file is always allowed)
checks:      test -f docs/plan/s1-crit10-0405/CURSOR-CLOUD-AGENT-SETUP-SOP.md; test -f docs/plan/s1-crit10-0405/MVP-EVIDENCE-05.01.md; git grep -lF '90.50.10.0405' -- labs/stage1-route/ ':!docs/plan/s1-framing-*' | grep -q .; git grep -lF '## Build wf' -- docs/plan/s1-crit10-0405/CURSOR-CLOUD-AGENT-SETUP-SOP.md | grep -q .; git grep -lF 'CURSOR-S1-CRIT10-01' -- docs/plan/s1-crit10-0405/MVP-EVIDENCE-05.01.md | grep -q .   (one command each, split by ;)
done-when:
SOP delivered; misfit list in return; live checks pass at return SHA; checker verifies packs log seqs named in MVP-EVIDENCE; WF-CHAIN and board line on report branch post-return.
stop if:     none
wf pin used: unknown
issue:       (empty until issue)
templates:   5
check-tier:  light
pack-mistakes: If a sealed pack field is wrong: ask 'Does this stop work item N?' No → pack-typo note (blocking=no) and continue. Yes → mark that item not done; request a new pass. No wf re-pack (D157).
smoke:       none
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 12, hash 1f45a8525fb8
  face 06:        entry 15, hash 2110ed76f496
  last closed 05: none
sources:
  face 01:        v2 entry 9 hash d4e8d470a429
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7
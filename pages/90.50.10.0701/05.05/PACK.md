WORKSHOP PACK 90.50.10.0701.05.05
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0701 (wf loop lab: one harness, every wf trial)
prime:       Codex
predecessor: 05.04
repo:        work
start:       3092d492ecfee67db9372564af501d5dcf2dac75
branch:      codex/0701-lab-0408/grok-1
return file: .workshop/returns/90.50.10.0701.05.05.md
grant:       tests/ (t432u)
axioms:      1.7.8,2,9
outcome:     the independent 0408.05.01 trial passes with the page code and fails at withdraw on the pinned baseline
overview:    t623u and 0701 entry 43 authorize this trial only. The code under trial is e2140ad843f76906dff2b2fc068b1b66cb4c8605 on the start tree (0408 entry 8). Trial commit 42304af3c53b7f967a39b75e119c47bbf61e7379 and the earlier independent Windows outputs are recorded at ed6d685ca09ec2d9a2a3fe1822cc3ce7e4724959 on codex/0701-lab-0408/lead. Prima noted the planned --why requirement for withdraw. Record that in the return and leave this trial at the pinned behavior.
jobs:
  w01: File the existing tests/lab_0408.rs trial from Grok-1 on codex/0701-lab-0408/grok-1 and keep its bytes. It reuses tests/common/mod.rs and proves the withdrawal and later claim refusal in a disposable fixture. Fill the standard return file with evidence for both source pins and note the future --why change.
may touch:   tests/lab_0408.rs
must not:    anything outside may touch (the return check refuses it)
checks:      cargo test --test lab_0408   (one command each, split by ;)
done when:   Done when: cargo test --test lab_0408 passes at the filed return with the 0408 page code.
Done when: the identical test compiles and fails at the withdraw step on a823ee284574be3d9f6247925b9088137a27a539 because withdraw is an unknown command.
Done when: the trial uses the shared harness, proves withdrawal preserves the packed pass and its log, and proves a later claim is refused without changing the log.
Done when: Grok-Check records an independent check. The return cites both full runs and their exit codes.
stop if:     the test differs from the reviewed candidate or any other code path needs a change. Stop if the branch or pin differs, if another worker holds this pass, or if the baseline fails before withdraw.
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 34, hash 3097491e86cf
  face 06:        entry 45, hash 2e62b6b7a543
  last closed 05: 05.04 closed at entry 42
sources:
  face 01:        v7 entry 44 hash 912ebcce4926
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

WORKSHOP PACK 90.50.10.0413.05.02
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0413 (work-order-view)
prime:       Prima
predecessor: 05.01 withdrawn (start commit fix)
repo:        .
start:       f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
branch:      pass/90.50.10.0413.05.02
return file: .workshop/returns/90.50.10.0413.05.02.md
grant:       src/render.rs, tests/lab_0413.rs, src/lib.rs, src/cmd.rs (t436u, t820u-framing-02-grant, t820u-cmd-gate)
axioms:      
outcome:     WORK-ORDER.md prints from the log; lab_0413.rs passes.
overview:    CURSOR-S1-FRAMING-02 / S1-SET-13 repack: same work, workflow start pin.
builder:     (set at issue)
checker:     Cursor-Checker-1
close:       Prime only (D141; D156)
jobs:
  w01: Implement render::work_order and views(); ViewDiff::blocks_commands for legacy missing WORK-ORDER.md.
  w02: Add tests/lab_0413.rs with 0498.05.01 demo from packs log.
may touch:   src/render.rs, src/lib.rs, tests/lab_0413.rs
must not:    anything outside may touch (the return check refuses it; the official return file is always allowed)
checks:      CARGO_TARGET_DIR=target-lab0413 cargo test --test lab_0413 && CARGO_TARGET_DIR=target-wf cargo test --test wf work_order   (one command each, split by ;)
done-when:
lab_0413.rs green; 0498.05.01 WORK-ORDER shows closed pass sections.
stop if:     none
wf pin used: unknown
issue:       (empty until issue)
templates:   5
check-tier:  full
pack-mistakes: If a sealed pack field is wrong: ask 'Does this stop work item N?' No → pack-typo note (blocking=no) and continue. Yes → mark that item not done; request a new pass. No wf re-pack (D157).
smoke:       none
pins (Prime read these before drafting; checked again at release):
  face 04:        none
  face 06:        entry 39, hash d00b63aa5929
  last closed 05: none
sources:
  face 01:        v1 entry 5 hash a8e4f4d1a34f
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7
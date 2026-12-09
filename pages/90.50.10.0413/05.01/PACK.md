WORKSHOP PACK 90.50.10.0413.05.01
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0413 (work-order-view)
prime:       Prima
predecessor: none
repo:        .
start:       e4ff150adf8d785b79dbb36dbfda8953f1cf0ed2
branch:      pass/90.50.10.0413.05.01
return file: .workshop/returns/90.50.10.0413.05.01.md
grant:       src/render.rs, tests/lab_0413.rs, src/lib.rs, src/cmd.rs (t436u, t820u-framing-02-grant)
axioms:      
outcome:     WORK-ORDER.md prints from the log per PASS-RECORD; lab_0413.rs passes.
overview:    CURSOR-S1-FRAMING-02 / S1-SET-13: work-order view (G5).
builder:     (set at issue)
checker:     Cursor-Checker-1
close:       Prime only (D141; D156)
jobs:
  w01: Implement render::work_order and views(); gate optional missing WORK-ORDER.md; eight sections per PASS-RECORD §5.
  w02: Add tests/lab_0413.rs (0701 cases 1-9 scoped for framing); demo includes 0498.05.01 fixture read.
may touch:   src/render.rs, src/lib.rs, tests/lab_0413.rs
must not:    anything outside may touch (the return check refuses it; the official return file is always allowed)
checks:      CARGO_TARGET_DIR=target-lab0413 cargo test --test lab_0413 && CARGO_TARGET_DIR=target-wf cargo test --test wf work_order   (one command each, split by ;)
done-when:
lab_0413.rs green; verify --fix on packs 0498 prints 05.01/WORK-ORDER.md with closed pass sections; pack hashes unchanged.
stop if:     none
wf pin used: unknown
issue:       (empty until issue)
templates:   5
check-tier:  full
pack-mistakes: If a sealed pack field is wrong: ask 'Does this stop work item N?' No → pack-typo note (blocking=no) and continue. Yes → mark that item not done; request a new pass. No wf re-pack (D157).
smoke:       none
pins (Prime read these before drafting; checked again at release):
  face 04:        none
  face 06:        entry 11, hash 5173b166af60
  last closed 05: none
sources:
  face 01:        v1 entry 5 hash a8e4f4d1a34f
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7
WORKSHOP PACK 90.50.10.0424.05.04
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0424 (book-board)
prime:       prima
predecessor: 05.03 closed blocked
repo:        work
start:       96a639bd032beec2472202bd6c64246066f42935
branch:      pass/90.50.10.0424.05.04
return file: .workshop/returns/90.50.10.0424.05.04.md
grant:       src/board.rs, tests/page_0424.rs, reports/cloud/2026-11-29/P3-0424-05.02-DRAFT.txt, reports/cloud/2026-11-29/P3-0424-BOOK-BOARD-RETURN.md, .workshop/returns/90.50.10.0424.05.02.md (t541u, proxy for Matthew t641u, P3 pass t713u and t717u (3:29 PM EST Nov 30), under construction)
axioms:      1.4.5.6.8.9
outcome:     CURSOR-S1-SET03 pass 05.04 verifies unchanged 05.03 board code (start 96a639bd); same-OS baseline comparison; no code edit expected.
overview:    Verification-only after 05.03 blocked close. Builder Cursor-Builder-1; checker Cursor-Checker-1. SET-03 MVP crit 6 board evidence.
builder:     Cursor-Builder-1
checker:     Cursor-Checker-1
close:       Prime only (D141; D156)
jobs:
  w01: Run cargo test --offline --test page_0424 at start; must exit 0. Record exit and pass count.
  w02: On this OS, run cargo test --offline --no-fail-fast at 1034432b and at return candidate 96a639bd (CARGO_TARGET_DIR unset). Record both exit codes and every failing test name. Confirm zero names added vs baseline.
  w03: File return only: before-release and after-release book-board evidence (claimed by / lock held by) per tests/page_0424 returned_pass_shows_lock_then_claim_only_after_release; misfit list. Builder releases face 05 after return on packs.
may touch:   .workshop/returns/90.50.10.0424.05.04.md
must not:    anything outside may touch (the return check refuses it; the official return file is always allowed)
checks:      cargo test --offline --test page_0424   (one command each, split by ;)
done-when:
Focused tests exit 0; independent checker confirms D152 labels (claimed by; lock held by only while held) and zero added full-suite failure names vs start 1034432b on same OS; both full-suite exits recorded.
stop if:     start differs from 96a639bd; focused tests fail; board behavior differs; new full-suite failure name vs 1034432b baseline on this OS
wf pin used: unknown
issue:       (empty until issue)
templates:   5
check-tier:  full
pack-mistakes: If a sealed pack field is wrong: ask 'Does this stop work item N?' No → pack-typo note (blocking=no) and continue. Yes → mark that item not done; request a new pass. No wf re-pack (D157).
smoke:       none
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash d6276abdf644
  face 06:        entry 74, hash 53551e64e379
  last closed 05: 05.03 closed at entry 69
sources:
  face 01:        v3 entry 42 hash 753449672891
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7
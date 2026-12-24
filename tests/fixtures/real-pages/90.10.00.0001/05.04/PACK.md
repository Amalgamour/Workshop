WORKSHOP PACK 90.10.00.0001.05.04
Printed by wf from templates/pack.txt. Do not edit.

page:        90.10.00.0001 (workflow kit)
prime:       prima
predecessor: 05.03
repo:        kit
start:       693e608897e2bda21ec680534b22af9b0a0bc086
branch:      pass/90.10.00.0001.05.04
return file: .workshop/returns/90.10.00.0001.05.04.md
grant:       src/, tests/, templates/, docs/, examples/, README.md, AGENTS.md, Cargo.toml (t267u)
axioms:      6,9
outcome:     two wf commands on one page can never write from stale state; the log chain cannot be broken by timing
overview:    Codex review t275u P1 (triage CODEX-WF-REVIEW-t275u-TRIAGE.md). Repro: two claims both "won" and the log broke at line 8; 13 of 50 parallel init-page runs left a page unreadable.
jobs:
  w01: every command that writes takes the page lock BEFORE Page::load and the view check, and keeps it through append and reprint (main.rs:103-144); read-only commands (status, observe without --record, verify without --fix, check --dry-run) take no lock
  w02: init-page creates the page folder, takes the lock, then checks log.jsonl does not exist (cmd.rs:66-72); verify --fix and observe --record run under the lock too
  w03: Lock::take retries for up to 5 seconds before refusing, so two quick commands queue instead of failing
  w04: tests: 8 init-page runs of one page at once leave a readable log with exactly one init; 8 claim runs of one pass at once leave a readable log with exactly one claim
may touch:   src/main.rs, src/cmd.rs, tests/
must not:    anything outside may touch (the return check refuses it)
checks:      cargo test -q   (one command each, split by ;)
done when:   Done when: cargo test passes and the new behaviour has a test.
stop if:     the fix needs a new dependency, an OS-specific lock API, or a change to the log format
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash 2941350ca526
  face 06:        entry 30, hash 8ce4c2d002e0
  last closed 05: 05.03 closed at entry 27
sources:
  face 01:        v2 entry 28 hash bc3d76bb491c
  docs/AXIOMS.md: hash 552014964d27
  docs/DESIGN.md: hash 010dd8b72a43

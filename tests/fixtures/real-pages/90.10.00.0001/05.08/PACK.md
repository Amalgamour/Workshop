WORKSHOP PACK 90.10.00.0001.05.08
Printed by wf from templates/pack.txt. Do not edit.

page:        90.10.00.0001 (workflow kit)
prime:       prima
predecessor: 05.07
repo:        kit
start:       d9de6cfce40f7b5af9a4c53ba2cdf27914ff24d6
branch:      pass/90.10.00.0001.05.08
return file: .workshop/returns/90.10.00.0001.05.08.md
grant:       src/, tests/, templates/, docs/, examples/, README.md, AGENTS.md, Cargo.toml (t267u)
axioms:      6,7
outcome:     wf never writes onto an unfinished log line, a new log survives a crash, view checks never follow symlinks, and git path lists are exact
overview:    fix-up of 05.07 (Tester FAIL, log entry 59); 05.07 cards other than w05 stand
jobs:
  w01: log::read refuses a non-empty log that does not end in a newline, naming it like a torn line ("last line has no newline: entry N; nothing was changed"); every command refuses, verify --fix included; no repair
  w02: log::append writes the JSON line and its newline in one write call, then syncs the file; when append creates log.jsonl it also syncs the page folder
  w03: a view path that is a symlink counts as changed (verify reports it); verify --fix and every reprint replace the symlink with a regular file and never write through it
  w04: git::changed uses -z with --name-status --no-renames and splits on NUL, so names with spaces, tabs, newlines or non-ASCII are exact; tests run with core.quotepath=true
  w05: tests for w01-w04, each shown to fail on d9de6cf
may touch:   src/, tests/
must not:    anything outside may touch (the return check refuses it)
checks:      cargo test -q   (one command each, split by ;)
done when:   Done when: cargo test passes and the new behaviour has a test.
stop if:     this needs wf to rewrite or cut log.jsonl, or a new dependency
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash 2941350ca526
  face 06:        entry 62, hash 4d4e785efc78
  last closed 05: 05.07 closed at entry 61
sources:
  face 01:        v2 entry 28 hash bc3d76bb491c
  docs/AXIOMS.md: hash 552014964d27
  docs/DESIGN.md: hash 010dd8b72a43

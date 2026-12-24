WORKSHOP PACK 90.10.00.0001.05.05
Printed by wf from templates/pack.txt. Do not edit.

page:        90.10.00.0001 (workflow kit)
prime:       prima
predecessor: 05.04
repo:        kit
start:       fbd8fd146613e545cbe9fda766f1bc0998e9d074
branch:      pass/90.10.00.0001.05.05
return file: .workshop/returns/90.10.00.0001.05.05.md
grant:       src/, tests/, templates/, docs/, examples/, README.md, AGENTS.md, Cargo.toml (t267u)
axioms:      1,4,7
outcome:     a pass cannot be signed off "passed" while work is unfinished, an authority question is open, or the agreement changed, unless Prime says why
overview:    Codex review t275u P2, P3 and the why items (triage CODEX-WF-REVIEW-t275u-TRIAGE.md). Repro: w02 blocked + checks ok -> signoff passed -> close says "w02 accepted"; check judged a face 01 written after the pack.
jobs:
  w01: check reads done-when from the pack (pk.done_when), not the current face 01 (cmd.rs:338); if face 01 changed after the pack, the report adds one line "drift: face 01 changed since pack (now vN entry E)"; share one drift helper with status.rs:93-96
  w02: check report adds "jobs not done: wNN, ..." when any job is need or blocked, so "checks ok" and "work done" stay separate
  w03: signoff --outcome passed is refused while (a) a job is need or blocked and --cards does not name it, (b) an elevation --to person on this pass has no answer, or (c) face 01 drifted; --cards for a not-done job, or drift, also needs --note "<why> (ref)"; default cards stay as now for done jobs
  w04: --overlap-ok needs --why "<reason> (ref)", stored with the pack; set-prime needs --ref; signoff --cards that change a default needs --note
  w05: tests for w01-w04 and w06, including a blocked job with passing checks and an unanswered person elevation; README and AGENTS.md command lines updated
  w06: check runs its check commands WITHOUT the page lock, then takes the lock, reloads, and re-confirms the pass is still in return with the same pack and return hashes before it appends (refuse cleanly if not); read-only verify keeps no lock
may touch:   src/cmd.rs, src/main.rs, src/page.rs, src/status.rs, tests/, README.md, AGENTS.md
must not:    anything outside may touch (the return check refuses it)
checks:      cargo test -q   (one command each, split by ;)
done when:   Done when: cargo test passes and the new behaviour has a test.
stop if:     this needs a new log event kind, a change to old log entries, or a rule about which elevations block that is not (a)-(c) above
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash 2941350ca526
  face 06:        entry 38, hash d27ea2602c2e
  last closed 05: 05.04 closed at entry 37
sources:
  face 01:        v2 entry 28 hash bc3d76bb491c
  docs/AXIOMS.md: hash 552014964d27
  docs/DESIGN.md: hash 010dd8b72a43

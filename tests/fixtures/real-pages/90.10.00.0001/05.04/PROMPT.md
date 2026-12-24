=== WORKSHOP JOB 90.10.00.0001.05.04 ===
Pack hash: 4ce56d53fd75fd32ed9118896c0f6fa4e0de1fb1ed691628e74b6803294b35aa (log entry 32, 2026-11-17T21:59:56Z)
You are: the builder. Claim first:
  wf claim 90.10.00.0001 04 --as <your-name>
Repo: kit   Branch: pass/90.10.00.0001.05.04   Start: 693e608897e2bda21ec680534b22af9b0a0bc086
Read first: pages/90.10.00.0001/05.04/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: every command that writes takes the page lock BEFORE Page::load and the view check, and keeps it through append and reprint (main.rs:103-144); read-only commands (status, observe without --record, verify without --fix, check --dry-run) take no lock
  w02: init-page creates the page folder, takes the lock, then checks log.jsonl does not exist (cmd.rs:66-72); verify --fix and observe --record run under the lock too
  w03: Lock::take retries for up to 5 seconds before refusing, so two quick commands queue instead of failing
  w04: tests: 8 init-page runs of one page at once leave a readable log with exactly one init; 8 claim runs of one pass at once leave a readable log with exactly one claim
May touch: src/main.rs, src/cmd.rs, tests/
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test -q
Done when (face 01): Done when: cargo test passes and the new behaviour has a test.
Stop if: the fix needs a new dependency, an OS-specific lock API, or a change to the log format (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.10.00.0001/05.04/RETURN-TEMPLATE.md to .workshop/returns/90.10.00.0001.05.04.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.10.00.0001 04 --branch pass/90.10.00.0001.05.04 --commit <sha> --file .workshop/returns/90.10.00.0001.05.04.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

=== WORKSHOP JOB 90.10.00.0001.05.05 ===
Pack hash: a70690b71e8ea8bb8be4e84d16482d7bda47d93a1c8b81174983d3ed12f06ba7 (log entry 40, 2026-11-17T22:08:57Z)
You are: the builder. Claim first:
  wf claim 90.10.00.0001 05 --as <your-name>
Repo: kit   Branch: pass/90.10.00.0001.05.05   Start: fbd8fd146613e545cbe9fda766f1bc0998e9d074
Read first: pages/90.10.00.0001/05.05/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: check reads done-when from the pack (pk.done_when), not the current face 01 (cmd.rs:338); if face 01 changed after the pack, the report adds one line "drift: face 01 changed since pack (now vN entry E)"; share one drift helper with status.rs:93-96
  w02: check report adds "jobs not done: wNN, ..." when any job is need or blocked, so "checks ok" and "work done" stay separate
  w03: signoff --outcome passed is refused while (a) a job is need or blocked and --cards does not name it, (b) an elevation --to person on this pass has no answer, or (c) face 01 drifted; --cards for a not-done job, or drift, also needs --note "<why> (ref)"; default cards stay as now for done jobs
  w04: --overlap-ok needs --why "<reason> (ref)", stored with the pack; set-prime needs --ref; signoff --cards that change a default needs --note
  w05: tests for w01-w04 and w06, including a blocked job with passing checks and an unanswered person elevation; README and AGENTS.md command lines updated
  w06: check runs its check commands WITHOUT the page lock, then takes the lock, reloads, and re-confirms the pass is still in return with the same pack and return hashes before it appends (refuse cleanly if not); read-only verify keeps no lock
May touch: src/cmd.rs, src/main.rs, src/page.rs, src/status.rs, tests/, README.md, AGENTS.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test -q
Done when (face 01): Done when: cargo test passes and the new behaviour has a test.
Stop if: this needs a new log event kind, a change to old log entries, or a rule about which elevations block that is not (a)-(c) above (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.10.00.0001/05.05/RETURN-TEMPLATE.md to .workshop/returns/90.10.00.0001.05.05.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.10.00.0001 05 --branch pass/90.10.00.0001.05.05 --commit <sha> --file .workshop/returns/90.10.00.0001.05.05.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

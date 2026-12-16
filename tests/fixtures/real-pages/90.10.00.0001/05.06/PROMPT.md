=== WORKSHOP JOB 90.10.00.0001.05.06 ===
Pack hash: 7e840049aa2f6d56d7b54ba72e91d75183e60ef0fd74c59fcfe16f853d4dae8d (log entry 48, 2026-11-17T22:22:00Z)
You are: the builder. Claim first:
  wf claim 90.10.00.0001 06 --as <your-name>
Repo: kit   Branch: pass/90.10.00.0001.05.06   Start: e12cfdcd8ce7f9255fbeb4580e3e48ad7170ae49
Read first: pages/90.10.00.0001/05.06/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: one helper decides a valid "<why> (ref)": the why and the ref must both have non-blank text after trimming; use it for --why, --note where required, and set-prime --ref (refuse blank or spaces)
  w02: answer --text must have non-blank text after trimming; a blank answer does not count as an answer
  w03: close re-runs the signoff refusals (unfinished jobs not named, unanswered person question on this pass, face 01 drift without a note) when the outcome is passed, so a question raised after signoff stops the close
  w04: check builds its report (including the drift line) after it takes the lock and reloads, so the filed check shows drift that happened during the check
  w05: replace the weak w06 lock test with one that fails on fbd8fd1: during a check whose command sleeps 2s, assert no .wf-lock exists and a writer finishes in well under 1s; tests for w01-w04
May touch: src/, tests/, README.md, AGENTS.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test -q
Done when (face 01): Done when: cargo test passes and the new behaviour has a test.
Stop if: this needs a new log event kind or a change to old log entries (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.10.00.0001/05.06/RETURN-TEMPLATE.md to .workshop/returns/90.10.00.0001.05.06.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.10.00.0001 06 --branch pass/90.10.00.0001.05.06 --commit <sha> --file .workshop/returns/90.10.00.0001.05.06.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

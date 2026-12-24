=== WORKSHOP JOB 90.10.00.0001.05.08 ===
Pack hash: b51b1d4a7fbe2365bb095a884d7743305f5a4293e4b80dfd7ff9039e4a219c91 (log entry 64, 2026-11-17T22:45:44Z)
You are: the builder. Claim first:
  wf claim 90.10.00.0001 08 --as <your-name>
Repo: kit   Branch: pass/90.10.00.0001.05.08   Start: d9de6cfce40f7b5af9a4c53ba2cdf27914ff24d6
Read first: pages/90.10.00.0001/05.08/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: log::read refuses a non-empty log that does not end in a newline, naming it like a torn line ("last line has no newline: entry N; nothing was changed"); every command refuses, verify --fix included; no repair
  w02: log::append writes the JSON line and its newline in one write call, then syncs the file; when append creates log.jsonl it also syncs the page folder
  w03: a view path that is a symlink counts as changed (verify reports it); verify --fix and every reprint replace the symlink with a regular file and never write through it
  w04: git::changed uses -z with --name-status --no-renames and splits on NUL, so names with spaces, tabs, newlines or non-ASCII are exact; tests run with core.quotepath=true
  w05: tests for w01-w04, each shown to fail on d9de6cf
May touch: src/, tests/
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test -q
Done when (face 01): Done when: cargo test passes and the new behaviour has a test.
Stop if: this needs wf to rewrite or cut log.jsonl, or a new dependency (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.10.00.0001/05.08/RETURN-TEMPLATE.md to .workshop/returns/90.10.00.0001.05.08.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.10.00.0001 08 --branch pass/90.10.00.0001.05.08 --commit <sha> --file .workshop/returns/90.10.00.0001.05.08.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

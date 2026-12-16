=== WORKSHOP JOB 90.10.00.0001.05.02 ===
Pack hash: c6f5d5096428f78f09c5e2fc88a9bcbd6da463ea25827f85a7ce0704983636fd (log entry 14, 2026-11-17T18:14:27Z)
You are: the builder. Claim first:
  wf claim 90.10.00.0001 02 --as <your-name>
Repo: kit   Branch: pass/90.10.00.0001.05.02   Start: 22f78db202d2137790003b146410577657e7328e
Read first: pages/90.10.00.0001/05.02/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: printed job and AGENTS.md: say "commit on your pass branch, created from the start commit; push only where your setup says"; say the return file under .workshop/returns/ is always allowed and must be listed in changed; say hashes are sha256 (12-char prefix); say pass numbers may be written 1 or 01
  w02: AGENTS.md fixes: remove or explain the "cold set 1.7.8" line; fix empty "Axioms named by this pack:" (name the axioms or drop the line); tell the checker to read the return file and the diff and where "done when" lives; carry the face 01 done-when lines into the pack and printed job
  w03: define open tails once in code and docs (pack, open/claimed, return, review all hold files); --overlap-ok refuses a pass that is not open; help text in main.rs and the README table list --overlap-ok, check --note/--fail
  w04: wf check --dry-run runs the checks and prints full output, writes nothing; check output keeps the full test summary (not only the last line)
  w05: pin text prints 05.01 not 05.1; stale-pin refusal says to write a new 06 note and redraft
  w06: tests for w03, w04, w05
May touch: src/, tests/, README.md, AGENTS.md, templates/
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test -q
Done when (face 01): 
Stop if: the change needs a new dependency or changes the log line format (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.10.00.0001/05.02/RETURN-TEMPLATE.md to .workshop/returns/90.10.00.0001.05.02.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.10.00.0001 02 --branch pass/90.10.00.0001.05.02 --commit <sha> --file .workshop/returns/90.10.00.0001.05.02.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

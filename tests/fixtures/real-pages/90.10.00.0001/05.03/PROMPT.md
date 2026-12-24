=== WORKSHOP JOB 90.10.00.0001.05.03 ===
Pack hash: 9da75b3eae9697ed2506a7f24a3d4e4d6c408b6971064a9d374e427c361363e1 (log entry 22, 2026-11-17T18:25:42Z)
You are: the builder. Claim first:
  wf claim 90.10.00.0001 03 --as <your-name>
Repo: kit   Branch: pass/90.10.00.0001.05.03   Start: 8a2c6eb9df3679902cf29a5d5daa69ab93727ec4
Read first: pages/90.10.00.0001/05.03/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: done_when_lines finds "done when:" anywhere in a line (case-insensitive) and takes the text from there to the end of that line; test with this page's real one-line face 01 text
  w02: pack warns on stderr when face 01 has no done-when (still packs); test it
  w03: AGENTS.md and README: the wf you run must be a pinned build of the last merged commit kept apart from where builders build; builders set their own CARGO_TARGET_DIR and never build into the pinned copy; README setup shows the two-step (build once, copy binary)
  w04: check stores at most the last 40 lines of each check command's output in the log entry (note how many lines were cut); test it
May touch: src/, tests/, README.md, AGENTS.md, templates/
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test -q
Done when (face 01): none
Stop if: the change needs a new dependency or touches the log format beyond the check output field (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.10.00.0001/05.03/RETURN-TEMPLATE.md to .workshop/returns/90.10.00.0001.05.03.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.10.00.0001 03 --branch pass/90.10.00.0001.05.03 --commit <sha> --file .workshop/returns/90.10.00.0001.05.03.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

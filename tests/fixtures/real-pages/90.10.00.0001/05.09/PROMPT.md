=== WORKSHOP JOB 90.10.00.0001.05.09 ===
Pack hash: b2c16300a8ce9b784cdb7eb423b7c1461a5df429b44ffa3df9f7b0d0657aad3d (log entry 72, 2026-11-17T22:58:14Z)
You are: the builder. Claim first:
  wf claim 90.10.00.0001 09 --as <your-name>
Repo: kit   Branch: pass/90.10.00.0001.05.09   Start: 6e364d1afec0fbabdaccbfed4da64d12f7b7210b
Read first: pages/90.10.00.0001/05.09/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: edited checks every part of each view path below the page folder with symlink_metadata; any link at any part counts as changed (verify names it); --fix and reprints refuse a linked folder by naming it, never writing through it
  w02: reprint writes each view to a temp file in the same folder, syncs it, then renames it over the view, so a hard-linked or symlinked view file is replaced, not written through
  w03: tests for w01 (05.NN folder linked to an outside folder) and w02 (hard-linked view), each shown to fail on 6e364d1
May touch: src/, tests/
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test -q
Done when (face 01): Done when: cargo test passes and the new behaviour has a test.
Stop if: this needs a new dependency or touches log.jsonl handling (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.10.00.0001/05.09/RETURN-TEMPLATE.md to .workshop/returns/90.10.00.0001.05.09.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.10.00.0001 09 --branch pass/90.10.00.0001.05.09 --commit <sha> --file .workshop/returns/90.10.00.0001.05.09.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

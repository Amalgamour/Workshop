=== WORKSHOP JOB 90.10.00.0001.05.01 ===
Pack hash: ebd6e87d26fb0c56bae2756c332013593ee0851e2ebc79e4a19a124bc468e10e (log entry 6, 2026-11-17T18:08:36Z)
You are: the builder. Claim first:
  wf claim 90.10.00.0001 01 --as <your-name>
Repo: kit   Branch: pass/90.10.00.0001.05.01   Start: 3703d2ebdbdca695749db72c7f645bac90bbba5d
Read first: pages/90.10.00.0001/05.01/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: in pack, find other open (packed, claimed or returned, not closed) passes on the page; refuse if any may-touch path overlaps (same file, or one is a folder prefix of the other); print the overlapping pass and paths
  w02: add --overlap-ok NN to pack; record it in the pack event; still refuse overlaps with any pass not named
  w03: tests in tests/ for refuse, allowed-with-flag, and no overlap after the other pass closes; update README command table line for pack
May touch: src/, tests/, README.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test -q
Done when (face 01): 
Stop if: the change needs a new dependency or touches the log format (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.10.00.0001/05.01/RETURN-TEMPLATE.md to .workshop/returns/90.10.00.0001.05.01.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.10.00.0001 01 --branch pass/90.10.00.0001.05.01 --commit <sha> --file .workshop/returns/90.10.00.0001.05.01.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

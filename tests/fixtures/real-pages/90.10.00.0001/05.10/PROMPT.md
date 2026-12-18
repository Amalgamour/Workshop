=== WORKSHOP JOB 90.10.00.0001.05.10 ===
Pack hash: 1a6ef49bf6d11555c373913fee701ea1a68ed0d96952343998fc39dda52f085d (log entry 80, 2026-11-17T23:06:11Z)
You are: the builder. Claim first:
  wf claim 90.10.00.0001 10 --as <your-name>
Repo: kit   Branch: pass/90.10.00.0001.05.10   Start: 90b6c1bcbbce9b821464635a120a04ef3ca299e0
Read first: pages/90.10.00.0001/05.10/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: draft refuses a new pass number above 98 with "counter 98 reached: after 98 is open (QD16); ask Prime"; refuses pass 0 (R9, DIRECTOR-RULINGS.md:38)
  w02: README Not-in-v0 and docs/DESIGN.md: wf v0 page ids are temporary labels, not checked as SeqAddr; a SeqAddr check comes later through seqaddr-core
  w03: tests: drafting a 99th pass is refused; a reprint failure after append gives the logged-as message
  w04: Tester 05.09 follow-ups: when the log append succeeded but a reprint failed, the error says "logged as entry N; views not reprinted; run wf verify --fix" instead of "nothing was changed"; write_atomic opens its temp file with create_new
May touch: src/, tests/, README.md, docs/DESIGN.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test -q
Done when (face 01): Done when: cargo test passes and the new behaviour has a test.
Stop if: the work needs seqaddr-core as a dependency, or any change to SeqAddr docs or rulings (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.10.00.0001/05.10/RETURN-TEMPLATE.md to .workshop/returns/90.10.00.0001.05.10.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.10.00.0001 10 --branch pass/90.10.00.0001.05.10 --commit <sha> --file .workshop/returns/90.10.00.0001.05.10.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

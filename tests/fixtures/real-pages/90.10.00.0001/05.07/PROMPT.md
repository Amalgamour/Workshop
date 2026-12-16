=== WORKSHOP JOB 90.10.00.0001.05.07 ===
Pack hash: 31bd10863349444825156d57a3c20db8c88abf718cbf4c5302a1c818223c8cf9 (log entry 56, 2026-11-17T22:32:43Z)
You are: the builder. Claim first:
  wf claim 90.10.00.0001 07 --as <your-name>
Repo: kit   Branch: pass/90.10.00.0001.05.07   Start: e1389b96045945cb463669fadeeaecc4c0bdc248
Read first: pages/90.10.00.0001/05.07/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: render::edited returns missing, unreadable and changed views separately (render.rs:181-191); verify reports each kind; --fix reprints missing and changed; unreadable stays an error naming the file; write commands refuse on any of the three
  w02: the "hand-edited" message becomes "differs from the log (hand edit or a failed reprint)", since a failed reprint after an append leaves the same state
  w03: git::changed uses git diff --name-status --no-renames (git.rs:36-38), so a rename lists both the deleted and the added path; the return event keeps each path with its letter (A, M, D); every path is checked against may touch
  w04: the builder's "changed:" line is kept as the builder's words; face 05 and the close record print the git list as the evidence; AGENTS.md:43-44 and templates/return.txt say the tool takes the list from git and the line is the builder's summary (create, modify, delete)
  w05: log::append syncs the file after writing; log::read names a torn last line ("last line is half written: entry N; nothing was changed") and every command, verify --fix included, refuses and leaves the log as it is
  w06: README: "Check nothing was tampered" (README.md:72) becomes "check the log chain and views"; Not-in-v0 says the chain shows the log is consistent, not that it was never rewritten: anyone who can write log.jsonl can rewrite and rehash it
  w07: tests for w01, w03 (rename out of scope is refused), w05, w08
  w08: Tester 05.06 follow-ups: close with outcome passed refuses if face 01 changed after the signoff entry (a note stored for something else does not cover it); grant --ref uses the same non-blank check as set-prime
May touch: src/render.rs, src/git.rs, src/log.rs, src/cmd.rs, src/main.rs, templates/return.txt, tests/, README.md, AGENTS.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test -q
Done when (face 01): Done when: cargo test passes and the new behaviour has a test.
Stop if: repairing a torn line needs wf to rewrite or cut log.jsonl (that is Matthew's call, axiom 6) (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.10.00.0001/05.07/RETURN-TEMPLATE.md to .workshop/returns/90.10.00.0001.05.07.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.10.00.0001 07 --branch pass/90.10.00.0001.05.07 --commit <sha> --file .workshop/returns/90.10.00.0001.05.07.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

=== WORKSHOP JOB 90.20.00.0001.05.04 ===
Pack hash: 9372e8101b42e5ac2e2a28b9823d8db6891b52a51130f58e0d962b3bb17c4ccc (log entry 33, 2026-11-18T18:10:27Z)
You are: the builder. Claim first:
  wf claim 90.20.00.0001 04 --as <your-name>
Repo: core   Branch: pass/90.20.00.0001.05.04   Start: a3987783b53fbd03c9b1f4b61ae33ffe581ffea0
Read first: pages/90.20.00.0001/05.04/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: CONTRACT.md: append an addendum (do not edit earlier sections) for delivery ids on POST /propose: field name and where it goes, per-writer scope, the 128-char and control-char limits (400), mixed ids in one proposal (400), replay (200, same answer, +0, which fields come back after a restart and which do not: findings), other content (409, first_fingerprint and first_book, how the fingerprint is made), refused answers not remembered, auth first; each line cites the code (file:line) and the test that pins it
  w02: crates/seqaddr-core/API.md: check it matches the crate's public API at this commit; fix any mismatch, or record "no change needed" in BUILD-LOG with how it was checked; no code change to seqaddr-core unless a doc test proves the doc wrong
  w03: BUILD-LOG: append a 05.04 section: (a) forward risk: a line booked under 05.01 with an id over 128 chars or holding a newline now gets 400 on resend, because the id check runs before the replay (store.rs ~750), marked 7 draft choice with the options; (b) the stale-binary trap: with a shared CARGO_TARGET_DIR, clean plus touch between old and new builds; (c) a short list of every draft choice on this page (05.01-05.04) with its line, all marked "draft choice, not a ruling; awaits Matthew's K4 ruling"
  w04: a doc test or test that fails if CONTRACT.md's status codes for delivery ids (400, 409, 200 replay) drift from the code; keep it small; it must fail on a deliberately wrong doc line (show this once, then restore)
May touch: crates/compute/, crates/seqaddr-core/, docs/CONTRACT.md, docs/BUILD-LOG.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: CARGO_TARGET_DIR=/workspace/workshop-build/repo/target cargo test -q -p compute -p seqaddr-core
Done when (face 01): Done when: the lost-reply case survives restart: a committed write whose reply was lost, resent after the compute restarts, adds no second edit and gets the original result; each new regression test fails on the start commit of its own pass for the expected reason (05.01: f3ed48d's parent line 7f2b56b; 05.02: f3ed48d; 05.03 on: 800ea5e or later), and a guard test that passes on old code by design is named as one. Source: t285u, t292u (Codex), R37 item 2, K4; wording per Tester 05.02/05.03.
Stop if: any behaviour change to the compute, any change outside the grant, or a doc claim that would need a code change to become true (report it instead) (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.20.00.0001/05.04/RETURN-TEMPLATE.md to .workshop/returns/90.20.00.0001.05.04.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.20.00.0001 04 --branch pass/90.20.00.0001.05.04 --commit <sha> --file .workshop/returns/90.20.00.0001.05.04.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

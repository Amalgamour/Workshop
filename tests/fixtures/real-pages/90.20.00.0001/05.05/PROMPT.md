=== WORKSHOP JOB 90.20.00.0001.05.05 ===
Pack hash: 71cd1f081527d0c9efbe5a00be1843336f6ea4ce815abc719f55212c412e4a54 (log entry 43, 2026-11-18T18:28:33Z)
You are: the builder. Claim first:
  wf claim 90.20.00.0001 05 --as <your-name>
Repo: core   Branch: pass/90.20.00.0001.05.05   Start: 280ff8036e2aa7394792d408f1617768ba801ae3
Read first: pages/90.20.00.0001/05.05/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: BUILD-LOG: append a 05.05 section that marks 7 ("draft choice, not a ruling; awaits Matthew's K4 ruling") and names in one complete list every draft choice on this page, including: the 409 code and body (conflict, K4); the fingerprint method; first write wins across books, equal time goes to the lower book id; queue_id rebuilt from .queue; ids per writer; ids trimmed; non-ASCII ids get 422 (R4) and ids are case-sensitive; the 05.01 choices at :455 and every earlier marked line; do not rewrite old sections
  w02: BUILD-LOG 05.05: record Tester's risk notes for Matthew as 7 notes, no code change: a hand-edited book line replays as booked (no tamper check, v0 trust line); a lost .queue drops queue_id on replays and a forged .queue line hands its queue_id to a replay; about 6 KB memory per unique id with no cap or eviction
  w03: CONTRACT.md: append a short "05.05 corrections" addendum (do not edit the 2026-11-18 addendum above it): non-ASCII id gives 422 (R4); ids are trimmed and case-sensitive; 409 and 400 carry no queue_id; the 400 body shape; what a client should do on 409 (do not resend; the first write stands; send a new id for new content); correct cites lib.rs:190-193, store.rs:1192, delivery.rs:343
  w04: replace the body of contract_delivery.rs's check with one that starts the compute and checks behaviour against the doc: the pinned 400/409/200 line, plus 401 for a missing token, 128 ok and 129 refused; it reads the pinned line from the newest addendum and fails if two pinned lines disagree; keep it small; show once that it fails on a wrong doc line, then restore
May touch: crates/compute/tests/, docs/CONTRACT.md, docs/BUILD-LOG.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: CARGO_TARGET_DIR=/workspace/workshop-build/repo/target cargo test -q -p compute -p seqaddr-core
Done when (face 01): Done when: the lost-reply case survives restart: a committed write whose reply was lost, resent after the compute restarts, adds no second edit and gets the original result; each new regression test fails on the start commit of its own pass for the expected reason (05.01: f3ed48d's parent line 7f2b56b; 05.02: f3ed48d; 05.03 on: 800ea5e or later), and a guard test that passes on old code by design is named as one. Source: t285u, t292u (Codex), R37 item 2, K4; wording per Tester 05.02/05.03.
Stop if: any change to crates/compute/src or crates/seqaddr-core, any change outside the grant, or a doc claim that needs a code change to become true (report it instead) (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.20.00.0001/05.05/RETURN-TEMPLATE.md to .workshop/returns/90.20.00.0001.05.05.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.20.00.0001 05 --branch pass/90.20.00.0001.05.05 --commit <sha> --file .workshop/returns/90.20.00.0001.05.05.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

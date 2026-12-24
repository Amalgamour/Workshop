=== WORKSHOP JOB 90.20.00.0001.05.03 ===
Pack hash: 6638ad299bd0c29dfb2f6c250a865c3ae521adc6cbdc93893d3285af301c407a (log entry 24, 2026-11-18T17:56:21Z)
You are: the builder. Claim first:
  wf claim 90.20.00.0001 03 --as <your-name>
Repo: core   Branch: pass/90.20.00.0001.05.03   Start: 800ea5ecb0e2df1432c3014ec94cd45fd9f8d381
Read first: pages/90.20.00.0001/05.03/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: same writer + same delivery id + different content is refused (409) and the answer names the first write's fingerprint (a hash of the first proposal's content) and its book; nothing new is booked; identical content still replays the original answer (+0); a test for each, before and after a restart
  w02: Tester 05.02 follow-up 1: when the same writer and id are in two different books, the rebuild keeps the entry written first (by commit order the compute can prove from what is on disk, e.g. timestamp then book order, named in BUILD-LOG), not the lowest book id; the first write's resend gets its original 200 after restart; a test that fails on 800ea5e
  w03: decide and record as draft choices in BUILD-LOG ("draft choice, not a ruling; awaits Matthew's K4 ruling", marked 7): (a) a proposal with an id on some ops and none on others; (b) whether a refused (non-200) answer is remembered for its id or the id stays free; add a test that pins each choice
  w04: rebuild queue_id after restart from .queue (store.rs keeps every record there) if it needs no new file and no format change; else name why in BUILD-LOG; findings may stay [] if they cannot be rebuilt, named in BUILD-LOG
May touch: crates/compute/, crates/seqaddr-core/, docs/BUILD-LOG.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: CARGO_TARGET_DIR=/workspace/workshop-build/repo/target cargo test -q -p compute -p seqaddr-core
Done when (face 01): Done when: the lost-reply case survives restart: a committed write whose reply was lost, resent after the compute restarts, adds no second edit and gets the original result; each new test fails on f3ed48d for the expected reason. Source: t285u, t292u (Codex), R37 item 2, K4.
Stop if: any change to the book file format beyond the optional delivery id, a new file next to the books, a change outside the grant, or a change to how existing id-less writes are booked (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.20.00.0001/05.03/RETURN-TEMPLATE.md to .workshop/returns/90.20.00.0001.05.03.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.20.00.0001 03 --branch pass/90.20.00.0001.05.03 --commit <sha> --file .workshop/returns/90.20.00.0001.05.03.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

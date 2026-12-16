=== WORKSHOP JOB 90.20.00.0001.05.01 ===
Pack hash: deb6491af8001253b12361fdb4316973deeedb066eb3e6d53f4becda37a57088 (log entry 6, 2026-11-18T17:24:09Z)
You are: the builder. Claim first:
  wf claim 90.20.00.0001 01 --as <your-name>
Repo: core   Branch: pass/90.20.00.0001.05.01   Start: 7f2b56b6e33df43d6f56949ae066eb02ea67f4c9
Read first: pages/90.20.00.0001/05.01/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: /propose request takes an optional delivery id field (seqaddr-core request shape, crates/seqaddr-core/src/validate.rs:16-43); the id is stored on the book entry; field name is a draft choice, marked 7 in BUILD-LOG
  w02: the compute gate (crates/compute) keeps an in-memory index of id+writer to the first answer; same id, writer and content returns the first answer with no new entry
  w03: tests: one write sent twice with one id grows the book by one change and both replies match; a write with no id behaves as today; each new test fails on f3ed48d
  w04: BUILD-LOG line for the pass with the draft choices marked 7
May touch: crates/compute/, crates/seqaddr-core/, docs/BUILD-LOG.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: CARGO_TARGET_DIR=/workspace/workshop-build/repo/target cargo test -q -p compute -p seqaddr-core
Done when (face 01): Done when: the delivery-id tests pass, and each new test fails on f3ed48d. Source: t285u, plan docs/design/PLAN-2026-11-18-core-via-wf.md, R37 item 2, K4.
Stop if: the work needs a change outside the grant, a change to the book file format beyond one optional field, or a different refusal for mismatched content (that is 05.02) (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.20.00.0001/05.01/RETURN-TEMPLATE.md to .workshop/returns/90.20.00.0001.05.01.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.20.00.0001 01 --branch pass/90.20.00.0001.05.01 --commit <sha> --file .workshop/returns/90.20.00.0001.05.01.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

=== WORKSHOP JOB 90.30.00.0001.05.01 ===
Pack hash: 9e63fc487814efc9646634ddb05276bca20d3d586b91293df9cf170e2a442d26 (log entry 6, 2026-11-18T18:41:26Z)
You are: the builder. Claim first:
  wf claim 90.30.00.0001 01 --as <your-name>
Repo: wfdev   Branch: pass/90.30.00.0001.05.01   Start: 8eb1fdb6768e0924f494a6ddcb39b711de48fe4b
Read first: pages/90.30.00.0001/05.01/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: add `wf halt <page> --note T` (prime or person) and `wf resume <page> --note T` (prime or person); both are log entries with a non-blank note and a (ref); halt is refused while a pass is open (pack, open, return or review)
  w02: on a halted page, status NOW shows "halted" with who, when and the note, and next says who can resume; draft, pack and claim are refused with a message that says the page is halted and how to resume; observe does not report a stall on a halted page
  w03: wf draft is refused while any earlier pass is drafted, packed, open, returned or in review and not yet closed, with a message naming that pass and the next step for it (today draft is accepted and the pack is later refused as a stale pin)
  w04: tests for each that run the wf binary on a temp page (no reading of source text); each fails on 8eb1fdb for the expected reason; README command table and AGENTS.md get the two commands in one line each
May touch: src/, tests/, templates/, README.md, AGENTS.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: CARGO_TARGET_DIR=/workspace/workshop-build/target-wf-dev cargo test -q
Done when (face 01): Done when: each gap has a test that fails on 8eb1fdb for the expected reason, the full wf test suite passes, the README and AGENTS.md say how, and the pin is rebuilt from the merged tip. Source: t267u (authority on workflow), t285u Q3 (record WF gaps, get WF ready for next week), t301u (98%), t303u (spec and journal with the whys).
Stop if: the log entry format must change in a way that makes old logs fail wf verify, or a change outside the grant is needed (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.30.00.0001/05.01/RETURN-TEMPLATE.md to .workshop/returns/90.30.00.0001.05.01.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.30.00.0001 01 --branch pass/90.30.00.0001.05.01 --commit <sha> --file .workshop/returns/90.30.00.0001.05.01.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

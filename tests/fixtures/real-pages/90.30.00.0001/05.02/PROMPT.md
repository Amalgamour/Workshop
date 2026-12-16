=== WORKSHOP JOB 90.30.00.0001.05.02 ===
Pack hash: 326c3ad38723821e427c4f50b2154ba7b6d4d69776a03027d152321eecf30b12 (log entry 14, 2026-11-18T19:05:42Z)
You are: the builder. Claim first:
  wf claim 90.30.00.0001 02 --as <your-name>
Repo: wfdev   Branch: pass/90.30.00.0001.05.02   Start: 8eb1fdb6768e0924f494a6ddcb39b711de48fe4b
Read first: pages/90.30.00.0001/05.02/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: `wf draft <page> --file F --overlap-ok NN --why T` lets Prime draft while pass NN is open (pack, open, return or review), logged with the why and a (ref); without the flag the 05.01 refusal stands; the pack overlap check on may-touch paths stays live and is tested from a fresh page (refused without --overlap-ok, allowed with it), bringing back the pack-overlap refusal and --overlap-ok success tests that 05.01's rewrite dropped (tests/wf.rs:206, :656 now end on a refusal; Tester entry 9); a draft is still refused while another pass sits at draft (not packed)
  w02: the "logged as" reprint hint names the real cause and the page id; fix the cosmetic "+1" and "05.100" outputs; a test for each that runs the binary
  w03: AGENTS.md and the job box: name where AXIOMS.md and DESIGN.md are as a path that works from the folder holding pages/ (the kit folder), not a bare docs/AXIOMS.md; add one line to AGENTS.md and README: when old and new builds share a CARGO_TARGET_DIR, clean the package and touch the sources between them
  w04: make the 99-pass test fast (under 10 s) without weakening it, e.g. by writing closed passes through the tool's own library calls instead of 98 process runs; no new crate
  w05: refuse control characters (newline, CR, tab, other C0) in halt and resume notes and every other one-line note field that status prints, so status can never show a fake line (Tester entry 9 found a newline in a halt note printed a fake 'next: draft' at src/status.rs:42); a binary test for halt with a newline
May touch: src/, tests/, templates/, README.md, AGENTS.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: CARGO_TARGET_DIR=/workspace/workshop-build/target-wf-dev cargo test -q
Done when (face 01): Done when: each gap has a test that fails on 8eb1fdb for the expected reason, the full wf test suite passes, the README and AGENTS.md say how, and the pin is rebuilt from the merged tip. Source: t267u (authority on workflow), t285u Q3 (record WF gaps, get WF ready for next week), t301u (98%), t303u (spec and journal with the whys).
Stop if: the log entry format must change in a way that makes old logs fail wf verify, or a change outside the grant is needed (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.30.00.0001/05.02/RETURN-TEMPLATE.md to .workshop/returns/90.30.00.0001.05.02.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.30.00.0001 02 --branch pass/90.30.00.0001.05.02 --commit <sha> --file .workshop/returns/90.30.00.0001.05.02.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

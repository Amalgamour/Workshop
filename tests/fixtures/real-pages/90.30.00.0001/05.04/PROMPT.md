=== WORKSHOP JOB 90.30.00.0001.05.04 ===
Pack hash: fd099c0db89ef33454a54e0bf5fd81e0e025b445daa7b74602922acf79274f01 (log entry 31, 2026-11-18T19:55:02Z)
You are: the builder. Claim first:
  wf claim 90.30.00.0001 04 --as <your-name>
Repo: wfdev   Branch: pass/90.30.00.0001.05.04   Start: 5da98064ec76a89083fb652132868231145ed082
Read first: pages/90.30.00.0001/05.04/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: two layers, one place: (a) input: the shared check refuses every char whose Unicode general category is Cc, Cf, Zl, Zp, Co or Cn, plus U+3164 and U+115F/U+1160 fillers and a field that is only combining marks; written as a small table in the source, no new crate; CR refused everywhere, newline kept only in face and pack-field text; draft field keys checked too; (b) output: every text that came from a builder (return file job lines, notes, elevation items made from them, changed file names from git) is shown escaped (e.g. \u{1b}) wherever status, observe or the 05.NN views print it, so a hostile return can still be logged as evidence but never displayed raw; past views of real pages must still verify unchanged (escape only where the bytes contain an unsafe char, which no real page has; prove it with the existing real-page test)
  w02: the pack "templates" field: only a missing field or the string "1" mean v1, "2" means v2, any other value refuses with a clear message naming the page and entry
  w03: tests/wf.rs past_packed_pages_still_verify: if the box pages path is missing, skip with a printed note instead of panicking; AGENTS.md and README describe the checks exactly (input refuse list, builder text escaped on output, which text keeps newlines: face --file and --text, pack fields), no claim broader than the code
May touch: src/, tests/, templates/, README.md, AGENTS.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: CARGO_TARGET_DIR=/workspace/workshop-build/target-wf-dev cargo test -q
Done when (face 01): Done when: each gap has a test that fails on 8eb1fdb for the expected reason, the full wf test suite passes, the README and AGENTS.md say how, and the pin is rebuilt from the merged tip. Source: t267u (authority on workflow), t285u Q3 (record WF gaps, get WF ready for next week), t301u (98%), t303u (spec and journal with the whys).
Stop if: a real page would need its log changed, or a past view's text would change, or a change outside the grant is needed (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.30.00.0001/05.04/RETURN-TEMPLATE.md to .workshop/returns/90.30.00.0001.05.04.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.30.00.0001 04 --branch pass/90.30.00.0001.05.04 --commit <sha> --file .workshop/returns/90.30.00.0001.05.04.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

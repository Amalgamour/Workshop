=== WORKSHOP JOB 90.30.00.0001.05.03 ===
Pack hash: 8da72d7b598aa7be304a0af68e5ac97bdde830619952fa55cf2ca61a205bda0b (log entry 23, 2026-11-18T19:37:29Z)
You are: the builder. Claim first:
  wf claim 90.30.00.0001 03 --as <your-name>
Repo: wfdev   Branch: pass/90.30.00.0001.05.03   Start: 104ccc370ceafaeebf99238d82f7cdc746abdcdf
Read first: pages/90.30.00.0001/05.03/AGENTS.md, docs/AXIOMS.md, docs/DESIGN.md
Jobs:
  w01: past views render exactly as they were packed: the template change from 05.02 (templates/agents.txt, templates/prompt.txt, AGENTS.md lines about the kit folder and clean+touch) applies only to packs made by the new binary; past packs re-render from the template text they were packed with (e.g. a template version recorded in the new pack entry, missing meaning v1 = the 8eb1fdb text kept verbatim in the binary). Test: copies of the three real pages (wf-run/pages 90.10, 90.20, 90.30, read-only; copy into a temp dir) give "ok: log chain holds" and every view matches with the new binary, and `verify --fix` changes no file on them. Old pinned wf verifying new-format pages is not required; say in the return what it does
  w02: one shared text check for every field that status, observe, close records or job boxes print, from any command (--as names, init-page --title, --person, --prime, set-prime name, notes, --why, --item, --record, --text, grant refs): refuse C0 controls, DEL, C1 (U+0080-U+009F), U+2028, U+2029, bidi controls (U+202A-U+202E, U+2066-U+2069), zero-width (U+200B-U+200D, U+2060, U+FEFF); multi-line face text from --file keeps newlines but refuses the rest; a binary test plants each class through --as, --title and a note and shows the refusal
  w03: AGENTS.md overlap line (now :34) names its authority: Director t262u ("sometimes multiple models can sit at this", docs/review/DIRECTOR-WORDS-t262u.md in the build repo); fix any test or text that cites t285u for it; the builder box in templates/agents.txt gains the clean+touch line AGENTS.md already has
May touch: src/, tests/, templates/, README.md, AGENTS.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: CARGO_TARGET_DIR=/workspace/workshop-build/target-wf-dev cargo test -q
Done when (face 01): Done when: each gap has a test that fails on 8eb1fdb for the expected reason, the full wf test suite passes, the README and AGENTS.md say how, and the pin is rebuilt from the merged tip. Source: t267u (authority on workflow), t285u Q3 (record WF gaps, get WF ready for next week), t301u (98%), t303u (spec and journal with the whys).
Stop if: a real page would need its log changed, or a past view's text would change, or a change outside the grant is needed (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.30.00.0001/05.03/RETURN-TEMPLATE.md to .workshop/returns/90.30.00.0001.05.03.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.30.00.0001 03 --branch pass/90.30.00.0001.05.03 --commit <sha> --file .workshop/returns/90.30.00.0001.05.03.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

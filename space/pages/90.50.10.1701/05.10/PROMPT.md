=== WORKSHOP JOB 90.50.10.1701.05.10 ===
Pack hash: 78c7f3cf7a727b74a010bb03d922f62a7569a0bfadef1558d6f31440c6621c30 (log entry 135, 2026-12-01T00:23:56Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1701 10 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: f5c2db3ad725ed647b3212a3b1941d6dc43be16d
Read first: pages/90.50.10.1701/05.10/AGENTS.md (sha256 846f2419c51b), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Keep Hemi Wars Classic scoring separate from Tuning and Practice. Builder: Grok-2. Checker: Codex.
Done when: From Tuning at a non-default slider value and from Practice, selecting Classic starts a new scored first-to-seven match at the normal base speed and 3 percent ramp with the Classic orientation. No tuning rate, practice marker or unscored mode leaks into boxing records. Rematch keeps the scored settings.
Done when: Timed Rally returns to the original scored timed challenge, while Reverse, Rotated, Practice and Tuning remain separately usable. Tuning and Practice do not create scored records. Existing saved history stays readable.
Done when: The packed Node suite passes. New regression assertions fail on 05.09 for the wrong mode or rate. Verify the button sequence in Windows Edge from disk. Keep both 7-6 wins, automatic non-final serves, readable timing, layout, and one offline HTML.

Jobs:
  w01: Stop mode and speed carryover when switching into scored Classic and Timed Rally. Keep tuning and practice unscored. Add narrowly targeted regressions and verify the actual browser controls. Write your own why before editing and include it in the return.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: From Tuning at a non-default slider value and from Practice, selecting Classic starts a new scored first-to-seven match at the normal base speed and 3 percent ramp with the Classic orientation. No tuning rate, practice marker or unscored mode leaks into boxing records. Rematch keeps the scored settings.
Done when: Timed Rally returns to the original scored timed challenge, while Reverse, Rotated, Practice and Tuning remain separately usable. Tuning and Practice do not create scored records. Existing saved history stays readable.
Done when: The packed Node suite passes. New regression assertions fail on 05.09 for the wrong mode or rate. Verify the button sequence in Windows Edge from disk. Keep both 7-6 wins, automatic non-final serves, readable timing, layout, and one offline HTML.
Stop if: start or branch differs, another path or the network is needed, or the negative check fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1701/05.10/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1701.05.10.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1701 10 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1701.05.10.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

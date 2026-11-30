=== WORKSHOP JOB 90.50.10.1701.05.03 ===
Pack hash: 9cbd10dca40c168a6ebcb223e1f96f1b20622aeb1d9817db3976751b3f965dac (log entry 63, 2026-11-30T19:38:43Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1701 03 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: d9df6e4fe94c8cc48c9efbe4e3aa299ad5fc5d5e
Read first: pages/90.50.10.1701/05.03/AGENTS.md (sha256 34e5373baf88), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Build the solo two-hand Paddle Rally follow-up. Builder: Grok-2. Checker: Codex.
Done when: One person plays both paddles in a self-contained Windows HTML file. A scored session is seven completed rallies. Each hit adds 0.5% of base speed within a rally. Results show hit counts, longest active rally, and left/right saves out of opportunities.
Done when: Mirrored serves, a slower practice with an optional landing marker, and a readable miss cue help the player learn. Scored runs use fixed settings and save the last ten completed sessions. Edge from disk retains history after reopen at the same location, and offline export/import restores it when browser storage is unavailable.
Done when: The packed Node check passes and deliberate breaks fail at intended assertions for acceleration, seven-rally completion, active time, left/right opportunities, and history. The wf return includes the builder's own why, green and red evidence, and a Windows Edge file-based run.

Jobs:
  w01: Build solo Paddle Rally from the returned game. Keep both paddle controls, count seven finished rallies per scored session, apply the additive speed ramp, show rally and left/right results, and retain ten sessions offline. Add slow practice, an optional practice landing marker and a miss cue. Write your own why before editing and include it in the return.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: One person plays both paddles in a self-contained Windows HTML file. A scored session is seven completed rallies. Each hit adds 0.5% of base speed within a rally. Results show hit counts, longest active rally, and left/right saves out of opportunities.
Done when: Mirrored serves, a slower practice with an optional landing marker, and a readable miss cue help the player learn. Scored runs use fixed settings and save the last ten completed sessions. Edge from disk retains history after reopen at the same location, and offline export/import restores it when browser storage is unavailable.
Done when: The packed Node check passes and deliberate breaks fail at intended assertions for acceleration, seven-rally completion, active time, left/right opportunities, and history. The wf return includes the builder's own why, green and red evidence, and a Windows Edge file-based run.
Stop if: the start or branch differs, another path must change, the game needs a network, or a red run fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1701/05.03/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1701.05.03.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1701 03 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1701.05.03.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

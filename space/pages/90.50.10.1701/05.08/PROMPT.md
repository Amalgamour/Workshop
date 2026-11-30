=== WORKSHOP JOB 90.50.10.1701.05.08 ===
Pack hash: a91357b5bcaee71b6cc840074b260a85d3ada3ebb4ad503aa0b7925f9db4c4f8 (log entry 114, 2026-11-30T23:14:48Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1701 08 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: cb7f33cf14302bc8cc29d2d3f33224e1d3e395f1
Read first: pages/90.50.10.1701/05.08/AGENTS.md (sha256 67de6fd548a4), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Apply the three Paddle Rally play-test fixes. Builder: Grok-2. Checker: Codex.
Done when: Physical KeyD replaces KeyS in every challenge. Classic D down and F up, Reverse D up and F down, Rotated D left and F right. J/K retain their mappings. Update controls and verify mismatched typed letters and physical codes.
Done when: Game-facing durations use seconds with one decimal place. Keep exact internal timing and saved history. Displaying a rounded time does not change whether the target clears.
Done when: One deliberate start begins the first rally. Non-final misses in scored and tuning play start the next 3, 2, 1, START countdown automatically with the missed side serving. Each beat stays at 750 ms and launch needs no key. The seventh miss shows the summary. Practice stays manual.
Done when: The Node suite passes and three new tests fail as intended on 05.07. Windows Edge from disk verifies the controls, time labels and progress through all seven rallies without extra start presses.

Jobs:
  w01: Replace physical KeyS with KeyD, format all player-facing durations to 0.1 seconds without rounding the scoring clock, and automatically start the countdown on each non-final miss in scored or tuning play. Write your own why before editing and include it in the return.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: Physical KeyD replaces KeyS in every challenge. Classic D down and F up, Reverse D up and F down, Rotated D left and F right. J/K retain their mappings. Update controls and verify mismatched typed letters and physical codes.
Done when: Game-facing durations use seconds with one decimal place. Keep exact internal timing and saved history. Displaying a rounded time does not change whether the target clears.
Done when: One deliberate start begins the first rally. Non-final misses in scored and tuning play start the next 3, 2, 1, START countdown automatically with the missed side serving. Each beat stays at 750 ms and launch needs no key. The seventh miss shows the summary. Practice stays manual.
Done when: The Node suite passes and three new tests fail as intended on 05.07. Windows Edge from disk verifies the controls, time labels and progress through all seven rallies without extra start presses.
Stop if: start or branch differs, another path or network is required, or a red control fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1701/05.08/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1701.05.08.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1701 08 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1701.05.08.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

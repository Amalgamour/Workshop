=== WORKSHOP JOB 90.50.10.1701.05.02 ===
Pack hash: 7421c85ea94e3a7b1a86fa19ba68ea9463632110f2af2838ab9d61f614832ef1 (log entry 50, 2026-11-30T18:32:09Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1701 02 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: 9a8af272c90a4bf8d651b92c564dda43712dd35d
Read first: pages/90.50.10.1701/05.02/AGENTS.md (sha256 2544d970b28e), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Build Paddle Rally as a single offline HTML file. Builder: Grok-2. Checker: Codex.
Done when: Two people can download and double-click the HTML on Windows with the network off, play using the listed keys, score on a miss, win at seven, and restart.
Done when: node --test space/tests/paddle-rally.test.cjs passes. Each of paddle hit, point on a miss, seventh point, and restart has an expected red run that reaches its intended assertion.
Done when: The filed return includes the builder's own why, full green and red outputs, and offline browser play-test evidence.

Jobs:
  w01: Build the original Paddle Rally game and its tests. Two paddles, one ball, visible scores, W/S, Up/Down, and Space to serve or restart. First to seven wins. Use one self-contained HTML file with inline CSS and JavaScript. Write your own why before editing and include it in the return.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: Two people can download and double-click the HTML on Windows with the network off, play using the listed keys, score on a miss, win at seven, and restart.
Done when: node --test space/tests/paddle-rally.test.cjs passes. Each of paddle hit, point on a miss, seventh point, and restart has an expected red run that reaches its intended assertion.
Done when: The filed return includes the builder's own why, full green and red outputs, and offline browser play-test evidence.
Stop if: another path must change, the sealed start or branch differs, the HTML needs network access, or a red run fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1701/05.02/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1701.05.02.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1701 02 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1701.05.02.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

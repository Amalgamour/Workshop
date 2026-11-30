=== WORKSHOP JOB 90.50.10.1701.05.05 ===
Pack hash: 1b6669dd4635a52f305bcd4bd5ccb9e4e7138951acbf252151f9fac29e32de16 (log entry 83, 2026-11-30T21:07:45Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1701 05 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: c526873d16b42f6771d7d919e1d5389495c7fe9e
Read first: pages/90.50.10.1701/05.05/AGENTS.md (sha256 52a4e1d08ece), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Make the solo Paddle Rally court inviting and improve challenge pacing and keyboard play. Builder: Grok-2. Checker: Codex.
Done when: The offline court has original, visible left and right brain halves. Each carries its side's large background saves score. The ball, paddles, goal, and controls remain easy to see. The artwork and scores fit a Windows browser at a compact viewport.
Done when: Seven live-time goals start at 5, 10, and 15 seconds then rise by five seconds per rally. Reaching a goal counts once and the rally continues. A miss advances to the next goal. The session summary shows goals cleared and keeps existing rally results and history.
Done when: The scored preset adds 3% of the base speed per hit. A labelled unscored tuning slider provides 0.5% through 10% in 0.5-point steps with the same targets and no entry in scored history. Apply the setting on the next serve. Keep older scored records readable and distinguish different preset versions.
Done when: Holding Up or Down on a short Edge viewport moves the right paddle without scrolling or shifting the court. Initial and repeated keydowns are covered. Focused controls keep their normal key behavior. The Node tests pass and deliberate break tests show evidence for timed goals, speed tuning, and repeat key scrolling.

Jobs:
  w01: Build the original brain-themed court with side scores behind play. Add the seven timed targets and unscored speed tuning. Fix repeated ArrowUp and ArrowDown during play and preserve standard keys in focused controls. Choose the detailed art treatment. Write your own why before editing and include it in the return.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: The offline court has original, visible left and right brain halves. Each carries its side's large background saves score. The ball, paddles, goal, and controls remain easy to see. The artwork and scores fit a Windows browser at a compact viewport.
Done when: Seven live-time goals start at 5, 10, and 15 seconds then rise by five seconds per rally. Reaching a goal counts once and the rally continues. A miss advances to the next goal. The session summary shows goals cleared and keeps existing rally results and history.
Done when: The scored preset adds 3% of the base speed per hit. A labelled unscored tuning slider provides 0.5% through 10% in 0.5-point steps with the same targets and no entry in scored history. Apply the setting on the next serve. Keep older scored records readable and distinguish different preset versions.
Done when: Holding Up or Down on a short Edge viewport moves the right paddle without scrolling or shifting the court. Initial and repeated keydowns are covered. Focused controls keep their normal key behavior. The Node tests pass and deliberate break tests show evidence for timed goals, speed tuning, and repeat key scrolling.
Stop if: the start or branch differs, a change needs another path or the network, or a red run fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1701/05.05/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1701.05.05.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1701 05 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1701.05.05.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

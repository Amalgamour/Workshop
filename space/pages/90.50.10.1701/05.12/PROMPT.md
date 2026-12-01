=== WORKSHOP JOB 90.50.10.1701.05.12 ===
Pack hash: 9b8885fa1814d6f7990803bda33d0462a2fb351efdfddd13e048d41d8689b182 (log entry 155, 2026-12-01T01:53:25Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1701 12 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: 54c45790b707dac98adcb9903f30a368297b263e
Read first: pages/90.50.10.1701/05.12/AGENTS.md (sha256 808f4c29ddae), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Use one Hemi Wars ring and reveal the winner only after the glove lift. Builder: Grok-2. Checker: Codex.
Done when: The intro, court, and animated decision use one fixed-position stage. After Skip and after Rematch, the entire court and visible keyboard-reachable Serve fit in the initial viewport at 480 by 720 and 900 by 720 in Windows Edge. The court and primary controls stay put through countdown, play and decision. Keep the original boxers, scores and ring design.
Done when: The game locks the final score immediately. No canvas, status, rally label, banner, or accessible live announcement names the winner until the final punch, bell, tally and referee lift have completed. At that point the correct text appears. Reduced motion and mute preserve the result and sequence.
Done when: Both 7-6 wins, contact, skip, rematch, automatic rounds, keyboard settings and other modes still work in one offline HTML. Run the packed Node suite and prove the prior build fails the new announcement or stage checks at the intended assertion. Measure and exercise both viewport sizes in Edge from disk.

Jobs:
  w01: Put the opening, play and result in one fixed stage. Bring Serve and the short instructions beside it. Gate all user-facing winner text on the decision reveal. Keep scoring locked at the final miss. Write your own why and file the browser and regression evidence.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: The intro, court, and animated decision use one fixed-position stage. After Skip and after Rematch, the entire court and visible keyboard-reachable Serve fit in the initial viewport at 480 by 720 and 900 by 720 in Windows Edge. The court and primary controls stay put through countdown, play and decision. Keep the original boxers, scores and ring design.
Done when: The game locks the final score immediately. No canvas, status, rally label, banner, or accessible live announcement names the winner until the final punch, bell, tally and referee lift have completed. At that point the correct text appears. Reduced motion and mute preserve the result and sequence.
Done when: Both 7-6 wins, contact, skip, rematch, automatic rounds, keyboard settings and other modes still work in one offline HTML. Run the packed Node suite and prove the prior build fails the new announcement or stage checks at the intended assertion. Measure and exercise both viewport sizes in Edge from disk.
Stop if: start or branch differs, another path or network is needed, or a negative control fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1701/05.12/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1701.05.12.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1701 12 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1701.05.12.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

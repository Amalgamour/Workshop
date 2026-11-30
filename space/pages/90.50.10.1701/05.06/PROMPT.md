=== WORKSHOP JOB 90.50.10.1701.05.06 ===
Pack hash: 88a69f846367fc6ae2a7e7e63b2aa3c2c9fd99873b1a6b84403306d9ca3877c0 (log entry 94, 2026-11-30T21:57:15Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1701 06 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: 283acb9ba546a6ab6b5a9c79ac78d000017186d8
Read first: pages/90.50.10.1701/05.06/AGENTS.md (sha256 893978ffd25b), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Add physical home-row control and three scored challenge modes to solo Paddle Rally. Builder: Grok-2. Checker: Codex.
Done when: The physical S/F and J/K positions work across keyboard layouts. Classic, Reverse and Rotated follow the action table in the lead brief. Show the positions and directions before serving. Keep normal keyboard behavior in focused controls and keep held arrows from scrolling during play.
Done when: Classic and Reverse keep side paddles. Rotated gives the left hand the top paddle and the right hand the bottom paddle. Each mode keeps the arcade court, goals, countdown and missed-side serve. A playable crossing and miss cue follow the active orientation.
Done when: Show targets cleared, longest active rally and best hit count against personal bests for the same mode and rules preset. Keep bests past the last ten sessions. Preserve readable old results and offline import and export. Tuning remains unscored.
Done when: Space on a focused button activates that control without serving. A miss just before the time target earns no clear. At or after the target earns exactly one. Pass the packed Node suite with intended red cases on the 05.05 candidate and verify controls, focus, timing and rotated play in Windows Edge from disk.

Jobs:
  w01: Implement the physical bindings and three challenge modes. Save personal bests by mode and rules preset. Repair focus ownership and the actual time of a miss within a frame. Keep the arcade court and other 05.05 work. Write your own why before editing and include it with full green and red proof in the return.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: The physical S/F and J/K positions work across keyboard layouts. Classic, Reverse and Rotated follow the action table in the lead brief. Show the positions and directions before serving. Keep normal keyboard behavior in focused controls and keep held arrows from scrolling during play.
Done when: Classic and Reverse keep side paddles. Rotated gives the left hand the top paddle and the right hand the bottom paddle. Each mode keeps the arcade court, goals, countdown and missed-side serve. A playable crossing and miss cue follow the active orientation.
Done when: Show targets cleared, longest active rally and best hit count against personal bests for the same mode and rules preset. Keep bests past the last ten sessions. Preserve readable old results and offline import and export. Tuning remains unscored.
Done when: Space on a focused button activates that control without serving. A miss just before the time target earns no clear. At or after the target earns exactly one. Pass the packed Node suite with intended red cases on the 05.05 candidate and verify controls, focus, timing and rotated play in Windows Edge from disk.
Stop if: the start or branch differs, another path or network is needed, or a red run fails before the intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1701/05.06/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1701.05.06.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1701 06 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1701.05.06.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

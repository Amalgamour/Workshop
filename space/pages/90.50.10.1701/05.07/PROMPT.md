=== WORKSHOP JOB 90.50.10.1701.05.07 ===
Pack hash: 4e2e0eb605f5fe4d8d47f92ddf22876a84f1f7dafa4988a1d0c36675635e0e5d (log entry 104, 2026-11-30T22:44:12Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1701 07 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: ff2f70fc9d8ec13f4d4f91717f51c3114fb2a612
Read first: pages/90.50.10.1701/05.07/AGENTS.md (sha256 f454c72a8f86), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Make it obvious how to start a selected challenge and make arrow aliases respect Reverse. Builder: Grok-2. Checker: Codex.
Done when: A player can select any challenge using mouse or keyboard and follow a visible Start or Serve action to enter the countdown. The action is keyboard reachable and works after choosing scored, practice or tuning. Preserve native activation on focused settings, correct Space on the game, and repeat suppression.
Done when: Right-hand arrow aliases, if retained in play, use the same directions as the physical right-hand keys in the active mode. Reverse cannot be bypassed through aliases. Arrows in focused controls keep their normal behavior. Held movement keys do not scroll or shift the court during play.
Done when: Existing 05.06 modes, physical bindings, duration, countdown, missed-side serve and history still work. The packed Node suite passes, new checks fail against 05.06 at their intended assertions, and Windows Edge from disk demonstrates trusted mouse and keyboard flows.

Jobs:
  w01: Repair the path from selecting a mode to starting a rally. Make right-hand arrow aliases follow the active mode. Add targeted checks and prove the native browser interaction. Write your own why before editing and include it in the filed return.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: A player can select any challenge using mouse or keyboard and follow a visible Start or Serve action to enter the countdown. The action is keyboard reachable and works after choosing scored, practice or tuning. Preserve native activation on focused settings, correct Space on the game, and repeat suppression.
Done when: Right-hand arrow aliases, if retained in play, use the same directions as the physical right-hand keys in the active mode. Reverse cannot be bypassed through aliases. Arrows in focused controls keep their normal behavior. Held movement keys do not scroll or shift the court during play.
Done when: Existing 05.06 modes, physical bindings, duration, countdown, missed-side serve and history still work. The packed Node suite passes, new checks fail against 05.06 at their intended assertions, and Windows Edge from disk demonstrates trusted mouse and keyboard flows.
Stop if: the start or branch differs, another path or network is needed, or the red run fails before the intended assertions (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1701/05.07/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1701.05.07.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1701 07 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1701.05.07.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

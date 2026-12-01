=== WORKSHOP JOB 90.50.10.1704.05.04 ===
Pack hash: c60f2dd0d501228dfbd245ac99c9f7e1a051e3af3a4a82d737bb4ccba7d60470 (log entry 34, 2026-12-01T21:05:42Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1704 04 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: ab9d46deefe1f921eb4f6193402e975a79ade30c
Read first: pages/90.50.10.1704/05.04/AGENTS.md (sha256 e4d4f218a61a), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Put the Classic clock inside the painted top rail above the court, following Matthew's markup. Builder: Grok-2. Checker: Codex.
Done when: At 480 by 720 and 900 by 720, the whole bold round and countdown readout fits in the painted ring-floor header shown in the markup. The clock and eventual verdict do not overlap. Ring, court and controls do not shift. Show the actual rendered positions after Skip, in live play, at the verdict and after Rematch.
Done when: The same single clock starts each round at 60.0 s and stops at 0.0 s. The old placement fails the new regression. Preserve the checked gameplay, clear court and offline release and dev builds.

Jobs:
  w01: Move the single Classic clock into the painted ring-floor header above the court, in the slot marked by Matthew. Allow the result banner its own readable position, or share the slot without overlap. Keep the border, court and controls stationary and the countdown legible.
  w02: Add a regression that fails on the 05.03 location. Measure the clock, ring-floor and court boxes in offline Edge at 480 by 720 and 900 by 720. Check ready, countdown, active play, final result and rematch. Return your own why, Node green and expected red.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: At 480 by 720 and 900 by 720, the whole bold round and countdown readout fits in the painted ring-floor header shown in the markup. The clock and eventual verdict do not overlap. Ring, court and controls do not shift. Show the actual rendered positions after Skip, in live play, at the verdict and after Rematch.
Done when: The same single clock starts each round at 60.0 s and stops at 0.0 s. The old placement fails the new regression. Preserve the checked gameplay, clear court and offline release and dev builds.
Stop if: Start or branch differs, another write path is needed, or the old placement does not fail the new regression (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1704/05.04/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1704.05.04.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1704 04 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1704.05.04.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

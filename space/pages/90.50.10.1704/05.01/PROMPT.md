=== WORKSHOP JOB 90.50.10.1704.05.01 ===
Pack hash: 5bc099efbcc70d173fca3fe083a5dd56a31435d2b600a663ab2abe4b01da8471 (log entry 6, 2026-12-01T17:32:18Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1704 01 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: 95ad5b4bd08fca096f140b75e94e98fcd8cca9d2
Read first: pages/90.50.10.1704/05.01/AGENTS.md (sha256 477e5f2d8db9), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Make Classic a continuous three-round boxing match with a release-gated speed slider for testing. Builder: Grok-2. Checker: Codex.
Done when: Three 60-second rounds run. Saves score zero. Scoring walls grant one punch to the opposite corner and bounce the live ball at its incoming speed. The clock excludes breaks, shows total match time left, and freezes scoring at the final horn. Totals stay hidden through play and surface only after the final horn.
Done when: Both winners and a draw resolve correctly. The normal build uses a 3 percent base-speed gain per save. Dev Mode can adjust the gain from the next save, stays out of normal records, and disappears when the release switch is off.
Done when: The offline game retains the fixed stage and physical controls. Return Node green and intended red checks, and Edge evidence at 480 by 720 and 900 by 720.

Jobs:
  w01: Implement continuous scoring-wall reflection, a three-round match clock, the final-only hits-landed totals, and both winner and draw results.
  w02: Implement the release-gated Dev Mode speed slider in the actual timed Classic game. Keep dev matches out of normal history and bests.
  w03: Update the tests and supply the offline browser evidence and intended red controls. Write your own why before editing and file it in the return.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: Three 60-second rounds run. Saves score zero. Scoring walls grant one punch to the opposite corner and bounce the live ball at its incoming speed. The clock excludes breaks, shows total match time left, and freezes scoring at the final horn. Totals stay hidden through play and surface only after the final horn.
Done when: Both winners and a draw resolve correctly. The normal build uses a 3 percent base-speed gain per save. Dev Mode can adjust the gain from the next save, stays out of normal records, and disappears when the release switch is off.
Done when: The offline game retains the fixed stage and physical controls. Return Node green and intended red checks, and Edge evidence at 480 by 720 and 900 by 720.
Stop if: Start or branch differs, a path outside the grant is needed, or a negative control fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1704/05.01/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1704.05.01.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1704 01 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1704.05.01.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

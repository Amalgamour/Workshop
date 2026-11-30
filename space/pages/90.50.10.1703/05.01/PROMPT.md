=== WORKSHOP JOB 90.50.10.1703.05.01 ===
Pack hash: 879be15f5ff40b22413f4b481f74d67909dfef83b63aa978963a525d043d9c94 (log entry 7, 2026-11-30T23:36:24Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1703 01 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok1   Start: 9a8af272c90a4bf8d651b92c564dda43712dd35d
Read first: pages/90.50.10.1703/05.01/AGENTS.md (sha256 5e734803196a), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Build a standalone offline preview of Classic boxing ring animation and sound. Builder: Grok-1. Checker: Codex.
Done when: Windows Edge from disk previews a start bell, each side's landed punch, and a 7-6 win for either boxer with no network resources. Use the approved red and blue boxer art. Keep the ring still and preview controls keyboard reachable.
Done when: Each landed punch produces one score increment, one reaction and one short sound. A decision counts both totals first, then the referee visibly raises the winning glove before the winner text. Replay and reset do not leave old cues running.
Done when: Muted and reduced-motion views preserve the score and result. Provide the event and reset contract, identify temporary art, and show intended red and green tests for punch count, tally order and both winners. File the Edge preview evidence and your own why in the return.

Jobs:
  w01: Build the ring preview, bell, two punch cues, tally and both referee decisions. Keep artwork and sound offline. Verify reset, mute and reduced motion. Write your own why before editing. Put the event contract and proof in the return.
May touch: space/reports/classic-animation/index.html,space/reports/classic-animation/animation.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/reports/classic-animation/animation.test.cjs
Done when (face 01): Done when: Windows Edge from disk previews a start bell, each side's landed punch, and a 7-6 win for either boxer with no network resources. Use the approved red and blue boxer art. Keep the ring still and preview controls keyboard reachable.
Done when: Each landed punch produces one score increment, one reaction and one short sound. A decision counts both totals first, then the referee visibly raises the winning glove before the winner text. Replay and reset do not leave old cues running.
Done when: Muted and reduced-motion views preserve the score and result. Provide the event and reset contract, identify temporary art, and show intended red and green tests for punch count, tally order and both winners. File the Edge preview evidence and your own why in the return.
Stop if: start or branch differs, the work needs another path or the network, or a red control fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1703/05.01/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1703.05.01.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1703 01 --branch throwaway/model-pong/grok1 --commit <sha> --file space/.workshop/returns/90.50.10.1703.05.01.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

=== WORKSHOP JOB 90.50.10.1703.05.02 ===
Pack hash: c281e720834b57c089d8ebe4cb8de52dee840a558e14e3c0c6bb2656697ee78b (log entry 17, 2026-12-01T00:23:55Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1703 02 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok1   Start: a47c13fe20652950ed71f572c0520aaf5e2ac3e8
Read first: pages/90.50.10.1703/05.02/AGENTS.md (sha256 c457445b269a), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Make the referee visibly take and raise the winning glove in the Classic demo. Builder: Grok-1. Checker: Codex.
Done when: After both punch tallies finish, the referee reaches the winner, visibly contacts the inside glove, and raises it with the boxer. The referee hand and winning glove meet throughout the lift. No detached glove appears. The correct winner banner follows.
Done when: Verify both winner sides in Windows Edge from disk at 480 px and 900 px. Provide frames or measured hand and glove positions at contact and raised hold. The old demo must fail the contact check. Keep the approved standing sprites, offline single-file demo, sounds, still ring, mute, reduced motion, and reset behavior.

Jobs:
  w01: Repair the reach, contact and lift. Keep the checked tally and sound behavior. Give the checker visual frames or measurements for both sides and widths. Write your own why before editing and include it in the return.
May touch: space/reports/classic-animation/index.html,space/reports/classic-animation/animation.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/reports/classic-animation/animation.test.cjs
Done when (face 01): Done when: After both punch tallies finish, the referee reaches the winner, visibly contacts the inside glove, and raises it with the boxer. The referee hand and winning glove meet throughout the lift. No detached glove appears. The correct winner banner follows.
Done when: Verify both winner sides in Windows Edge from disk at 480 px and 900 px. Provide frames or measured hand and glove positions at contact and raised hold. The old demo must fail the contact check. Keep the approved standing sprites, offline single-file demo, sounds, still ring, mute, reduced motion, and reset behavior.
Stop if: start or branch differs, another path or the network is needed, or the negative check fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1703/05.02/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1703.05.02.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1703 02 --branch throwaway/model-pong/grok1 --commit <sha> --file space/.workshop/returns/90.50.10.1703.05.02.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

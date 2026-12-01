=== WORKSHOP JOB 90.50.10.1704.05.03 ===
Pack hash: 0fd0b56eb92fbca693bd2abc0dce8a0583ea0f93e631d9aa64500bb1cd32cb94 (log entry 25, 2026-12-01T19:06:21Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1704 03 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: f395e82a44a24d527e39b259dbdd5247ce30bb55
Read first: pages/90.50.10.1704/05.03/AGENTS.md (sha256 4df354f529ef), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Refine how Classic reads and handles at speed. Builder: Grok-2. Checker: Codex.
Done when: One bold per-round clock in the centered ring header counts from 60.0 to 0.0. The referee, its reach line and empty result boxes stay absent until the final decision. The court shows a subdued red and blue neuron network, clear glove paddles and a high-contrast ball. Check fixed layout at 480 by 720 and 900 by 720 in offline Edge.
Done when: Each Classic paddle moves at base speed through 100 ms and ramps linearly to 200 percent at 300 ms. Both hands, reversals and aliases work. The motion is frame-rate independent and release, pause, focus changes and rematch clear the boost.
Done when: Rounds launch at 100, 150 and 200 percent. At the standard 3 percent gain, a save adds 3 percent of original base speed and a scoring wall adds 6 percent once. Dev-only sliders cover 0 to 200 percent per additional round and 0 to 10 percent per save, with twice that save increment on scoring walls. Preserve the horn rule and record isolation.
Done when: Packed Node tests pass, targeted red controls fail as intended, and the offline browser check shows both layouts, the complete three-round flow, the clock and the dev and release configurations.

Jobs:
  w01: Give the current round a single bold 60.0-second clock in the ring header. Hide the referee and all result elements until after the final horn, and clear them on Rematch.
  w02: Draw a subdued neuron and synapse network and make the paddles read as outlined red and blue gloves, matching the checked collision bounds. Give the ball a strong silhouette and keep the subtle hit and block cues distinct.
  w03: Implement and test independent hold acceleration for Classic paddles. Use base speed through 100 ms, ramp to 2x at 300 ms and cap there. Integrate elapsed hold time and clear it on interruption.
  w04: Set normal round launch speeds to 6, 9 and 12. Use one additive gain on saves and two on scoring walls, both based on original speed 6. Add the two dev-only sliders and speed readout. Preserve the explicit default-off release gate and horn boundary.
  w05: Write your own why before editing. Return tests, deliberate red controls and offline Edge evidence showing both layouts, both corner outcomes, draw, rematch and both build configurations.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: One bold per-round clock in the centered ring header counts from 60.0 to 0.0. The referee, its reach line and empty result boxes stay absent until the final decision. The court shows a subdued red and blue neuron network, clear glove paddles and a high-contrast ball. Check fixed layout at 480 by 720 and 900 by 720 in offline Edge.
Done when: Each Classic paddle moves at base speed through 100 ms and ramps linearly to 200 percent at 300 ms. Both hands, reversals and aliases work. The motion is frame-rate independent and release, pause, focus changes and rematch clear the boost.
Done when: Rounds launch at 100, 150 and 200 percent. At the standard 3 percent gain, a save adds 3 percent of original base speed and a scoring wall adds 6 percent once. Dev-only sliders cover 0 to 200 percent per additional round and 0 to 10 percent per save, with twice that save increment on scoring walls. Preserve the horn rule and record isolation.
Done when: Packed Node tests pass, targeted red controls fail as intended, and the offline browser check shows both layouts, the complete three-round flow, the clock and the dev and release configurations.
Stop if: Start or branch differs, a path outside the grant is needed, or a negative control fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1704/05.03/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1704.05.03.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1704 03 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1704.05.03.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

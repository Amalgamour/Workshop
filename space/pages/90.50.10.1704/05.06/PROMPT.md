=== WORKSHOP JOB 90.50.10.1704.05.06 ===
Pack hash: 619c8d7d51919501dfcba7e1c1da57edab78b2c5c9a80746459b7002ed62c973 (log entry 54, 2026-12-02T16:47:41Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1704 06 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: 03ea23f191473777abefb0bfebfd7c173c85ee7f
Read first: pages/90.50.10.1704/05.06/AGENTS.md (sha256 be3f0f800b17), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Integrate the checked boxer poses, spirit referee and four Classic sound cues into the offline timed game. Builder: Grok-2. Checker: Codex.
Done when: Guard chooses the matching jab or uppercut. Only the attacker and defender play the corresponding punch and grimace. Saves use the block cue. Motion and sound never change the game score or clock.
Done when: After the final horn, tally the hits, bring in the referee spirit and lift the winning inside glove without moving the boxer's feet. The hand tracks the glove and any hover. Winner text and audio wait for actual lift completion. Draw, mute, reduced motion and Space rematch preserve their rules.
Done when: Pin the checked inputs and produce one HTML that works from disk. Verify both winners, draw, guard transitions, rapid events, mute cancellation, resets and stable layout at 480 by 720 and 900 by 720. Return Node green, intended red, and Edge evidence.

Jobs:
  w01: Connect the checked red and blue boxer pose work to typed punch and block events. Show one connected moving glove and the defender grimace. Clean visible cutout remnants.
  w02: Embed the approved v2 spirit, keep it absent until the final decision, and use a correct hand-to-glove lift and gentle hover with planted boxer feet. Keep the result and reduced-motion sequence.
  w03: Connect the four checked sound cues to real game events. Trigger the winner only after the actual visual lift. Preserve mute and reset cancellation and deduplicate replayed events.
  w04: Write your own why before editing. Return full tests and targeted red controls, offline Edge evidence for both widths and winners, draw and replay, plus input pins and match timing evidence.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: Guard chooses the matching jab or uppercut. Only the attacker and defender play the corresponding punch and grimace. Saves use the block cue. Motion and sound never change the game score or clock.
Done when: After the final horn, tally the hits, bring in the referee spirit and lift the winning inside glove without moving the boxer's feet. The hand tracks the glove and any hover. Winner text and audio wait for actual lift completion. Draw, mute, reduced motion and Space rematch preserve their rules.
Done when: Pin the checked inputs and produce one HTML that works from disk. Verify both winners, draw, guard transitions, rapid events, mute cancellation, resets and stable layout at 480 by 720 and 900 by 720. Return Node green, intended red, and Edge evidence.
Stop if: An input pin differs, another write path is needed, or a negative control fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1704/05.06/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1704.05.06.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1704 06 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1704.05.06.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

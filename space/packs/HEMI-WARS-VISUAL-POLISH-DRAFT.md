# Hemi Wars visual polish pack draft

Page 90.50.10.1704. The checked start candidate is f395e82a44a24d527e39b259dbdd5247ce30bb55 from 1704.05.02. Confirm the branch tip and next pass number at sealing. Draft for Matthew's review. Reconcile his next play-test notes before sealing.

Goal: Make the defending gloves, ball and clock easier to read at game speed. Preserve checked timed Classic mechanics and the existing single-file offline release.

## Why these proposals are in the draft

Claude's cold-start file at D:/Git/Workshop/labs/hemi-wars-test-build.html, SHA-256 db5a522a1864e13f5f577b65d7c6b8f840bf5288bf4ca14086d57b70682463f8, is a read-only visual reference. Matthew reports it took about 10 minutes to build. Its rounded, outlined paddles with bright inner highlights and warm yellow ball are easier to distinguish by shape and color than a solid rectangular bar. See its lines 698-712. It also puts the Pause action in plain view (lines 94-112).

The new pass takes visual ideas from that file. It starts from the checked 1704 return. Claude's 1701 cold-start version implements the old first-to-seven release. Its source marks the Timed Rally targets and launch angles as guesses (lines 139-140). It also changes the speed curve to multiplication (line 425). Log these as reconstruction observations for 1701. They are outside this polish pack.

## Proposed cards

1. Replace the solid paddle bars with compact red and blue glove paddles. Give them a readable cuff, a stable light edge and an inner highlight. Use existing collision bounds for the contact silhouette. Keep the decoration within the visible travel range, and do not imply that a decorative overhang stops the ball. Keep the current dimensions, movement and physics in this pass. At compact width, confirm both edges of each glove remain visible against its own half.
2. Give the ball a warm, high-contrast fill and a thin contrasting edge. A valid paddle save may briefly brighten its glove to reinforce contact. A wall punch may flash the receiving corner briefly. Keep both cues subtle. Reduced motion uses a short static tint. Do not expose running totals. Do not assign new sound triggers here.
3. Give the existing round and match time a fixed slot at the top of the ring, using big tabular digits and room for the round number. Keep the controls and game area still. If both progress and remaining time are shown, make the clock the single main readout. Expose an accessible text equivalent without live-announcing tenths of a second.
4. Optional for Matthew's approval: Surface a clearly labeled Pause/Resume action using the existing clock pause behavior. Keep Serve and Rematch reachable. Verify manual resume, loss of focus, cleared key holds and no time lost while paused.
5. Optional for a separate follow-up: Give Rotated actual top and bottom court colors that follow the corresponding corner and hands. Draw for the wide viewport directly instead of rotating a full wide canvas and clipping it. Keep this out of the first visual pass unless Matthew selects it.

## Proposed Done-when

- Offline Edge at 480 x 720 and 900 x 720 shows both gloves, the ball, the top clock and the primary controls. Check normal and reduced motion. Inspect both paddle edges and compare the rendered contact face with the checked collision bounds.
- Play saves and misses on both sides. Saves flash only the correct glove, points flash only the receiving corner, and score totals remain hidden until the final decision. Test in a batch of fast rallies and confirm cues clear after Rematch.
- The verified horn boundary, speed ramp, round timing, default release setting, Dev Mode isolation, controls and alternate modes pass the existing suite. The pack uses only space/game/index.html and space/tests/paddle-rally.test.cjs plus its normal return. Sound and referee integration use their checked packages in later work.

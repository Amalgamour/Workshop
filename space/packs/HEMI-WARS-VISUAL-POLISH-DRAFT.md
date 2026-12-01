# Hemi Wars visual polish pack draft

Page 90.50.10.1704. The checked start candidate is f395e82a44a24d527e39b259dbdd5247ce30bb55 from 1704.05.02. Confirm the branch tip and next pass number at sealing. Draft for Matthew's review. Matthew's latest play-test notes are below. Keep the pack unsealed for review.

Goal: Keep the ring clear and make the round clock, glove paddles and ball easier to read at game speed. Preserve checked timed Classic mechanics and the existing single-file offline release.

## Why these proposals are in the draft

Claude's cold-start file at D:/Git/Workshop/labs/hemi-wars-test-build.html, SHA-256 db5a522a1864e13f5f577b65d7c6b8f840bf5288bf4ca14086d57b70682463f8, is a read-only visual reference. Matthew reports it took about 10 minutes to build. Its rounded, outlined paddles with bright inner highlights and warm yellow ball are easier to distinguish by shape and color than a solid rectangular bar. See its lines 698-712. It also puts the Pause action in plain view (lines 94-112).

The new pass takes visual ideas from that file. It starts from the checked 1704 return. Claude's 1701 cold-start version implements the old first-to-seven release. Its source marks the Timed Rally targets and launch angles as guesses (lines 139-140). It also changes the speed curve to multiplication (line 425). Log these as reconstruction observations for 1701. They are outside this polish pack.

## Matthew's play-test update

The marked-up image puts the round clock in the centered header inside the ring, directly above the court. The checked build uses total match time and draws a second clock line in the court. The live-play screenshot also shows the block referee at center and an orphan reach line crossing the ring.

A scoring back wall reflects the ball at the same speed and awards one punch. Paddle saves add speed. Normal Classic adds 3% of base speed per save. The Dev Mode slider changes the gain for paddle saves only. This draft keeps those rules. [Wall reflection](https://github.com/Amalgamour/Workshop/blob/f395e82a44a24d527e39b259dbdd5247ce30bb55/space/game/index.html#L1883-L1913) · [Paddle gain](https://github.com/Amalgamour/Workshop/blob/f395e82a44a24d527e39b259dbdd5247ce30bb55/space/game/index.html#L1383-L1404)

## Ball speed and paddle control follow-up

Matthew reports that the ball still feels slow with the Dev Mode slider at 10%. Codex checked the actual slider in the 05.02 HTML in local Edge with scripted collisions. Both configurations launched at speed 6. At 3%, five saves produced 6.18, 6.36, 6.54, 6.72 and 6.90. At 10%, five saves produced 6.60, 7.20, 7.80, 8.40 and 9.00. A point off the back wall did not change speed in either configuration. The slider increases speed on saves by a fraction of base speed. Misses do not build speed. The speed returns to base at each new round. These measurements verify behavior and leave the play-test pacing question open.

Draft a Dev Mode readout for current ball speed and saves this round so a tester can see when the gain applies. Extend the dev-only upper limit to a provisional 30% for the play-test. Compare 3%, 10%, 20% and 30% under the same launch and save fixture. Gather play feedback in the timed Classic match before picking a faster release setting. Keep the release at the checked 3%, keep the existing starting speed, and keep back-wall points speed-neutral in this draft. If the opening still feels slow before the first save, review starting speed separately.

## Proposed cards

1. Move the Classic clock into the centered ring header shown in Matthew's markup. Use a small round label and a bold, high-contrast number with tabular digits, for example Round 1 and 60.0 s. Count down the current round from 60.0 s to 0.0 s. Reset to 60.0 s for each new round and hold it during the pre-round count and pauses. Keep the header the same size through play and the final decision. Remove the duplicate clock inside the court and the other match-total clock. Keep an accessible equivalent without live-announcing tenths.
2. Keep the court clear until the final decision. Hide the referee body, arms, reach line, glove marker, and any empty end-score boxes during the opening, Ready, countdown, play, pause and between-round breaks. Clear them again on Rematch. Only the final decision may show referee art. The approved spirit referee and connected victory pose belong to their checked integration. The block figure is temporary and must never obstruct play.
3. Replace the large flat brain silhouettes with a restrained, static neuron and synapse network behind play. Keep the red and blue side identities. Draw branching paths, junctions and sparse points of light against a dark court. Keep the network low contrast around the ball, paddles and center line, and use subdued nodes so nothing reads as a second ball. Keep the ring and approved boxers.
4. Replace the solid paddle bars with compact red and blue glove paddles. Give them a readable cuff, light edge and inner highlight. Match the visible contact face to the existing collision bounds. Keep the current dimensions and collision bounds. Use the movement curve in the next card. Give the ball a warm, high-contrast fill and thin edge. Use a subtle glove tint on a save and a separate receiving-corner tint on a punch. Use a static tint in reduced-motion play. Keep the totals hidden and leave sound triggers to their own integration.
5. Give each Classic paddle its own held-direction timer. For the first 100 ms of a continuous directional hold, use the current 100% movement speed. From 100 through 300 ms, ramp linearly to 200%. Hold at 200% thereafter. At 200 ms the instantaneous speed is 150%. Use elapsed active input time and integrate over the interval, so movement does not depend on frame rate or key repeat. Releasing, reversing, or pressing both directions clears the boost. Clear movement on game focus loss, pause, match reset, and when a slider takes keyboard focus. Use physical D/F and J/K and the existing aliases. Track direction per paddle so aliases do not stack speed or restart an uninterrupted same-direction hold. Clamp to existing court bounds. Keep alternate-mode tuning as checked for this pass.
6. Options to review before sealing. A visible Pause/Resume action can reuse the checked pause behavior. A separate Rotated art pass can draw top and bottom corner colors directly within the viewport.

## Proposed Done-when

- Offline Edge at 480 x 720 and 900 x 720 shows both gloves, the ball, the top clock and the primary controls. Check normal and reduced motion. Inspect both paddle edges and compare the rendered contact face with the checked collision bounds.
- Check the top header in all three rounds. It shows 60.0 s before live play, drops in tenths while playing, holds when paused, and never shows negative time. At 480 x 720 and 900 x 720 the clock, controls and stage do not shift. No second clock appears inside the court.
- Inspect the ring during intro, countdown, active play, inter-round breaks, final result and Rematch. Verify that no referee part, reach line or placeholder score box is visible before the final horn. Confirm the neuronal branches stay behind play and the ball and both paddles remain easy to follow.
- Play saves and misses on both sides. Saves flash only the correct glove, points flash only the receiving corner, and score totals remain hidden until the final decision. Test in a batch of fast rallies and confirm cues clear after Rematch.
- At 99 and 100 ms the movement factor is 1.0, at 200 ms it is 1.5, and at 300 ms and longer it is 2.0. Verify travel at different frame splits in both directions, fresh taps after a long hold, reversal, simultaneous controls for both paddles, alias handling, bounds, and release after focus moves to the slider.
- Verify the dev readout changes on saves, stays steady through back-wall punches and resets at the next round. Compare controlled gains at multiple settings and confirm the dev controls and readout stay absent in release.
- The verified horn boundary, speed ramp, round timing, default release setting, Dev Mode isolation, controls and alternate modes pass the existing suite. The pack uses only space/game/index.html and space/tests/paddle-rally.test.cjs plus its normal return. Sound and referee integration use their checked packages in later work.

# Hemi Wars visual polish pack draft

Page 90.50.10.1704. The checked start candidate is f395e82a44a24d527e39b259dbdd5247ce30bb55 from 1704.05.02. Confirm the branch tip and next pass number at sealing. Draft for Matthew's review. Matthew's latest play-test notes are below. Keep the pack unsealed for review.

Goal: Keep the ring clear and make the round clock, glove paddles and ball easier to read at game speed. Keep the checked match timing and scoring boundaries and add the revised speed rules below. Deliver the existing single-file offline release.

## Why these proposals are in the draft

Claude's cold-start file at D:/Git/Workshop/labs/hemi-wars-test-build.html, SHA-256 db5a522a1864e13f5f577b65d7c6b8f840bf5288bf4ca14086d57b70682463f8, is a read-only visual reference. Matthew reports it took about 10 minutes to build. Its rounded, outlined paddles with bright inner highlights and warm yellow ball are easier to distinguish by shape and color than a solid rectangular bar. See its lines 698-712. It also puts the Pause action in plain view (lines 94-112).

The new pass takes visual ideas from that file. It starts from the checked 1704 return. Claude's 1701 cold-start version implements the old first-to-seven release. Its source marks the Timed Rally targets and launch angles as guesses (lines 139-140). It also changes the speed curve to multiplication (line 425). Log these as reconstruction observations for 1701. They are outside this polish pack.

## Matthew's play-test update

The marked-up image puts the round clock in the centered header inside the ring, directly above the court. The checked build uses total match time and draws a second clock line in the court. The live-play screenshot also shows the block referee at center and an orphan reach line crossing the ring.

A scoring back wall reflects the ball at the same speed and awards one punch. Paddle saves add speed. Normal Classic adds 3% of base speed per save. The Dev Mode slider changes the gain for paddle saves only. The revised speed rules below replace the wall-speed and round-launch behavior. [Wall reflection](https://github.com/Amalgamour/Workshop/blob/f395e82a44a24d527e39b259dbdd5247ce30bb55/space/game/index.html#L1883-L1913) · [Paddle gain](https://github.com/Amalgamour/Workshop/blob/f395e82a44a24d527e39b259dbdd5247ce30bb55/space/game/index.html#L1383-L1404)

## Classic speed and Dev Mode

The 05.02 baseline used launch speed 6 in every round. A measured 10% slider setting reached 9 after five paddle saves. Back-wall punches preserved the incoming speed. The revised Classic rules are below.

| Event | Normal Classic | Dev Mode |
| --- | --- | --- |
| Round launch | Round 1 starts at 100%, Round 2 at 150%, and Round 3 at 200% of the original Classic launch speed. Discard speed carried from the previous round. | Separate round-start increase slider from 0% to 200% per additional round, default 50%. For round n, the multiplier is 1 + (n - 1) times the selected increase as a decimal. At 0% all starts match. At 200% the starts are 100%, 300%, and 500%. Apply a changed setting at the next round launch. |
| Paddle save | Add 3% of the original Classic base speed. No punch lands. | Keep the separate save-gain slider at 0% to 10%. Its next-save behavior stays additive to the current speed, using the original Classic base speed for the increment. At 0%, saves add no speed. |
| Scoring back wall | Award one punch to the opposite corner, reflect the ball into play, and double its incoming speed once. | Same wall rule. The paddle-save slider has no effect on this doubling. |
| Normal wall or horn | A normal wall changes only direction. A crossing at or after the horn gives no punch and no speed boost. | Same rule. |

Show the current ball speed and saves this round in Dev Mode. Label the sliders "Round-start increase per round" and "Speed gain per paddle save". Show the three launch percentages next to the round slider. Keep both sliders and the readout absent in the release. Dev Mode matches stay out of normal records.

Repeated scoring-wall doubles are exponential. Five punches without a save multiply speed by 32. Check high-speed collisions and repeated punches before sealing. The draft uses a literal 2x per valid back-wall punch and leaves a playable speed ceiling open for Matthew's review. The collision loop must remain responsive and must preserve the first event at the clock boundary. It cannot take one unbounded number of steps proportional to speed. If the exact behavior requires a speed ceiling or another rule change, record the result and bring that choice back before packing.

## Proposed cards

1. Move the Classic clock into the centered ring header shown in Matthew's markup. Use a small round label and a bold, high-contrast number with tabular digits, for example Round 1 and 60.0 s. Count down the current round from 60.0 s to 0.0 s. Reset to 60.0 s for each new round and hold it during the pre-round count and pauses. Keep the header the same size through play and the final decision. Remove the duplicate clock inside the court and the other match-total clock. Keep an accessible equivalent without live-announcing tenths.
2. Keep the court clear until the final decision. Hide the referee body, arms, reach line, glove marker, and any empty end-score boxes during the opening, Ready, countdown, play, pause and between-round breaks. Clear them again on Rematch. Only the final decision may show referee art. The approved spirit referee and connected victory pose belong to their checked integration. The block figure is temporary and must never obstruct play.
3. Replace the large flat brain silhouettes with a restrained, static neuron and synapse network behind play. Keep the red and blue side identities. Draw branching paths, junctions and sparse points of light against a dark court. Keep the network low contrast around the ball, paddles and center line, and use subdued nodes so nothing reads as a second ball. Keep the ring and approved boxers.
4. Replace the solid paddle bars with compact red and blue glove paddles. Give them a readable cuff, light edge and inner highlight. Match the visible contact face to the existing collision bounds. Keep the current dimensions and collision bounds. Use the movement curve in the next card. Give the ball a warm, high-contrast fill and thin edge. Use a subtle glove tint on a save and a separate receiving-corner tint on a punch. Use a static tint in reduced-motion play. Keep the totals hidden and leave sound triggers to their own integration.
5. Give each Classic paddle its own held-direction timer. For the first 100 ms of a continuous directional hold, use the current 100% movement speed. From 100 through 300 ms, ramp linearly to 200%. Hold at 200% thereafter. At 200 ms the instantaneous speed is 150%. Use elapsed active input time and integrate over the interval, so movement does not depend on frame rate or key repeat. Releasing, reversing, or pressing both directions clears the boost. Clear movement on game focus loss, pause, match reset, and when a slider takes keyboard focus. Use physical D/F and J/K and the existing aliases. Track direction per paddle so aliases do not stack speed or restart an uninterrupted same-direction hold. Clamp to existing court bounds. Keep alternate-mode tuning as checked for this pass.
6. Implement the Classic round launch speeds, both Dev Mode sliders, the speed readout and the scoring-wall double described above. Retain the checked horn boundary, hidden totals and fixed stage.
7. Options to review before sealing. A visible Pause/Resume action can reuse the checked pause behavior. A separate Rotated art pass can draw top and bottom corner colors directly within the viewport.

## Proposed Done-when

- Offline Edge at 480 x 720 and 900 x 720 shows both gloves, the ball, the top clock and the primary controls. Check normal and reduced motion. Inspect both paddle edges and compare the rendered contact face with the checked collision bounds.
- Check the top header in all three rounds. It shows 60.0 s before live play, drops in tenths while playing, holds when paused, and never shows negative time. At 480 x 720 and 900 x 720 the clock, controls and stage do not shift. No second clock appears inside the court.
- Inspect the ring during intro, countdown, active play, inter-round breaks, final result and Rematch. Verify that no referee part, reach line or placeholder score box is visible before the final horn. Confirm the neuronal branches stay behind play and the ball and both paddles remain easy to follow.
- Play saves and misses on both sides. Saves flash only the correct glove, points flash only the receiving corner, and score totals remain hidden until the final decision. Test in a batch of fast rallies and confirm cues clear after Rematch.
- At 99 and 100 ms the movement factor is 1.0, at 200 ms it is 1.5, and at 300 ms and longer it is 2.0. Verify travel at different frame splits in both directions, fresh taps after a long hold, reversal, simultaneous controls for both paddles, alias handling, bounds, and release after focus moves to the slider.
- Verify normal launch speeds of 6, 9 and 12. Verify Dev Mode round-start settings at 0%, 50% and 200%, and save settings at 0%, 3% and 10%. Changing the round setting takes effect at the next round launch. Changing the save setting takes effect at the next save.
- Verify both scoring walls land one punch, reverse the ball and double speed once. Test several consecutive wall hits, fast paddle interception, a normal wall bounce, and hits before, at and after the horn. The dev readout follows both speed changes and resets to the next round launch. Verify the release omits both controls and the readout.
- The verified horn boundary, round timing, default release setting, Dev Mode isolation, controls and alternate modes pass the existing suite. The pack uses only space/game/index.html and space/tests/paddle-rally.test.cjs plus its normal return. Sound and referee integration use their checked packages in later work.

# Grok-1 boxing poses

Build four reusable pixel-art animations in the standalone Classic animation preview. Start from the checked 1703.05.02 demo at 4d493b4e969271bdfe27a2f5943d2b64615e47b4. Keep the approved boxers recognizable.

## Work cards

1. Jab. Show a short, straight lead-glove strike with a quick return to guard. Keep the boxer planted.
2. Uppercut. Dip, then drive the glove up on a tight rising path and recover to guard. Give it a distinct silhouette and motion from the jab.
3. Hit reaction. Make one grimacing face and a short recoil on contact. Use that pose for either boxer. Mirror the direction and recolor the corner gear, including shorts and gloves, without recoloring the brain or skin.
4. Victory. Raise the inside glove with a clearly visible winning smile. Support either winner. Keep the body and feet planted and expose the glove anchor so the spirit referee can follow it in the later integration.

Build each pose once and reuse its timing, geometry and face frames for red and blue. Keep the visual work embedded in the demo HTML. Use the existing standing sprite art as the baseline. Use a shared palette or recolorable pose parts for corner gear. Do not use a whole-sprite hue shift. Provide keyboard-reachable previews for either color for all four animations. Keep the preview stage fixed. Include reduced-motion equivalents and keep reset or a second preview from leaving old cues active.

Expose a small integration contract in the return. Include events and parameters, frame or phase timings, the strike contact point, the victory glove anchor, red/blue mirroring, and reset. The timed Classic game will supply the landed-punch event and winner later. The game and spirit referee integration belong to a later pass. Use the approved referee sheet as a read-only placement reference if needed. [Spirit referee v2](https://github.com/Amalgamour/Workshop/blob/8fc1cbc5c500b98f550f317058906ec46eb6d652/space/reports/hemi-wars-spirit-referee-v2.png)

Write your own why before editing and quote it in the return.

## Done when

- Offline Edge previews jab, uppercut, grimace and victory for red and blue. Jab and uppercut read as different moves. The grimace faces the right way for each corner. Victory shows a smile and a raised inside glove with planted feet.
- Capture the contact or peak pose for each move and verify both colors at 480 px and 900 px. Record frames or measurable positions in the return. Verify keyboard controls, stable layout, reduced motion and clean interruption.
- Run node --test space/reports/classic-animation/animation.test.cjs. Keep the checked behavior in the demo. Add regressions for distinct strike paths, shared mirrored hit reaction and color mapping, and the planted victory pose and glove anchor. Prove each new check catches its intended failure with an isolated negative control.
- Return only the two allowed demo paths and the standard wf return. Include the animation interface and note any visual approximation that the integration must account for.

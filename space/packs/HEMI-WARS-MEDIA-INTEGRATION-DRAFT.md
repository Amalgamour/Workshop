# Hemi Wars Classic media integration

Page 90.50.10.1704. Follow the sealed [05.06 pack](../pages/90.50.10.1704/05.06/PACK.md). Grant only space/game/index.html and space/tests/paddle-rally.test.cjs plus the standard wf return. All media inputs are read-only pins.

## Inputs

- Game start: checked 1704.05.05 at 03ea23f191473777abefb0bfebfd7c173c85ee7f. [Guard check](../reports/1704-05.05-CHECK.md). Use its event contract for attacker, defender and punch type. Carry fixed clock, continuous ball play, hidden totals and Space-to-rematch.
- Boxer poses: checked 1703.05.04 commit c4f2a47a54a11002ea318c60dd1576908caec39a, space/reports/classic-animation/index.html. Use the connected pose geometry and the visible raised glove anchor. Clean cutout flecks during integration. [Animation check](../reports/1703-05.04-CHECK.md)
- Spirit referee: approved design v2 at 8fc1cbc5c500b98f550f317058906ec46eb6d652, space/reports/hemi-wars-spirit-referee-v2.png. Check SHA-256 c5643024e11dff846999b2ad1ba6d770bf3e82b23a2d0ff7d8fdb1d20154b54e before embedding. Use neutral, reach and lift poses with one continuous gentle hover. [Art and hover brief](HEMI-WARS-POLISH-INTAKE.md#referee-revision-2-and-idle-hover)
- Sound: checked 1705.05.03 at 120dd54e5dd41aac8ac677aded4130e0bfaf421b, space/reports/classic-sound/index.html. [Sound check](../reports/1705-05.03-CHECK.md). [Cue sheet](../reports/classic-sound/CUES.md)

## Work cards

1. Adapt the checked pose preview to the live ring. Trigger the attacker's jab or uppercut from the typed punch event and one grimace on the defender. A paddle save remains a block. The presentation must never change game state or delay collisions. Replace overlapping cues cleanly without leaving a spare glove or a fragment of a prior pose.
2. Replace the temporary referee in the final decision. At the horn, freeze gameplay and reveal the totals. After the tally, bring in the spirit, take the correct inside glove, and raise it. Match the hand and glove anchors through the lift and hover. Keep the boxer's feet planted. Then reveal the winner. On a draw leave both gloves down. Remove all obsolete referee and reach artifacts. Reduced motion snaps to stable poses while preserving result order.
3. Wire the four checked sound cue IDs to first match launch, valid paddle save, scoring back wall, and winner reveal after the lift. Start with three dings and finish with the 8-bit stinger and crowd. One cue per event. Draw and normal wall are silent for winner and impact cues respectively. Use completion of the actual visual lift to authorize the winner cue. Do not use the sound preview's independent timer as a proxy for that completion. Mute during lift must invalidate the pending authorization, even if the player unmutes before reveal. Cancel pending or active cues on mute or reset. Keep the suggested round-end and resume cues outside this pass.
4. Embed the approved assets and sound source in the single HTML. Test both corners, guard depletion and recovery, high-speed contact, both winners, a draw, space rematch, mute, reduced motion, no external resources, and no stage shift at 480 x 720 and 900 x 720. Return Node green, red controls at their intended assertions, Edge pose and sound evidence, and the asset pins. Verify no score, sound tail or animation leaks between matches.

## Release gate

Require a playable offline download and independent visual and audio checks before preparing the public release. Keep the mechanics tuning and public hosting out of this pass.

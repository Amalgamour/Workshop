# Hemi Wars guard and pace draft

Page 90.50.10.1704. Candidate start f142c4e55274be627fecc94ab82b18b2da79fe15, the checked 05.04 clock repair. Confirm the actual branch tip when a builder is available. This is a draft.

## Pace and Dev Mode

The checked game has three rounds and launch speeds of 6, 9 and 12. The current wall gain is twice the paddle-save gain. This draft replaces that wall gain with a guard event. A scoring wall still reflects the live ball and awards one punch to the opposite boxer. It preserves incoming speed. Paddle saves keep the existing additive speed gain. A non-scoring wall still changes direction only. At or after the horn a wall gives no punch or guard change.

Add a separate dev-only Max ball speed slider. The proposed test range is 100% to 1000% of original Classic base speed, with the absolute value and live speed visible. Apply the cap to each round launch and to speed gains. Lowering it during play clamps the ball at the next simulation update and preserves direction. Raising it raises the ceiling while the usual launch and save rules still determine gained speed. Test the cap below a configured round-three launch and show the effective launch speed in the readout. Keep the existing round-start and paddle-save sliders. The release control stays off and dev matches stay out of ordinary records.

Set the next normal round starts to 100%, 125% and 150% of the original base speed. With base 6 these launches are 6, 7.5 and 9. Keep the base speed and the three round-start multipliers as named values together in one Classic tuning block. The launch code and Dev Mode readouts should derive their numbers from that block. Use the configured round starts by default. With the Dev Mode round slider set to an explicit override, its default comparison setting is +25 percentage points per round. The override applies on the next round launch.

Matthew reports about 95% misses in round three of the checked 100%, 150%, 200% build. Compare that play-test observation with the revised first launch and later-round pacing using the same player and a comparable max-speed setting. Record saves and misses by round. Treat 95% as player feedback and keep the release cap open until the next play-test.

## Guard and punch type

Each boxer starts a match with 3 guard points and zero consecutive blocks. Track them independently. A scoring wall is a miss for the boxer defending that wall. Reset that boxer's block streak on the miss. If the boxer had guard before contact, the attack is a jab and the defender loses one guard point. A hit that removes the last guard point is a jab. Each following miss at zero guard is an uppercut until the defender restores guard. Jab and uppercut each award one punch. Score stays hidden until the final result.

A valid paddle save increments only that boxer's block streak. Three consecutive saves by that boxer restore one guard point, capped at 3. Clear the streak after that set of three. Opponent events and ordinary wall rebounds leave the streak alone. This draft treats a round break the same way. The next round carries guard and the unfinished block streak. Rematch restores both boxers to 3 guard and zero streaks.

Guard is an internal match rule in this draft. Expose the typed hit event with attacker, defender and jab or uppercut so the animation integration can consume it. Use the checked presentation until that integration. A block still lands no punch.

## Space-to-rematch

At a completed Classic decision, a fresh Space press resets the match, without needing to click Rematch. It returns the player to Ready at round one and 60.0 s. Release Space before it can serve again. A held Space or repeated key event cannot reset and launch in one action. Keep the button for mouse users. Preserve keyboard behavior for settings inputs, and verify Space works from the ordinary game focus and when Serve has retained focus from the last match. During active play Space must not reset the match.

## Proposed Done-when

- With both boxers starting at 3 guard, miss four times on one side. Observe three jabs, then an uppercut. The other side's guard is unchanged. Verify another uppercut at zero guard, then two blocks followed by a miss. That miss cancels the partial recovery. After three blocks in a row, that boxer has one guard and takes a jab on the next miss. Mirror the test for the other side.
- Verify guard carries through round breaks and resets on Rematch. Saves, normal wall rebounds, and events on the other side cannot award a point or consume the wrong side's guard. Verify the exact horn boundary and hidden score.
- Test release and dev in offline Edge. Verify 6, 7.5 and 9 for normal round starts. Change the round-start tuning values in a scratch copy and prove the starts and readouts follow them. Compare several max speed settings under the same launch and save fixture. Confirm a back-wall punch preserves speed, the cap applies to launches and saves, slider changes leave no stale boost, and release shows no dev controls.
- After either winner and a draw, Space returns to Ready, 60.0 s, zero punches and full guard. Holding Space cannot start the next match. Confirm a new Space press can serve and the ring stays steady at 480 x 720 and 900 x 720.

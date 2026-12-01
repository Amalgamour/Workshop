# Hemi Wars Classic polish intake

[Workshop page 90.50.10.1704](../pages/90.50.10.1704/05.md), title hemi-wars-polish. Matthew initialized the page. Codex leads the throwaway polish track. Grok-2 takes the first mechanics pack.

Start from checked game commit d62a4ecd49e946ee91f98b135306c1f886a940d5. The baseline is the offline single-file Hemi Wars Classic game. The release check records the tests and Windows Edge evidence for that starting point. [Game baseline](https://github.com/Amalgamour/Workshop/blob/d62a4ecd49e946ee91f98b135306c1f886a940d5/space/game/index.html) · [Release check](../reports/1701-05.12-CHECK.md)

Page 1701 holds the original build and its seated 05 reconstruction work. Track play-test feedback and future polish here. The gaming website is the intended release destination after Matthew reviews the polished build. The release site and publication are pending.

## File grant

- space/game/index.html
- space/tests/paddle-rally.test.cjs

Use the design below with the first pass boundary. Use the existing throwaway builder branches and check the live claims before dispatching any worker. Expand the proposed grant through Matthew or Prima if an accepted change needs additional files.

## Play-test queue

| ID | What Matthew observed | How to reproduce | Desired result | Status |
| --- | --- | --- | --- | --- |
| | P01 | The referee is a stick figure. | Finish a Classic match. | A slim brain spirit appears for the final decision and raises the winning boxer's arm. | Sprite draft ready for review |
| P02 | The ball resets on every miss and the match ends at seven. | Miss with either paddle. | The ball stays live across misses in a three-round timed boxing match. | Drafted |
| P03 | The score is shown throughout play. | Open the Classic ring. | Clock and round number during play. Hits landed appear after round three. | Drafted |
| P04 | Matthew needs to tune the speed ramp in the revised Classic rules. | Play three-round Classic in the test build. | A labeled Dev Mode speed slider with an off switch for release. | Drafted |

When a change is ready to pack, give it an observable Done-when and identify which checked behavior it touches. For a regression, reproduce it on the checked baseline and verify the repair in the returned build. Record play-test evidence for visual or interaction polish.

## First polish design

Classic is a three-round boxing match. Use 60 seconds of live play per round as the first tuning value. Show the current round and time remaining in the match above the ring. Pause that clock between rounds. Use the existing countdown to launch each round. Provisional defaults are to start each new round at base speed, carry landed hits through all three rounds, and call an equal final total a draw.

The red and blue back walls are scoring surfaces. A paddle save deflects the ball and lands no punch. When the ball crosses a scoring wall, award exactly one hit landed to the opposite boxer. Reflect the ball into play from that collision and continue the same clock and acceleration. No re-serve, countdown or reposition on a miss. Preserve the checked Classic paddle-hit acceleration within the round. Back-wall impacts preserve the built-up speed. Keep collision resolution ordered even at higher speeds so a single crossing cannot count twice or skip a paddle. A hit at or after the final horn does not score.

During rounds and the breaks, omit cumulative hit totals and any winner announcement from the court, score boxes, status and accessibility text. At the final horn freeze scoring and play. Reveal both totals as hits landed, then bring in the referee spirit. The ref takes the winning boxer's inside glove and raises that arm before announcing the winner. Mirror the pose for either boxer and keep the boxer planted. On a draw, keep both gloves down. Preserve the sequence in muted and reduced-motion play. Rematch clears the timer, totals, and referee.

### Dev Mode speed slider

Provide a clearly labeled Dev Mode switch in the test build. When switched on, show a Classic slider labeled "Speed gain per paddle save" with a live percentage readout. Reuse the existing tuning range of 0.5% to 10% in 0.5 percentage-point steps, starting at the checked 3%. The tester still plays the three-round Classic rules with the same clock, scoring, wall bounce and decision. Apply changes on the next paddle save. Use the selected rate for future speed increments and preserve speed already earned. Keep Dev Mode matches out of normal history and personal bests. Enter or leave Dev Mode from Ready or Rematch, so a match cannot switch record categories midstream.

Gate the dev controls with a release configuration switch. With it off, the Dev Mode entry and slider are absent from the UI and keyboard tab order. The release always uses the standard Classic ramp, even if the browser retains an older dev preference. Verify both builds. In the test build, play two slider settings and measure the next save's speed increment, then verify no dev match gets written to ordinary records. In the release build, confirm the 3% increment and ordinary record saving.

### Draft referee art

[Transparent spirit referee pose sheet](../reports/hemi-wars-spirit-referee-draft.png). SHA-256 4824110329ce3bdd729bd62aa0d47492f34fc174d023045b9f8420909e59cf2d. Built-in ImageGen, with Matthew's current result-screen screenshot used as the style and scale reference. Draft poses are neutral hover, reach and lift. Mirror the reach and lift for the other side. Crop to a shared body anchor so the referee stays put during the pose change. Align the referee's hand with the boxer's glove and use a separate boxer-arm pose so the body does not rise.

Generation prompt

> Use case: stylized-concept. Asset type: game sprite pose sheet for Hemi Wars Classic. The input screenshot is style and scale reference only. Generate a new unique character, a slim anthropomorphic brain spirit who referees a retro arcade boxing game. Match the crisp intentional 16-bit pixel clusters, chunky dark outlines and limited palette used by the two brain boxers at the edges of the reference. Make the referee recognizable as a folded brain in a natural narrow silhouette with an expressive calm face, thin but substantial arms, pale mint and ivory markings on a black and white striped official's shirt, tapering into a short wispy ghost tail in place of legs. Spectral cyan accent, opaque readable core, subtle halo, purely neutral neither red nor blue. Three separate full-body sprites of the SAME referee at the same pixel scale and baseline in a wide row with generous equal spacing: left sprite neutral hovering with hands low; middle sprite reaching one arm horizontally toward image-left at boxer-glove level, hand posed to take the glove; right sprite raising that same image-left arm high, with a clear point of hand contact for a separately layered boxer glove. The right-winning poses can use mirrored assets. Clear silhouette and readable at small size. True alpha-transparent background, with no checkerboard painted in. Render only these three referee sprites. No other characters, ring, props, UI, labels, pose borders, watermarks or text.

### Referee revision 2 and idle hover

[Refined transparent pose sheet](../reports/hemi-wars-spirit-referee-v2.png). SHA-256 c5643024e11dff846999b2ad1ba6d770bf3e82b23a2d0ff7d8fdb1d20154b54e. Use this revision for the spirit. Built-in ImageGen edited the original sheet, preserved above as the source reference.

When the spirit appears at the final decision, start a slow vertical hover. Start with a 2 CSS px amplitude and a 3 second cycle. Use the same continuous hover offset across hover, reach and lift poses so changing sprites does not restart the motion. While she holds the glove, use her hand's moving anchor for the boxer arm and keep the boxer's body and feet planted. Animate the sprite inside the fixed stage, so the ring and controls stay still. Reduced motion holds the hover offset at zero while preserving the result sequence.

Revision prompt

> Use case: identity-preserve. Edit the attached Hemi Wars 16-bit pixel art game sprite sheet. Keep the same three full-body poses in the same order, shared baseline and scale, face and brain folds, mint ghost tail, halo, palette, outlines, thin arms, whistle and fully covered black-and-white referee uniform. Make the adult feminine referee read a little more feminine through a subtly fuller, naturally curved chest beneath the modest striped shirt, slightly shaped waist, and very subtle soft cheek and eyelash detail. The change should be restrained and read at game sprite size. Keep the exact pose intent: neutral hover, horizontal reach toward image-left to take a glove, raised image-left hand for the winner lift. Maintain generous transparent separation and margins and no cropping. Make the background genuinely alpha-transparent. No labels, decorative text, ring or added characters.

### Checks to carry into the pack

- Save on either paddle and verify no punch. Miss on each side and verify one punch for the other corner, an immediate return toward play, and no loss of accumulated speed. Repeat at high speed and near a corner to catch double scores and missed collisions.
- Advance the clock through all three rounds. Verify the timer and round indicator, paused inter-round countdowns, scores carried across breaks, a locked final score, and no points added after the final horn.
- Check the rendered court and accessible announcements. Only the final result exposes the totals. The referee appears only after the final horn. Check both glove lifts, a draw, muted and reduced-motion play, and a clean rematch. Sample the hover at different times within one held pose. Verify visible drift, steady ring bounds, and hand-to-glove contact during the hover for either winner.
- Recheck the stable stage in offline Edge at 480 x 720 and 900 x 720. Keep the final result and primary controls visible within the same stage.

Match audio is designed and previewed on the separate [Classic sound page brief](../reports/classic-sound/CUES.md). Pin its checked return before integrating replacement cues.

## First pass boundary

1704.05.01 starts from Grok-2 branch commit 95ad5b4bd08fca096f140b75e94e98fcd8cca9d2. Its game and test files match the accepted 1701 release. The later docs in that commit belong to the independent rebuild and stay outside this pass. Change only the game HTML and its tests, plus the standard wf return.

Implement the live ball, round clock, hidden scoring, final decision and Dev Mode as specified above. Use 60 seconds of live play per round, three rounds, a 3% base-speed increment per paddle save in normal play, base-speed resets only at round boundaries, and a draw for tied final totals. Show total match time left and the current round while playing. Stop the clock for the countdown and breaks. Serve once at the start. Use the existing countdown for automatic transitions into rounds two and three. A scoring wall gives one punch and reflects the ball without resetting it or altering its speed. A normal wall is quiet and scores nothing. At an exact horn tie, the horn wins.

Use the existing local art and cues for this mechanics pass. Preserve the final announcement order. Reveal the hits-landed totals after the final horn, then run the existing result presentation. Skip the lift on a draw. The new spirit, boxer poses and audio have their own inputs and will be integrated after checks. Keep the checked alternate modes, physical controls, fixed stage, offline file, mute and reduced-motion behavior. Dev Mode uses the selected additive rate starting on the next paddle save, with no retroactive speed change and no normal record writes. Release mode always uses the standard rate even with stale dev state.

Return green Node tests and deliberate red controls for a miss resetting play, a premature score leak, and a dev setting affecting release play or records. Use an isolated test copy for negative controls. In Edge from disk, verify the 480 x 720 and 900 x 720 layouts, a final decision for both corners, a draw, rematch, and dev-on and release-off behavior. Fast-forward the clock with deterministic fixtures for repeated end-to-end checks and document the timing evidence.

See the [visual polish pack draft](HEMI-WARS-VISUAL-POLISH-DRAFT.md) for proposed improvements from the cold-start game. Review it after the current Grok-2 repair returns.

The next [guard and pace draft](HEMI-WARS-GUARD-POLISH-DRAFT.md) covers the Dev Mode speed ceiling, guard and punch type, and Space-to-rematch.

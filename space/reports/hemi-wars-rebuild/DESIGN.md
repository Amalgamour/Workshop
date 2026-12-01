# Hemi Wars Classic design

This is the stage, art, sound, and reading order for commit `d62a4ecd49e946ee91f98b135306c1f886a940d5`.
The behavior contract is SPEC.md.
The build order is BUILD-AND-VERIFY.md.
Older storyboard notes lose where this checked release differs.

## 1. One fixed stage

The opening, the court, and the decision share one ring section.
The canvas is inside the ring floor.
Serve, Rematch, and the short control line sit in a bar at the end of that same section.
The stage is in normal flow.
Do not pin it with `position: fixed`.
Skip uses `visibility: hidden` after the intro, so its box still takes space.
The winner banner is absolute, so it does not push the court.
The stage bar has a fixed height.
Countdown, play, decision, and rematch must not move the court or Serve.

The checked Edge 158 measurement, with scrollY 0, was:

| Viewport | Court top to bottom | Serve top to bottom | Stage shift |
| --- | --- | --- | --- |
| 480 by 720 | 249 to 451 | 485 to 529 | 0 CSS px |
| 900 by 720 | 249 to 511 | 545 to 589 | 0 CSS px |

A rebuild that uses the sizes below should land on those rects in the same browser.
The proof is that the full court and a keyboard-reachable Serve fit in the first screen at both sizes, before and after Skip and Rematch, with no scrolling.
Do not prove this in a window taller than 720.
A tall window hid the 05.11 overflow.

## 2. Sizes

The page background is `#071526`.
The text is `#f6f1e7`.
The font is system-ui.
The main column is at most 800 wide, with 16 padding.
The title is 28 px, with 8 px under it.
The intro line and the fight line are each 32 px tall, with 8 px under each.
Skip is a normal button and keeps an 8 px bottom margin.
The ring floor is 340 px tall, or 280 px when the viewport is at most 720 wide.
Its border is 10 px and its box sizing is border-box.
Its overflow is hidden.
The canvas is absolute, centered, 46 px from the top of the floor.
Its height is the floor content height minus 58 px.
Its width follows the 800 to 450 ratio, and it cannot exceed the floor width minus 24 px.
The stage bar is 52 px tall, with 8 px above it.
Its buttons do not add an extra margin.
The control line in the bar is 40 px tall, 15 px type, and it clips instead of growing the bar.

Below the ring, the score, diagram, keys, bests, rally, and status may extend past 720.
They are not the fit test.
The rally, status, cue, and bests lines reserve 78 px so later text does not jump.
Do not put that 78 px minimum on the short control line inside the stage bar.

## 3. Reading order

The title comes first.
Then the question, the fight line, and Skip.
Then the floor: Red score, winner banner, Blue score, the reach line, the canvas, Red, the referee, and Blue.
Then the stage bar: the short control line, Serve, and Rematch.
Then the rest of the page.
Serve is a real button with the default tab stop.
After Skip, the first Tab from the page lands on Serve.
The center of Serve is the Serve button itself, not a neighbor covering it.

## 4. Court paint

Paint the two brain halves before the paddles and the ball.
The left half is `#d4537e`.
The right half is `#3c8cc4`.
Each half is a filled lobe from the center line.
The left lobe uses these canvas points, with w and h as the internal court size.
Start at mid, 28.
Curve through w times 0.34, 18 and w times 0.12, 48 to 34, h times 0.22.
Curve through 12, h times 0.4 and 18, h times 0.62 to 48, h times 0.78.
Curve through w times 0.16, h minus 18 and w times 0.34, h minus 8 back to mid, h minus 28.
The right lobe mirrors those x positions from the right edge.
Inside each lobe, stroke two folds in `rgba(7, 21, 38, 0.45)` with a 4 px line.
The left folds run from w times 0.18, h times 0.3 through the control points to w times 0.36, h times 0.58, and from w times 0.14, h times 0.62 to w times 0.42, h times 0.8.
The right folds mirror them.

The court fill behind the lobes is `#123056`.
The left paddle is `#ff6b5a`.
The right paddle is `#2ec4b6`.
The ball is `#f6f1e7`.
Boxing totals on the canvas use `#ffb4c0` for Red and `#b7d4ff` for Blue, at 26 percent and 74 percent of the width.
The canvas also paints the current message along the bottom.
That message is the same string as the status line.
Set the canvas accessible name to that same string every paint.
The top canvas banner is `First to 7` in boxing, plus the Classic key line.
It is not the winner announcement.

The center line is a dark 8 px stroke and a dashed `#f6f1e7` stroke.
Rotated play draws that line across the court instead of down it.

## 5. Ring paint

The ready floor is tan, `#e0b06a` into `#c4844a`, with three cream ropes.
The ropes are 8 px bands of `#f4efe4` at 58, 92, and 126 px.
The conflict floor is `#1c140f` with no ropes.
Scores sit at the top of the floor, Red on the left and Blue on the right.
Each score is cream `#fffdf8` with dark type `#1c140f`.
Red's box is bordered `#c62828`.
Blue's box is bordered `#1565c0`.
During a decision the numbers read as punches out of 7, such as `7/7`.
During an ordinary punch they are the live punch count without the denominator.

The winner banner is centered at the top.
It is empty and transparent until it has text.
Then it is cream with a dark border.
Its live region is polite.
It is the only live region.

Boxers stand on the floor, Red at the left and Blue at the right.
In the conflict intro both stand near the center.
Red is shifted 90 px left of center.
Blue is shifted 30 px left of center.
A jab moves Red 22 px toward Blue, or Blue 22 px toward Red.
A reaction moves the other boxer 14 px away.
The raised pose moves that boxer's fighter up 36 px, or 26 px when the viewport is at most 720 wide.
Reduced motion removes those transitions.

## 6. Approved sprites

Obtain `space/reports/brain-boxers-draft.png` from commit `6da203429010e71da0deeab0e6d8fbde13e37cfc`.
The SHA-256 of the PNG bytes is `8357c2367b65314c4693638b5c5798252bb5627b9607f13fdca6381c8fee6513`.
The decoded length is 1051505.
The sheet is 1774 by 887.
Do not generate a replacement.
Embed it as one `data:image/png;base64` URL in CSS.
The background size is 1774 by 887.
The red window is 685 by 887 at background position -95, 0.
The blue window is 694 by 887 at background position -986, 0.
Scale the painted sprite by 0.2, and by 0.15 when the viewport is at most 720 wide.
Keep the pixels crisp.
The frame clips the scaled sprite.

The contact glove is an empty box on the sprite, not a second drawing of the glove.
Red's box is at left 82.48 percent, top 40.81 percent, width 15.18 percent, and height 15.56 percent.
Blue's box is at left 1.44 percent, top 40.81 percent, width 20.75 percent, and height 16.69 percent.
The hand sits inside that box.
Its left is 22 percent, its top is 18 percent, its width is 56 percent, and its height is 64 percent.
The hand has a 3 px `#1c140f` border and a `#f3d2b5` fill.
Border-box sizing keeps that border inside the glove.
The glove is invisible until the lift is contact or raised.
Then its opacity is 1.
The reach line runs from the referee's inner shoulder to the center of that glove.
The line is 8 px, dark, and round.
It is empty while the glove is down.

The referee is temporary CSS, not a sprite.
The body is 84 by 168, centered, 28 px off the floor.
The head is a 32 px circle of `#f3d2b5`.
The body is a striped shirt.
One arm hides on a lift so the near arm points at the winner.
This is the prototype the 05.12 check accepted.
Do not replace it with a new character in this rebuild.

The storyboard PNG is `baeab23f1533b0b171eecb1cd12e7129cb6a2fcb3e4566ea57b68abdd83712cd`.
Use it only as history.
The checked release lifts the whole winner sprite.
It does not tick save rates, and it does not tell a joke.

## 7. Decision frames

The visuals follow the ring snapshot.
They do not invent a winner.

1. The final miss locks the score and plays the last punch.
2. The status still says `Final punch.`
3. The bell plays.
4. The overhead numbers tally from zero to the locked totals.
5. The referee hand meets the winner glove.
6. The winner sprite rises.
7. The banner, status, rally, and canvas name then say who won.

Reduced motion may join the last three steps on the tick after the miss.
Mute keeps the pictures and drops the sound.

## 8. Sound

Use the Web Audio API in the page.
A punch is a square wave at 160 Hz for 120 ms.
A bell is a sine wave at 880 Hz for 350 ms.
The gain starts near silent, rises to 0.18 in 0.02 seconds, and falls to near silent by the end.
There is no sample file and no network.
Mute stops the current nodes and ignores later notes.
The sound-start count does not grow while muted.

## 9. Assistive text

The status, the rally, and the canvas name stay on `Final punch.` until step 7 above.
The banner is the polite live announcement, and it stays empty until that same step.
The static line `First to 7 punches wins` is the rule.
It is allowed before the decision.
Do not treat that rule line as the match result.
Buttons have visible names.
Mute and Reduced motion expose pressed state.
Skip is hidden from assistive tech once the intro is ready, and it is disabled then.

## 10. Color ownership

Page navy is `#071526`.
Panel blue is `#123056`.
Teal is `#2ec4b6`.
Coral paddle is `#ff6b5a`.
Left brain is `#d4537e`.
Right brain is `#3c8cc4`.
Ring ink is `#1c140f`.
Rope and card cream is `#f4efe4` and `#fffdf8`.
Skin tone for the temporary hand and head is `#f3d2b5`.
Red score border is `#c62828`.
Blue score border is `#1565c0`.
Canvas punch pink is `#ffb4c0`.
Canvas punch blue is `#b7d4ff`.

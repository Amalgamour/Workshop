# Hemi Wars Classic animation art and timing

Start with `fe61348cb76af6f1247d77039677b5cf9295351c`.
Use the new Red and Blue source sheets from the lead branch.
Crop each pose to its own transparent cell and align every frame to the boxer's feet.
Top row, left to right, is jab preparation, uppercut dip, light recoil, and victory preparation.
Bottom row is jab extension, uppercut peak, strong recoil, and victory hold.
Remove any isolated edge pixels during asset preparation and inspect the final render.

Blue's sheet already faces left.
Use it directly, with its own glove anchors. Remove the runtime mirror and color conversion for these new frames.
Use the approved standing sprites as guard. Embed all frames in the single offline HTML.
Keep the tongue pink and the teeth white. Use the drawn recoil for hits, with no opaque rectangle or full-frame tint.

| Motion | Current | Target |
| --- | ---: | ---: |
| Jab | 280 ms | 560 ms |
| Uppercut | 420 ms | 840 ms |
| Recoil | 280 ms | 560 ms on a jab, follow the 840 ms uppercut |
| Spirit contact to result | 420 ms | 840 ms, with raise at about 400 ms |

Show preparation, contact and recovery over the longer beat. Show the strongest recoil on the contact beat and recover into guard.
Hold the victory pose after the lift. Keep the spirit's hand on the painted inside glove on either winner.
Use the strong recoil at once in reduced motion, with no added wait in that mode.
Rapid events may replace the previous motion cleanly. Animation timing can't slow the match clock or the ball.
Preserve the match, guard, timer, controls, scores and audio ordering.

Run `node --test space/tests/paddle-rally.test.cjs`.
Add focused timing checks for attack, recoil and lift, including a failure against old timings.
Capture actual frames in Edge at 480 × 720 and 900 × 720. Show both corners in recoil and each winner with the referee's hand on their glove.
Include a close view where Blue's tongue is visible. Show that the court appears through the transparent area around a recoiling boxer.
Report how the old block and tongue defects fail the new checks. Include the captures in the return evidence without adding capture files to the worker branch.

## Art source

Codex used ImageGen with the approved standing artwork and retained the original sheets below.
The checked baseline is [Classic game source](https://github.com/Amalgamour/Workshop/blob/fe61348cb76af6f1247d77039677b5cf9295351c/space/game/index.html#L424-L458).
The original runtime gear heuristic is in the same source at [lines 1139–1145](https://github.com/Amalgamour/Workshop/blob/fe61348cb76af6f1247d77039677b5cf9295351c/space/game/index.html#L1139-L1145).

### Red

[Red source sheet](../reports/HEMI-WARS-RED-POSES-V2.png)

```text
Use case: stylized-concept. Create production-quality sprite frames for Hemi Wars Classic. The attached approved red-and-blue brain boxer art is a strict character and pixel-art style reference. Draw ONLY the same RED boxer (red shorts, red gloves, red shoes) facing screen RIGHT, as eight separate full-body pixel-art sprites in an evenly spaced 4 column by 2 row contact sheet on true transparent alpha. Blue will be mirrored and palette swapped later. Same exact character proportions, brain folds, expressive face, black pixel outlines, strong red gear, same scale and feet baseline in each row, generous blank margins between cells, no overlap, no cropped glove or toe. Hands are actual anatomically connected arms and gloves, use solid short athletic arms with elbow bends, two gloves, clean pixels. No residual pose fragments, rubber-hose long arms or floating gloves. Precisely order the poses: top row left to right: jab wind-up with lead elbow bent and rear glove guarding; uppercut dip with knees bent and attacking glove lowered near hip; light hit reaction with clear teeth-clenched grimace, guarding arms bent, head tilted away from screen right; victory setup with delighted smile and inside glove at upper chest ready for referee. Bottom row left to right: fully extended straight jab to screen right, body steady and rear glove guarding; uppercut peak with bent connected arm and attacking glove rising diagonally in front of and just above head, distinct from the straight jab; stronger grimace/recoil tilted back LEFT with eyes squeezed and both gloves connected; triumphant victory hold with natural bent arm and that same inside glove visibly OVER head, clear glove outline where a separately animated referee can take it, both feet planted. Keep same stage floor reference per row and fit all full sprites. Closely match the original chunky deliberate retro pixel clusters, crisp low-color shading and silhouette at small game scale. No game background, grid lines, captions, labels, text, effects, camera shifts, additional characters or shadows.
```

### Blue

[Blue source sheet](../reports/HEMI-WARS-BLUE-POSES-V2.png)

```text
Edit the first attached transparent eight-pose pixel-art sprite sheet into a production companion sheet for BLUE, using the separate red/blue standing artwork as the character reference. Keep the same exact 4 column by 2 row layout, all eight poses, equal cells and planted feet. Boxer faces LEFT in every cell (mirror the red pose reference, with the same anatomical placement and leftward jab). Keep the same original pink brain folds, skin, and PINK/CORAL TONGUE in every visible mouth. ONLY the gloves, shorts and boots use royal blue/cyan highlights instead of red; absolutely NO blue on tongue or lips or teeth or skin. Whites stay white. In third column, upper row: visible grimace with closed teeth and flinch; lower row: paint a full clearly drawn hit-reaction frame, lean away from the incoming punch (slightly to the right), eyes squeezed, gritted white teeth with pink lips, both gloves explicitly attached at the cuffs and translucent background. Keep black pixel outlines and hand shaded details on both hit poses, no solid square blocks, no flat filled rectangles, no whole-sprite tint/color flash, no particles and no external punch graphic. Fifth pose is extended jab, sixth uppercut peak, eighth victory. Leave wide transparent margins around every pose, never clip at the tile edges. No text, no overlaid labels, no shadows, genuine transparent alpha. Same sprite size, same shoes baseline and sharp pixel style as reference.
```

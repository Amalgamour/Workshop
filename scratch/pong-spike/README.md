# Paddle Rally practice spike

This is a practice prototype. It is not seated work, and it is not the throwaway Workshop model.

Open `pong.html` in a browser. The file needs no install and no network. Download it and double-click it.

The rules follow the filed design in `docs/plan/hemi-wars-design-2026-11-30.html` (title inside: Paddle Rally). The reading notes are in `docs/journal/firesale-2026-12-10/pong-spike/PHASE-1-READING.md`.

Shapes are plain rectangles and a circle. There is no sound.

## Keys

One player uses both hands.

- Classic: S down, F up, J or Up up, K or Down down.
- Reverse: S up, F down, J or Up down, K or Down up.
- Rotated: top paddle S left and F right; bottom paddle J, Left, or Up to the left, and K, Right, or Down to the right.
- Space serves. Space does not resume a pause. Use the Resume button.

## What is in the file

The rules live in the script tag `pong-engine` inside `pong.html`. Tests read that same tag so the page and the checks cannot drift apart. The page drawing is only the picture.

## Tests

From the repo root:

```
node --test scratch/pong-spike/test/rules.test.js scratch/pong-spike/test/replay.test.js
```

No packages to install. The tests call the tick directly. `rules.test.js` checks the rules one at a time. `replay.test.js` follows the ball with a fixed paddle policy and checks a long rally.

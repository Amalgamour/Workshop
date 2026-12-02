# Hemi Wars Classic sound cues

[Workshop page 90.50.10.1705](../../pages/90.50.10.1705/05.md), title hemi-wars-sound. Matthew initialized the page. Use the [sound cancellation repair, 05.03](../../pages/90.50.10.1705/05.03/PACK.md). Pass 05.02 returned the four cue recipes and failed the mute and unmute check. Older seal 05.01 remains retired from dispatch. Codex leads the throwaway sound page. Page 1704 will consume the checked result. [Polish design](../../packs/HEMI-WARS-POLISH-INTAKE.md)

## Cue sheet

| Cue ID | When it fires | Sound direction | Status |
| --- | --- | --- | --- |
| match-start | Once when the first countdown releases the ball into play | Three quick, clear boxing-bell dings | Requested |
| paddle-block | Once on a valid paddle save | Short, tight glove-on-glove thump with a little snap. Keep it light enough to hear repeatedly at high speed. | Requested |
| punch-landed | Once when the ball hits a scoring back wall | Deeper, heavier body-shot thud. Keep it distinct from a block and in sync with the hit reaction. | Requested |
| winner | Once after the spirit referee raises the winning glove and the verdict appears | Short 8-bit winner stinger followed by a brief swell of crowd cheers. | Requested |
| round-end | At the horn ending each round, including round three | One clearly distinct bell or buzzer. The final horn comes before the tally, glove lift and winner cue. | Suggested |
| round-resume | As rounds two and three go live | One short bell to bring the player back in. | Suggested |

Keep the court mostly quiet between cues so the player can tell blocks and landed punches apart. A normal side-wall bounce needs no sound in the first pass. Give a draw the final horn and its own neutral result, without the winner stinger.

## How the game calls it

The game emits each cue from the event that owns it. A paddle collision and a scoring back-wall collision are different events. The renderer may present either event on several frames, so playback is keyed to the event, not to the number of renders. No punch sound on a non-scoring wall. A held results screen plays the win cue once. Rematch stops old tails before a new match. Unlock browser audio on a deliberate user action. Mute silences pending and active sounds while timing, scores and animations still run.

Keep the first preview runnable from disk with no network calls or external dependencies. Cues can be synthesized or embedded in the preview. If we add recorded audio assets, record the file, version, source or license, SHA-256, duration, and gain here before integration. Page 1704 should pin the checked sound return commit and the cue IDs it uses.

## Preview grant and check

- space/reports/classic-sound/index.html
- space/reports/classic-sound/sound.test.cjs

Verify the requested four cues individually and in a short scripted match sequence. Test one playback per event, rapid blocks and punches, silent normal wall bounces, mute, rematch with a pending crowd tail, and winner audio after the glove lift. Listen in Edge from disk to distinguish the two impacts and hear the bell and stinger clearly. Additional production audio paths can be granted when we know what files we are adding.

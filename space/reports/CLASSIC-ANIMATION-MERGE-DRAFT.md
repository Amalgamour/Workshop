# 1701.05.11 — Hemi Wars Classic integration

Grok-2 owns the only gameplay lane for this integration. The runner and monsters are a later stage.

Integration begins on game page 1701.05.11. The accepted code start is 6d947e5de3f14b8fb8dec77567975e5198482c55 from 1701.05.10. The separate animation source is the HTML at 4d493b4e969271bdfe27a2f5943d2b64615e47b4 from 1703.05.02. Read its filed return for the event contract. [Animation check](1703-05.02-CHECK.md) · [Classic check](1701-05.10-CHECK.md) · [Accepted demo](https://github.com/Amalgamour/Workshop/blob/4d493b4e969271bdfe27a2f5943d2b64615e47b4/space/reports/classic-animation/index.html)

Carry over only the approved motion, sound and artwork from the animation return. Bring them into the one offline game HTML through an explicitly scoped integration commit. The two branch histories and wf logs stay separate. Release the game pass with an exact may-touch list for the HTML and game test. Keep the standalone demo on the animation branch for review and future edits.

Add the Hemi Wars opening for Classic. Show one brain in conflict, separate it into the two approved boxers, and reveal the ring. Show “Who is stronger?” and “FIGHT!” at the start transition. A skip lands at the same ready state with controls and the first-to-seven goal visible. A rematch starts at the ring. The first ball still waits for the normal start and countdown.

Play the start bell at the first launch of each Classic match. Connect each confirmed miss to one jab, one reaction and one sound for the scoring side. Dispatch from game events, outside the paint loop. Keep the ring, game status, and controls stable. The opposite side serves after the current four-beat countdown on non-final points. On the seventh punch, stop the match and let the final punch cue finish. Then ring the final bell, pass the actual punch totals to the tally and raise the winner's glove. Show the winner text after the lift. Preserve the hand-to-glove contact at compact and desktop widths. Cancel pending playback on rematch. The scoring code supplies each result. The animation uses the result. Preserve mute, reduced motion, readable status, fixed layout and offline play.

Done when: Independently run one full red win and one full blue win, including a 7–6 finish. Count cues and points. Verify there is no extra serve, stale sound or incorrect glove after the final tally or rematch. Run the full game test and the new integration checks. Include a browser run and expected-red evidence for duplicated events and the wrong winning glove. Compare the final motion and art with the checked demo.

Sources: [Grok-1 animation draft](../packs/GROK-1-CLASSIC-ANIMATION-DRAFT.md) · [Approved art and storyboard](BRAIN-BOXERS-ART.md)

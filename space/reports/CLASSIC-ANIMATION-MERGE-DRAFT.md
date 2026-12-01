# Classic animation integration pack — lead draft

Open this pass on the existing game page 90.50.10.1701 after the Classic game rules and the animation page each have checked returns. Use a single builder on the game lane. Pin the accepted Classic game commit as the start and cite the accepted animation SHA and the visual assets by exact path and revision. Pin the two independent check reports. The runner and monsters are a later stage.

Current gate: The first demo and first Classic candidate closed failed. Check the referee contact repair on 1703.05.02 and the Classic scoring isolation repair on 1701.05.10 before sealing integration. [Animation check](1703-05.01-CHECK.md) · [Classic check](1701-05.09-CHECK.md)

Carry over only the approved motion, sound and artwork from the animation return. Bring them into the one offline game HTML through an explicitly scoped integration commit. The two branch histories and wf logs stay separate. Release the game pass with an exact may-touch list for the HTML and game test. Keep the standalone demo on the animation branch for review and future edits.

Add the Hemi Wars opening for Classic. Show one brain in conflict, separate it into the two approved boxers, and reveal the ring. Show “Who is stronger?” and “FIGHT!” at the start transition. A skip lands at the same ready state with controls and the first-to-seven goal visible. A rematch starts at the ring. The first ball still waits for the normal start and countdown.

Connect the start bell to launch. Connect a confirmed miss to one animation and one sound for the scoring side. The opposite side serves after the current four-beat countdown on non-final points. On the seventh punch, stop the match, pass the final score to the tally and raise the actual winner's glove. Cancel pending playback on rematch. The scoring code supplies each result. The animation uses the result. Preserve mute, reduced motion, readable status, fixed layout and offline play.

Done when: Independently run one full red win and one full blue win, including a 7–6 finish. Count cues and points. Verify there is no extra serve, stale sound or incorrect glove after the final tally or rematch. Run the full game test and the new integration checks. Include a browser run and expected-red evidence for duplicated events and the wrong winning glove. Compare the final motion and art with the checked demo.

Sources: [Grok-1 animation draft](../packs/GROK-1-CLASSIC-ANIMATION-DRAFT.md) · [Approved art and storyboard](BRAIN-BOXERS-ART.md)

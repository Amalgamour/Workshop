# Hemi Wars Classic rebuild pack

Reconstruct the checked release from a blank folder. This pass writes the instructions for that reconstruction. The actual rebuild is a separate test of the seated pack.

## Evidence to read

- [Checked game source](https://github.com/Amalgamour/Workshop/blob/d62a4ecd49e946ee91f98b135306c1f886a940d5/space/game/index.html)
- [Checked test suite](https://github.com/Amalgamour/Workshop/blob/d62a4ecd49e946ee91f98b135306c1f886a940d5/space/tests/paddle-rally.test.cjs)
- [05.12 independent check](https://github.com/Amalgamour/Workshop/blob/bb1d55d91d5aed75b114d87c5c57c057dc191cf7/space/reports/1701-05.12-CHECK.md)
- [Approved art recipe and storyboard index](https://github.com/Amalgamour/Workshop/blob/6da203429010e71da0deeab0e6d8fbde13e37cfc/space/reports/BRAIN-BOXERS-ART.md)
- [Approved original sprite sheet](https://github.com/Amalgamour/Workshop/blob/6da203429010e71da0deeab0e6d8fbde13e37cfc/space/reports/brain-boxers-draft.png). SHA-256 8357c2367b65314c4693638b5c5798252bb5627b9607f13fdca6381c8fee6513.

Use the checked game as evidence while writing these documents. The blank-folder builder will receive the three documents and the pinned art inputs you list. Source links are for traceability. State which assets to obtain, how to verify and embed their bytes, and what to draw or synthesize in the new file. Audit the checked source for any other embedded inputs and pin them if needed. Preserve checked behavior where older design notes differ. Cite the release by commit and the relevant file and lines.

## Deliverables

All three files go in space/reports/hemi-wars-rebuild/.

- SPEC.md defines the player contract and the state transitions. Cover intro and skip, serve and countdown, ball and paddle motion, collision, active controls by physical key code, orientation and reversals wherever supported, punch scoring and the first-to-seven decision, save tally, lock and reveal, rematch, timers and rounding, options and alternate modes present in the release, and storage behavior including any import and export. Give the exact defaults, units, formulas and boundary rules where they affect outcomes. Distinguish displayed precision from calculation precision. Cite the evidence for each rule.
- DESIGN.md describes the fixed ring stage, layout at both checked viewport sizes, reading order, labels, shared dimensions and color ownership, sprites and placement, the intro, and the frame order from final miss through punch, bell, save tally, glove contact, lift and announcement. Explain how visuals and sound follow the game state. Cover keyboard focus, reduced motion, mute and text given to assistive technology. Specify the asset provenance, sound cues, and how to make the same cues offline.
- BUILD-AND-VERIFY.md starts at an empty folder. Give prerequisites and exact commands, a file tree, the build order, integration points, and the route to one self-contained playable HTML file. Cover the update loop and time units, input and reset ownership, how rules drive rendering and sound, and persistence boundaries. Give behavioral tests with setup, input sequence and expected outcomes, including negative cases that catch known regressions. Give manual Windows Edge steps for both 7–6 winners, glove contact and winner timing, Skip, Rematch, physical controls, mute, reduced motion and both 480×720 and 900×720 offline viewports.

Include a short checklist mapping every checked release feature to its instructions and verification step. Run the packed documentation checks and inspect the checklist for omissions. Keep Runner, monsters and future polish outside the checked baseline. Mark unresolved details UNKNOWN and state whether any block reproduction. File the integrity and coverage evidence in the wf return. Record the reconstruction as pending. The pass writes documentation only. The future builder must be able to implement the game without copying the existing HTML, CSS or JavaScript.

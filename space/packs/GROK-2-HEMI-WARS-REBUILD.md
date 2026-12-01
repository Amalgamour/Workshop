# Hemi Wars Classic rebuild pack

Reconstruct the checked release from a blank folder. This pass writes the instructions for that reconstruction. The actual rebuild is a separate test of the seated pack.

## Candidate for the seated 05

This is the candidate master pack for face 05 of page 90.50.10.1701. The restart path is the page's wf-generated 05 view, then the chosen seated pass and its pinned master build prompt. The checked master is what a new builder starts from next time.

Write BUILD-AND-VERIFY.md as the actual Workshop build pack for the 1701 face 05 seat. Title it "WORKSHOP PACK - 90.50.10.1701 - Hemi Wars Classic rebuild". The current 05.13 assignment commissions that pack. The pack you author directs the future model to implement and verify the whole game. SPEC.md and DESIGN.md preserve the detailed supporting record.

Use the readable Workshop pack structure. State the page and outcome, the empty-folder start, the inputs and their exact pins, the output paths and scope, the ordered jobs, checks, Done-when, stop conditions and hand-back evidence. Include enough design context and the exact rules for the model to execute the jobs. Pin every asset the model must obtain and say how to verify and embed it. Put historical source and test links in an evidence section. The model implementing the seat works from the page and its pinned build inputs.

Think through the work and author all jobs required to finish. Use numbered work cards and name what each depends on. For each card say what to build, where it belongs, how to handle the failure cases found in earlier passes, and what check proves it works. Include fixtures, steps and expected results, so the model can write and run the checks from scratch. Resolve design choices from the checked evidence and explain why where a wrong choice would bring back a bug. Make the last card assemble and verify the offline deliverable. Distinguish game implementation cards from the optional Workshop procedure for filing the new build.

Review the page as a handoff. A new model handed page 1701 and told "Build this" must be able to find the pack from face 05, identify the exact inputs, run its cards in order, and return a playable single HTML file with proof. Put a one-line restart instruction at the top of the pack and in the wf return. The game must be rebuildable from the seat without copying the old implementation or tests.

Make the candidate discoverable from face 05 through your standard wf return. In the done field write "Candidate seated 05 master: space/reports/hemi-wars-rebuild/BUILD-AND-VERIFY.md". In the proof field give the master file SHA-256 and the expected input set for the fresh trial. wf records the returned commit alongside this text on face 05. Do not edit the generated 05.md, add a second seat, or mark the candidate approved. Under R2, R20 and R22-R24, a fresh builder must try the candidate from an empty folder before Codex records an approved seat. Keep the earlier passes in the page lineage.

## Evidence to read

- [Checked game source](https://github.com/Amalgamour/Workshop/blob/d62a4ecd49e946ee91f98b135306c1f886a940d5/space/game/index.html)
- [Checked test suite](https://github.com/Amalgamour/Workshop/blob/d62a4ecd49e946ee91f98b135306c1f886a940d5/space/tests/paddle-rally.test.cjs)
- [05.12 independent check](https://github.com/Amalgamour/Workshop/blob/bb1d55d91d5aed75b114d87c5c57c057dc191cf7/space/reports/1701-05.12-CHECK.md)
- [Approved art recipe and storyboard index](https://github.com/Amalgamour/Workshop/blob/6da203429010e71da0deeab0e6d8fbde13e37cfc/space/reports/BRAIN-BOXERS-ART.md)
- [Approved original sprite sheet](https://github.com/Amalgamour/Workshop/blob/6da203429010e71da0deeab0e6d8fbde13e37cfc/space/reports/brain-boxers-draft.png). SHA-256 8357c2367b65314c4693638b5c5798252bb5627b9607f13fdca6381c8fee6513.

Use the checked game as evidence while writing these documents. The blank-folder builder will receive page 1701 with its seated pack and the pinned art inputs you list. Source links are for traceability. State which assets to obtain, how to verify and embed their bytes, and what to draw or synthesize in the new file. Audit the checked source for any other embedded inputs and pin them if needed. Preserve checked behavior where older design notes differ. Cite the release by commit and the relevant file and lines.

## Consolidate all twelve passes

Read 1701.05.01 through 1701.05.12 in the 05 face and its page log at the sealed lead snapshot. For each pass, read the PACK.md, return, check and close evidence where present. Follow each recorded return commit for evidence stored on a worker branch. Also read space/LESSONS.md, space/BREAK-LOG.md, and the hand-step rows those checks cite. Read the pinned 1703 animation return where 05.11 draws from it.

The output is one executable build pack in BUILD-AND-VERIFY.md, with SPEC.md and DESIGN.md as supporting records. The master prompt carries the exact rules and design details a fresh builder needs. The other two files preserve the detailed specification and design evidence. Put each lesson where it changes a build step, test, or workflow instruction. Add a traceability table to the plan with one row per pass. Each row needs the evidence citation, what the pass taught, where the plan applies it, and what would catch a regression or prove the workflow holds. When a lesson was superseded, say what replaced it and point to the controlling evidence. The table is an audit of the plan, so all twelve rows must point back to actionable instructions.

Use these topics as a reading map. Confirm them against the actual returns and checks.

| 05 pass | What to trace into the plan |
| --- | --- |
| 05.01 | How the isolated Workshop records the scoped in-space return, preserves sealed bytes and checks the branch, pack hash and changed paths. Keep this in a Workshop handoff section. The playable file needs no Workshop runtime. |
| 05.02 | The first offline paddle loop and how its replay and scoring tests established basic behavior. Identify which original controls and rules were replaced. |
| 05.03 | Solo play, speed ramp, feedback, practice and session history. Identify which rules survived in the final modes. |
| 05.04 | Stable session identity, newest-ten retention, stale import, and miss feedback at the playable crossing. |
| 05.05 | Court art, timed targets and the tuning control. Capture lessons about repeated arrows, focused controls and the native browser check. |
| 05.06 | Physical input, mode rules, separate bests, focus ownership and finding the point of a miss within the frame. |
| 05.07 | Starting a rally from the real controls and consistent Reverse behavior for arrow aliases. |
| 05.08 | Physical D/F correction, player-facing timing precision and automatic rounds after non-final misses. |
| 05.09 | Classic punches, first to seven, separate Timed Rally, and what the first Classic check exposed. |
| 05.10 | Mode and speed reset boundaries and exclusion of practice and tuning from scored records. |
| 05.11 | Checked animation input, gameplay ownership of the decision, opening, audio, and integration checks for both winners. |
| 05.12 | One stable ring, reachable Serve, immediate score lock and winner announcements after the referee lift. |

Done when the guide can be followed from start to finish without replaying the twelve historical packs. It tells a builder what to do first, what depends on it, and what result to verify before moving on. Include the documented workflow problems, safe workarounds, and hand steps in the separate Workshop handoff section so someone rerunning the seated pack can also reproduce its evidence.

## Deliverables

All three files go in space/reports/hemi-wars-rebuild/.

- SPEC.md defines the player contract and the state transitions. Cover intro and skip, serve and countdown, ball and paddle motion, collision, active controls by physical key code, orientation and reversals wherever supported, punch scoring and the first-to-seven decision, save tally, lock and reveal, rematch, timers and rounding, options and alternate modes present in the release, and storage behavior including any import and export. Give the exact defaults, units, formulas and boundary rules where they affect outcomes. Distinguish displayed precision from calculation precision. Cite the evidence for each rule.
- DESIGN.md describes the fixed ring stage, layout at both checked viewport sizes, reading order, labels, shared dimensions and color ownership, sprites and placement, the intro, and the frame order from final miss through punch, bell, save tally, glove contact, lift and announcement. Explain how visuals and sound follow the game state. Cover keyboard focus, reduced motion, mute and text given to assistive technology. Specify the asset provenance, sound cues, and how to make the same cues offline.
- BUILD-AND-VERIFY.md starts at an empty folder. Give prerequisites and exact commands, a file tree, the build order, integration points, and the route to one self-contained playable HTML file. Cover the update loop and time units, input and reset ownership, how rules drive rendering and sound, and persistence boundaries. Give behavioral tests with setup, input sequence and expected outcomes, including negative cases that catch known regressions. Give manual Windows Edge steps for both 7–6 winners, glove contact and winner timing, Skip, Rematch, physical controls, mute, reduced motion and both 480×720 and 900×720 offline viewports.

Include a short checklist mapping every checked release feature to its instructions and verification step. Run the packed documentation checks and inspect the checklist for omissions. Keep Runner, monsters and future polish outside the checked baseline. Mark unresolved details UNKNOWN and state whether any block reproduction. File the integrity and coverage evidence in the wf return. Record the reconstruction as pending. The pass writes documentation only. The future builder must be able to implement the game without copying the existing HTML, CSS or JavaScript.

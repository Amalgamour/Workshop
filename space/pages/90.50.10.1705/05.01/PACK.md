WORKSHOP PACK 90.50.10.1705.05.01
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1705 (hemi-wars-sound)
prime:       Codex
predecessor: none
repo:        ..
start:       1b14cd96976d86a33ea9abdb3f2d29463cc25a89
branch:      throwaway/model-pong/grok1
return file: space/.workshop/returns/90.50.10.1705.05.01.md
grant:       space/reports/classic-sound/index.html, space/reports/classic-sound/sound.test.cjs (Matthew approved the separate Hemi Wars Classic sound preview page)
axioms:      1.7.8,2,6,9
outcome:     A checked, offline sound preview and a reusable match cue interface
overview:    Read space/reports/classic-sound/CUES.md at the sealed lead snapshot. Build the four requested sounds and a short preview sequence. The round-end and resume sounds are later proposals.
jobs:
  w01: Create the three-ding start bell, a short block snap, a heavier landed punch, and an 8-bit winner stinger followed by a crowd cheer. Write your own why before editing.
  w02: Add keyboard previews and a scripted match sequence using match-start, paddle-block, punch-landed and winner. Unlock audio on user action. Trigger each cue once per game event. Make normal wall bounces and the draw winner cue silent. Cancel scheduled audio on mute and reset.
  w03: Add tests for trigger selection, event deduplication, result ordering and cancellation. Run intended negative controls and listen in Edge from disk. Document cue IDs, inputs, timing, gain, provenance and integration steps in the return.
may touch:   space/reports/classic-sound/index.html,space/reports/classic-sound/sound.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/reports/classic-sound/sound.test.cjs   (one command each, split by ;)
done when:   Done when: The preview plays three start dings, a light blocking hit, a heavier landed punch, and a short 8-bit winner stinger followed by crowd cheers. Each cue has a labeled keyboard-reachable preview and a place in the scripted match sequence.
Done when: A valid paddle save plays one block. A scoring back-wall impact plays one landed punch. A normal wall bounce is silent. The four cues stay distinct in offline Edge. The verdict plays only after the glove lift. A draw plays no winner cue.
Done when: Mute and reset stop active and scheduled audio. Rapid impacts stay intelligible. The return includes the cue interface, durations, sound provenance, the automated checks and intended failures, and the listen-through notes.
stop if:     The pinned start or branch differs, an extra write path or runtime network access is needed, or the source of a supplied sound is unknown
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash c33ead4df856
  face 06:        entry 6, hash 88cd4c8a37d5
  last closed 05: none
sources:
  face 01:        v1 entry 2 hash 505783e0c1af
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

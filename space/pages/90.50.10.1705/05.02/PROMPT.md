=== WORKSHOP JOB 90.50.10.1705.05.02 ===
Pack hash: a1aca1957a7be22a96da7bdbcfba6ca690cf2ed7230196aebca52966d80cf359 (log entry 12, 2026-12-01T21:05:42Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1705 02 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok1   Start: c4f2a47a54a11002ea318c60dd1576908caec39a
Read first: pages/90.50.10.1705/05.01/AGENTS.md (sha256 2f4eff2cb6c3, reused from 05.01), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Build and check the four Hemi Wars Classic sounds in a standalone offline preview. The sound page supplies checked cues to polish page 90.50.10.1704.
Done when: The preview plays three start dings, a light blocking hit, a heavier landed punch, and a short 8-bit winner stinger followed by crowd cheers. Each cue has a labeled keyboard-reachable preview and a place in the scripted match sequence.
Done when: A valid paddle save plays one block. A scoring back-wall impact plays one landed punch. A normal wall bounce is silent. The four cues stay distinct in offline Edge. The verdict plays only after the glove lift. A draw plays no winner cue.
Done when: Mute and reset stop active and scheduled audio. Rapid impacts stay intelligible. The return includes the cue interface, durations, sound provenance, the automated checks and intended failures, and the listen-through notes.

Jobs:
  w01: Create the three-ding start bell, a short block snap, a heavier landed punch, and an 8-bit winner stinger followed by a crowd cheer. Write your own why before editing.
  w02: Add keyboard previews and a scripted match sequence using match-start, paddle-block, punch-landed and winner. Unlock audio on user action. Trigger each cue once per game event. Make normal wall bounces and the draw winner cue silent. Cancel scheduled audio on mute and reset.
  w03: Add tests for trigger selection, event deduplication, result ordering and cancellation. Run intended negative controls and listen in Edge from disk. Document cue IDs, inputs, timing, gain, provenance and integration steps in the return.
May touch: space/reports/classic-sound/index.html,space/reports/classic-sound/sound.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/reports/classic-sound/sound.test.cjs
Done when (face 01): Done when: The preview plays three start dings, a light blocking hit, a heavier landed punch, and a short 8-bit winner stinger followed by crowd cheers. Each cue has a labeled keyboard-reachable preview and a place in the scripted match sequence.
Done when: A valid paddle save plays one block. A scoring back-wall impact plays one landed punch. A normal wall bounce is silent. The four cues stay distinct in offline Edge. The verdict plays only after the glove lift. A draw plays no winner cue.
Done when: Mute and reset stop active and scheduled audio. Rapid impacts stay intelligible. The return includes the cue interface, durations, sound provenance, the automated checks and intended failures, and the listen-through notes.
Stop if: The pinned start or branch differs, an extra write path or runtime network access is needed, or the source of a supplied sound is unknown (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1705/05.02/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1705.05.02.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1705 02 --branch throwaway/model-pong/grok1 --commit <sha> --file space/.workshop/returns/90.50.10.1705.05.02.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

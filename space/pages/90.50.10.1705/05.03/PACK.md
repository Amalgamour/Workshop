WORKSHOP PACK 90.50.10.1705.05.03
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1705 (hemi-wars-sound)
prime:       Codex
predecessor: 05.02
repo:        ..
start:       a992334185bfb4fb84d19631c1bbf24af4579e88
branch:      throwaway/model-pong/grok1
return file: space/.workshop/returns/90.50.10.1705.05.03.md
grant:       space/reports/classic-sound/index.html, space/reports/classic-sound/sound.test.cjs (Matthew approved the separate Hemi Wars Classic sound preview page)
axioms:      1.7.8,2,6,9
outcome:     Sound cancellation stays effective through unmute without blocking the result
overview:    Read space/reports/1705-05.02-CHECK.md at the sealed lead snapshot. Fix the pending winner sound across mute and unmute. Preserve the preview and recipes. Retired 05.01 remains unclaimed.
jobs:
  w01: Keep result completion separate from the queued audio authorization. Mute during lift permanently cancels the old winner cue, even if unmuted before reveal. A new unmuted match and new valid cue still play.
  w02: Add the timing regression and prove 05.02 fails it. Check reset, normal winner, draw, and other cue cancellation in Edge from disk. Write your own why and include the exact integration event interface.
may touch:   space/reports/classic-sound/index.html,space/reports/classic-sound/sound.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/reports/classic-sound/sound.test.cjs   (one command each, split by ;)
done when:   Done when: Mute during the lift and unmute before it ends. The result still completes and no old winner sound plays. A new unmuted cue and the next unmuted match still play once. Mute and reset still cancel active and pending sounds.
Done when: The packed tests pass, the old commit fails the new timing regression, and Edge from disk verifies the mute sequence and a normal unmuted winner. Preserve the four cue recipes and their cue IDs.
stop if:     Start or branch differs, another write path is needed, or the negative control fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash c33ead4df856
  face 06:        entry 19, hash 3ca9108c0080
  last closed 05: 05.02 closed at entry 17
sources:
  face 01:        v2 entry 18 hash 31a91d5a0c26
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

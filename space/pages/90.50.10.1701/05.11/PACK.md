WORKSHOP PACK 90.50.10.1701.05.11
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1701 (model-pong)
prime:       Codex
predecessor: 05.10
repo:        ..
start:       6d947e5de3f14b8fb8dec77567975e5198482c55
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1701.05.11.md
grant:       space/wf-model/, space/game/index.html, space/tests/paddle-rally.test.cjs, space/reports/ (Matthew approved brief Q1-Q5 and the throwaway branches on Nov 30, 2026. Prima recorded init as his proxy under t641u.)
axioms:      1.7.8,2,6,9
outcome:     The checked Hemi Wars Classic game with ring opening, punch cues, sound, and animated boxing results
overview:    Follow space/reports/CLASSIC-ANIMATION-MERGE-DRAFT.md. The animation input is exactly 4d493b4e969271bdfe27a2f5943d2b64615e47b4 from 1703.05.02, read only. Bring approved content into the HTML through the game lane.
jobs:
  w01: Integrate the checked animation and sound contract into Classic. Keep gameplay authoritative for scoring and winner. Add the Hemi Wars opening, sound and final decision with reliable reset and offline launch. Write your own why before editing and include the pinned source, green and red evidence, and browser proof in the return.
may touch:   space/game/index.html,space/tests/paddle-rally.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/tests/paddle-rally.test.cjs   (one command each, split by ;)
done when:   Done when: Classic opens with one brain in conflict, two boxers taking corners, Who is stronger, and the ring reveal. The introduction can be skipped. Normal Serve starts the first countdown, then FIGHT and a bell accompany launch. Rematch goes straight to the ring.
Done when: Each confirmed Classic miss produces one correct punch with a jab, reaction, score and short sound. The seventh punch finishes before the final bell and tally. Both overhead totals complete before the referee contacts and raises the actual winner's glove and the winner text appears. Verify both 7-6 winners.
Done when: The court and controls stay still. Mute, reduced motion, pause, replay and rematch have no stale cues. Preserve physical keys, scored settings, automatic rounds, time labels, and other challenge modes. All resources are embedded in the HTML.
Done when: The packed Node suite passes, intended red controls catch duplicate scoring events and wrong winner animation, and offline Windows Edge verifies the intro, both winners, visible glove contact and rematch at narrow and desktop widths.
stop if:     start or branch differs, animation SHA differs, another path or network is needed, or a negative control fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 13, hash 329c001776d1
  face 06:        entry 143, hash 31db6f2985ca
  last closed 05: 05.10 closed at entry 141
sources:
  face 01:        v11 entry 142 hash 06070a19aae7
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

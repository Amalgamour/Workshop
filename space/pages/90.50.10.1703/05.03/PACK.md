WORKSHOP PACK 90.50.10.1703.05.03
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1703 (classic-animation)
prime:       Codex
predecessor: 05.02
repo:        ..
start:       4d493b4e969271bdfe27a2f5943d2b64615e47b4
branch:      throwaway/model-pong/grok1
return file: space/.workshop/returns/90.50.10.1703.05.03.md
grant:       space/reports/classic-animation/index.html, space/reports/classic-animation/animation.test.cjs (Matthew approved the separate Classic animation page and Grok-1 pack)
axioms:      1.7.8,2,6,9
outcome:     Four reusable boxing animations with mirrored red and blue variants
overview:    Read space/packs/GROK-1-BOXING-POSES.md at the sealed lead snapshot. Build the standalone demo and give the later integration a small animation interface.
jobs:
  w01: Add distinct jab and uppercut previews for both corners.
  w02: Add one reusable mirrored grimace and recoil. Recolor corner gear and preserve skin and brain colors.
  w03: Add a smiling victory pose with a raised inside glove and planted feet. Document the handoff interface. Write your own why before editing and file it with the proof.
may touch:   space/reports/classic-animation/index.html,space/reports/classic-animation/animation.test.cjs
must not:    anything outside may touch (the return check refuses it)
checks:      node --test space/reports/classic-animation/animation.test.cjs   (one command each, split by ;)
done when:   Done when: The standalone offline demo shows distinct jab and uppercut paths, a shared mirrored grimace with correct corner gear, and a smiling victory pose with the inside glove raised and the feet planted. Preview all four for both colors.
Done when: Run the packed tests and intended negative controls. Check both colors in offline Edge at 480 px and 900 px. Show stable layout, keyboard controls, reduced motion and clean interruption. Return frame evidence and an integration contract with the contact and victory glove anchors.
stop if:     Start or branch differs, a file outside the grant is needed, or a negative test fails before its intended assertion
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 3, hash ed8fa996bf1d
  face 06:        entry 25, hash f534c9ca910c
  last closed 05: 05.02 closed at entry 23
sources:
  face 01:        v3 entry 24 hash 59a26527da7b
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

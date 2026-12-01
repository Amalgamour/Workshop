WORKSHOP PACK 90.50.10.1701.05.13
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1701 (model-pong)
prime:       Codex
predecessor: 05.12
repo:        ..
start:       d62a4ecd49e946ee91f98b135306c1f886a940d5
branch:      throwaway/model-pong/grok2
return file: space/.workshop/returns/90.50.10.1701.05.13.md
grant:       space/wf-model/, space/game/index.html, space/tests/paddle-rally.test.cjs, space/reports/ (Matthew approved brief Q1-Q5 and the throwaway branches on Nov 30, 2026. Prima recorded init as his proxy under t641u.)
axioms:      1.7.8,2,6,9
outcome:     Complete standalone reconstruction instructions for the checked Hemi Wars Classic release
overview:    Read space/packs/GROK-2-HEMI-WARS-REBUILD.md at the sealed lead snapshot. Freeze behavior at the 05.12 release. Write instructions and acceptance evidence for a future independent implementation.
jobs:
  w01: Write the specification, design and build-and-verify guide. Write your own why before starting and quote it in the return. Report documentation checks and any gaps.
may touch:   space/reports/hemi-wars-rebuild/SPEC.md,space/reports/hemi-wars-rebuild/DESIGN.md,space/reports/hemi-wars-rebuild/BUILD-AND-VERIFY.md
must not:    anything outside may touch (the return check refuses it)
checks:      git ls-files --error-unmatch -- space/reports/hemi-wars-rebuild/SPEC.md space/reports/hemi-wars-rebuild/DESIGN.md space/reports/hemi-wars-rebuild/BUILD-AND-VERIFY.md; git diff --check d62a4ecd49e946ee91f98b135306c1f886a940d5 HEAD -- space/reports/hemi-wars-rebuild/   (one command each, split by ;)
done when:   Done when: SPEC.md, DESIGN.md and BUILD-AND-VERIFY.md describe the checked 05.12 release with pinned evidence, exact rules, assets and a complete offline build sequence.
Done when: The guide gives an independent builder observable outcomes for each feature, both 7-6 winners, and negative cases for layout and premature winner text. The source serves as evidence and the pinned assets are listed as inputs.
Done when: Only the three documents and the standard return are changed. The return records the builder's own why, the documentation checks and any reproduction blocker. Reconstruction remains a separate test.
stop if:     Start or branch differs, another write path is needed, or the checked evidence cannot resolve a detail required for reconstruction
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 13, hash 329c001776d1
  face 06:        entry 163, hash bb0fb0bf7a33
  last closed 05: 05.12 closed at entry 161
sources:
  face 01:        v13 entry 162 hash 2518cf72903a
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

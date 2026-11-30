WORKSHOP PACK 90.50.10.1701.05.01
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.1701 (model-pong)
prime:       Codex
predecessor: none
repo:        ..
start:       71c5c46e2610242e01746c65dab58365a389d339
branch:      throwaway/model-pong/grok1
return file: .workshop/returns/90.50.10.1701.05.01.md
grant:       space/wf-model/, space/game/index.html, space/tests/paddle-rally.test.cjs, space/reports/ (Matthew approved brief Q1-Q5 and the throwaway branches on Nov 30, 2026. Prima recorded init as his proxy under t641u.)
axioms:      1.7.8,2,6,9
outcome:     the model can record returns in its granted space using a copy of a823
overview:    Use space/packs/GROK-1.md for the scoped handoff. Read the sealed prompt and return template. The stock a823 pack prints the legacy .workshop path. For this model use space/.workshop/returns/90.50.10.1701.05.01.md after Prima accepts the candidate. Store the source pin and your own why in the return.
jobs:
  w01: Copy handed-in/wf-a823 into space/wf-model and record its source pin. Implement and test a scoped return path for model packs. Preserve the old pack and prompt bytes. Write your own why before editing and put it in the return.
may touch:   space/wf-model/
must not:    anything outside may touch (the return check refuses it)
checks:      cargo test --manifest-path space/wf-model/Cargo.toml --test model_return_paths   (one command each, split by ;)
done when:   Done when: cargo test --manifest-path space/wf-model/Cargo.toml --test model_return_paths passes.
Done when: the a823-sealed model pack can file its return under space using the model build, while the stock build refuses that same in-space return. The original sealed pack and prompt hashes still hold.
Done when: a new model pack prints the in-space return path. A wrong return path and an out-of-grant change are refused. A stock pack still files its usual return.
Done when: the return includes the builder's own why, the source pin, and full green and expected-red evidence from scratch. Prima reviews the candidate before it files the live return.
stop if:     a path outside the grant must change, the sealed start or branch differs, a stock pack no longer works, or Prima has not yet accepted the candidate for live filing
pins (Prime read these before drafting; checked again at release):
  face 04:        entry 13, hash 329c001776d1
  face 06:        entry 15, hash 4a3d0757f5ed
  last closed 05: none
sources:
  face 01:        v1 entry 12 hash 068c03f6cc4c
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

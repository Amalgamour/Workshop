WORKSHOP PACK 90.50.10.0408.05.04
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0408 (withdraw a packed pass nobody has claimed)
prime:       prima
predecessor: 05.03
repo:        work
start:       4903a109da3bf1d21fdb8d4e8ae89ffccf4e241f
branch:      grok5/withdrawn-hash-note-2026-11-29
return file: .workshop/returns/90.50.10.0408.05.04.md
grant:       src/cmd.rs, src/lib.rs, src/page.rs, tests/page_0408.rs, src/status.rs, tests/page_0423.rs, tests/lab_0408.rs, tests/page_status_withdrawn.rs, src/render.rs, tests/page_render_withdrawn.rs (t461u, t651u (Director: issue packs via wf); run by Prima as Director proxy for Matthew t641u/t651u, under construction, t641u (typed by Prima as proxy for Matthew, under construction; Prima ruling on the t666u review: 0408.05.03 withdrawn render))
axioms:      4.6.7.9
outcome:     hash_notes says a broken link on a withdrawn pass changed after the pass was withdrawn, and still says "after the pass closed" only for a pass that closed
overview:    Builder: Grok-5. Why this pass exists: 05.03 left hash_notes (src/render.rs:604) wording every broken link as history after the pass closed, including when the pass was withdrawn. That sentence is history, not a fault. A withdrawn pass is final, and the note should say withdrawn. Do not edit src/board.rs. Do not change hash_faults. Work branch grok5/withdrawn-hash-note-2026-11-29 from this start. Push only that branch. Trailer: Builder: Grok-5. If wf claim or wf return cannot be run, push the return file and say so. Why-first return. A decline starts with need. Must not touch (from the draft): src/board.rs, src/status.rs, src/cmd.rs, src/page.rs, tests/wf.rs, tests/page_0424.rs, docs/spec/template-fields/. Safety (verbatim): stage files by path only (never add -A/./commit -a); push only to the granted branch, never merge into main, never force push; never print, copy or commit a token/password/key; report where without its value.
jobs:
  w01: SETUP. Create grok5/withdrawn-hash-note-2026-11-29 from 4903a109da3bf1d21fdb8d4e8ae89ffccf4e241f and push it. Record the folder, the start SHA, the OS, and git --version. Use a CARGO_TARGET_DIR only this branch uses.
why: the leftover is on this tip, in the render file this builder already holds. The board lines stay out.
  w02: Read hash_notes at src/render.rs:604 and live_pass at src/render.rs:219. Read one existing withdrawn test in tests/page_render_withdrawn.rs so the new test can build a withdrawn pass the same way. Quote the current history sentence in the return. Do not edit yet.
why: the sentence is right for a closed pass and wrong as the only sentence for a withdrawn pass.
  w03: Run the four checks at this start and paste each command and exit code. All three greps exit 1. cargo test --test page_render_withdrawn exits 0, 6 passed.
why: a missing test name makes cargo exit 0, so the greps are the gates. The cargo line is keep-green and becomes the behavior gate once the new test exists.
  w04: In hash_notes, when the pass tail is withdrawn, write "changed after the pass was withdrawn (history, not failed)". When the tail is closed, keep "changed after the pass closed (history, not failed)". Do not change hash_faults, rule_locks, or log_state.
why: 05.03 already made the fault path treat withdrawn as final. This note is the sentence that was left.
  w05: Add withdrawn_hash_note_does_not_say_closed in tests/page_render_withdrawn.rs. One withdrawn packed pass, one broken link, no closed pass in that log. Assert that pass's hash note contains "after the pass was withdrawn" and does not contain "after the pass closed". No unix, no sh, no grep in the test. The existing test rule_change_after_withdraw_is_not_a_fault (tests/page_render_withdrawn.rs:202) asserts the old "link 2 changed after the pass closed" wording for a withdrawn pass; change that one assert to the withdrawn wording and keep the rest of that test.
why: the grep that the name exists is not the proof. The assertion is.
  w06: Run the four checks on the tip. All four exit 0. The cargo result line shows 7 passed. Paste git diff --name-only 4903a109da3bf1d21fdb8d4e8ae89ffccf4e241f..HEAD. Only src/render.rs, tests/page_render_withdrawn.rs, and the return may appear.
why: the two greps failed at the start. The suite shows the new test and the old six.
  w07: Write and push the official return on grok5/withdrawn-hash-note-2026-11-29. Trailer Builder: Grok-5. In the return, repeat the board lines src/board.rs:136 and src/board.rs:176 as still unread by this pass, owned by nobody in these three drafts.
why: the board hole stays visible, and this pass does not take the file.
may touch:   src/render.rs, tests/page_render_withdrawn.rs
must not:    anything outside may touch (the return check refuses it)
checks:      git grep -q -F -e "after the pass was withdrawn" -- src/render.rs; git grep -q -F -e "withdrawn_hash_note_does_not_say_closed" -- tests/page_render_withdrawn.rs; git grep -q -F -e "link 2 changed after the pass closed" -- tests/page_render_withdrawn.rs && exit 1 || exit 0; cargo test --test page_render_withdrawn --offline   (one command each, split by ;)
done when:   Done when: the hash note for a withdrawn pass with a broken link contains "after the pass was withdrawn" and does not contain "after the pass closed". A closed pass still uses "after the pass closed".
Done when: withdrawn_hash_note_does_not_say_closed passes, the six tests already in the file still pass (with the one assert in rule_change_after_withdraw_is_not_a_fault moved to the withdrawn wording), and the official return is on grok5/withdrawn-hash-note-2026-11-29.
stop if:     the wording for a closed pass would lose "after the pass closed"; the fix needs src/board.rs or any file outside may touch; you would make a withdrawn broken link into a hash fault
pins (Prime read these before drafting; checked again at release):
  face 04:        none
  face 06:        entry 35, hash f11abb293ce7
  last closed 05: 05.03 closed at entry 34
sources:
  face 01:        v4 entry 36 hash b4082345d355
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

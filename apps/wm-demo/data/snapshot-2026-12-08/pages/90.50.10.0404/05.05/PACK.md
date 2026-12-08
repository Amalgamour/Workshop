WORKSHOP PACK 90.50.10.0404.05.05
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0404 (wf: returns state a design review (t416u))
prime:       prima
predecessor: 05.04
repo:        work
start:       ef3c5d5ce154d183e385ed2d84ae64e8d35ff407
branch:      grok3/done-when-once-2026-11-29
return file: .workshop/returns/90.50.10.0404.05.05.md
grant:       src/, templates/, tests/wf.rs, tests/page_why_first.rs (t461u, 0404 check entry 10, t651u (Director: issue packs via wf); run by Prima as Director proxy for Matthew t641u/t651u, under construction)
axioms:      2.4.6.9
outcome:     a printed prompt and a printed pack show the Done-when label once. Face 01 text is unchanged. done_when_lines returns the text after the label.
overview:    Builder: Grok-3. Why this pass exists: catch 38. done_when_lines at src/page.rs:114 returns the face slice starting at "done when:", label included. The prompt template then prints "Done when (face 01): " in front of that, and the pack field prints "done when:   " in front of it. tests/wf.rs:43 and tests/wf.rs:348-350 lock the double. Return the text after the label, and update those asserts and the unit test in src/page.rs. Do not edit the templates. Do not edit src/cmd.rs. Work branch grok3/done-when-once-2026-11-29 from this start. Push only that branch. Trailer: Builder: Grok-3. If wf claim or wf return cannot be run, push the return file and say so. Why-first return. A decline starts with need. Must not touch (from the draft): templates/, src/cmd.rs, src/render.rs, src/why_first.rs, tests/page_pack_delegate.rs, tests/page_render_withdrawn.rs, docs/spec/template-fields/. Safety (verbatim): stage files by path only (never add -A/./commit -a); push only to the granted branch, never merge into main, never force push; never print, copy or commit a token/password/key; report where without its value.
jobs:
  w01: SETUP. Create grok3/done-when-once-2026-11-29 from ef3c5d5ce154d183e385ed2d84ae64e8d35ff407 and push it. Record the folder, the start SHA, the OS, and git --version. Use a CARGO_TARGET_DIR only this branch uses.
why: the double is on this tip, which is the closed 05.04 tree. The hook pack uses a different tree and does not list these files.
  w02: Read src/page.rs done_when_lines and its unit test done_when_lines_reads_face_01. Read tests/wf.rs pack_prints_prompt_and_pins_axioms_and_design and pack_reads_inline_done_when_from_real_face_01, including REAL_FACE_01 and REAL_DONE_WHEN. Quote the two assert strings in the return. Do not edit yet.
why: the face line keeps its own "Done when:". Only the extracted value drops the label the template adds again.
  w03: Run the four checks at this start and paste each command and exit code. All three greps exit 1. cargo test --lib done_when_lines exits 0.
why: the greps fail because the tests lock the bug. The lib test passes because the unit test matches today's function.
  w04: Change done_when_lines so the returned text starts after "done when:" and one following space, and keeps the rest of the line, including the source tail. Update the unit test in the same file. "DONE WHEN: Yes." becomes "Yes." An empty face still returns "none".
why: one label, from the template. The stored face text is not rewritten.
  w05: In tests/wf.rs change only REAL_DONE_WHEN and the asserts that expect the doubled label. REAL_FACE_01 stays. The prompt assert becomes one "Done when (face 01):" plus the body. The pack assert becomes one "done when:" field plus the body. The check-report assert at tests/wf.rs:516 ("done when (01): Done when: checks pass.") reads the same pack field, so it becomes "done when (01): checks pass." too. Do not edit any other test in that file. The six Windows failures and the 10s draft test stay as they are.
why: those two tests are what lock catch 38. The rest of tests/wf.rs is a different pass, and 5d37e990 already has its own copy.
  w06: Run the four checks on the tip. All four exit 0. Also run cargo test --test wf pack_prints_prompt_and_pins_axioms_and_design, cargo test --test wf pack_reads_inline_done_when_from_real_face_01 and cargo test --test wf check_reads_done_when_from_the_pack_and_notes_drift, and paste the result lines. pack_prints_prompt_and_pins_axioms_and_design already fails at the start at tests/wf.rs:37 (the AGENTS.md link-table assert; a start failure on Windows and Linux, named in the 0404.05.04 return), before it reaches the Done-when asserts. That is not this pass: paste where it panics; it must not panic at the Done-when asserts. Paste git diff --name-only ef3c5d5ce154d183e385ed2d84ae64e8d35ff407..HEAD. Only src/page.rs, tests/wf.rs, and the return may appear. If another test fails because of this change, stop and end the job need. Name the file. Do not edit it.
why: the greps are the gates that failed at the start. The two named wf tests are the behavior. A third file is outside the grant.
  w07: Write and push the official return on grok3/done-when-once-2026-11-29. Trailer Builder: Grok-3.
why: Prima files the page from that file.
may touch:   src/page.rs, tests/wf.rs
must not:    anything outside may touch (the return check refuses it)
checks:      git grep -q -F -e "Done when (face 01): Done when:" -- tests/wf.rs && exit 1 || exit 0; git grep -q -F -e "done when:   Done when:" -- tests/wf.rs && exit 1 || exit 0; git grep -q -F -e "done when (01): Done when:" -- tests/wf.rs && exit 1 || exit 0; cargo test --lib done_when_lines --offline   (one command each, split by ;)
done when:   Done when: done_when_lines("Goal: a.\nDone when: checks pass.\n") returns "checks pass." and the "DONE WHEN: Yes." case returns "Yes."
Done when: pack_reads_inline_done_when_from_real_face_01 and check_reads_done_when_from_the_pack_and_notes_drift pass with the label once; the Done-when asserts in pack_prints_prompt_and_pins_axioms_and_design expect the label once (that test already fails at the start at tests/wf.rs:37, a start failure, and must not newly fail at its Done-when asserts); the four checks pass on the tip.
Done when: the official return is on grok3/done-when-once-2026-11-29.
stop if:     a failing test is in a file outside may touch (end that job need and name the file); you would change a template, src/cmd.rs, or the face 01 text a page stores; you would edit tests/wf.rs except the Done-when asserts this pack names
pins (Prime read these before drafting; checked again at release):
  face 04:        none
  face 06:        entry 46, hash ed4f0675eac7
  last closed 05: 05.03 closed at entry 45
sources:
  face 01:        v5 entry 47 hash f8e52e26fb5a
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

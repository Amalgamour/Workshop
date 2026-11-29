=== WORKSHOP JOB 90.50.10.0408.05.04 ===
Pack hash: 30ec732edf29f6f59509233b026fbc6237800d058f2bb59bdc51b30eea456c53 (log entry 38, 2026-11-29T22:58:40Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0408 04 --as <your-name>
Repo: work   Branch: grok5/withdrawn-hash-note-2026-11-29   Start: 4903a109da3bf1d21fdb8d4e8ae89ffccf4e241f
Read first: pages/90.50.10.0408/05.04/AGENTS.md (sha256 3a629707ebb3), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: hash_notes says a broken link on a withdrawn pass changed after the pass was withdrawn, and still says "after the pass closed" only for a pass that closed
Builder: Grok-5. Pack drafted by Checker-1 (0707.05.03, docs/checks/ at a1a1754e); reviewed and issued by Prima (t676u, t677u).
Done when: the hash note for a withdrawn pass with a broken link contains "after the pass was withdrawn" and does not contain "after the pass closed". A closed pass still uses "after the pass closed".
Done when: withdrawn_hash_note_does_not_say_closed passes, the six tests already in the file still pass (with the one assert in rule_change_after_withdraw_is_not_a_fault moved to the withdrawn wording), and the official return is on grok5/withdrawn-hash-note-2026-11-29.

Jobs:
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
May touch: src/render.rs, tests/page_render_withdrawn.rs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: git grep -q -F -e "after the pass was withdrawn" -- src/render.rs; git grep -q -F -e "withdrawn_hash_note_does_not_say_closed" -- tests/page_render_withdrawn.rs; git grep -q -F -e "link 2 changed after the pass closed" -- tests/page_render_withdrawn.rs && exit 1 || exit 0; cargo test --test page_render_withdrawn --offline
Done when (face 01): Done when: the hash note for a withdrawn pass with a broken link contains "after the pass was withdrawn" and does not contain "after the pass closed". A closed pass still uses "after the pass closed".
Done when: withdrawn_hash_note_does_not_say_closed passes, the six tests already in the file still pass (with the one assert in rule_change_after_withdraw_is_not_a_fault moved to the withdrawn wording), and the official return is on grok5/withdrawn-hash-note-2026-11-29.
Stop if: the wording for a closed pass would lose "after the pass closed"; the fix needs src/board.rs or any file outside may touch; you would make a withdrawn broken link into a hash fault (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0408/05.04/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0408.05.04.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0408 04 --branch grok5/withdrawn-hash-note-2026-11-29 --commit <sha> --file .workshop/returns/90.50.10.0408.05.04.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

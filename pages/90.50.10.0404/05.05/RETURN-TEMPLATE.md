# Return 90.50.10.0404.05.05
pack: a4aaa3f23abdb26baf5d4f4b1ef7ca099b3bec9befdf164706dce2dd3ec84f36
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - SETUP. Create grok3/done-when-once-2026-11-29 from ef3c5d5ce154d183e385ed2d84ae64e8d35ff407 and push it. Record the folder, the start SHA, the OS, and git --version. Use a CARGO_TARGET_DIR only this branch uses.
why: the double is on this tip, which is the closed 05.04 tree. The hook pack uses a different tree and does not list these files.
w02: <done | need | blocked> - Read src/page.rs done_when_lines and its unit test done_when_lines_reads_face_01. Read tests/wf.rs pack_prints_prompt_and_pins_axioms_and_design and pack_reads_inline_done_when_from_real_face_01, including REAL_FACE_01 and REAL_DONE_WHEN. Quote the two assert strings in the return. Do not edit yet.
why: the face line keeps its own "Done when:". Only the extracted value drops the label the template adds again.
w03: <done | need | blocked> - Run the four checks at this start and paste each command and exit code. All three greps exit 1. cargo test --lib done_when_lines exits 0.
why: the greps fail because the tests lock the bug. The lib test passes because the unit test matches today's function.
w04: <done | need | blocked> - Change done_when_lines so the returned text starts after "done when:" and one following space, and keeps the rest of the line, including the source tail. Update the unit test in the same file. "DONE WHEN: Yes." becomes "Yes." An empty face still returns "none".
why: one label, from the template. The stored face text is not rewritten.
w05: <done | need | blocked> - In tests/wf.rs change only REAL_DONE_WHEN and the asserts that expect the doubled label. REAL_FACE_01 stays. The prompt assert becomes one "Done when (face 01):" plus the body. The pack assert becomes one "done when:" field plus the body. The check-report assert at tests/wf.rs:516 ("done when (01): Done when: checks pass.") reads the same pack field, so it becomes "done when (01): checks pass." too. Do not edit any other test in that file. The six Windows failures and the 10s draft test stay as they are.
why: those two tests are what lock catch 38. The rest of tests/wf.rs is a different pass, and 5d37e990 already has its own copy.
w06: <done | need | blocked> - Run the four checks on the tip. All four exit 0. Also run cargo test --test wf pack_prints_prompt_and_pins_axioms_and_design, cargo test --test wf pack_reads_inline_done_when_from_real_face_01 and cargo test --test wf check_reads_done_when_from_the_pack_and_notes_drift, and paste the result lines. pack_prints_prompt_and_pins_axioms_and_design already fails at the start at tests/wf.rs:37 (the AGENTS.md link-table assert; a start failure on Windows and Linux, named in the 0404.05.04 return), before it reaches the Done-when asserts. That is not this pass: paste where it panics; it must not panic at the Done-when asserts. Paste git diff --name-only ef3c5d5ce154d183e385ed2d84ae64e8d35ff407..HEAD. Only src/page.rs, tests/wf.rs, and the return may appear. If another test fails because of this change, stop and end the job need. Name the file. Do not edit it.
why: the greps are the gates that failed at the start. The two named wf tests are the behavior. A third file is outside the grant.
w07: <done | need | blocked> - Write and push the official return on grok3/done-when-once-2026-11-29. Trailer Builder: Grok-3.
why: Prima files the page from that file.
proof: <commits, tests run and what they showed>
design review: <the design files you compared your work against (at least docs/AXIOMS.md and docs/DESIGN.md in the kit), what matched, and any place it differs; t416u>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

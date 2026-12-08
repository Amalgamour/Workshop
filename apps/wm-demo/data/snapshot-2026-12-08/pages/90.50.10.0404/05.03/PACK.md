WORKSHOP PACK 90.50.10.0404.05.03
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0404 (wf: returns state a design review (t416u))
prime:       prima
predecessor: 05.02
repo:        work
start:       b382c7c5debf274502d1d1f9371815f37915eb96
branch:      pass/90.50.10.0404.05.03
return file: .workshop/returns/90.50.10.0404.05.03.md
grant:       src/, templates/, tests/wf.rs, tests/page_why_first.rs (t461u, 0404 check entry 10, t651u (Director: issue packs via wf); run by Prima as Director proxy for Matthew t641u/t651u, under construction)
axioms:      1.7.8.9
outcome:     New template version 5 prints a why / status / did / issues block per job, plus pack review, and wf return refuses a missing why (return-refused); the Q1-Q8 defaults are in the code; cargo test --lib, cargo test --test page_why_first and cargo test --test page_0408 pass on the work branch; existing withdraw tests stay green
overview:    Builder: Grok-3. Checker: Grok-Check. This wf pack (90.50.10.0404.05.03) replaces the hand-written G3 prompt on work page 2026-11-29b (t651u). Work branch already created, keep using it: grok3/wf-why-first-impl-2026-11-29. wf will also print pass/90.50.10.0404.05.03 as the formal pack branch; do not create that pass/ branch, and push only the grok3 branch. Start is P1 tip b382c7c5. Read WF-WHY-FIRST.md with git show origin/cloud/wf-why-first:docs/spec/WF-WHY-FIRST.md (trial design only). Stay out of withdraw: do not change src/cmd.rs withdraw() or the draft withdrawn-skip unless a required test breaks, and then say so. Return format (why-first, t637u): each job in the return has, in order, Why (your why-first answer and the axioms it serves), Did (status first: done / partly done / declined, then what you did), and Issues (or none). After the jobs: not done, issues found, noticed, authority needed next, and a look-back on all the whys. The official return file is the one this pack prints. Keep any commits already on the grok3 branch that fit this pack; redo or drop the ones that do not, and say which in the return.
jobs:
  w01: SETUP. Confirm you are on grok3/wf-why-first-impl-2026-11-29 at b382c7c5debf274502d1d1f9371815f37915eb96, the branch is pushed, cargo build succeeds, and the return records the local folder, the start SHA, and cargo --version.
  w02: Read, read-only: WF-WHY-FIRST.md sections 1-6 and 9; the cite index; src/cmd.rs parse_return, RETURN_KEYS, jobs_not_done, ret, refuse_passed, signoff; src/render.rs TEMPLATE_VER and packed_templates, at the start commit. The return's task 2 cites each spot with file and line and restates Q1-Q8 in one short list.
  w03: Baseline. Run cargo test --lib and cargo test --test page_0408 at the start commit. Save the result lines. Expect lib 52 passed and page_0408 9 passed (P1 tip). Both result lines go in the return.
  w04: Add src/why_first.rs with the parse helpers: multi-line job blocks; required non-empty why:; status in the Q1 set of five (done, partly-done, declined, need, blocked); required did: and issues:; pack review required and non-placeholder. Unit-test these helpers. cargo test --lib must pass and the new helper tests are named in the return.
  w05: Add template version 5. Bump TEMPLATE_VER to 5. Teach packed_templates to accept 5 and refuse unknown versions as today. Keep v1-v4 byte-for-byte in behaviour. Put the why-first return stub in templates/v5/return.txt (or the path packed_templates uses). A unit test in render.rs shows v5 selects the new return text, v4 is unchanged, and TEMPLATE_VER is 5.
  w06: Change return_template so a v5 pack prints the four-part job stub (why, status, did, issues), not the old first-word line. Old versions keep the old line. A test shows the v5 stub text, and a v4 (or v2) pack still gets the old job line.
  w07: Wire parse_return in src/cmd.rs to use the why_first helpers when the pack's template version is 5 (and only then). A missing why refuses the return and records return-refused. Keep the first-word done|need|blocked rule for v1-v4. Tests in tests/page_why_first.rs prove: a good v5 return is accepted; a v5 return with no why is refused and the log has return-refused; a v4 return in the old shape is still accepted.
  w08: Wire jobs_not_done, ret() elevate, and refuse_passed / signoff for declined and partly-done (Q1, Q8). Elevate those statuses. A passed signoff with a declined job and no --cards + --note is refused. With --cards naming the job carried (or the pack's card word) plus --note why (ref), it may pass. Tests cover both the refuse and the --cards + --note path.
  w09: Update templates/prompt.txt and templates/agents.txt (and v5 copies if you added them) so a new pack tells the builder: write why first, decline is allowed with a report, pack review is required after all jobs, no fake why. Prefer putting why-first wording in the v5 files and leaving the shared templates/prompt.txt and agents.txt safe for older versions if those files are also used by v2.
  w10: Tests in tests/page_why_first.rs, Windows-safe: no std::os::unix; no checks that are only true, grep, or test. Include at least: missing why refuses; declined job is not-done; pack review missing refuses; old v4 still works; after a declined job, signoff passed needs --cards + --note. cargo test --test page_why_first and cargo test --test page_0408 and cargo test --lib all pass, and each new test name is in the return.
  w11: Fail as designed. Put only your new tests/page_why_first.rs on a worktree of the start commit (no src or template changes) and run cargo test --test page_why_first there. Remove that worktree after. The return shows that the new tests fail at the start, and the reason each fails.
  w12: If override-decline needs src/page.rs (KINDS is there), write the exact hook lines in the return (do not edit page.rs). If you found you could finish without a new kind, say why in the return.
  w13: Look back over every why, then write and push the official wf return file this pack names, with the why-first form in the overview. Commit by path, trailer Builder: Grok-3, push only grok3/wf-why-first-impl-2026-11-29.
may touch:   src/why_first.rs, src/cmd.rs, src/render.rs, templates/pack.txt, templates/return.txt, templates/prompt.txt, templates/agents.txt, templates/v5/return.txt, templates/v5/agents.txt, templates/v5/prompt.txt, tests/page_why_first.rs
must not:    anything outside may touch (the return check refuses it)
checks:      cargo test --lib; cargo test --test page_why_first; cargo test --test page_0408   (one command each, split by ;)
done when:   Done when: New template version 5 prints a why / status / did / issues block per job, plus pack review, and wf return refuses a missing why (return-refused), on the work branch.
Done when: The Q1-Q8 defaults are in the code. Tests cover the new parse, a decline, pack review, and old v1-v4 packs still parse the old way.
Done when: cargo test --lib and cargo test --test page_why_first and cargo test --test page_0408 pass on the work branch. Existing withdraw tests stay green.
Done when: the wf return file is filled in the why-first form (each job: Why, Did, Issues; then look-back) and pushed.
stop if:     a file outside may touch must change to make a test pass, except you may write a page.rs hook file in the return and decline or partly-do that one task; the only way forward weakens P1's withdraw --why or the draft withdrawn-skip, or deletes, skips or ignores a test; you would need to run wf on a real page, or touch .workshop/ or pages/ except the official return file this pack names
pins (Prime read these before drafting; checked again at release):
  face 04:        none
  face 06:        entry 25, hash 7c4475d096fd
  last closed 05: 05.02 closed at entry 22
sources:
  face 01:        v3 entry 24 hash bbb681e8e8a9
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

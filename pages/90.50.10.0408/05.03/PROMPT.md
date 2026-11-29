=== WORKSHOP JOB 90.50.10.0408.05.03 ===
Pack hash: 95a7c78a76cc308ac13a5b4bd4fd4796341c999c621d2a507598d41f58fa8873 (log entry 27, 2026-11-29T20:49:33Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0408 03 --as <your-name>
Repo: work   Branch: grok5/withdrawn-render-2026-11-29   Start: 120ec19436db5127597be2f373bd4ded7a750887
Read first: pages/90.50.10.0408/05.03/AGENTS.md (sha256 7683a5e95bd8), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Make src/render.rs treat a withdrawn pass as final, not current, in rule_locks, log_state and the rule-lock part of hash_faults, as wf status already does since 05.02. Sealed pack files of a withdrawn pass keep their tamper and hash checks. src/board.rs (P3, 0424) is reported only. Band door: 90.50.10.0400.
Builder: Grok-5. Work branch: grok5/withdrawn-render-2026-11-29, from start 120ec19436db5127597be2f373bd4ded7a750887 (05.02 tip). Checker: prima-check.
Done when: rule_locks, log_state and hash_faults no longer treat a withdrawn pass as the live pass, with tests in tests/page_render_withdrawn.rs that fail at the start and pass at the tip.
Done when: a stripped hash on a withdrawn pack is still a fault.
Done when: cargo test --lib, cargo test --test page_0408, cargo test --test page_status_withdrawn, cargo test --test lab_0408 and cargo test --test page_render_withdrawn pass, and the full suite has no new failure against the start.
Done when: the src/board.rs report is in the return, and the wf return is filled in the why-first form and pushed on the work branch.

Jobs:
  w01: SETUP. Create grok5/withdrawn-render-2026-11-29 from 120ec19436db5127597be2f373bd4ded7a750887 and push it. Confirm cargo build succeeds with your own CARGO_TARGET_DIR. The return records the local folder, the start SHA, the target dir, cargo --version and git --version.
  w02: Read, read-only, at the start commit: your 05.02 return (w10 table and issues found); src/render.rs rule_locks, log_state, folder_state, hash_faults and broken_links; src/status.rs live() from 05.02 (read only); src/board.rs about lines 136 and 176 (read only). Cite each spot with file:line, say what it does today with a withdrawn pass, and say in one line whether it should change and why.
  w03: Baseline. At the start commit run the five checks (page_render_withdrawn will not exist yet; say so) and cargo test --no-fail-fast, with your own target dir. Put the result lines and every failing test name in the return.
  w04: rule_locks. A withdrawn pass is not listed as rule-locked. A live pass still is. Test it.
  w05: log_state. The page state skips a withdrawn pass the way status does: halted, else the newest live pass's tail, else closed if any pass closed, else a word for a page whose only passes are withdrawn (pick it, say why, and keep the views readable), else init. Test it, including a page with one closed pass and a later withdrawn pass.
  w06: hash_faults. The mid-pass rule-change check does not fire for a withdrawn pass. The missing-hash and reuse checks on that pass's sealed files still fire. Test both: a rule file change after a withdraw is not a fault for that pass; a stripped hash on the withdrawn pack is still a fault.
  w07: Any other spot in src/render.rs that filters only on tail != "closed" and means live: list each, change it the same way if it means live, or say why it stays. One small shared helper is fine if it keeps the code clear.
  w08: Tests in tests/page_render_withdrawn.rs, Windows-safe (no std::os::unix, no checks that are only true, grep or test). cargo test --test page_render_withdrawn passes, and each test name is in the return.
  w09: Fail as designed. Put only tests/page_render_withdrawn.rs on a worktree of the start commit and run cargo test --test page_render_withdrawn there. Remove that worktree after. The return shows which tests fail at the start and why each fails.
  w10: Run the five checks and cargo test --no-fail-fast at your tip, with your own target dir. Compare the full list to w03: fixed, still failing, new. No new failure.
  w11: Read-only report for P3: src/board.rs lines about 136 and 176 at your tip. A short table: file:line, today's behaviour with a withdrawn pass, the change you would make, why, and that P3 (0424) owns it.
  w12: Look back over every why, then write and push the official wf return file this pack names, in the why-first form. Commit by path, trailer Builder: Grok-5, push only grok5/withdrawn-render-2026-11-29.
May touch: src/render.rs, tests/page_render_withdrawn.rs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test --lib; cargo test --test page_0408; cargo test --test page_status_withdrawn; cargo test --test lab_0408; cargo test --test page_render_withdrawn
Done when (face 01): Done when: rule_locks, log_state and hash_faults no longer treat a withdrawn pass as the live pass, with tests in tests/page_render_withdrawn.rs that fail at the start and pass at the tip.
Done when: a stripped hash on a withdrawn pack is still a fault.
Done when: cargo test --lib, cargo test --test page_0408, cargo test --test page_status_withdrawn, cargo test --test lab_0408 and cargo test --test page_render_withdrawn pass, and the full suite has no new failure against the start.
Done when: the src/board.rs report is in the return, and the wf return is filled in the why-first form and pushed on the work branch.
Stop if: a file outside may touch must change to make a check pass (including src/status.rs, src/board.rs, src/cmd.rs, tests/common/mod.rs, tests/page_0408.rs); the only way forward drops a tamper or hash check on sealed pack files, or deletes, skips, ignores or loosens a test; you would edit a file another pack owns this round; you would need to run wf on a real page, or touch .workshop/ or pages/ except the official return file this pack names (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0408/05.03/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0408.05.03.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0408 03 --branch grok5/withdrawn-render-2026-11-29 --commit <sha> --file .workshop/returns/90.50.10.0408.05.03.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

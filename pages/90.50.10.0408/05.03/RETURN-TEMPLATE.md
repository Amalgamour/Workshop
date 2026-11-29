# Return 90.50.10.0408.05.03
pack: 95a7c78a76cc308ac13a5b4bd4fd4796341c999c621d2a507598d41f58fa8873
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - SETUP. Create grok5/withdrawn-render-2026-11-29 from 120ec19436db5127597be2f373bd4ded7a750887 and push it. Confirm cargo build succeeds with your own CARGO_TARGET_DIR. The return records the local folder, the start SHA, the target dir, cargo --version and git --version.
w02: <done | need | blocked> - Read, read-only, at the start commit: your 05.02 return (w10 table and issues found); src/render.rs rule_locks, log_state, folder_state, hash_faults and broken_links; src/status.rs live() from 05.02 (read only); src/board.rs about lines 136 and 176 (read only). Cite each spot with file:line, say what it does today with a withdrawn pass, and say in one line whether it should change and why.
w03: <done | need | blocked> - Baseline. At the start commit run the five checks (page_render_withdrawn will not exist yet; say so) and cargo test --no-fail-fast, with your own target dir. Put the result lines and every failing test name in the return.
w04: <done | need | blocked> - rule_locks. A withdrawn pass is not listed as rule-locked. A live pass still is. Test it.
w05: <done | need | blocked> - log_state. The page state skips a withdrawn pass the way status does: halted, else the newest live pass's tail, else closed if any pass closed, else a word for a page whose only passes are withdrawn (pick it, say why, and keep the views readable), else init. Test it, including a page with one closed pass and a later withdrawn pass.
w06: <done | need | blocked> - hash_faults. The mid-pass rule-change check does not fire for a withdrawn pass. The missing-hash and reuse checks on that pass's sealed files still fire. Test both: a rule file change after a withdraw is not a fault for that pass; a stripped hash on the withdrawn pack is still a fault.
w07: <done | need | blocked> - Any other spot in src/render.rs that filters only on tail != "closed" and means live: list each, change it the same way if it means live, or say why it stays. One small shared helper is fine if it keeps the code clear.
w08: <done | need | blocked> - Tests in tests/page_render_withdrawn.rs, Windows-safe (no std::os::unix, no checks that are only true, grep or test). cargo test --test page_render_withdrawn passes, and each test name is in the return.
w09: <done | need | blocked> - Fail as designed. Put only tests/page_render_withdrawn.rs on a worktree of the start commit and run cargo test --test page_render_withdrawn there. Remove that worktree after. The return shows which tests fail at the start and why each fails.
w10: <done | need | blocked> - Run the five checks and cargo test --no-fail-fast at your tip, with your own target dir. Compare the full list to w03: fixed, still failing, new. No new failure.
w11: <done | need | blocked> - Read-only report for P3: src/board.rs lines about 136 and 176 at your tip. A short table: file:line, today's behaviour with a withdrawn pass, the change you would make, why, and that P3 (0424) owns it.
w12: <done | need | blocked> - Look back over every why, then write and push the official wf return file this pack names, in the why-first form. Commit by path, trailer Builder: Grok-5, push only grok5/withdrawn-render-2026-11-29.
proof: <commits, tests run and what they showed>
design review: <the design files you compared your work against (at least docs/AXIOMS.md and docs/DESIGN.md in the kit), what matched, and any place it differs; t416u>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

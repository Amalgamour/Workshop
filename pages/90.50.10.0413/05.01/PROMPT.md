=== WORKSHOP JOB 90.50.10.0413.05.01 ===
Pack hash: 73e20dcc2f30c059b31b3b99c012bab15260b4dee00db36c4d4c634877e5ce53 (log entry 18, 2026-12-09T17:05:10Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0413 01 --as <your-name>
Repo: .   Branch: pass/90.50.10.0413.05.01   Start: e4ff150adf8d785b79dbb36dbfda8953f1cf0ed2
Read first: pages/90.50.10.0413/05.01/AGENTS.md (sha256 b0346c125790), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Page 90.50.10.0413 delivers the read-only work-order view (G5, STAGE-PLAN §14). wf prints pages/<page>/05.NN/WORK-ORDER.md from the log only — sections in order, no write path.

Done when: A pass is closed passed with real tests in tests/lab_0413.rs; the view prints 90.50.10.0498 pass 05.01 correctly from the packs log; PACK.md and PROMPT.md hashes still hold for seated passes.
Jobs:
  w01: Implement render::work_order and views(); gate optional missing WORK-ORDER.md; eight sections per PASS-RECORD §5.
  w02: Add tests/lab_0413.rs (0701 cases 1-9 scoped for framing); demo includes 0498.05.01 fixture read.
May touch: src/render.rs, src/lib.rs, tests/lab_0413.rs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: CARGO_TARGET_DIR=target-lab0413 cargo test --test lab_0413 && CARGO_TARGET_DIR=target-wf cargo test --test wf work_order
Done when (face 01): lab_0413.rs green; verify --fix on packs 0498 prints 05.01/WORK-ORDER.md with closed pass sections; pack hashes unchanged.
Stop if: none (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0413/05.01/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0413.05.01.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0413 01 --branch pass/90.50.10.0413.05.01 --commit <sha> --file .workshop/returns/90.50.10.0413.05.01.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

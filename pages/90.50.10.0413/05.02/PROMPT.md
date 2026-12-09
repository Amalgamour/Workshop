=== WORKSHOP JOB 90.50.10.0413.05.02 ===
Pack hash: cf5e9e510ad872bab08f836dc897a7152dce8cbba17d54e6eb8eb0231509261e (log entry 49, 2026-12-09T17:08:36Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0413 02 --as <your-name>
Repo: .   Branch: pass/90.50.10.0413.05.02   Start: f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
Read first: pages/90.50.10.0413/05.01/AGENTS.md (sha256 b0346c125790, reused from 05.01), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Page 90.50.10.0413 delivers the read-only work-order view (G5, STAGE-PLAN §14). wf prints pages/<page>/05.NN/WORK-ORDER.md from the log only — sections in order, no write path.

Done when: A pass is closed passed with real tests in tests/lab_0413.rs; the view prints 90.50.10.0498 pass 05.01 correctly from the packs log; PACK.md and PROMPT.md hashes still hold for seated passes.
Jobs:
  w01: Implement render::work_order and views(); ViewDiff::blocks_commands for legacy missing WORK-ORDER.md.
  w02: Add tests/lab_0413.rs with 0498.05.01 demo from packs log.
May touch: src/render.rs, src/lib.rs, tests/lab_0413.rs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: CARGO_TARGET_DIR=target-lab0413 cargo test --test lab_0413 && CARGO_TARGET_DIR=target-wf cargo test --test wf work_order
Done when (face 01): lab_0413.rs green; 0498.05.01 WORK-ORDER shows closed pass sections.
Stop if: none (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0413/05.02/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0413.05.02.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0413 02 --branch pass/90.50.10.0413.05.02 --commit <sha> --file .workshop/returns/90.50.10.0413.05.02.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

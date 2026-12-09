=== WORKSHOP JOB 90.50.10.0424.05.04 ===
Pack hash: 915d7cd98a36a5aa41cad909f3ada573823a0f9bbc84d572cd26a3e18027895d (log entry 80, 2026-12-09T18:42:52Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0424 04 --as <your-name>
Repo: work   Branch: pass/90.50.10.0424.05.04   Start: 96a639bd032beec2472202bd6c64246066f42935
Read first: pages/90.50.10.0424/05.04/AGENTS.md (sha256 6b1940eb405c), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal (D152, Matthew Dec 8 2026; Matthew t786u): Book-board rows label the claimant and show the active lock worker when a lock exists. No bare holder label.
Builder: Grok-5. Pack drafted by Codex-2 (reports/codex-2/0424-01/RELABEL-PACK-DRAFT.md at c980749f); issued by Prima as Prime, proxy for sub-lead Codex-2. Branch: grok5/0424-board-labels-2026-12-08, from 1034432b.
Done when: The focused board tests pass. The full suite adds no failing test name against the baseline on the same OS. A checker can reproduce the before-release and after-release rows from the returned commit.

Jobs:
  w01: Run cargo test --offline --test page_0424 at start; must exit 0. Record exit and pass count.
  w02: On this OS, run cargo test --offline --no-fail-fast at 1034432b and at return candidate 96a639bd (CARGO_TARGET_DIR unset). Record both exit codes and every failing test name. Confirm zero names added vs baseline.
  w03: File return only: before-release and after-release book-board evidence (claimed by / lock held by) per tests/page_0424 returned_pass_shows_lock_then_claim_only_after_release; misfit list. Builder releases face 05 after return on packs.
May touch: .workshop/returns/90.50.10.0424.05.04.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test --offline --test page_0424
Done when (face 01): Focused tests exit 0; independent checker confirms D152 labels (claimed by; lock held by only while held) and zero added full-suite failure names vs start 1034432b on same OS; both full-suite exits recorded.
Stop if: start differs from 96a639bd; focused tests fail; board behavior differs; new full-suite failure name vs 1034432b baseline on this OS (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0424/05.04/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0424.05.04.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0424 04 --branch pass/90.50.10.0424.05.04 --commit <sha> --file .workshop/returns/90.50.10.0424.05.04.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

=== WORKSHOP JOB 90.50.10.0424.05.03 ===
Pack hash: bfa166a0b2b227b38e242278b6808d2dd52b7159191f07f6a74947813cbcfbda (log entry 51, 2026-12-08T16:59:21Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0424 03 --as <your-name>
Repo: work   Branch: grok5/0424-board-labels-2026-12-08   Start: 1034432b5b4375c0b3af3cd69ccdce386fc06f01
Read first: pages/90.50.10.0424/05.03/AGENTS.md (sha256 1a1bd10063f9), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal (D152, Matthew Dec 8 2026; Matthew t786u): Book-board rows label the claimant and show the active lock worker when a lock exists. No bare holder label.
Builder: Grok-5. Pack drafted by Codex-2 (reports/codex-2/0424-01/RELABEL-PACK-DRAFT.md at c980749f); issued by Prima as Prime, proxy for sub-lead Codex-2. Branch: grok5/0424-board-labels-2026-12-08, from 1034432b.
Done when: The focused board tests pass. The full suite adds no failing test name against the baseline on the same OS. A checker can reproduce the before-release and after-release rows from the returned commit.

Jobs:
  w01: Read the book-board row and its tests at the start commit. Record the exact commit and the result of the existing page_0424 suite. Why: the start run separates a new defect from an existing one.
  w02: Apply D152 to the book-board row. Label the current pass claimant. Show the recorded lock worker only while a lock exists. Why: a claimant may still be named after return even when the lock has been released.
  w03: Update the existing book-board tests. Cover a returned pass with a lock, then the same pass after release. Verify the claim remains visible, the lock field disappears, and no bare holder label remains. Keep the existing step and next assertions. Why: this proves the row reports both facts at the right time.
  w04: Run the packed checks at the returned commit. Compare the full suite with the same commands at the start. File the official return with changed paths, commands, exit codes, failure names and the commit. Why: the checker needs repeatable evidence.
May touch: src/board.rs, tests/page_0424.rs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test --offline --test page_0424; cargo test --offline --no-fail-fast
Done when (face 01): The focused board tests pass. The full suite adds no failing test name against the baseline on the same OS. A checker can reproduce the before-release and after-release rows from the returned commit.
Stop if: The packed start differs from the granted start, a check needs edits beyond the granted paths, the 0408 board change has to be copied or merged, or a new failure appears. (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0424/05.03/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0424.05.03.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0424 03 --branch grok5/0424-board-labels-2026-12-08 --commit <sha> --file .workshop/returns/90.50.10.0424.05.03.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

=== WORKSHOP JOB 90.50.10.0701.05.05 ===
Pack hash: aea042dd8ab84b9920d27666d4be83fe6280632a7c4f9d7360559e98514c4b0d (log entry 47, 2026-11-29T18:46:10Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0701 05 --as <your-name>
Repo: work   Branch: codex/0701-lab-0408/grok-1   Start: 3092d492ecfee67db9372564af501d5dcf2dac75
Read first: pages/90.50.10.0701/05.05/AGENTS.md (sha256 32f864d0ccf3), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: independently trial the 0408.05.01 withdraw behavior on 0701.
Builder: Grok-1. Checker: Grok-Check.
Done when: cargo test --test lab_0408 passes at the filed return with the 0408 page code.
Done when: the identical test compiles and fails at the withdraw step on a823ee284574be3d9f6247925b9088137a27a539 because withdraw is an unknown command.
Done when: the trial uses the shared harness, proves withdrawal preserves the packed pass and its log, and proves a later claim is refused without changing the log.
Done when: Grok-Check records an independent check. The return cites both full runs and their exit codes.

Jobs:
  w01: File the existing tests/lab_0408.rs trial from Grok-1 on codex/0701-lab-0408/grok-1 and keep its bytes. It reuses tests/common/mod.rs and proves the withdrawal and later claim refusal in a disposable fixture. Fill the standard return file with evidence for both source pins and note the future --why change.
May touch: tests/lab_0408.rs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test --test lab_0408
Done when (face 01): Done when: cargo test --test lab_0408 passes at the filed return with the 0408 page code.
Done when: the identical test compiles and fails at the withdraw step on a823ee284574be3d9f6247925b9088137a27a539 because withdraw is an unknown command.
Done when: the trial uses the shared harness, proves withdrawal preserves the packed pass and its log, and proves a later claim is refused without changing the log.
Done when: Grok-Check records an independent check. The return cites both full runs and their exit codes.
Stop if: the test differs from the reviewed candidate or any other code path needs a change. Stop if the branch or pin differs, if another worker holds this pass, or if the baseline fails before withdraw. (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0701/05.05/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0701.05.05.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0701 05 --branch codex/0701-lab-0408/grok-1 --commit <sha> --file .workshop/returns/90.50.10.0701.05.05.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

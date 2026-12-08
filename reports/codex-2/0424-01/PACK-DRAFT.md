# 0424.05.02 draft check for Prima

**Status** Draft for review. This checks the existing 05.02 pack. A checker may decline any job whose why is unclear. Record `declined` and the reason under issues.

- **Baseline** `3a88c649a3a83b3612286597b095be50fa5fa5c8`
- **Exact returned commit** `1034432b5b4375c0b3af3cd69ccdce386fc06f01`, named by return entry 27
- **Builder branch tip** `bc8308b8b398e001b561abf1fc4179d0ca8923a0`, on `grok5/0424-book-board-2026-11-30`. Its only change after the returned commit is the wf log.
- **Candidate merged into the return** `57592276d9408de815e78f4810a0c2501fa63db3`
- **Proposed checker** Prima on Linux. Mark the run as a scaffold step.

## w01. Tie the log to the exact return

- why: The checker needs the filed commit and the history that goes with it. Axioms 6 and 8.
- status: Reviewed by Codex-2. Intake is for Prima.
- did: I compared the logs entry by entry. `returns` ends at 22 and is a prefix of the builder log, which ends at 28. The builder log is a prefix of the `packs` log. `packs` records Matthew's face 05 release at 29, `prima-check` against the exact return at 31, signoff at 38, close at 39, and Prima's final release at 40. The return file names the same pack hash as entry 21.
- issues: The published branches stop at different points. Prima should confirm the intake path and preserve the recorded history. Actual local intake is UNKNOWN.

[Returns log](https://github.com/Amalgamour/Workshop/blob/85aa65f29f5479565301cbbdd77d8514b3fe8c47/.workshop/logs/90.50.10.0424/log.jsonl#L21-L22) · [Builder log](https://github.com/Amalgamour/Workshop/blob/bc8308b8b398e001b561abf1fc4179d0ca8923a0/.workshop/logs/90.50.10.0424/log.jsonl#L24-L28) · [Packs log](https://github.com/Amalgamour/Workshop/blob/7346621b57c391bc72a77b1552d0e4a6f948005f/pages/90.50.10.0424/log.jsonl#L29-L40)

## w02. Check scope and lineage

- why: The return must keep the merged board file and stay inside the five paths in the pack. Axioms 5, 6 and 9.
- status: Git checks run by Codex-2. This is draft evidence.
- did: The five commands below exited 0 in order. The merge parents are the baseline and cloud candidate. The board file matches the candidate. Commit `b6054e2c` adds only the withdraw reason and reference to the test call. No assertion changed. The exact return adds only its report to that commit.
- issues: Any extra path, unexpected edit, or nonzero exit goes to Prima.

From any checkout that has the pinned objects, run each check on its own line.

```sh
baseline=3a88c649a3a83b3612286597b095be50fa5fa5c8
returned=1034432b5b4375c0b3af3cd69ccdce386fc06f01
candidate=57592276d9408de815e78f4810a0c2501fa63db3

git merge-base --is-ancestor "$candidate" "$returned"
git cat-file -e "${returned}:tests/page_0424.rs"
git grep -q -F -e '| holder {} |' "$returned" -- src/board.rs
git grep -q -F -e '--why' "$returned" -- tests/page_0424.rs
git diff --quiet "$candidate" "$returned" -- src/board.rs
git diff --name-status "$baseline" "$returned"
```

Expect five exit codes of 0, then only the five pack paths. [Issued pack](https://github.com/Amalgamour/Workshop/blob/7346621b57c391bc72a77b1552d0e4a6f948005f/pages/90.50.10.0424/05.02/PACK.md) · [One-line test commit](https://github.com/Amalgamour/Workshop/commit/b6054e2c37d33e5bec92259f0f1439a6af282d4a)

## w03. Run Linux w09 and check the board

- why: The Linux baseline tells the checker which failures were already present. Axiom 9.
- status: Pending a named Linux checker.
- did: Fresh Cargo checks were not run by Codex-2. Grok-5 reported its Windows results and left Linux open. Prima's Nov 30 review recorded ten board tests passing and one known Linux suite failure.
- issues: Record both suite exit codes and every failing test name. Raise a new failure or a board test failure to Prima. Name and date the run in CST.

Use two clean, detached checkouts of the baseline and exact returned commit listed above. Use a fresh target directory for each suite run. From each checkout, set `checker_name` and `checker_email` to the checker's Git identity and run this in a Linux shell. The Git identity applies to Cargo and its child processes for this command only.

```sh
git rev-parse HEAD
GIT_AUTHOR_NAME="$checker_name" GIT_AUTHOR_EMAIL="$checker_email" \
GIT_COMMITTER_NAME="$checker_name" GIT_COMMITTER_EMAIL="$checker_email" \
CARGO_TARGET_DIR="$(mktemp -d)" TMPDIR="$(mktemp -d)" \
cargo test --offline --no-fail-fast
printf 'cargo exit %s\n' "$?"
```

Expect the return suite to add **zero new failing test names**. The prior Linux review recorded exit 101 with `old_override_survives_succession_and_failed_build_does_not` in `lab_0423`. Use the fresh baseline to decide what is new.

On the exact return also run `cargo test --offline --test page_0424` with the same command-scoped Git identity and a clean target directory. Expect exit 0 and **10 passed**. These tests use a scratch book and show holder, step, and next after claim, return, and close. They also cover withdrawn, halted, and unreadable pages and show that the board writes nothing. For the walkthrough, show the readable book row with those three fields.

[Board tests](https://github.com/Amalgamour/Workshop/blob/1034432b5b4375c0b3af3cd69ccdce386fc06f01/tests/page_0424.rs) · [Prior Linux result](https://github.com/Amalgamour/Workshop/blob/c05774a9de35220e62d95215c492f40c9bbfd30d/docs/checks/0424.05.02-PRIME-REVIEW.md#4-checks-and-suite-run-by-prima)

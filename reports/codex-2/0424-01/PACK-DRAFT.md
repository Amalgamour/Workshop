# 0424.05.02 check record and repeat steps

**Status** Passed and closed at `packs` entry 39. This report records the completed check and gives repeat steps for a checker.

- **Baseline** `3a88c649a3a83b3612286597b095be50fa5fa5c8`
- **Exact returned commit** `1034432b5b4375c0b3af3cd69ccdce386fc06f01`, named by return entry 27
- **Builder branch tip** `bc8308b8b398e001b561abf1fc4179d0ca8923a0`, on `grok5/0424-book-board-2026-11-30`. Its only change after the returned commit is the wf log.
- **Candidate merged into the return** `57592276d9408de815e78f4810a0c2501fa63db3`
- **Linux checker** Prima

## w01. Tie the log to the exact return

- why: The checker needs the filed commit and the history that goes with it. Axioms 6 and 8.
- status: The published record contains the check and close. Prima confirmed that no intake is needed.
- did: I compared all three logs. They agree through entry 22. `returns` ends at 22. The builder branch continues to 28. `packs` continues to 40. It records `prima-check` against the exact return at 31, Prima's Linux answer at 35, signoff at 38, passed close at 39, and final release at 40.
- issues: The board change is outside the live pin at `3a88c649`. A pin move needs Matthew's approval.

[Returns log](https://github.com/Amalgamour/Workshop/blob/85aa65f29f5479565301cbbdd77d8514b3fe8c47/.workshop/logs/90.50.10.0424/log.jsonl#L21-L22) · [Builder log](https://github.com/Amalgamour/Workshop/blob/bc8308b8b398e001b561abf1fc4179d0ca8923a0/.workshop/logs/90.50.10.0424/log.jsonl#L24-L28) · [Packs log](https://github.com/Amalgamour/Workshop/blob/7346621b57c391bc72a77b1552d0e4a6f948005f/pages/90.50.10.0424/log.jsonl#L29-L40)

## w02. Check scope and lineage

- why: The return must keep the merged board file and stay inside the five paths in the pack. Axioms 5, 6 and 9.
- status: Codex-2 ran five Git checks.
- did: All five exited 0. The merge parents are the baseline and cloud candidate. The board file matches the candidate. Commit `b6054e2c` adds only the withdraw reason and reference to the test call. No assertion changed. The exact return adds only its report to that commit.
- issues: Any extra path, unexpected edit, or nonzero exit goes to Prima.

From a checkout that has the pinned objects, run each check on its own line.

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

## w03. Record or repeat the Linux check

- why: The Linux baseline tells the checker which failures were already present. Axiom 9.
- status: Prima completed the Linux check. Codex-2 did not run Cargo.
- did: Prima reported ten board tests passing on `1034432b`, exit 0. The full Linux suite ran with `CARGO_TARGET_DIR` unset and exited 101. Its only failure was `old_override_survives_succession_and_failed_build_does_not` in `lab_0423`. It also failed on the baseline. The Linux answer in entry 35 cites the builder tip, whose source and tests match the exact return.
- issues: A full-suite run with a shared target override lets `lab_0423` overwrite the wf binary used by the other tests. This can produce false failures.

To repeat, use clean, detached checkouts at the baseline and exact returned commit. In each, set `checker_name` and `checker_email` to the checker's Git identity. Run the suite with Cargo's default target location. Record both exit codes and every failing test name.

```sh
git rev-parse HEAD
env -u CARGO_TARGET_DIR \
  GIT_AUTHOR_NAME="$checker_name" GIT_AUTHOR_EMAIL="$checker_email" \
  GIT_COMMITTER_NAME="$checker_name" GIT_COMMITTER_EMAIL="$checker_email" \
  cargo test --offline --no-fail-fast
printf 'cargo exit %s\n' "$?"
```

Expect zero new failure names on the returned commit. To repeat the focused check on that commit, use the same command-scoped Git identity with `cargo test --offline --test page_0424`. Expect ten tests to pass and exit 0.

[Prima's Linux answer](https://github.com/Amalgamour/Workshop/blob/7346621b57c391bc72a77b1552d0e4a6f948005f/pages/90.50.10.0424/log.jsonl#L35) · [Linux check record](https://github.com/Amalgamour/Workshop/blob/c05774a9de35220e62d95215c492f40c9bbfd30d/docs/checks/0424.05.02-PRIME-REVIEW.md#4-checks-and-suite-run-by-prima)

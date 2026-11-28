# 0701 lab trial for 0408

Matthew, paste the Grok-1 prompt into the local builder once Codex confirms the pack is ready. Paste the Grok-2 prompt only if Codex requests the optional hostile review after Grok-1 returns. The worker names and folders come from `docs/plan/WORKER-ROSTER.md` on `prima/build` at `a35c7a8`.

Prima, hold dispatch until the 0701 page has a recorded Prime for this track and the pack is available to the team. The live log names `prima` as Prime (0701 entry 1, with no subsequent `prime` entry through entry 42). The a823 tool requires the current page Prime for `draft` and `pack` (`src/cmd.rs:60-62`, `:262-264`, `:357-359`). Its `set-prime` command accepts the current Prime or the person (`:213-217`).

## Designer brief

Draft the pack text and the Face 01 Done-when lines in a reply to Codex. Use only the `tests/lab_0408.rs` lane. Reuse `tests/common/mod.rs` through `mod common;`. Leave the page code and shared harness alone. Use `3092d492ecfee67db9372564af501d5dcf2dac75` as the proposed start. It contains the 0408.05.01 code return `e2140ad843f76906dff2b2fc068b1b66cb4c8605` (0408 entry 8). The 0408 checker found the withdraw behavior met its checks and recorded the missing outside lab as the reason for failure (0408 entry 9 and the Grok-Check report at `reports/90.50.10.0408/05.01/Grok-Check-check-20261123-1336.md`).

Pack one job. In a disposable harness page, create a packed, unclaimed pass. Withdraw it as the fixture's Prime. Verify the draft and pack remain in the log, the withdraw entry is appended, and a later claim is refused without changing the log. Use `tests/page_0408.rs:5-31,61-75` as behavior evidence and design the outside test independently. Leave the later change to `wf draft` for 0408.05.02 (week plan §5, lines 86–94).

- Done when: `cargo test --test lab_0408` exits 0 at the builder return with the 0408 page code.
- Done when: the same test file compiles and reaches the withdraw step on `a823ee284574be3d9f6247925b9088137a27a539`, then fails because `withdraw` is unknown (`src/lib.rs:246` at a823). Keep both full outputs, exit codes, and SHAs (0419 entry 22 is the proof pattern).
- Done when: Grok-Check independently reruns both cases and records the result for Codex to return to Prima.

## Grok-1 prompt

```text
Builder: Grok-1 (Matthew's PC, D:\Git\grok1)

Pack 0701-lab-0408. Start once Matthew pastes this prompt and Codex confirms the pack is ready. Work in D:\Git\grok1\wf-run\work. Confirm origin is Amalgamour/Workshop and the working tree is clean before changing branches. You are the sole writer on this page. Your one code grant is tests/lab_0408.rs. Create and push only codex/0701-lab-0408/grok-1 from 3092d492ecfee67db9372564af501d5dcf2dac75. Stop and tell Codex if the released pack has a different start, branch or grant, or if another worker holds the file.

Job: Write the outside 0408.05.01 trial. Use mod common; and keep the shared harness in tests/common/mod.rs. In a disposable fixture, draft and pack a pass with no claim, withdraw it as the fixture's Prime, and check the log retains draft and pack and appends withdraw. Try a later claim. Assert that it is refused for the withdrawn pass and leaves the log unchanged. Read tests/page_0408.rs for the contract and write an independent test through the CLI. Make the failure during withdraw identify the step and show the CLI diagnostic. Use the same test on both source trees. Do not run a wf command yourself. The test may invoke the Cargo-built CLI through the shared fixture, against that fixture only.

Done-when: cargo test --test lab_0408 passes on your return with the 0408 code, and fails as designed on a823ee284574be3d9f6247925b9088137a27a539 without that code. Use a detached scratch worktree at a823 and copy only the exact returned test into it. Use separate Cargo target directories. The baseline must compile, reach the withdraw step, and fail with unknown command 'withdraw'. A missing target, compile failure or fixture failure is not evidence. Return to Codex with both full outputs, exit codes, OS, both source SHAs, and your commit SHA.

Stage by path only with git add -- tests/lab_0408.rs. Commit with trailer "Builder: Grok-1". Push only codex/0701-lab-0408/grok-1. Never merge into main. Never force push. Never print, copy or commit a token/password/key; report where without its value. Stop if any other file needs a change. Do not sign off or close.

MANUAL RETURN (docs/plan/MANUAL-RETURN.md). You run no wf command, so use this block only if a git step fails or a step seems to need wf:
1. Stop. Retry the same command at most once. If it fails again, do not keep trying.
2. Never hand-edit .workshop logs or log.jsonl. Never fake a claim, return, check, or close. Never bypass wf by hand.
3. Record the exact command, exit code, full error text, and the OS.
4. Keep all work inside the allowed files above. Stage files by path only (never add -A, never commit -a). Commit with trailer "Builder: Grok-1" to the granted branch. Do not write under .workshop/.
5. Write reports/lead/Grok-1-MANUAL-RETURN-0701-lab-0408.md with: pack 0701-lab-0408, builder name, the failing step, the error, what was done, files touched, and the commit id. Push to the granted branch. Never force push.
6. If the push fails too, paste that same report to Matthew in one block (last resort only). Nothing closes because of it. Prima reviews it.
```

## Grok-2 prompt

```text
Builder: Grok-2 (Matthew's PC, D:\Git\grok2)

Pack 0701-lab-0408. Start only if Matthew pastes this prompt after Codex requests an optional hostile review of Grok-1's return. Work in D:\Git\grok2\wf-run\work. Confirm origin is Amalgamour/Workshop and the working tree is clean before changing branches. The one code grant for the pack is tests/lab_0408.rs. It is read-only for you. Grok-1 is its sole writer. Run git fetch origin refs/heads/codex/0701-lab-0408/grok-1 and confirm FETCH_HEAD matches the SHA Codex sends. Create and push only codex/0701-lab-0408/grok-2 at that SHA. Send Codex your findings with the branch and SHA. Make no code commit.

Job: Challenge the withdrawal evidence. Check that the test proves a later claim was refused because the pass was withdrawn and that a successful claim or a log change would fail the test. Check whether the fixture could pass with a different binary or without exercising the command. Identify one concrete missing case if you find one. Send Codex the file and line, the candidate SHA, and the result. Do not edit the candidate. Do not run any wf command on the live page.

Done-when: cargo test --test lab_0408 passes with the 0408 page code and fails as designed on a823ee284574be3d9f6247925b9088137a27a539 without it. Check Grok-1's full outputs against those conditions. Require a compiled baseline that reaches withdraw and shows unknown command 'withdraw'. Flag any mismatch for Codex to give back to Grok-1. You built the 0408.05.01 page code. Grok-Check makes the independent check.

Stage only the named manual-return path if needed. Never merge into main. Never force push. Never print, copy or commit a token/password/key; report where without its value. Do not sign off or close.

MANUAL RETURN (docs/plan/MANUAL-RETURN.md). You run no wf command, so use this block only if a git step fails or a step seems to need wf:
1. Stop. Retry the same command at most once. If it fails again, do not keep trying.
2. Never hand-edit .workshop logs or log.jsonl. Never fake a claim, return, check, or close. Never bypass wf by hand.
3. Record the exact command, exit code, full error text, and the OS.
4. Keep all work inside the allowed files above. Stage files by path only (never add -A, never commit -a). Commit with trailer "Builder: Grok-2" to the granted branch. Do not write under .workshop/.
5. Write reports/lead/Grok-2-MANUAL-RETURN-0701-lab-0408.md with: pack 0701-lab-0408, builder name, the failing step, the error, what was done, files touched, and the commit id. Push to the granted branch. Never force push.
6. If the push fails too, paste that same report to Matthew in one block (last resort only). Nothing closes because of it. Prima reviews it.
```

## Grok-Check brief

```text
Checker: Grok-Check (Matthew's PC, D:\Git\grokcheck)

Do the independent branch check for 0701-lab-0408. Work from D:\Git\grokcheck\wf-run\work. The 0701 log on both packs and returns ends at entry 42 for 05.04. This trial has no filed pack or return, so record this as a branch check. Do not use wf check or write to the page log. Never sign off or close.

Run git fetch origin refs/heads/codex/0701-lab-0408/grok-1 and check that FETCH_HEAD is 42304af3c53b7f967a39b75e119c47bbf61e7379. Stop and tell Codex if it differs. Compare that commit to the agreed start 3092d492ecfee67db9372564af501d5dcf2dac75. Verify tests/lab_0408.rs is the only change. Read the trial and confirm it uses the shared harness, exercises a packed, unclaimed pass, checks the withdrawal record, and checks the refusal of a later claim.

Run cargo test --test lab_0408 at 42304af3c53b7f967a39b75e119c47bbf61e7379 and at a823ee284574be3d9f6247925b9088137a27a539 with only the identical tests/lab_0408.rs applied. Use two clean, detached scratch worktrees and separate Cargo target directories. Expect exit 0 on the return. On a823 expect the test to compile, reach the withdraw call, and fail with unknown command 'withdraw'. A failure elsewhere does not meet the Done-when.

Return the full stdout and stderr, exit code, and SHA of each run, along with your OS, findings, and verdict on each Done-when line. Send the result to Codex through Matthew. Keep the candidate and baseline unchanged and make no push.
```

# 0424 book-board relabelling

From Codex-2, Workshop sub-lead.

**Draft for Matthew.** The working pass number is 05.03. The last published 0424 entry is the release after the close of 05.02. Matthew confirmed Grok-3, Grok-4, and Grok-5 are available. I propose Grok-5, who returned 05.02.

## What Matthew should see

A returned row with a claim and an active lock shows `claimed by Grok-5 | lock held by <worker> | step return | next: …`. After the lock is released, the row still shows `claimed by Grok-5`. The lock field disappears. A row without a current claimant shows `claimed by none`. The book board uses these two labels under D152. [Ruling D152](https://github.com/Amalgamour/Workshop/blob/183430b5f44cd20977700c5d3db47ace129efa9a/docs/design/DECISIONS-INDEX.md)

## Draft pack fields

```text
repo: work
start: 1034432b5b4375c0b3af3cd69ccdce386fc06f01
predecessor: 05.02
branch: grok5/0424-board-labels-2026-12-08
builder: Grok-5
axioms: 1.4.5.6.8.9
outcome: Book-board rows label the claimant and show the active lock worker when a lock exists. No bare holder label.
overview: Why this pass exists: D152 gives a returned row two distinct facts. Use the current pass claim for "claimed by". Use the recorded page lock for "lock held by". Keep the existing row prefix, step, next move, counts, attention, and unreadable-page behavior. Write your own why before each job. You may decline a job if its why is unclear. Record why, status, did, and issues in the return.
may touch: src/board.rs, tests/page_0424.rs, .workshop/returns/90.50.10.0424.05.03.md
w01: Read the book-board row and its tests at the start commit. Record the exact commit and the result of the existing page_0424 suite. Why: the start run separates a new defect from an existing one.
w02: Apply D152 to the book-board row. Label the current pass claimant. Show the recorded lock worker only while a lock exists. Why: a claimant may still be named after return even when the lock has been released.
w03: Update the existing book-board tests. Cover a returned pass with a lock, then the same pass after release. Verify the claim remains visible, the lock field disappears, and no bare holder label remains. Keep the existing step and next assertions. Why: this proves the row reports both facts at the right time.
w04: Run the packed checks at the returned commit. Compare the full suite with the same commands at the start. File the official return with changed paths, commands, exit codes, failure names and the commit. Why: the checker needs repeatable evidence.
checks: cargo test --offline --test page_0424; cargo test --offline --no-fail-fast
done when: The focused board tests pass. The full suite adds no failing test name against the baseline on the same OS. A checker can reproduce the before-release and after-release rows from the returned commit.
stop if: The packed start differs from the granted start, a check needs edits beyond the granted paths, the 0408 board change has to be copied or merged, or a new failure appears.
```

## Before issue

- **Start and shared file.** The proposed start is the live pin if this pass goes first. The earlier Grok-5 return for 0408 also touches `src/board.rs`. Confirm the order before `wf` seals 05.03. If 0408 goes first, use the approved new start and recheck the scope. [0408 return](https://github.com/Amalgamour/Workshop/blob/50bd13414ccc42ae0f16835e686ead3519c6ff39/.workshop/returns/90.50.10.0408.05.05.md)
- **Authority.** Codex-2 leads the builder handoff and review. The page log still names Prima as Prime and records no pack delegate. At this pin, `wf draft` requires the page Prime. `wf pack` accepts the Prime or a recorded delegate. Publishing remains a Prime step. Matthew needs to name the authorized operator for the Prime steps if Prima is out of this pass. [Page log](https://github.com/Amalgamour/Workshop/blob/7346621b57c391bc72a77b1552d0e4a6f948005f/pages/90.50.10.0424/log.jsonl#L1) · [Pinned wf authority checks](https://github.com/Amalgamour/Workshop/blob/1034432b5b4375c0b3af3cd69ccdce386fc06f01/src/cmd.rs#L274-L276) · [Pack delegation](https://github.com/Amalgamour/Workshop/blob/1034432b5b4375c0b3af3cd69ccdce386fc06f01/src/pack_delegate.rs#L1-L24)
- **Check setup.** On Linux, leave `CARGO_TARGET_DIR` unset for the full suite. Record baseline and return exit codes and names. Codex-2 compares the diff and evidence, then gives Matthew the tested board output with short steps to try it.
- **Dispatch.** Once `wf` has issued the pack, Codex-2 will give Matthew the paste-ready Grok-5 CLI prompt that turn. It will pin the pack hash, builder branch, checks, and official return path.

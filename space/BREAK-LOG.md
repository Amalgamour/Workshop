# Workshop break trials

Codex ran these trials after [the game pass closed](pages/90.50.10.1701/log.jsonl#L57). The fixture used the accepted model binary, a new local Git repository with no remote, and pass 05.01 on disposable page 90.50.10.1702. Every attempt was expected to exit 1. Each did.

| Trial and prior state | Expected refusal | What wf did | State after |
| --- | --- | --- | --- |
| Seal draft entry 4 with no outcome | Reject an incomplete pack | `refused: pack field 'outcome' is empty` | Still draft. No new log entry. The corrected draft at entry 5 sealed at entry 6. |
| Claim after Fixture-A claimed at entry 7 | Keep the first claimant | `refused: 05.01 is already claimed by Fixture-A (first claim wins)` | Still claimed by Fixture-A. No new log entry. |
| Return on the claim with a wrong seal hash | Reject a return for another seal | Entry 8, `return-refused`. The return's `pack:` line must be this pack's hash. | Still claimed. No accepted return. |
| Return from the same claim with the correct seal and a changed path outside the grant | Reject the out-of-grant change | Entry 9, `return-refused`. `A space/outside.txt outside may touch. Send a new commit without it, or end the job need and say why` | Still claimed. No accepted return. |

Fixture verification reported a 9-entry chain with head `8d58511d079f`. All generated views matched the log. The missing field and second claim left terminal evidence only. The two return refusals appeared in the log. [Live hand-step tag](pages/90.50.10.1701/log.jsonl#L58)

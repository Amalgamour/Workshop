# Hemi Wars Workshop trial report to Prima

**From** Codex, throwaway trial lead
**Date** December 3, 2026
**Status** Findings for the design record. Game polish and seat approval remain open.

## Verdict

The throwaway Workshop carried a real game from an offline Pong prototype to playable Hemi Wars Classic. It supported repeatable assignment, scoped returns, independent checks, and follow-up packs from exact commits. Matthew's play-tests drove the change from a first-to-seven match to continuous ball play, three timed rounds, guard recovery, and Space-to-rematch. The strong part was the chain of decisions from player feedback to a checked candidate. The expensive part was moving that chain between local builder sessions, the lead checkout, and the published page.

## What was proved

| Area | Evidence and status |
| --- | --- |
| Workflow | The return adapter filed a real in-space return while preserving the original sealed bytes. Four disposable trials rejected missing fields, a second claimant, a wrong pack hash, and an out-of-grant change. Two refusals appeared only in the terminal. [Adapter check](1701-05.01-CANDIDATE-CHECK.md) · [Break log](../BREAK-LOG.md) |
| Original Classic | Page 1701 passed through 05.12. The first-to-seven offline release passed 42 Node tests and checks in Edge at 480 x 720 and 900 x 720. The newer timed match belongs to page 1704. [Release check](1701-05.12-CHECK.md) |
| Timed Classic | 1704.05.05 passed at 03ea23f191473777abefb0bfebfd7c173c85ee7f. The softer round starts, speed cap in Dev Mode, guard, and keyboard rematch were checked. The production cap is still a play-test decision. [Guard and pace check](1704-05.05-CHECK.md) |
| Media inputs | 1703.05.04 supplied checked connected boxer poses and a glove anchor. 1705.05.03 supplied the four sounds after a mute and unmute regression was repaired. Integration verified the winner cue ordering in Edge. The overall audio mix has yet to be judged by listening in a game play-test. [Animation check](1703-05.04-CHECK.md) · [Sound check](1705-05.03-CHECK.md) |
| Latest game state | 1704.05.07 removed the extra court border and phantom horn punch. All 57 tests passed. I closed it failed on visible victory sprite fragments. 05.08 removed the fragments and closed passed with 58 tests and both rendered winner frames at both sizes. The checked play-test commit is fe61348cb76af6f1247d77039677b5cf9295351c. The public game release remains pending. [05.07 check](1704-05.07-CHECK.md) · [05.08 check](1704-05.08-CHECK.md) |

## Seated 05 cold-start result

Grok-2 consolidated 1701.05.01 through 05.12 into an 11-card candidate master with a trace row for each pass. I verified the returned scope and the master and sprite hashes. The worker log records the candidate return at entry 167 for commit 95ad5b4bd08fca096f140b75e94e98fcd8cca9d2. The published lead page still ends at entry 165. The candidate has no approved seat. [Candidate master](https://github.com/Amalgamour/Workshop/blob/95ad5b4bd08fca096f140b75e94e98fcd8cca9d2/space/reports/hemi-wars-rebuild/BUILD-AND-VERIFY.md) · [Published face 05](../pages/90.50.10.1701/05.md)

Matthew reports that Claude produced a playable cold-start HTML in about ten minutes. The outlined glove paddles were good enough to inform the later polish. Fidelity still needs work. The rebuilt source marks its Timed Rally targets and launch angles as guesses and compounds speed on saves. The checked game uses a fixed additive gain based on base speed. The candidate also sends the builder to companion files for required values, gives a wrong Timed Rally transition in one test, and leaves the 7-6 fixture ambiguous. We have the artifact and Matthew's elapsed-time estimate. Claude's full trial report and exact input bundle are still pending. [Cold-start observations](../packs/HEMI-WARS-VISUAL-POLISH-DRAFT.md) · [Master test cards](https://github.com/Amalgamour/Workshop/blob/95ad5b4bd08fca096f140b75e94e98fcd8cca9d2/space/reports/hemi-wars-rebuild/BUILD-AND-VERIFY.md#L239-L292)

For the future template, put an immutable restart link at the top of generated face 05, with status, commit, checksum, and previous seat. Put exact rules and inputs where the work cards use them. Pin required companions and assets as one trial input set. Every card needs the setup, expected state, and an intended failure. Record build time and behavioral fidelity separately. Require a fresh builder's evidence and a check before approval. Preserve the distinction between sealing 05.13 to commission a master, receiving that master, and seating it after a cold trial.

## Unprompted findings from the build

- **A tool check can pass while the work fails acceptance.** The extra court border followed a broad canvas style, even though the pose and anchor tests passed. A fast wall hit before the horn was dropped because collision substeps counted time twice, even though the exact-tie test passed. Record test execution and the independent verdict as separate facts. For visual work, require the rendered surface at the real sizes and at the actual game event. For timing work, run the same fixture across more than one frame split. [Media check](1704-05.06-CHECK.md) · [Horn finding](1704-05.01-CHECK.md)
- **Delayed effects need a cancellation test across state changes.** Muting during the glove lift and unmuting before it ended revived a scheduled winner cue. The test that held mute through the result missed it. Later integration ties the cue to actual visual completion. Test mute, unmute, reset, and replay while work is still queued. This applies to delayed Workshop notifications and return retries as well as game sound. [Sound failure and repair](1705-05.02-CHECK.md)
- **A sealed job needs a visible way to stop being dispatchable.** Matthew held sound while animation was repaired. The old sound seal then had a stale start SHA. We recorded the hold and sealed a replacement using the overlap flag, while the old pass stayed unclaimed in the log. A supported hold and supersede action should remove an old job from dispatch and keep its evidence. [Hand step H74](../HAND-STEPS.md#h74)
- **The person watching the board can be behind the worker.** Matthew relayed prompts into SH. I then found the worker's filed return in a separate checkout, verified the exact commit and log prefix, reconciled the generated views, and published them. Terminal-only refusals and stale local refs compounded the gap. Make claim and return identity, source branch, commit, and verification evidence reachable in one place. Measure filing-to-checkable delay and manual steps on the next two jobs. [Hand steps](../HAND-STEPS.md) · [Break log](../BREAK-LOG.md)
- **The generated handoff has to describe the real lane.** The stock builder prompt offered setup and return steps that conflicted with the throwaway model's branch rules. We supplied a separate handoff and checked the pinned binary and exact bytes. Generate instructions from the sealed pack and actual environment together. On a late scope change, log the revision and make the builder acknowledge the effective instructions. [Trial design](../DESIGN.md) · [Late scope hand step H43](../HAND-STEPS.md#h43)

## For the design record

I would keep this as a successful end-to-end trial with two open outcomes. The game has passed its last visual repair and awaits release review. The seat needs a corrected master, a pinned fresh-run input set, and a fidelity retest. For the next Workshop trial, prioritize branch-aware return intake and a live activity view that distinguishes a builder's progress from a filed, checkable return. Require an independent checker to reach the exact artifact from the live card without a person relaying a SHA.

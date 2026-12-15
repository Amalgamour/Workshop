# ROUND 2 LOOP 2 — situations again

SCAFFOLDING. Tester notes. Not a wf page.

- Run: CURSOR-WF-TEST-01, round 2, loop 2
- Start (CST): 2026-12-08 14:01:02 CST
- End (CST): 2026-12-08 14:01:27 CST
- Fetch: tip unchanged
- Designer tip: `6360c823512a1fa5c0e2ad4392b54579b835d022`
- Prime settle: a sub-lead may not claim a pass in its own page set
- Method: paper walk. No new wf commands exist to run. Pin rules cited from `1034432b` where the new text depends on today's refusals.

## Situation table

The first nine are the round 1 walks. The last three are new.

| # | Situation | Result | Evidence |
|---|---|---|---|
| 1 | Sub-lead issues inside its set | holds | Walk A: Cursor (sub-lead) lock, draft, pack, issue, publish. Local Grok claims. That matches D156 and the Prime settle. Walk A refuse line still names only the issuing sub-lead. The happy path itself is consistent. |
| 2 | Stranger publishes | holds | DESIGN.md publish row: Prime or the set sub-lead. A stranger is neither. Pack `0447-05.01` refuses non-Prime. Pack `0447-05.05` adds the set allow and the outside-set refuse. |
| 3 | Builder claims before issue | holds | DESIGN.md claim row and pack `0447-05.04` done-when 2: refuse until a matching issue. Tail must still be pack (pin `cmd.rs:478`). |
| 4 | Failed check, then elevate | breaks | DESIGN.md:65 and pack `0447-05.01` keep the claim name, leave tail at review, and elevate on the second fail (pin `cmd.rs:1065–1066`). Walk A step 12 (`WALKTHROUGH.md:61`) still says "claim stays gone." A builder who follows the walk clears the name that `cmd.rs:1010` uses to refuse the builder. Same gap as T12. |
| 5 | Withdrawn pass, no claim | holds | Withdraw from pack with no claim (pin `cmd.rs:489–494`). Next text is a new draft (`status.rs:36`, cited on PAGE-0447). Claim stays refused because the tail is not pack. |
| 6 | Light tier on a pack that touches `src/` | holds | DESIGN.md §8: light requires no `src/`. Pack `0447-05.08` done-when 1 refuses light when may-touch includes `src/`. |
| 7 | Typo that blocks, and one that does not | holds | Non-blocking: note `blocking=no`, keep working, return, checker may still fail the wave (Walk C, D157). Blocking: Walk C-alt now says signoff failed, close, then draft. That matches pin `cmd.rs:302`, which refuses a new draft while the old pass is in review. DESIGN.md §13 still does not list those close steps. The walk does. |
| 8 | Two passes land in the wrong order | holds | One list. DESIGN.md §16 and CHANGE-PLAN.md:421 put `0448-05.01` before `0447-05.03`. Pack predecessors match. The old opposite list is gone. |
| 9 | Rollback after the pin moved | holds | DESIGN.md rollback says the old binary cannot load `issue` or `page-set`, and says not to put those kinds on live pages until the pin move is accepted. That is the repair T20 asked for. |
| 10 | Sub-lead who did not issue tries to claim a pass in the set | breaks | The settled rule is no claim in the set. Pack `0447-05.06` done-when 1 says any set sub-lead claim is refused. The same outcome sentence, and DESIGN.md:40, then say Prime may grant that sub-lead "as a worker on a pass it did not issue." A pass it did not issue can still be inside the set. The pack's done-when and the escape cannot both be coded. See T30. |
| 11 | Checker raises a docs light pack to full | breaks | `--raise-full` is named (DESIGN.md check row). It runs "the full suite named in the pack, or the pack's checks if no separate full list." A light pack is only required to name smoke. Raise then re-runs smoke. Pack `0447-05.08` does not require a heavier suite on the light pack. Same gap as T17. |
| 12 | Builder claims and stops | breaks | Withdraw needs no claim (pin `cmd.rs:494`). Halt refuses while the tail is open (pin `cmd.rs:92–93`). DESIGN.md §9 item 6 calls halt and withdraw the rescue. They are not, for this case. No `unclaim` was added. The page cannot take another claim (pin `page.rs:294–301`). Same gap as T19. |

## Count

- Holds: 8 (rows 1, 2, 3, 5, 6, 7, 8, 9).
- Breaks: 4 (rows 4, 10, 11, 12).

Row 7 holds only if the builder follows Walk C-alt, not the shorter DESIGN.md §13.

## Finding

### T30 — major

The claim ban and the "Prime grants them as a worker" sentence are not the same rule.

What is wrong: Prima settled this: a sub-lead may not claim a pass in its own page set. Pack `0447-05.06` done-when 1 says that. DESIGN.md:40 and the pack outcome then add: if the sub-lead must build, Prime grants them as a worker on a pass they did not issue. That pass is not said to be outside the set. A pass they did not issue inside the set is still a pass in the set. Done-when 1 would refuse it. The escape would allow it. A builder of 05.06 cannot satisfy both sentences.

Evidence: DESIGN.md:40. Pack `0447-05.06` outcome and done-when 1. Prime settle in this round's prompt.

Tip: 6360c823.

Fix: Delete the escape, or rewrite it so the person is not acting as sub-lead and the pass is not in that set. Do not leave both sentences in the pack. Matthew may still override the ban. Until he does, the settled ban is the one to code.

## Files opened

- DESIGN.md §§2, 8, 9, 13, 14, 16
- WALKTHROUGH.md Walk A step 12, Walk B step 9, Walk C and C-alt
- CHANGE-PLAN.md critical path
- packs `0447-05.01`, `0447-05.04`, `0447-05.05`, `0447-05.06`, `0447-05.08`
- Pin `cmd.rs:92–94`, `cmd.rs:302`, `cmd.rs:478`, `cmd.rs:494`, `cmd.rs:1010`, `cmd.rs:1065–1066`, `page.rs:294–301`

Model: Cursor (tester)

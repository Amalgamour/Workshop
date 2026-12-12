# LOOP 3 — will the new wf work

SCAFFOLDING. Tester notes. Not a wf page.

- Run: CURSOR-WF-TEST-01, round 1, loop 3
- Start (CST): 2026-12-08 13:48:00 CST
- End (CST): 2026-12-08 13:50:17 CST
- Fetch at loop start: tip unchanged
- Designer tip tested: `f190dfb234215ee76c87a73000614269a442ffc6`
- Pin behavior used as ground: `1034432b` (loop 2). This loop does not run wf. It walks the new design on paper.
- Assumption: DESIGN.md plus WALKTHROUGH.md plus the packs at this tip are the design under test. Where they disagree, that disagreement is the result.

## Files opened

- `f190dfb2:docs/plan/cursor-wf-rewrite-0445-0449/WALKTHROUGH.md` (full)
- `f190dfb2:.../packs/0447-05.01-PACK-DRAFT.md` (full)
- `f190dfb2:.../packs/0447-05.07-PACK-DRAFT.md` (full)
- DESIGN.md §§2–9 and §14 (this tip; lines cited below)
- CHANGE-PLAN.md build order and C22 (lines cited below)
- Pin: `src/page.rs` lock_block and open_claim_block and is_open_tail; `src/cmd.rs` draft filter, halt comment, claim, signoff passed rule
- D156 text from origin/prima/build DECISIONS-INDEX (loop 1 read)

## How a row is judged

Holds: the steps have one outcome, and it matches the ruling.
Breaks: two texts disagree, or a step the design asks for is refused by a rule the design also keeps.
Vague: a builder would have to guess.

## Situation table

| # | Situation | Result | Evidence | Tip |
|---|---|---|---|---|
| 1 | Sub-lead issues inside its set | breaks | Walk A lets Cursor draft, pack, issue, and publish-pack on 0447, then Local Grok claims. That half matches D156. DESIGN.md:32 and C11 also say a sub-lead may not claim at all. Walk B step 9 then has Cursor claim 0445 because Prima issued. The walk's own invariant only bans the issuing sub-lead. Three rules. See T16. | f190dfb2 |
| 2 | Stranger tries to publish | holds | Finished design: publish is Prime or the set sub-lead (DESIGN.md:98, D156). A stranger is neither, so publish is refused. Pack 0447-05.01 refuses non-Prime first; 05.05 adds the set exception. Walk A stop-if says not to add the set half in 05.01. Between those two passes a set sub-lead is also refused. That is temporary and named. | f190dfb2 |
| 3 | Builder claims before issue | holds | DESIGN.md:92 refuses claim when there is no matching issue. Walk A claims only after step 5. Tail must still be pack (pin `cmd.rs:478`). A withdrawn pass stays refused even if an old issue line is in the log, as long as that tail check stays. | f190dfb2 |
| 4 | Failed check, then elevate | breaks | Tail goes to review and does not go back to open (pin `page.rs:551–554`). Second fail appends elevate (pin `cmd.rs:1065–1066`). That half holds and matches D144. The walk and pack 0447-05.01 then say the claim is gone. The claim name stays (pin `page.rs:546–549`) and is how check refuses the builder (`cmd.rs:1010`). The named test `failed_check_does_not_restore_claim` ("claim stays gone") fights `builder_cannot_check_own_work`. See T12 and T21. | f190dfb2 |
| 5 | Withdrawn pass | holds for an unclaimed pack; breaks after a claim | Prime withdraws a packed pass with no claim (DESIGN.md:84, pin `cmd.rs:489–494`). Tail withdrawn. Next text is a new draft (pin `status.rs:36`, not :144 — T10). Claim is refused. After someone has claimed, withdraw is refused (claim is set). No command drops that claim. See T19. | f190dfb2 |
| 6 | Light check on work that should be full | breaks | A pack whose may-touch includes `src/` and says `check-tier: light` is refused (DESIGN.md:176–179, C22). That part holds. Two holes: raising light to full has no suite if the pack only named smoke, and Walk B invents a `--raise-full` flag the design never defines. A single file under `tests/` is not `src/`, so the written small-rule allows light. See T17 and T22. | f190dfb2 |
| 7 | Typo that blocks, and one that does not | non-blocking holds; blocking breaks | Non-blocking: note `pack-typo` with blocking=no, keep working, return, checker may still fail the wave (Walk C, D157). No re-pack. Holds. Blocking: C-alt says start a new pass. Draft of the next pass is refused while the old pass is still in review (pin `cmd.rs:302`, tail is not closed and not withdrawn). The design does not say to close the old pass first, or to use `--overlap-ok`. See T18. | f190dfb2 |
| 8 | Two passes land in the wrong order | breaks | Numbered path runs `0447-05.03` (done-when source) before `0448-05.01` (template slots). The next paragraph says the opposite (CHANGE-PLAN.md:421–436). If 05.03 lands first, print looks for a pack field the template does not have yet, and done-when comes out empty. Same finding as T04. | f190dfb2 |
| 9 | Rollback after the pin has moved | breaks | New kinds `issue` and `page-set` are not in KINDS (pin `page.rs:203–204`). The pin refuses any other kind at load. Pointing `workflow` back at `1034432b` (DESIGN.md:261) makes `wf status` fail on every page that already has those lines. "Freeze new issue entries" (CHANGE-PLAN R2) does not make the old binary load the page. History must not be rewritten. See T20. | f190dfb2 |

## Count

- 9 situations (more than the 6 asked).
- Holds: 2 (stranger publish; claim before issue).
- Holds only on one side: 1 (withdraw before claim).
- Breaks: 6.

## Findings

### T16 — blocker

The design has three different rules for whether a sub-lead may claim.

What is wrong: A builder of pass 0447-05.06 cannot tell what to code.

1. DESIGN.md:32 and CHANGE-PLAN C11: a sub-lead may not claim. They lead. They do not build.
2. WALKTHROUGH.md Walk B step 9: Cursor, the set sub-lead, claims 0445 because Prima issued that pass. The invariant table only says the issuing sub-lead may not claim.
3. D156 says the sub-lead drafts, packs, issues, publishes inside the set, hands workers their prompts, and has someone else check. It does not say the sub-lead can never claim. It also does not say the sub-lead may claim.

Walk A matches reading 2 for the issuer. Walk B matches a looser reading. C11 matches reading 1. This is not a place for the tester to pick. Matthew has to say which sentence is the rule.

Evidence: DESIGN.md:32; WALKTHROUGH.md Walk B step 9 and the invariant table; CHANGE-PLAN.md:124–127; D156 on origin/prima/build.

Tip: f190dfb2.

Fix: One sentence in DESIGN.md, PAGE-0447, C11, and both walks. Until that sentence exists, do not start 0447-05.06. Flag it. Do not settle it here.

### T17 — major

"Raise to full" is not a check a builder can implement from the text.

What is wrong: DESIGN.md:187 says the checker may raise light to full and nobody may lower it. Walk B names a flag `--raise-full` that no command table lists. Full check means "run the suite named in the pack" (DESIGN.md:183). A light pack is told to name `smoke` or `smoke: none` (DESIGN.md:181). It is not told to also name the full suite. After a raise, the checker has nothing to run except the smoke command they were already allowed to skip. A docs pack that hides a behavior change can be raised in name only.

Evidence: DESIGN.md:176–187; WALKTHROUGH.md Walk B step 12; CHANGE-PLAN.md:237–246.

Tip: f190dfb2.

Fix: Name the command flag in the command table. Require every light pack to name the full suite as well as the smoke command, and say raise means "run that suite." Add a test that raise on a smoke-only pack is refused, or that the suite field is required.

### T18 — major

A blocking typo asks for a new pass, and draft will not start that pass.

What is wrong: D157 and Walk C-alt say: if the typo stops the item, mark it not done and request a new pass. No re-pack. On the pin, `draft` refuses while any other pass is not closed and not withdrawn (`cmd.rs:302–308`). After the builder returns, the bad pass sits at `return` or `review`. Both are in that filter. The follow-up cannot be drafted. `is_open_tail` also still holds the files for return and review (`page.rs:231`), so pack overlap would refuse the same paths even if draft were forced with `--overlap-ok`. C-alt does not say "Prime signoff failed and close, then draft" and does not mention `--overlap-ok`.

Evidence: WALKTHROUGH.md C-alt; pin `cmd.rs:302–308`; pin `page.rs:231`. D157 (no re-pack; new pass if it blocks).

Tip: f190dfb2.

Fix: In the typo section, write the next commands: checker fails or Prime signoff failed, Prime close, then a new draft. Say that until that close, draft of the next pass is refused. Add that step to Walk C-alt.

### T19 — major

An open claim that nobody returns has no way out.

What is wrong: Withdraw works only when the tail is pack and there is no claim (DESIGN.md:84, pin `cmd.rs:493–494`). The design's rescue word is "abandoned packed pass" (DESIGN.md:58 and :254) and "override abandoned locks" (DESIGN.md:28). A lock override does not clear a claim. Halt is refused while a pass is open (pin `cmd.rs:87` comment; HELP line for halt). `open_claim_block` refuses any second claim on the page while one tail is `open` (pin `page.rs:294–301`), even if the paths do not overlap. One builder who claims and stops bricks the page. The new design keeps that rule and adds no rescue.

Evidence: DESIGN.md:28, :58, :84, :254. Pin `cmd.rs:489–494`, `cmd.rs:87`, `page.rs:294–301`.

Tip: f190dfb2.

Fix: Flag for Matthew. Safe default until he speaks: say in the design that this hole is still open, and do not pretend withdraw covers it. Do not invent an unclaim command in the packs.

### T20 — major

Rolling the pin back does not bring the page back.

What is wrong: The rollout proof is "old pin refuses a log that contains `issue`" (DESIGN.md:259). That refusal is at load, because unknown kinds are refused (pin `page.rs:203–204` and the comment above KINDS). After Matthew points `workflow` back at `1034432b`, every page that already has `issue` or `page-set` cannot be statused, claimed, checked, or closed with the live pin. The design also says workers run the live pin, and that history is not rewritten and packs are not force-pushed (DESIGN.md:261–262). Freezing further issue lines (CHANGE-PLAN R2) leaves the bad lines in place. There is no written repair.

Evidence: DESIGN.md:254–262; CHANGE-PLAN.md R2; pin `page.rs:201–204`.

Tip: f190dfb2.

Fix: Write the repair in the rollout section before any trial issues a new kind, even on a throwaway page that might get published. Flag the choice for Matthew: keep the new binary beside the old pin for those pages, or do not publish any log that contains the new kinds until the pin move is accepted. Do not pick for him.

### T21 — major

The failed-check test asks the builder to delete the claim the checker test needs.

What is wrong: This is T12 turned into a pack. Pack 0447-05.01 outcome and done-when 4 say a failed check does not put the claim back, and the named test gloss says "claim stays gone". The same pack's `builder_cannot_check_own_work` needs the stored claim name (pin `cmd.rs:1010`). If the builder asserts `claim` is none, that assert fails on a correct pin replay. If they clear `claim` so the new assert passes, the builder can check their own work. Walk A step 12 repeats "claim stays gone."

Evidence: pack 0447-05.01 at this tip, jobs w04, done-when 4, named-tests `failed_check_does_not_restore_claim`. Pin `page.rs:546–554` and `cmd.rs:1010`. DESIGN.md:63.

Tip: f190dfb2.

Fix: Rename the test to `failed_check_does_not_reopen_tail`. Assert tail stays `review` and `claim` is still the builder's name. Use that name in the checker-refuse test.

### T22 — minor

A one-file test change counts as small.

What is wrong: Small means may-touch is only under `docs/`, or one file that is not under `src/` and is not template-law (DESIGN.md:176–178, Q6). `tests/page_close.rs` is one file and is not under `src/`. The written rule allows `check-tier: light` for a test that can change what wf accepts. D159 says lighter checks for small work. It does not say a test file is small. This is the edge Q6 left open. Not settled here.

Evidence: DESIGN.md:176–178 and Q6 (line 294 on this tip).

Tip: f190dfb2.

Fix: Flag beside Q6. Safe default until Matthew speaks: any path under `tests/` or `src/` is full. Light stays on `docs/` and one non-test, non-template file.

## Situations that held

A stranger publish is a clear refuse once both publish passes have landed. A claim before issue is a clear refuse if the tail-is-pack check stays beside the new issue check. A non-blocking typo can be noted and the same pass can still close. Those three are sound.

Model: Cursor (tester)

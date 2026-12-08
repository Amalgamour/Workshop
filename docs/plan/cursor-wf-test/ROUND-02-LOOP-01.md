# ROUND 2 LOOP 1 — re-test every round 1 finding

SCAFFOLDING. Tester notes. Not a wf page.

- Run: CURSOR-WF-TEST-01, round 2, loop 1
- Start (CST): 2026-12-08 13:58:33 CST
- End (CST): 2026-12-08 14:00:36 CST
- Fetch: `git fetch origin gbtest/wf-rewrite-2026-12-08`
- Designer tip read (not merged): `6360c823512a1fa5c0e2ad4392b54579b835d022`
- Tip subject: Phase D loop 3: findings table + cross-check
- Tip time: 2026-12-08 13:57:14 CST
- Prime settle used: a sub-lead may not claim a pass in its own page set
- Their Phase D table was read after the files. It is not the evidence.

## How a row was judged

Fixed: the wrong sentence is gone from the place a builder would follow, and the new sentence matches the pin or the Prime settle.
Not fixed: a builder-facing sentence still teaches the old mistake, or the stated rescue does not work on the pin.
Regressed: a fix from tip `f190dfb2` was undone. None found.

## Finding table

| Id | Result | Evidence at 6360c823 | Their table |
|---|---|---|---|
| T01 | fixed | Packs still carry check-tier, pack-mistakes, smoke, a named checker, and file paths. Example: `packs/0447-05.02-PACK-DRAFT.md` checks and check-tier lines. | n/a (already dropped) |
| T02 | fixed | `TEST-LIST.md` still maps DESIGN sections. §3 now says `failed_check_leaves_claim_name`, not "claim stays gone". | n/a |
| T03 | fixed | `WALKTHROUGH.md` still has Walk A, Walk B, and Walk C. Walk B no longer lets the sub-lead claim. | n/a |
| T04 | fixed | CHANGE-PLAN.md:421 is titled "the only order". Step 3 is `0448-05.01`. Step 4 is `0447-05.03`. DESIGN.md §16 matches. | fixed |
| T05 | fixed | REPORT.md section 2 now says publish is Prime or a set sub-lead (D156). The old "Prime-only push" and "never publish" lines are gone. | fixed |
| T06 | fixed | PAGE-0445 Phase B artifacts say C01–C34 and 13 packs. Residual: line 65 still lists "Start Phase B" under "may not do", after Phase B–D already ran. The count a builder uses is correct. | fixed |
| T07 | fixed | PAGE-0447 §Roles "may not" now includes claim. The Prime sentence is on the next lines. | fixed |
| T08 | fixed | PAGE-0447 says "review returns" means read and judge, not `wf check`. | fixed |
| T09 | fixed | TRACE.md names catch 8 (why not: not a wf command), catch 20 (frame), and catch 34 (tip/lineage). | fixed |
| T10 | fixed | No `status.rs:144` left in the design folder. PAGE-0447 cites `status.rs:36`. Pin line 36 is the withdrawn next text. | fixed |
| T11 | fixed | DESIGN.md cite index says `lib.rs:22–53`. Pin HELP string ends at line 53. | fixed |
| T12 | not fixed | DESIGN.md:65, PAGE-0447, pack `0447-05.01`, and TEST-LIST now say the claim name remains. Walk A step 12 (`WALKTHROUGH.md:61`) still says "claim stays gone". `_gen_packs_loop3.py` still generates that old test gloss. A reader of the walk still deletes the claim the checker needs. | says fixed |
| T13 | not fixed | DESIGN.md:201, Q7, and pack `0447-05.07` w03 say locks do not expire. CHANGE-PLAN.md C16 shape point 4 (line 177) still says "Idle timeout still applies." The generator still says "idle timeout kept". The pack and the change spec disagree. | says fixed |
| T14 | fixed | DESIGN.md command row for intake says HELP says prime and the function takes no actor (`lib.rs:151–152`, `cmd.rs:879`). It says do not claim the gate is enforced. | fixed |
| T15 | fixed | PAGE-0448 says the pin already strips the Done-when label. Do not treat the strip as new work. | fixed |
| T16 | fixed | DESIGN.md, PAGE-0447, PAGE-0449, pack `0447-05.06`, and Walk B use the Prime sentence: a sub-lead may not claim in its own set. Walk B step 9 claims as Local Grok, not Cursor. | fixed |
| T17 | not fixed | DESIGN.md check row names `--raise-full`, then says it runs the full suite or the pack's `checks` if there is no separate full list. A light pack is not required to name a heavier suite. Raise can re-run smoke. Pack `0447-05.08` w03 still does not say what command runs. | says fixed |
| T18 | fixed | Walk C-alt now says: signoff failed, close (or withdraw if never claimed), then draft. Pin `cmd.rs:302` still refuses draft while the old pass is in review, so those steps are the right order. DESIGN.md §13 is still the short form and does not list them. The walk a builder of the typo case would follow does. | fixed |
| T19 | not fixed | PAGE-0449 flags the hole and does not invent `unclaim`. That half matches the ask. DESIGN.md §9 item 6 then says the rescue is "Prime halt/withdraw paths already in wf". On the pin, halt refuses while any tail is pack, open, return, or review (`cmd.rs:92–93`, `page.rs:231`). Withdraw refuses once a claim exists (`cmd.rs:494`). Those paths do not free an open claim. | says fixed (flag) |
| T20 | fixed | DESIGN.md rollback now says the old binary cannot load a log that contains `issue` or `page-set`, and gives a safe procedure: keep those kinds off live pages until the pin move is accepted. | fixed |
| T21 | fixed | Pack `0447-05.01` test is `failed_check_leaves_claim_name`. Done-when 4 says tail stays review and the claim name remains. The generator still emits the old name; the pack a builder reads does not. | fixed |
| T22 | fixed | Q6 in DESIGN.md and PAGE-0449 flags one `tests/` file as risky and does not settle it. Matthew may tighten. | fixed (flag) |
| T23 | fixed | Pack `0447-05.06` outcome, w01, and done-when 1 are the same ban: any set sub-lead claim on a set page is refused. w02 is the check ban. Done-when 3 allows a non-sub-lead worker. | fixed |
| T24 | fixed | Pack `0447-05.03` done-when 3: empty pack done-when is refused. The "warn or refuse" pick is gone. | fixed |
| T25 | fixed | Each `checks:` line is one cargo invocation with one filter, or the rollout `test -f && rg`. No second bare test name. Whether those tests exist on the pin is loop 3. | fixed |
| T26 | fixed | Predecessor on each pack matches the single serial list. `0447-05.03` predecessor is `0448-05.01`. `0448-05.01` predecessor is `0447-05.02`. `0445-05.01` predecessor is `0447-05.08`. | fixed |
| T27 | fixed | Pack `0447-05.02` done-when 1: pack succeeds when may-touch lists the return path and the grant does not. That is the case pin `cmd.rs:403–405` refuses today. | fixed |
| T28 | not fixed | Their table says pack `0447-05.04` owns `board.rs:27` after D152. The pack may-touch does not include `src/board.rs`. Job w06 says do not edit board.rs. Stop-if says the same. Overview says status.rs only. No job changes the Ready next line. | says fixed |
| T29 | fixed | Smoke and checks point at `ROLLOUT-CHECKLIST.md`, which is not in the tip. The search no longer hits DESIGN.md. The file appears when that pack is built. | fixed |

## Count

- Fixed: 24 (T01–T11 except T12 and T13, plus T14–T16, T18, T20–T27, T29)
- Not fixed: 5 (T12, T13, T17, T19, T28)
- Regressed: 0

Their loop 3 says the search for old bad phrases found 0 issues. Two old phrases are still in the tree: "claim stays gone" (`WALKTHROUGH.md:61` and `_gen_packs_loop3.py`) and "Idle timeout still applies" (`CHANGE-PLAN.md:177`).

## Files opened

- DESIGN.md (roles, check row, lock, board, typo, rollout, Q6–Q7, cite index)
- PAGE-0445.md, PAGE-0447.md, PAGE-0448.md, PAGE-0449.md
- CHANGE-PLAN.md critical path and C16 shape
- WALKTHROUGH.md Walk A, B, C-alt
- TRACE.md catch 8, 20, 34
- REPORT.md section 2 and the Phase D table
- All 13 pack drafts (predecessors, checks, and the packs named above in full or in the job block)
- `_gen_packs_loop3.py` via search
- Pin: `cmd.rs:87–97`, `page.rs:227–232`, `status.rs:36`, `lib.rs:53` (from the pin worktree and the prior read)

Model: Cursor (tester)

# Stage 1 goals and assessment (Dec 7, 2026)

**PROPOSAL. Not seated.** **Goals list G1-G7 ADOPTED by Matthew, Dec 7, 2026, about 1:50 PM CST (2:50 PM EST), card t776s3502 (D131).** The adopted list is still not seated. The assessment text is Prima's view. Written by Prima (chief engineer, Prime) for Matthew, Mon Dec 7, 2026, CST (asked in t776u).
Matthew's recorded rulings win over this file, over v17 wording, and over Gemini. Where they clash, this file flags it. It does not choose.

Sources checked today (Dec 7, about 9:30 AM CST): v17 design (`docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` and `.html`), `intro/` pack (commit `de282ac5`), Codex-2's report (branch `codex-2/intro-01`, commit `94c31881`), Hemi Wars findings, `MVP-GOAL-PROPOSAL.md`, `STAGE1-STATUS-AND-SUBLEAD-2026-11-28.md`, page logs on the `returns` branch, and the `workflow` branch.
Not checked: wf was not re-run. Gemini's review file was not found on the box today, so Gemini points come from my Dec 3 notes.

## Matthew's answers (Dec 7, 2026, about 1:50 PM CST, card t776s3502)

1. Stage 1 = the 7 goals. **Adopted** (D131).
2. Fast-forward `workflow` to `3a88c649`. **Granted and done** (D132). `workflow` was `a00bc535`, now `3a88c649`. Clean fast-forward, 231 commits, no force.
3. The 40 unsourced v17 rulings: confirm them all now (D133). List: `docs/plan/V17-RULINGS-TO-CONFIRM-2026-12-07.md`.
4. Codex-2's first track is 0424, the book board (D134). Prompt: `docs/plan/CODEX-2-0424-PROMPT-2026-12-07.md`.
5. Tiered ceremony **adopted** as a direction (D135). Draft: `docs/design/TIERED-CEREMONY-DRAFT-2026-12-07.md`.
6. Speed goal recorded as a later-stage target, functional first (D136): `docs/plan/SPEED-GOAL-LATER-STAGE-2026-12-07.md`.
7. Intro pack fixed on `intro` (D137), commit `812b2478`.

**Correction to G3 (found Dec 7 after the above):** Grok-5 did return 0424.05.02. The return is filed on its own branch (`bc8308b8`, Nov 30, 2:46 PM CST), but not taken in on `returns`. Its Linux job (w09) is `need`. So G3 is "partly: return waiting for intake and a Linux check", not "no return".

## Bottom line

- The workflow works. Hemi Wars proved it carries real work from pack to checked close.
- The rules are ahead of the tool. Several key rules are followed by habit, not enforced by wf.
- The v17 design is a good target, but none of it is built. wf stays the clerk for now (CD-D4).
- Our biggest risk is not code. It is too much leading and too little building, and docs that drift from the truth.
- Stage 1 should stay small: make wf trustworthy, run one real page end to end (0498), and show Matthew a work-order view.

## A. Assessment, piece by piece

| Piece | What works | What is weak | Risk |
|---|---|---|---|
| wf (today's clerk and guard) | Claim, return, check, signoff, close all work. Refusals worked in trials (missing field, second claimant, wrong hash, out-of-grant change). The log is hash-chained. | "Only Prime closes and publishes" is not enforced at pin `3a88c649`. Fix pack 0423.05.08 was published Nov 30 and is unclaimed. Test count unverified (flaky Dec 1). `--as <name>` is trusted, not proven. | **New today:** pin `3a88c649` is not on the `workflow` branch. On GitHub it sits only on three Grok-5 builder branches. `workflow` stops at `a00bc535` (Nov 18). A fast-forward is possible. Until fixed, "wf source is on `workflow`" is false, and the intro pack says it. |
| Guardian (v17) | Clear design: a gate before the writer, checks shape and facts, no write handle (CD-D1, CD-D7). | Not built (CD-D30). Today the basic checker does it (CD-D33). | Low for now. Keep it later, as v17 says. |
| Pages and faces | Faces, counters (05.NN runs, 06.NN notes) and the 00 / `00.counter` seat record are ruled (R25, N16, N17). D130 seated-05 template approved Dec 3 as a proposal. | wf knows faces 00-08 only. No face 09 (the page log in R28). The face freeze rules (R30, R32, R34) are not enforced. | Medium. Codex-2 found a wording error in our own intro pack on the freeze rule (R32 vs R34). Docs drift fast. |
| Packs and 05.NN work orders | Template v5 why-first jobs work. Decline outlet works. Climb, don't rewrite (R24) is followed. | No page has used the D130 seated-05 template yet. The Hemi Wars master pack was not good enough to seat. | Medium. A test can pass while the work fails. Keep test result and checker verdict as separate facts. |
| Template book (v17, book 00.00.02) | Strong idea: each field sits beside its check on face 02, so form and check can't drift (CD-D7). | Nothing exists yet. "Finished" (N9) is a big test: a template for every face, book type, band type, pack and return. | High if we try to finish it in Stage 1. Start with two templates only. |
| Work-order view (Matthew's goal) | Clearly described in v17: on a 05.NN, watch checks run on each face, see past runs, pull up any page and see how it connects. | Not built. wf board shows state, but not this view. | High value. This is what makes the system visible to Matthew. |
| Board | `wf board` works. | Book board does not show holder, step and next. 0424.05.02 was issued to Grok-5 on Nov 30 and has no return. The last full builder board is from Nov 30. | Medium. The board lags the work. |
| Builders, checker, sub-primes | Grok builders are good at logic, rules and tests. Independent check works. Codex ran a full trial well. Codex-2 returned its intro report today (9:16 AM CST) and found a real problem. | Grok builders are weak at art and sound (Matthew's view). Sub-prime parent/child pages are not in wf (pyramid is a proposal). Grok-3 sat idle when I built packs but didn't hand over prompts. | **High: too many leaders, not enough workers.** Hemi Wars used about 20% of weekly usage, mostly on game polish (Matthew's figure, not re-measured). |
| Records and honesty | Log is the truth. Rulings carry message ids and times. We mark unknowns with `7`. | 40 of the 58 CD rulings in v17 say "source: unconfirmed" (no message id or time). The under-10 ms speed goal is not written as a goal in any repo doc (only bench numbers exist). | Medium. If we build on an unconfirmed ruling, we may build the wrong thing. |

## B. What we learned last week

| Lesson | What it changes |
|---|---|
| 18 versions of the overview was too many. Matthew stopped it at v17. | Once an overview is adopted, no new versions. Fix wording with a short "leftover wording" list instead. |
| Hemi Wars proved the workflow on real work. | We don't need another throwaway trial to prove it. Next proof is a real Workshop page (0498). |
| Most of the trial's usage went into game polish. | Trials must have a stop line. Prove the workflow, then stop. The game track is parked (t775u). |
| A test can pass while the work fails. | Record "tests passed" and "checker says pass" as two facts. For screens, check at real size. |
| Grok builders: strong code, weak art and sound. | Give Grok builders code, logic and tests. Art and sound go to another model or a person. Matthew judges person-facing quality. |
| Claude's fast cold start guessed missing values. | Axiom 7 applies to designers too. Claude stays design only. |
| I built packs but didn't hand out prompts, so Grok-3 sat idle. | Rule: a pack and its prompt go out in the same turn. |
| Usage: too many leaders, not enough workers. | This week: Grok Bot under 30% of weekly usage, about 50% to builders. Oversight stays lean. Work becomes builder prompts. |
| Gemini reviewed old theory papers, so it used old words (Curator, CONFER, TT00-TT09 doors). | Old theory papers need a rewrite or a "superseded" mark. Use Gemini as a cold checker and ceremony auditor, after mapping its words to ours. |
| Codex-2 read a small 31 KB pack and was useful in minutes. | Small onboarding packs work. Keep `intro/` small and fix what Codex-2 found. |
| The wf pin is not on the `workflow` branch (found today). | Docs said otherwise. Check claims against the repo before we teach them. |

## C. Updated Stage 1 goals

Stage 1 meaning: Workshop is usable every day, on wf, by Matthew and a small team. This keeps the existing Stage 1 done-when: page 0498 passes the 11 acceptance lines in `MVP-GOAL-PROPOSAL.md` section 4, and Matthew says go, hold or redo.
The v17 pieces enter only as small first slices. wf stays the clerk until the clerk takes over claim and return (CD-D4).

| # | Goal (v17 piece) | Done test Matthew can check | Status (evidence) | Next builder-sized step |
|---|---|---|---|---|
| G1 | **wf is trustworthy** (today's clerk + writer) | (a) `wf close` and `wf publish-pack` refuse anyone but Prime, shown by a refusal in a trial. (b) The full wf test run is green twice in a row, with the count written down. (c) The live pin is on the `workflow` branch. | **Partly.** Ruling followed but not enforced. 0423.05.07 closed passed; 0423.05.08 published Nov 30, unclaimed. Test count unverified. Pin now on `workflow` (fixed Dec 7, D132). | Hand 0423.05.08 to a Grok builder today, with its prompt. Separate small job: two full test runs, count recorded. |
| G2 | **One real page from pack to close** (pages, faces, 05.NN) | Matthew runs the 0498 walkthrough himself. It shows a refusal and a fixed retry, a second 05 pass that keeps the first, and every hand-off in the log. | **Not started.** 0498 has no log. Hemi Wars proved the steps in a throwaway (1701.05.01 closed passed). | Prima writes 0498 faces 01 and 04 and its first pack, using the D130 template. |
| G3 | **Board shows holder, step, next** (board) | During the 0498 run, `wf board` shows holder, step and next for every page, book board included. | **Partly.** 0424.05.02 issued to Grok-5 Nov 30. No return on `returns`. | Check branch `grok5/0424-book-board-2026-11-30`. Then check and close, or re-issue to a builder. |
| G4 | **Seated-05 template in real use** (packs, 00 / `00.counter`) | 0498's best pack is seated as a new 05.NN, the seat recorded on 00 and `00.counter`, after a fresh builder and an independent check. | **Partly.** D130 approved Dec 3 (proposal). Not used on any page. How `00.counter` climbs is still `7` (R25). | Use D130 for the 0498 pack. Raise the `00.counter` climb question only when the first seat needs it. |
| G5 | **First work-order view** (v17 view, read-only) | Matthew types a pass id such as `0498.05.02` and sees: the runs on it, the checks, the earlier passes, and links to connected pages. Built only from the log. Nothing in it can write. | **Not started.** Design only (v17, CD-D39, t744u). | One builder pack: a read-only `wf` view (or small page) that prints this from `log.jsonl`. |
| G6 | **First two templates** (template book 00.00.02) | Pages for the pack template and the return template exist, with each field beside its check on face 02. The 0498 pack and return match them, and a checker confirms. | **Not started.** | Prima drafts the two templates from wf's current pack and return shapes. A checker compares. |
| G7 | **Sub-prime runs one real track** (builders, checker, sub-primes) | Codex-2 plans one Stage 1 page, a Grok builder builds it, a different checker checks it, and Prima closes it. Usage is noted. | **Partly.** Codex-2's intro report is in (`94c31881`, Dec 7, 9:16 AM CST). No track granted yet. | Grant Codex-2 one track (proposed: G3, the book board). |

### Later stages (not Stage 1)

- Full template book and its first seat (N9 test).
- Guardian module and the compute clerk taking over claim and return.
- Front door, sign-in, per-builder keys, punch clock. Cloud sign-in stays off until the thin key exists (t766s3450).
- Secret check before the clerk's first write (CD-D54), backup job, GitHub mirror export.
- Face 09 in the tool; face freeze rules enforced (R30, R32, R34).
- Sub-prime parent/child pages in wf (pyramid proposal).
- Budgets (CD-D23), VPS host, GUI Workshop manager.
- Speed goal (under 10 ms lookup, dozens per second), once written down.
- Second-field trial after 0498.
- Theory-paper rewrite.

## Decisions needed from Matthew

| # | Question | Proposed answer | Why (axioms) |
|---|---|---|---|
| 1 | Is Stage 1 these seven goals, with everything else later? | **Yes.** | 5 Frame: a small, clear frame. Keeps usage on builders. |
| 2 | The live wf pin `3a88c649` is not on `workflow`. May Prima fast-forward `workflow` to it? (It is a clean fast-forward. No history is lost.) | **Yes, fast-forward only.** It needs your grant because I push only to `prima/build` today. | 1 Authority: needs your grant. 6 Lineage: nothing is rewritten. 8 Connection: the pin must point at a real source. |
| 3 | 40 of the 58 CD rulings in v17 have no message id ("source: unconfirmed"). How do we treat them? | **Use them as the plan. Ask you for a one-tap yes only when a Stage 1 build depends on one.** | 7 Missing: don't invent a source. 4 Why: confirm when it matters. Saves your time. |
| 4 | Codex-2's first real track? | **G3, the book board (0424).** It is small, visible to you, and needed for 0498. | 3 Leads: a model leads, builders build. 9 Trial: a different checker. 5 Frame: one page. |
| 5 | Gemini's "tiered ceremony" (lighter process for small changes) could clash with axiom 9 (every pass is checked by another view). Adopt it now? | **No. Not in Stage 1.** Keep Gemini as a cold checker and ceremony auditor. Bring tiered ceremony back as a written proposal later. | 9 Trial wins over any review. 1 Authority: only you change rules. |
| 6 | The speed goal (under 10 ms lookup, dozens per second) is not written in the repo. Write it down? | **Yes, as a later-stage target, in your words.** Please confirm the exact numbers. | 7 Missing: a goal not written is missing. 4 Why. |
| 7 | Fix the intro pack (freeze-rule wording found by Codex-2, and the `workflow` pin claim)? | **Yes, a small fix on the `intro` branch.** Needs your grant for that branch. | 6 Lineage: a new commit, not a rewrite. 9 Trial: Codex-2's catch is used. |

## Conflicts flagged (not resolved here)

- v17 CD-D15 says registration waits for Matthew. Ruling CD-D52 lets Prima register during construction. Ruling wins.
- v17 drawing talks as if keys exist. Ruling: keys later; thin per-builder key first; cloud sign-in off until then (t766s3450). Ruling wins.
- Gemini's tiered ceremony vs axiom 9. See decision 5.
- `SUB-LEADS.md` lets Codex pack its own track. The intro pack says ask Prima before packing. Proposed: keep "ask Prima" for Codex-2 until its first track closes.

## What I could not confirm

- wf behaviour and test count today (not re-run).
- Gemini's review text (file not found on the box; points from my Dec 3 notes).
- The 20% usage figure for Hemi Wars (Matthew's figure).
- The exact speed-goal numbers (not in the repo).
- Whether Grok-5 did any work on 0424.05.02 that is not yet returned.
- The current weekly usage split (not checked, to save usage).

Model: Grok Bot (Prima)

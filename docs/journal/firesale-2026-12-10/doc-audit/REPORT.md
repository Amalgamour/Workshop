# Doc audit, Dec 10 2026

## Summary

What this pass did. It checked every markdown and html file for broken relative links and missing anchors, then checked branch names, pins, and commit ids against origin, then counted the words that drift (pack, ready, sub-lead, face numbers, band, book). One extra pass looked at backtick paths that are not links. Safe link fixes were committed on their own. No file was deleted. No ruling and no quote was rewritten. No lock was added.

Commits on `firesale/doc-audit-2026-12-10`:

- `55172626` link checker and the first scan
- `b2764ca1` stale branches, pins, and clashing rules
- `c6668530` this cleanup list, before the fixes
- `4ea05390` 140 links in the pack's questions file
- `4ca7373e` two lineage links in the pack's v17 page
- `bd0abfd8` the kernel workflow face's F.2 link
- `8995fe80` terminology counts
- the later commit on this file records this summary, the three fix ids above, and the backtick-path pass

Tests. The link checker has 11 tests. All 11 passed. The first scan was 560 markdown files and 4 html files, 673 relative links, 341 broken, 0 missing anchors. After the three fix commits the same checker reports 198 broken links. The 143 that dropped are the ones those commits changed. The 6 that remain in those files were left because two copies exist.

Findings, shortest form. The live wf pin is `f8ae3863` (D161, and `origin/workflow`). Several standing pages still say `a823ee28`, `3a88c649`, or `1034432b`. Sub-lead pages disagree with D156 about publish-pack and with each other about who closes. The index totals say 144 decisions and 19 rulings. The table has 161 decisions and 36 rulings. Face 07 is reserved in the spec and labs on the work pages. `docs/DESIGN.md` and `docs/AXIOMS.md` exist on `workflow` and not on this branch.

Question for Matthew. Does R5 close D46 / O3 (is a draft found)? Suggested default: do not edit the pages this week. Tell builders the index still says open. The four-part form is at the bottom.

Cleanup list for the morning. Ranked by how badly a builder could be misled.
Nothing here is a new ruling. The decisions index on `prima/build` is the page that wins when an older page disagrees.

The checks and the long lists live in `scratch/doc-audit/`. This page is the short list.

## 1. Do not build wf from the pin these pages still call live

`origin/workflow` is `f8ae3863`. That is D161.

These pages still tell a builder to use an older pin. The old commits are still on origin. The words "live" and "tip of workflow" are the problem.

- `docs/plan/SUB-LEADS.md` lines 38, 44, and 67. Pack with wf from `a823ee28` (full id in the file). The page calls itself the standing rule.
- `docs/plan/WORKER-ROSTER.md` line 13 and `docs/plan/CORE-RUN.md` lines 27 and 29. Live pin `3a88c649`.
- `docs/plan/CODEX-2-0424-PROMPT-2026-12-07.md` lines 8, 33, and 46. "The workflow branch now sits at" `3a88c649`.
- `docs/plan/workorders/WO-PUNCH-CLOCK-01-2026-12-08.md` line 7. Live pin `3a88c649`, "also the tip of workflow, D132."
- `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md` line 37. Tip `1034432b`.
- `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md` line 298. "What wf at the live pin `3a88c649` does today."
- `docs/spec/WF-90.30.md` line 3. Branch `workflow` at `a00bc53`.

The Nov 30 pin checklist is a finished log of the move to `3a88c649`. Read that one as history. Read the list above as current orders that are out of date.

This pass does not rewrite those orders.

## 2. A sub-lead will follow the wrong page

D156 (Dec 8) says a sub-lead, also called a sub-prime, may draft, pack, and publish-pack inside the page set Prime assigned. Close and signoff stay with Prime. The same row says this replaces the "never publish-pack" lines in `docs/plan/SUB-LEADS.md`. Those lines were not edited.

`docs/plan/SUBLEAD-WORK-LOOP.md` lines 27 and 71 match D156.
`docs/plan/SUB-LEADS.md` lines 27 and 73 still forbid publish-pack, close, and a push to `packs`.

`docs/spec/WF-SUBLEAD-PYRAMID.md` lines 15 and 174-175. Matthew, Nov 28: a sub-lead closes its children, never its own page. Lines 117 and 164 keep publish-pack with Prima. D141 and D156 keep close with Prime. D153 says that clash is raised and not resolved.

Open `SUB-LEADS.md` or the pyramid and you will refuse a publish D156 allows, or close a child D156 keeps with Prime.

## 3. Broken relative links

564 files checked (560 markdown, 4 html). 673 relative links checked. 211 external links skipped. 11 checker tests passed.

341 links point at a file that is not there. 0 anchors are missing on a file that is there. 34 headings share a slug, so a second "What got done" becomes `#what-got-done-1`.

335 of the broken links are in the Dec 1 Gemini pack. The files were copied and the relative paths were not rewritten. 186 of those are in `GEMINI-PACK-COMBINED.md`, which repeats other files. The combined file is not edited here. A link inside it has no single home directory, so a new relative path would be a guess.

140 links in `docs/review/gemini-pack-2026-12-01/02-design/rulings/QUESTIONS-FOR-DIRECTOR.md` have one target. The same link, read from `docs/design/QUESTIONS-FOR-DIRECTOR.md`, already lands on a real file, and the pack has no second copy of that file. Those URLs are rewritten in their own commit. The visible words stay.

2 links on line 9 of the pack's v17 markdown have one target each, in `docs/design/`. Those URLs are rewritten in their own commit. The review link on line 8 is left. The pack has its own copy of that review, and `docs/plan/` has another. Either could be the intended page.

Left broken on purpose:

- `docs/spec/workflow-loop.003.md` lines 16, 295, and 301. They point at `workflow-loop.003-notes.md`. That file is not in the repo. The `.002` notes file is a different document.
- The same missing notes link in `kernel/00.00.00/00.00.00.0057.workflow-loop.06.01.draft.md` line 20.
- `kernel/CONFLICTS.md` line 122 quotes `.003` and includes its link to `workflow-loop.md`. Fixing it would change a quote.
- Five `../spec/DIRECTOR-RULINGS.md` links in the pack's questions file. The live spec and a pack copy both exist.
- The pack v4 note that points at v17. A v17 file sits in the pack and another sits in `docs/design/`.

One live link is certain. `kernel/00.00.00/00.00.00.0057.workflow-loop.01.draft.md` line 30 uses the same F.2 link as `docs/spec/workflow-loop.003.md` line 53. The only `decisions.md` is `docs/spec/decisions.md`, and the anchor `f2-a26-amendment-for-workflow-sets` is there. The URL is rewritten. The sentence is not.

Full link list: `scratch/doc-audit/out/phase1-problems.txt`.

## 4. The index totals are short

The table runs D01 through D161. No gaps. No duplicate ids.

The status cells say spec 88, ruling 36, open 37. That is 161.

The totals block still says spec 88, ruling 19, open 37, all 144.

Spec and open still match. Ruling is short by 17, and so is the all-count. A reader who stops at the totals misses 17 rulings. This pass does not edit the index.

## 5. Is a draft found?

`docs/design/OPEN.md` line 40 says O3 was answered on Nov 11. Drafts are found (R5).

`kernel/CONFLICTS.md` lines 113-114 mark K18 settled by the same ruling.

Index D46 still says open, and asks O3 again. The index is the newer page. A lookup of a draft face has two answers. The question for Matthew is at the bottom. No page was edited.

## 6. Face numbers are three lists

Counts are from 505 markdown files, with the Gemini pack left out so copies are not double counted. Detail is in `scratch/doc-audit/out/phase3-terms.md`.

The spec list is seqAddr section 5.1 and D24. 01 law, 02 schema, 03 operate, 04 user, 05 tasks, 06 notes, 07 reserved, 08 map.

`docs/spec/Axioms.md` line 3 uses another list for the axioms folder: 01 agent form, 02 cite card, 03 menu, 04 full explanation, 06 notes. D124 says those names are still open.

The 0424 work pages use a third list. `docs/review/AGENTS-V3-REVIEW-t386u.md` lines 42-44 and `docs/research/BOARD-DESIGN-ALTERNATIVES-2026-11-26.md` line 140. 01 agents card, 02 pseudo code, 03 menu, 04 dev space, 05 work, 06 prime notes, 07 labs, 08 connections.

Face 07 is the one that can cause a wrong edit. The spec says reserved. The work-page list says labs.

Face 03 is also a rule clash, not only a name. D35 limits it on normal books to pages 0001-0099. R35 says any page may have a face 03 menu, and that this updates that limit. The index still prints the narrower rule.

`01 law` appears 16 times. `01 agent` appears 16 times. `03 operate` appears 9 times. `03 menu` appears 75 times. `08 map` appears 7 times. `08 link` appears 91 times.

## 7. pack, ready, band, book, sub-prime

`pack` is four things, and D102 says three of the outcomes are separate.

- The tail `pack` (D41), beside draft, open, return, review. Bare means closed.
- The face 05 pack that gets seated (R22). The phrase "the pack" appears 667 times.
- The packed form of a 04 card on face 01 (D121). The phrase "packed form" appears 4 times.
- A ready pack: a builder can start it today. `ready pack` appears 14 times in 7 files. It is not a tail and it is not "MVP done".

`sub-lead` appears 246 times in 33 files. `sub-prime` 61 times in 11. `subprime` 74 times in 10. Only 5 files use both. D156 treats them as one role. The Nov 30 Grok Build trial page uses sub-prime for Grok Build only, and says Claude is a different kind of sub-lead.

A book is one file (`docs/spec/format.md` line 20). A band is 100 pages (`docs/spec/decisions.md` lines 109-111). `band head` appears 123 times. `book board` appears 62 times and means page 0424, not a book and not a band.

## 8. Branch names and commit ids that are gone

Checked after a fetch of all 136 origin branches.

Gone, and a builder could still follow them:

- `docs/spec/WRITE-ONCE.md` line 3. "branch build at 2166b46 (core-wf 2f66bda)." No `build` branch. Both ids are gone. There is also no `main` and no `workshop`. The master directory already says there is no `main`.
- `docs/plan/PROJECT-MANAGEMENT-DESIGN-FRAME.md` line 64. Deliver on `claude/project-management-design`. That name is not on origin. The design is on `claude-build/project-management-design-2026-11-28`.
- `docs/plan/BUILDER-BOARD.md` line 18. 0423.05.08 still "not claimed" on `grok4/0423-close-who-2026-11-30`. That branch is not on origin.
- `docs/MASTER-DIRECTORY.md` says its Nov 29 branch tables are stale. They still name `pass/90.20...`, `pass/90.30...`, `cloud/design`, `cloud/pack`, and `cloud/test`. None of those are on origin.

`prime/handbook` is a proposed name. The work order says it was not created. `firesale/proto-2026-11-26` is described as never pushed. Those match origin.

Every commit object still in this clone sits on at least one origin branch. 164 ids written next to the words commit, pin, or branch do not resolve. 149 of them are 7 characters. Checked gone: `2166b46`, `2f66bda`, `6daa3a6`, `ab19e04`, `093c64a`, `54b737d`, `8263b87`. `docs/design/CORE-AND-TOOLS-SPEC.md` line 6 and `docs/design/PACK-TEMPLATE.md` line 31 cite some of those. One hit is not a commit: the agent id ending `8a53de3e35c6` in the Cursor wf-rewrite test record. `0dca7c82` in the Nov 26 log is a sha256 prefix. The log already says so.

## 9. Cloud sign-in, if someone reads only the Dec 1 review

The v16 review still prints "cloud Groks must be able to sign in." D143 keeps cloud sign-in off until a thin key exists. D145 and the punch-clock work order are local only. The index already says to raise cloud sign-in before anyone turns it on. No edit.

## Fixes in this pass

Only relative links whose target is one real file. No file deleted. No ruling text and no quote rewritten. Each fix is its own commit.

- `4ea05390`. `docs/review/gemini-pack-2026-12-01/02-design/rulings/QUESTIONS-FOR-DIRECTOR.md`. 140 links. The same URL, read from `docs/design/QUESTIONS-FOR-DIRECTOR.md`, already landed on one real file, and the pack has no second copy of that file.
- `4ca7373e`. The pack v17 markdown, line 9. `WORKSHOP-CORE-DESIGN-2026-11-30.md` and `WORKSHOP-CORE-DESIGN-v4-2026-11-30.html` exist only under `docs/design/`.
- `bd0abfd8`. `kernel/00.00.00/00.00.00.0057.workflow-loop.01.draft.md` line 30. The F.2 link now points at `docs/spec/decisions.md#f2-a26-amendment-for-workflow-sets`. The sentence is the same.

After these commits the checker reports 198 broken links, down from 341. The 6 left inside the edited files are the review link and the five `DIRECTOR-RULINGS.md` links that have two copies.

## Extra pass: paths written in backticks

The link checker does not see `` `docs/foo.md` ``. A second pass checked 1,483 of those cites that start with a repo folder. 48 paths are not files on this branch. The list is `scratch/doc-audit/out/phase-extra-paths.md`.

The one that matters: `docs/DESIGN.md` (14 cites) and `docs/AXIOMS.md` (9 cites) are real files on `origin/workflow` and are not files on this branch. The spec copies here are `docs/spec/Design.md` and `docs/spec/Axioms.md`. There is also `docs/design/DESIGN.md`. `docs/review/PENDING-RULES.md` line 24 points at the wf kit path. Opening it on `prima/build` fails. Opening it on `workflow` works. Those cites were not rewritten.

`docs/REPORTS.md` is named 4 times and is on neither branch. `docs/plan/REPORTS.md` exists here. That was not assumed.

## Left alone

Orders that name an old pin. The index totals. Face names. Sub-lead pages. The missing `.003` notes file. Links inside quotes. Links with two possible files. The combined Gemini file.

## Hardening ideas (not built)

A later check could compare the words "live pin" and "tip of workflow" with `origin/workflow`, and compare the index totals with the D-rows. The link checker in `scratch/doc-audit/` can be run by hand. It does not fail a build. No guard was added.

## Question for Matthew

Question: Does ruling R5 close index D46 and OPEN O3 (is a draft found)?

Why it matters: OPEN.md and CONFLICTS K18 say yes, drafts are found. The index still marks D46 open. A builder looking up a draft face does not know which page to follow. Until you say otherwise, the index is the page that wins, so D46 reads as open.

Options:

1. Treat R5 as the close. Update the index row. Leave the older "answered" lines as history.
2. Keep D46 open. Treat "not active" as a different question from "is a draft found", and reopen O3 in OPEN.md.
3. Leave every page as it is for now, and tell builders to follow the index.

Suggested default: option 3. Do not edit the index or the ruling quotes in this pass.

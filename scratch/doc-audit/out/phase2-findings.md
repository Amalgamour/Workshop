# Phase 2 findings: stale names, pins, and clashing rules

Checked on Dec 10, 2026 against every branch on origin (136 heads).
`origin/workflow` is `f8ae386366dd5f06c3e5e0380594bd5c77d6dccb`.
That matches D161. The raw scan is `phase2-stale.txt`. The script is `scratch/doc-audit/stale_refs.py`.

The scan is wider than this list. It also matches folder names, proposed names, and one agent id. The rows below were opened and checked.

## How much this can mislead

### 1. Guides still tell a builder to use an old wf pin

The commit objects are still on origin. The words "live pin" and "tip of workflow" are wrong.

D161 says the pin moved from `1034432b` to `f8ae3863`. `origin/workflow` is that commit.

These pages still speak as if an older pin is the one to run:

- `docs/plan/SUB-LEADS.md` lines 38, 44, and 67. Prima and Codex pack with wf built from `a823ee284574be3d9f6247925b9088137a27a539`. The file calls itself the standing rule.
- `docs/plan/WORKER-ROSTER.md` line 13. "Live wf pin" is `3a88c649a3a83b3612286597b095be50fa5fa5c8`. It says `a823ee28` is retired.
- `docs/plan/CORE-RUN.md` lines 27 and 29. Same `3a88c649` pin, and it says to put that `wf.exe` in the Grok-4 folder.
- `docs/plan/CODEX-2-0424-PROMPT-2026-12-07.md` lines 8, 33, and 46. "The workflow branch now sits at the live pin `3a88c649`."
- `docs/plan/workorders/WO-PUNCH-CLOCK-01-2026-12-08.md` line 7. Live pin `3a88c649`, "also the tip of workflow, D132."
- `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md` line 37. Live pin and workflow tip `1034432b`.
- `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md` line 298, and the same sentence in the v4 copy. "What wf at the live pin `3a88c649` does today."
- `docs/spec/WF-90.30.md` line 3. The tool "on branch workflow at a00bc53." That short id is the older pin `a00bc535`, which D132 already moved past.

`docs/plan/repack-2026-11-29/PIN-MOVE-CHECKLIST.md` records the Nov 30 move to `3a88c649` as a finished log. That read is history. The pages above read as current orders.

### 2. Two live rules for what a sub-lead may do

Cite both. The newer index row wins on publish-pack. Close of a child page is still an open tension inside the index. The old pages were not edited.

Newer, Dec 8, D156 in `docs/design/DECISIONS-INDEX.md`: inside its page set the sub-lead drafts, packs, and issues (publish-pack for those pages only). It comes back to Prima once. Prima signs off and closes. The same page says this supersedes the "never publish-pack" lines in `SUB-LEADS.md`.

Same picture, written for the sub-lead to read: `docs/plan/SUBLEAD-WORK-LOOP.md` lines 27 and 71, and `docs/plan/SUBLEAD-WORKER-PROMPTS.md` line 34.

Older standing page, still unedited: `docs/plan/SUB-LEADS.md` lines 27 and 73. Claim, publish-pack, signoff, close, and merge stay forbidden. A sub-lead never pushes to `packs`.

Older design, still unedited: `docs/spec/WF-SUBLEAD-PYRAMID.md`.

- Line 15 and lines 174-175. Matthew, Nov 28: "Yes, it closes its children, never its own page."
- Lines 117, 138, and 164. `publish-pack` stays with Prima. A test name is `publish_pack_refuses_sublead`.

D141 says a sub-lead never closes. D153 says close stays with Prime, and it records the clash with pyramid Q4 as raised, not resolved.

A builder who opens `SUB-LEADS.md` or the pyramid will refuse a publish-pack that D156 allows, or will close a child page that D141 and D156 keep with Prime.

### 3. The decisions index totals do not match the table

The table has D01 through D161. 161 rows. No gaps. No duplicate ids.

Counted from the status cell:

- spec: 88
- ruling: 36
- open: 37

The totals block at the bottom still says spec 88, ruling 19, open 37, all 144.

Spec and open match. Ruling is short by 17. The all-count is short by 17. A reader who stops at the totals misses 17 rulings.

This audit does not edit the index.

### 4. Drafts found: three pages, three answers

`docs/design/OPEN.md` line 40. O3 is marked answered on Nov 11, 2026. "Yes, drafts are found (ruling R5)."

`kernel/CONFLICTS.md` lines 113-114. K18 is marked settled by R5. "Draft faces count and lookups find them."

`docs/design/DECISIONS-INDEX.md` D46. Status is still `open (O3: is a draft found?)`. The decision text is "`draft` means not active."

The index is the newer file and it still says open. OPEN.md and CONFLICTS say settled. A builder cannot tell if a draft is found.

### 5. Cloud sign-in is described as both required and off

Dec 1, 1:03 PM, still printed as the ruling in `docs/plan/CORE-DESIGN-v16-REVIEW-2026-12-01.md` (the C14 row) and in `docs/design/OPEN.md`: cloud Groks must be able to sign in.

Dec 1, 1:58 PM, and D143: cloud sign-in stays off until a thin per-builder key exists.

D145 and `docs/plan/workorders/WO-PUNCH-CLOCK-01-2026-12-08.md` line 27: local only. No cloud sign-in in that work.

The index note under the Dec 8 rulings says D139 ("make it work first") does not say whether cloud sign-in is also lifted. Raise it before any cloud sign-in.

The punch-clock work order follows D145. The v16 review, read alone, does not.

### 6. Branch names a builder can still be sent to

These names are not on origin.

- `docs/spec/WRITE-ONCE.md` line 3. "branch build at 2166b46 (core-wf 2f66bda)." There is no `build` branch. Both ids are gone. There is also no `main` and no `workshop` branch. `docs/MASTER-DIRECTORY.md` line 9 already says there is no `main`.
- `docs/plan/PROJECT-MANAGEMENT-DESIGN-FRAME.md` line 64. Deliver the design on `claude/project-management-design`. That name is not on origin. The file is on `claude-build/project-management-design-2026-11-28` instead (`docs/spec/PROJECT-MANAGEMENT-DESIGN.md` there).
- `docs/plan/BUILDER-BOARD.md` line 18. 0423.05.08 is "not claimed yet" on `grok4/0423-close-who-2026-11-30`. That branch is not on origin.
- `docs/MASTER-DIRECTORY.md` lines 12-13 and the Nov 29 branch tables. It names `prima/assignments` and `sof/gm-kit` as protected names that are absent, and it says the rest of the map is stale (lines 15-19). Old `pass/90.20...` and `pass/90.30...` names and `cloud/design`, `cloud/pack`, `cloud/pack-probe`, `cloud/test` are in that stale map. They are not on origin. The warning is in the file. The tables are still easy to follow by mistake.

`prime/handbook` is a proposed name. The work order says the branch is not created. That is not a missing branch yet.

`firesale/proto-2026-11-26` is described as never pushed. That still matches origin.

`grok/signin-local-2026-11-30` and `grok3/signin-0427-05-01-2026-11-30` are examples in a work order that says "not created in this pass."

### 7. Commit ids that are gone

Every commit object still in this clone is on at least one origin branch. The scan found none that exist only as local leftovers.

Ids that do not resolve, after a fetch of every head:

- 149 are 7 characters, 4 are 8, 7 are 12, 1 is 16, 3 are 40.
- Checked gone: `2166b46`, `2f66bda`, `6daa3a6`, `ab19e04`, `093c64a`, `54b737d`, `8263b87`.
- `docs/design/CORE-AND-TOOLS-SPEC.md` line 6 cites sources "at" those short ids (`6daa3a6`, `ab19e04`, `26a17be`, and others).
- `docs/design/PACK-TEMPLATE.md` lines 31 cites `093c64a` and `54b737d` as the check and the concept fix that landed.
- `docs/design/R23-R25-six-tests.md` lines 121-122. Full hashes `0430347c0f8499652d4566dd7d30cee5a3cf2f21` and `b521febd5b0251192f8c789bfcb37bd4608e51cd` are not objects here. The note calls `8263b87` the commit. That short id is gone too.

Not a commit: `docs/checks/CURSOR-WF-REWRITE-TEST-01-2026-12-08.md` line 8 ends an agent id with `8a53de3e35c6`. The scanner listed it because the same line says "branch". Ignore that hit.

`0dca7c82` in the Nov 26 fire-sale log is a sha256 prefix, not a commit. The log already says so.

### 8. "Still open" next to a decided D-number

Most hits are the word "open" inside the tail list "draft, pack, open, return, review", or "reads are open". Those are not claims that the decision is unsettled.

One real mismatch is item 4 above (D46 / O3).

`docs/design/QUESTIONS-FOR-DIRECTOR.md` line 21 says "CONFLICTS D11, D12, D13, D14 and D16 are still open." Those D-numbers are the conflict list in `kernel/CONFLICTS.md`, not index D14 or D16. Index D14 is a spec row about desk numbers. The same letters mean two lists. Easy to mix up. The counts on that line (66 open) are from Nov 11 and sit above a long log of later updates.

## Hardening idea (not built)

A later check could compare the words "live pin" and "tip of workflow" to `origin/workflow`, and compare the totals block to the D-rows. This audit does not add that check. No guard, no failing test in CI.

## Question for Matthew

Question: Does ruling R5 close index D46 and OPEN O3 (is a draft found)?

Why it matters: OPEN.md and CONFLICTS K18 say yes, drafts are found. The index still marks D46 open. A builder looking up a draft face does not know which page to follow. The standing rule is that the index wins, so today D46 reads as open even though two older pages say it was settled.

Options:

1. Treat R5 as the close. Update the index row and leave the older "answered" lines as they are.
2. Keep D46 open. The "not active" wording is a different question from "is a draft found", and O3 should be reopened in OPEN.md.
3. Leave every page as it is until a normal decisions pass, and tell builders the index is the one to follow.

Suggested default: option 3 for this week. Do not edit the index or the ruling quotes in a fire-sale pass. Say in the morning list that the index is the page to follow, and that O3's "answered" line disagrees.

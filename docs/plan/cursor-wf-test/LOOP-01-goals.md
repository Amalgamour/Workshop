# LOOP 1 — goals

SCAFFOLDING. Tester notes. Not a wf page.

- Run: CURSOR-WF-TEST-01, round 1, loop 1
- Start (CST): 2026-12-08 13:40:50 CST
- End (CST): 2026-12-08 13:43:39 CST
- Designer tip tested: `837b28c752a17a787ef2e080707f2e7b82bd53e3`
- Designer tip subject: CURSOR-WF-REWRITE-01 Phase C loop 2: re-verify pin cites
- Designer tip time: 2026-12-08 13:40:12 CST (19:40:12 UTC)
- Fetched: `git fetch origin gbtest/wf-rewrite-2026-12-08 prima/build` at loop start
- prima/build tip seen: `50b93a1f` (D157–D159)
- Scores do not use the designer's own ticks as proof. Ticks were opened and compared to the text.

## What this loop tested

Every done-when line in work order section 2 (Phase A and Phase B), and Phase C items 1–7 from the tester prompt.

## Files opened

- `docs/plan/workorders/WO-CURSOR-WF-REWRITE-01-2026-12-08.md` (full)
- `docs/plan/cursor-wf-rewrite-0445-0449/DESIGN.md` (full)
- `docs/plan/cursor-wf-rewrite-0445-0449/REPORT.md` (full)
- `docs/plan/cursor-wf-rewrite-0445-0449/PAGE-0445.md` (full)
- `docs/plan/cursor-wf-rewrite-0445-0449/PAGE-0446.md` (full)
- `docs/plan/cursor-wf-rewrite-0445-0449/PAGE-0447.md` (full)
- `docs/plan/cursor-wf-rewrite-0445-0449/PAGE-0448.md` (full)
- `docs/plan/cursor-wf-rewrite-0445-0449/PAGE-0449.md` (full)
- `docs/plan/cursor-wf-rewrite-0445-0449/CHANGE-PLAN.md` (full)
- All 13 files in `docs/plan/cursor-wf-rewrite-0445-0449/packs/` (field scan; 0447-05.01, 0447-05.08, 0448-05.04 read in full)
- `docs/quality/CATCH-LOG.md` rows 1–35 (to check the "all 70 rows" claim)
- `git diff --name-only f4a12d4f..837b28c7` (scope)
- `git show --stat 624f8702 837b28c7` (Phase C commits)

## Goals table

| Item | Result | Evidence | Tip |
|---|---|---|---|
| A1. Five pages exist; goals ticked or honestly not met | met | Pages 0445–0449 exist. Checklists are ticked and the sections they name are in the files (PAGE-0445:24–30, PAGE-0446:17–22, PAGE-0447:18–27, PAGE-0448:17–24, PAGE-0449:17–23). | 837b28c7 |
| A2. Design covers roles, states, pass loop, pack, return, check/close, board, D153, why-first, field template; each part cites a lesson or decision | met | PAGE-0447 §Roles through §Field templates (lines 32–192). DESIGN.md §§2–13 cover the same ground. | 837b28c7 |
| A3. New pack template: fields, worked example, side-by-side, why each field | met | PAGE-0448 field table 39–71 (why column filled), side-by-side 76–89, worked example 91–117. | 837b28c7 |
| A4. Every lesson has a row: answered, or why not | partly met | Ledger rows on PAGE-0445:115–264 each have an answer column. The catch claim "all 70 rows covered by theme" (line 115) is false: catch rows 8, 20 and 34 are not in any theme id list. See T09. | 837b28c7 |
| A5. Conflicts flagged, not settled by the designer | met | PAGE-0449:25–49. FC1–FC12 are marked settled by D141 and D144 and D156–D159, which are Director rows. No designer override found in this pass. | 837b28c7 |
| A6. REPORT.md has the Phase A sections | met | REPORT.md sections 1–8 (lines 10–171) are present. Section 2 is stale versus later rulings. See T05. | 837b28c7 |
| A7. Zero code, zero pin move, zero edit outside the folder | met | `git diff --name-only f4a12d4f..837b28c7` lists only paths under `docs/plan/cursor-wf-rewrite-0445-0449/`. Pin named in the pages is still 1034432b. v17 is not in the diff. | 837b28c7 |
| B1. CHANGE-PLAN lists every change with id, from, to, why, fixes, risk, passes | met | C01–C34 are headed in CHANGE-PLAN.md:34–362. Each block has those fields. C19 is marked dropped (D157) with passes none. C21 fixes is "n/a" and says why. | 837b28c7 |
| B2. Draft packs in the new template, build order, checker is another view, Prime closes | partly met | 13 pack files exist. Each has `close: Prime only` and a checker line that says "other view", not a person. Build order contradicts itself (T04). Current template fields 27–29 are absent from every pack (T01). | 837b28c7 |
| B3. In-flight work named and left alone | met | CHANGE-PLAN.md:469–474 names Codex-2 0424.05.03 (D152) and 0427 (D148–D150). Packs say must-not on punch-clock and on board label rewrite. | 837b28c7 |
| B4. Rollout, rollback, pin move needs Matthew's yes | met | CHANGE-PLAN.md:478–493 and DESIGN.md:254–264. Both say the pin does not move in this work. | 837b28c7 |
| B5. REPORT.md Phase B section pushed on the design branch | met | REPORT.md:176–283. The design branch tip includes that text. This tester has not pushed the design branch. | 837b28c7 |
| B6. Same zero-code, zero-pin, zero-override limits | met | Same diff as A7. PAGE-0449 says no open FC left and points each one at a ruling. | 837b28c7 |
| C1. DESIGN.md is the whole new wf, readable alone | partly met | DESIGN.md:1–295 is one plain-words design. It still sends the reader to PAGE-0448 for fields (line 135) and to CHANGE-PLAN for pack ids (line 282). It also disagrees with PAGE-0447 on sub-lead claim (T07). | 837b28c7 |
| C2. Every code cite re-verified at 1034432b | partly met | Loop 2 commit edited DESIGN.md and two lines of PAGE-0445 only (`git show --stat 837b28c7`). The cite index is DESIGN.md:298–350. Cites in PAGE-0446 and CHANGE-PLAN were not in that commit. This tester has not opened the pin yet. That is loop 2 of this test. The line "No wrong behavior claim was found" (DESIGN.md:350) is the designer's own claim. | 837b28c7 |
| C3. Every pack draft issue-ready | not met | Designer's own register: "3 packs + tests \| not started" (PAGE-0445:97). No pack has `check-tier`, `pack-mistakes`, or `smoke`. Checker and many paths are "(set at pack)" or a whole directory. Checks are not named tests. See T01. | 837b28c7 |
| C4. A test list: each rule has a test that would fail | not met | No test-list file. REPORT.md:357 still says the test list is open. PAGE-0445:97 says that loop is not started. | 837b28c7 |
| C5. Three walk-throughs: code pass, docs-only light check, non-blocking typo | not met | PAGE-0445:98 "4 walk-throughs \| not started". R6 and R7 in CHANGE-PLAN.md:562–574 are five-line sketches, not a full pass. No code-pass walk-through of one pack from lock to close. | 837b28c7 |
| C6. Every lesson, friction and conflict traces to a change and a design section, or a reason why not | partly met | Frictions F1–F6 map to sections (PAGE-0445:132–140) and to C03, C04, C34, C16, C25, C10. FC1–FC12 map to settled rows (PAGE-0449:35–46). Many ledger rows name a section and not a change id. Catch 8, 20, 34 have neither (T09). | 837b28c7 |
| C7. Open questions only where no ruling covers them, each with a safe default | met | Open rows are Q3, Q6, Q7 (PAGE-0449:58–63 and DESIGN.md:286–292). Each has a default. Q1, Q2, Q4, Q5 are in Settled because D156–D159 cover them. No ruling was found that already seats templates:5 for every new pack, so Q3 is still a real open. | 837b28c7 |

## Count

- Met: 12
- Partly met: 5 (A4, B2, C1, C2, C6)
- Not met: 3 (C3, C4, C5)

Phase A and Phase B are largely in place. Phase C is not complete. The designer's register agrees: loops 3, 4 and 5 of Phase C are "not started" (PAGE-0445:97–99). REPORT.md stops at the end of Phase C loop 1's "still open" line (line 357) even though loop 2 already landed the cite index. The report was not updated for loop 2.

## Findings

### T01 — blocker

Pack drafts are not issue-ready, and the plan says they are.

What is wrong: A builder cannot start from these drafts. The current template requires `check-tier`, `pack-mistakes` and `smoke` (PAGE-0448:69–71). A search of `packs/` finds none of those keys. Every checker line is "(set at pack) — other view", not a named checker. may-touch uses whole trees (`tests/`, `templates/*`, `src/cmd.rs`) and the words "named at pack". Checks say things like "cargo test for close/publish/claim-after-fail; name failing cases" (0447-05.01 line 26) instead of a test name. CHANGE-PLAN.md:385 still says "all 11 drafts have PAGE-0448 fields" and "named checker". There are 13 drafts, and fields 27–29 are missing.

Evidence: packs grep; 0447-05.01 lines 13–26; 0447-05.08 lines 13–27; 0448-05.04 lines 11–26; CHANGE-PLAN.md:385; PAGE-0445:97.

Tip: 837b28c7.

Fix: One pass over all 13 drafts. Fill check-tier with a reason, name the checker, replace directory globs with real paths, name the tests that fail if the rule breaks, and delete or rewrite the stale audit sentence.

### T02 — major

There is no test list.

What is wrong: Phase C item 4 asks for a list where each rule has a test that would fail if the rule broke. That list is not in DESIGN.md, CHANGE-PLAN, or REPORT. Risk lines say "know: tests for …" but do not name the test.

Evidence: REPORT.md:357; PAGE-0445:97; CHANGE-PLAN risk lines such as :49 and :85.

Tip: 837b28c7.

Fix: Add a table: rule, change id, test name, which pack owns it, what failure looks like. Include rules that are "keep" (C18, C28, C30), not only new commands.

### T03 — major

The three required walk-throughs are not written.

What is wrong: Item 5 asks for a code pass, a docs-only light-check pass, and a non-blocking typo pass (D157). R6 (typo) and R7 (light check) are short sketches (CHANGE-PLAN.md:562–574). They do not walk lock, draft, pack, issue, claim, return, check, signoff, close. There is no walk-through of a code pass that must stay on full check. The designer's loop log says walk-throughs are not started.

Evidence: PAGE-0445:98; CHANGE-PLAN.md:562–574; REPORT.md:357.

Tip: 837b28c7.

Fix: Write the three walks in DESIGN.md as numbered steps, including the refuse points (src/ may-touch cannot be light; blocking typo does not continue; code pass runs the named suite).

### T04 — blocker

The build order contradicts itself.

What is wrong: The numbered critical path puts `0447-05.03` (done-when print) at step 3 and `0448-05.01` (template fields) at step 4 (CHANGE-PLAN.md:421–426). The next paragraph says the opposite: land `0448-05.01` before `0447-05.03` (line 436). Step 3's own note says it needs the template first. DESIGN.md:280 follows the "template then done-when" order, not the numbered list. A builder who follows the numbers edits render and cmd in the wrong order. The parallel note (line 439) also allows `0447-05.02` beside `0448-05.01` while both touch `src/cmd.rs`.

Evidence: CHANGE-PLAN.md:421–439; DESIGN.md:280; pack may-touch lines for 0447-05.02 and 0448-05.01.

Tip: 837b28c7.

Fix: One ordered list. Put 0448-05.01 before 0447-05.03. Do not mark two `src/cmd.rs` packs as parallel. Make DESIGN.md copy that same list.

### T05 — minor

REPORT section 2 still describes the pre-D156 publish rule.

What is wrong: REPORT.md:99 says publish-pack is Prime-only. REPORT.md:105 says a sub-lead never publishes. DESIGN.md:32 and PAGE-0447:49 follow D156: a set sub-lead may publish-pack for set pages. Phase B was told to keep the Phase A report text, so this is a stale summary, not a silent override. A reader who stops at section 2 gets the old rule.

Evidence: REPORT.md:99 and :105; DESIGN.md:32; PAGE-0447:49; D156 on origin/prima/build.

Tip: 837b28c7.

Fix: Add one line under section 2: "Phase B and D156 changed set publish. Read DESIGN.md. This section is the Phase A snapshot."

### T06 — minor

The register is behind the files.

What is wrong: PAGE-0445:61 still says this run may not start Phase B. PAGE-0445:109 says changes are C01–C30 and that there are 11 packs. The plan now has C01–C34 and 13 packs (CHANGE-PLAN.md:576–581). Phase C loop 2 updated the loop table and did not update REPORT.md.

Evidence: PAGE-0445:60–66 and :106–110; CHANGE-PLAN.md:576–581; REPORT.md ends at 357 with loop 1's open list.

Tip: 837b28c7.

Fix: Refresh the register counts and the Phase C report section in the same commit as the work they describe.

### T07 — major

Two design texts disagree on whether a sub-lead may claim.

What is wrong: DESIGN.md:32 says a sub-lead may not claim. CHANGE-PLAN C11 (line 124) says the same. PAGE-0447 §Roles (line 38) does not list claim under "may not". PAGE-0447 §Rights (line 50) gives claim to "builder / claim holder" with no sub-lead ban. A builder who reads only page 0447 can think a sub-lead may claim.

Evidence: DESIGN.md:32; PAGE-0447:37–50; CHANGE-PLAN.md:124–127.

Tip: 837b28c7.

Fix: Put the same sentence in PAGE-0447 §Roles and §Rights. Flag for Matthew if the ban is stricter than D153/D156 (those rulings say the sub-lead does not close and does not check its own issue; they do not say the sub-lead can never claim). Do not settle that here.

### T08 — major

"Review returns" and "may not check" are easy to mix up.

What is wrong: PAGE-0447:38 says a sub-lead may "review returns". DESIGN.md:94 says check refuses the issuing sub-lead. D156 says the sub-lead has the work checked by someone else. "Review" can be read as "check". If it means only reading, the design should say "read, not check".

Evidence: PAGE-0447:38; DESIGN.md:32 and :94; D156 text in DECISIONS-INDEX (origin/prima/build).

Tip: 837b28c7.

Fix: Replace "review returns" with "read returns; never check a pass this sub-lead issued".

### T09 — minor

Three catch-log rows are missing from the ledger's "all 70" claim.

What is wrong: PAGE-0445:115 says all 70 catch rows are covered by theme. The id lists in lines 118–129 do not include 8, 20 or 34. Catch 8 is "do not delete a box folder without Matthew's yes". Catch 20 is a prompt that skipped question 2. Catch 34 is a return header that omitted its tip (same family as catch 27 and 30, which are listed under L-LOG, while 34 is not).

Evidence: PAGE-0445:115–129; CATCH-LOG.md rows 8 (line 30), 20 (line 42), 34 (line 56).

Tip: 837b28c7.

Fix: Add the three ids to the right theme, or add a row that says why each one does not change wf.

## Not a finding

Scope is clean. No wf code, no pin move, no v17 edit, no file outside the design folder. Conflicts that later rulings settled are marked settled with the D-number. That matches the conflict rule.

Model: Cursor (tester)

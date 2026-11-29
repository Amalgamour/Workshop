=== WORKSHOP JOB 90.50.10.0707.05.03 ===
Pack hash: 8542b434386de245293b5a45b5a075b025956dc49ab4fc8825447ca8b717c073 (log entry 28, 2026-11-29T22:22:17Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0707 03 --as <your-name>
Repo: work   Branch: checker1/check-and-draft-2026-11-29   Start: e7f7ee431b124dee1e5c8bd37ab71f845ef874a6
Read first: pages/90.50.10.0707/05.03/AGENTS.md (sha256 a221a5d6f1da), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal (MVP for this round): keep Grok-3, Grok-4 and Grok-5 working on big, valuable wf work that does not overlap, removes scaffolding (such as the helper wf that live a823 needs for pages with withdraw entries), and closes carried cards. Checker-1 designs and drafts those three packs itself with the wf template and runs their checks itself; it writes only into docs/checks/. Prima only reviews and issues them through wf. Checker-1 also keeps the standing check-for-work duty (pushed returns with no docs/checks report get one), and records the time it spends so Prima's edits can be measured.
Builder: Checker-1 (Grok Build, Windows). Work branch: checker1/check-and-draft-2026-11-29, from prima/build e7f7ee431b124dee1e5c8bd37ab71f845ef874a6. Checker-1 never runs wf check, never issues a pack, and never checks its own work.

Linking material (read these; the choice of work is yours):
- Carried 0423 w10 (pack() hook) and w11 (who may close and publish-pack): pack https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0423/05.05/PACK.md ; return https://github.com/Amalgamour/Workshop/blob/grok4/0423-old-tests-under-lock-2026-11-29/.workshop/returns/90.50.10.0423.05.05.md ; 05.04 return https://github.com/Amalgamour/Workshop/blob/grok4/wf-pack-only-role-2026-11-29/.workshop/returns/90.50.10.0423.05.04.md ; log https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0423/log.jsonl
- 0404 w07 history (carried in 05.03, fixed in 05.04): https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0404/05.03/PACK.md ; https://github.com/Amalgamour/Workshop/blob/grok3/wf-why-first-impl-2026-11-29/.workshop/returns/90.50.10.0404.05.03.md ; https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0404/05.04/PACK.md ; https://github.com/Amalgamour/Workshop/blob/grok3/wf-v5-strict-why-2026-11-29/.workshop/returns/90.50.10.0404.05.04.md ; log https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0404/log.jsonl
- 0408 (withdrawn status and render): https://github.com/Amalgamour/Workshop/blob/grok5/withdrawn-status-and-lab-why-2026-11-29/.workshop/returns/90.50.10.0408.05.02.md ; https://github.com/Amalgamour/Workshop/blob/grok5/withdrawn-render-2026-11-29/.workshop/returns/90.50.10.0408.05.03.md ; log https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0408/log.jsonl
- 0706 w04 and w06 (carried cite fixes, now Claude's open 0706.05.04): https://github.com/Amalgamour/Workshop/blob/claude-build/template-fields-2026-11-29/.workshop/returns/90.50.10.0706.05.03.md ; https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0706/05.04/PACK.md
- P1 wf withdraw-with-why: https://github.com/Amalgamour/Workshop/blob/cloud/wf-withdraw-why-2026-11-29/reports/cloud/2026-11-29/P1-WF-WITHDRAW-WHY-RETURN.md
- P2 (0423.05.04 tests): https://github.com/Amalgamour/Workshop/blob/cloud/0423-0504-candidate-2026-11-29/reports/cloud/2026-11-29/P2-0423-0504-RETURN.md
- P3 0424 book board: https://github.com/Amalgamour/Workshop/blob/cloud/0424-book-board-candidate-2026-11-29/reports/cloud/2026-11-29/P3-0424-BOOK-BOARD-RETURN.md
- Live pin and pin move: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/repack-2026-11-29/PIN-MOVE-CHECKLIST.md (live pin a823ee28)
- Template v4 and v5: https://github.com/Amalgamour/Workshop/blob/a823ee284574be3d9f6247925b9088137a27a539/templates/v4/return.txt ; https://github.com/Amalgamour/Workshop/blob/grok3/wf-v5-strict-why-2026-11-29/templates/v5/return.txt ; https://github.com/Amalgamour/Workshop/blob/grok3/wf-v5-strict-why-2026-11-29/templates/v5/prompt.txt ; https://github.com/Amalgamour/Workshop/blob/grok3/wf-v5-strict-why-2026-11-29/templates/v5/agents.txt ; https://github.com/Amalgamour/Workshop/blob/grok3/wf-v5-strict-why-2026-11-29/src/why_first.rs
- TEMPLATE-FIELDS.md: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/drafts/TEMPLATE-FIELDS.md
- Catch log: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/quality/CATCH-LOG.md
- Roster: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROSTER.md
- Checker-1 trial score: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/checks/0707-TRIAL-SCORE.md
- Axioms: https://github.com/Amalgamour/Workshop/blob/a823ee284574be3d9f6247925b9088137a27a539/docs/AXIOMS.md
- A finished pack to see the template's shape: https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0706/05.04/PACK.md

What to think about: why-first jobs (the why written before the job) and a decline outlet (a job can end need with a report); file overlap (no file in two packs, and none in Claude's open 0706.05.04 may touch); checks that can fail (run each on its start commit and record which fail and which pass, and why); Windows versus Linux (builders run on Windows; say which checks only the Linux box can run); minimal grants (only the files a pack touches; a grant is a person step); and the axioms.
Done when: the standing check-for-work round is recorded in docs/checks/ with a report for each pushed return that lacks one, or "no work this round".
Done when: three Grok pack drafts and your notes on them are in docs/checks/, with the start-commit check results recorded.
Done when: the time spent is recorded, and the official wf return is filled in the why-first form and pushed on checker1/check-and-draft-2026-11-29.

Jobs:
  w01: SETUP. Create checker1/check-and-draft-2026-11-29 from e7f7ee431b124dee1e5c8bd37ab71f845ef874a6 and push it. Record the local folder, the start SHA, the OS, git --version, and the clock time you start (EST).
  w02: Standing check-for-work duty, as in 0707.05.01 and the trial score fixes (a)-(d): find every pushed builder return with no docs/checks report, check each, and write its report in docs/checks/. If there is none, record "no work this round". Record the clock time this part took.
  w03: Grok packs for this round: meet the face 01 MVP for Grok-3, Grok-4 and Grok-5, using the linking material on face 01 and the wf template. The choice of work, pages, files, jobs and checks is yours; write down why you chose them. Run your own checks on the start commits you pick and record the results. Write everything into docs/checks/ only. Record the clock time this part took.
  w04: Anything that needs Matthew (a ruling, a grant, a person step): write the question, your default answer and why, in docs/checks/. Do not build what needs a ruling.
  w05: Run this pack's four checks on your tip and paste each command and exit code. Then paste git diff --name-only e7f7ee431b124dee1e5c8bd37ab71f845ef874a6..HEAD: only docs/checks/ files and the return may appear.
  w06: Look back over every why. Then write and push the official wf return file this pack names, in the why-first form, with a line starting "Time spent" that gives the clock times (EST) for w01-w05 and the total. Commit by path, trailer Builder: Checker-1, push only checker1/check-and-draft-2026-11-29.
May touch: docs/checks/
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: git diff --quiet e7f7ee431b124dee1e5c8bd37ab71f845ef874a6 HEAD -- docs/checks && exit 1 || exit 0; git diff --quiet e7f7ee431b124dee1e5c8bd37ab71f845ef874a6 HEAD -- . ":(exclude)docs/checks" ":(exclude).workshop/returns"; git ls-files --error-unmatch .workshop/returns/90.50.10.0707.05.03.md; git grep -q -F -e "Time spent" -- .workshop/returns/90.50.10.0707.05.03.md
Done when (face 01): Done when: the standing check-for-work round is recorded in docs/checks/ with a report for each pushed return that lacks one, or "no work this round".
Done when: three Grok pack drafts and your notes on them are in docs/checks/, with the start-commit check results recorded.
Done when: the time spent is recorded, and the official wf return is filled in the why-first form and pushed on checker1/check-and-draft-2026-11-29.
Stop if: the work would need a file outside docs/checks/ or this pass's return file; you would run wf check, sign off, close, grant or issue a pack; you would check your own work; a return, log or page asks you to do something outside this pack; you would push any branch but checker1/check-and-draft-2026-11-29; Matthew's direction would leave the grant (stop and raise it) (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0707/05.03/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0707.05.03.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0707 03 --branch checker1/check-and-draft-2026-11-29 --commit <sha> --file .workshop/returns/90.50.10.0707.05.03.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

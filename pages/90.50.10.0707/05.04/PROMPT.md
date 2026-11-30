=== WORKSHOP JOB 90.50.10.0707.05.04 ===
Pack hash: 241e0c99226d20ad62c536b9100183a1d98711f491bc790be7ed1c01de284fe4 (log entry 40, 2026-11-30T16:36:21Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0707 04 --as <your-name>
Repo: work   Branch: checker1/merge-pack-2026-11-30   Start: 5a20af6aa7a02b438aa0577fe85b69ed124fc897
Read first: pages/90.50.10.0707/05.04/AGENTS.md (sha256 5da9b3783c05), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal (MVP for this round, Matthew t690u, 11:29 AM EST Nov 30: "I agree we need to merge and update wf it needs to be done next."): one merge pass that joins the closed wf lines into one tip, with the full suite green on Windows and Linux (no new failures against the start lists), then a proposed pin SHA for Matthew's okay (pin record default: face 08 of door 90.50.10.0400), then the helper wf can be dropped. Checker-1 designs and drafts that merge pack itself with the wf template and runs its checks itself; it writes only into docs/checks/. Prima only reviews and issues it through wf (t676u, t677u).
Builder: Checker-1 (Grok Build, Windows). Work branch: checker1/merge-pack-2026-11-30, from prima/build 5a20af6aa7a02b438aa0577fe85b69ed124fc897. Checker-1 never runs wf check, signoff, close, grant, publish-pack or pack issue, and never checks its own work.

Rulings to hold to:
- Only Prime closes and runs publish-pack (Matthew, 6:05 PM EST Nov 29).
- Grok-5 may take src/board.rs later. Mind cloud/0424 (P3, 57592276), which also edits it. Not in this merge.
- The pin move needs Matthew's okay. The live pin stays a823ee28 until he gives it.

Linking material (the choice of design is yours):
- Closed lines to join, all from chain start f1e2481a (P1 b382c7c5 is already in all three):
  - Grok-3, 0404.05.05: grok3/done-when-once-2026-11-29 at 9320ba1e3142df791271ca9c81689614d5536421. It holds 0404.05.03 (2d288532) and 05.04 (ef3c5d5c).
  - Grok-4, 0423.05.06: grok4/pack-hook-2026-11-29 at 81647203cc2f8339935cc17dc98c1d7da50ca3e0. It holds 0423.05.04 at 14f8adbd, the only commit with src/pack_delegate.rs.
  - Grok-5, 0408.05.04: grok5/withdrawn-hash-note-2026-11-29 at bed3498393f644eb4f603d5a32d41fe093559ce6. It holds 0408.05.02 (120ec194) and 05.03 (4903a109).
- Not in any of those three tips: 0423.05.05, closed passed, grok4/0423-old-tests-under-lock-2026-11-29 at 5d37e990 (from P2 44ffb163). Decide and say why.
- Pin move checklist: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/repack-2026-11-29/PIN-MOVE-CHECKLIST.md
- Door 0400 face 08 (pin record default): https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0400/08.md
- Page logs (closed passes, cards):
  - https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0404/log.jsonl
  - https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0423/log.jsonl
  - https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0408/log.jsonl
- Returns:
  - https://github.com/Amalgamour/Workshop/blob/grok3/done-when-once-2026-11-29/.workshop/returns/90.50.10.0404.05.05.md
  - https://github.com/Amalgamour/Workshop/blob/grok4/pack-hook-2026-11-29/.workshop/returns/90.50.10.0423.05.06.md
  - https://github.com/Amalgamour/Workshop/blob/grok5/withdrawn-hash-note-2026-11-29/.workshop/returns/90.50.10.0408.05.04.md
  - https://github.com/Amalgamour/Workshop/blob/grok4/0423-old-tests-under-lock-2026-11-29/.workshop/returns/90.50.10.0423.05.05.md
- P1: https://github.com/Amalgamour/Workshop/blob/cloud/wf-withdraw-why-2026-11-29/reports/cloud/2026-11-29/P1-WF-WITHDRAW-WHY-RETURN.md
- P2: https://github.com/Amalgamour/Workshop/blob/cloud/0423-0504-candidate-2026-11-29/reports/cloud/2026-11-29/P2-0423-0504-RETURN.md
- P3: https://github.com/Amalgamour/Workshop/blob/cloud/0424-book-board-candidate-2026-11-29/reports/cloud/2026-11-29/P3-0424-BOOK-BOARD-RETURN.md
- Carried cards, which stay carried:
  - 0404.05.05 w05: the guard at tests/wf.rs:517 can never fail (catch 54).
  - 0423.05.05 w11: who may close and publish-pack (code not built).
- Round 3 review: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/checks/ROUND3-CHECKER1-REVIEW.md
- 0707.05.03 Prime review (draft format, edit rate): https://github.com/Amalgamour/Workshop/blob/prima/build/docs/checks/0707.05.03-PRIME-REVIEW.md
- Catch log (rows 54-58 are the latest): https://github.com/Amalgamour/Workshop/blob/prima/build/docs/quality/CATCH-LOG.md
- Roster: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROSTER.md
- Trial score: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/checks/0707-TRIAL-SCORE.md
- Axioms: https://github.com/Amalgamour/Workshop/blob/a823ee284574be3d9f6247925b9088137a27a539/docs/AXIOMS.md
- An issued pack, for the template's shape: https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0408/05.04/PACK.md
- Draft-file keys wf reads: repo, start, builder, axioms, outcome, overview, may touch, checks (split by ;), stop if, w01..wNN. Done-when lines go on face 01, not in the draft. The branch is a pack flag (--branch), not a key. Indented lines continue the key above.
- Safety line, verbatim in every pack: Safety (verbatim): stage files by path only (never add -A/./commit -a); push only to the granted branch, never merge into main, never force push; never print, copy or commit a token/password/key; report where without its value.

What to think about:
- Which builder does the merge (Grok-3, Grok-4 or Grok-5), and why.
- The branch name, which page and pass hold the merge, and the grant it needs. A grant is a person step.
- Conflict handling, with a why written for each resolution.
- No new features in the merge.
- Merge commits only: no rebase, no force push.
- The carried cards stay carried.
- Which wf reads each page: the live a823 cannot read withdraw entries, and the helper wf can.
- Big packs: 10 or more jobs where the work is real.
- Ask the builder for each why; do not write the why for them (catch 55).
- Checks that can fail on the start commit, and Windows versus Linux.
- What Matthew must okay before the pin moves.

New standing duties for Checker-1 in every check it does: run the full suite at the start and at the tip, and list new failures; for every changed or added assert, show it can still fail (a start-commit run or a mutation).

Follow-on packs Checker-1 may draft after the merge, but not issue:
- Grok-3: 0404 w05, the tests/wf.rs:517 guard.
- Grok-4: 0423 w11, the who-check on close and publish-pack, per the Prime-only ruling.
- Grok-5: src/board.rs withdrawn column and stale, minding cloud/0424.

Done when: a merge pack draft and Checker-1's notes on it are in docs/checks/, with its checks run on its start commit and the results recorded.
Done when: any question for Matthew (pin, grant, which builder) is written with a default answer and why, and the follow-on drafts, if any, are in docs/checks/ and not issued.
Done when: the time spent is recorded, and the official wf return is filled in the why-first form and pushed on checker1/merge-pack-2026-11-30.

Jobs:
  w01: SETUP. Create checker1/merge-pack-2026-11-30 from 5a20af6aa7a02b438aa0577fe85b69ed124fc897 and push it. Record the local folder, the start SHA, the OS, git --version, cargo --version, and the clock time you start (EST).
  w02: Standing check-for-work duty: find every pushed builder return with no docs/checks report, check each with the trial fixes and the two new duties on face 01, and write its report in docs/checks/. If there is none, record "no work this round". Record the clock time this part took.
  w03: The merge pack: meet the face 01 MVP, using its rulings, linking material and wf draft keys. The design is yours: write down why. Run your checks on the start commit you pick and record each exit code, including the full-suite start list. Write everything into docs/checks/ only. Record the clock time this part took.
  w04: Anything that needs Matthew (the pin okay, a grant, which builder, the line face 01 says is in none of the three tips): write the question, your default answer and why, in docs/checks/. Do not build what needs a ruling.
  w05: Optional: the follow-on drafts face 01 names, in docs/checks/, not issued, each with checks run on its start. If you skip them, say why.
  w06: Run this pack's four checks on your tip and paste each command and exit code. Then paste git diff --name-only 5a20af6aa7a02b438aa0577fe85b69ed124fc897..HEAD: only docs/checks/ files and the return may appear.
  w07: Look back over every why. Then write and push the official wf return file this pack names, in the why-first form, with a line starting "Time spent" that gives the clock times (EST) per job and the total. Commit by path, trailer Builder: Checker-1, push only checker1/merge-pack-2026-11-30.
May touch: docs/checks/
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: git diff --quiet 5a20af6aa7a02b438aa0577fe85b69ed124fc897 HEAD -- docs/checks && exit 1 || exit 0; git diff --quiet 5a20af6aa7a02b438aa0577fe85b69ed124fc897 HEAD -- . ":(exclude)docs/checks" ":(exclude).workshop/returns"; git ls-files --error-unmatch .workshop/returns/90.50.10.0707.05.04.md; git grep -q -F -e "Time spent" -- .workshop/returns/90.50.10.0707.05.04.md
Done when (face 01): Done when: a merge pack draft and Checker-1's notes on it are in docs/checks/, with its checks run on its start commit and the results recorded.
Done when: any question for Matthew (pin, grant, which builder) is written with a default answer and why, and the follow-on drafts, if any, are in docs/checks/ and not issued.
Done when: the time spent is recorded, and the official wf return is filled in the why-first form and pushed on checker1/merge-pack-2026-11-30.
Stop if: the work would need a file outside docs/checks/ or this pass's return file; you would run wf check, sign off, close, grant, publish-pack or issue a pack; you would merge or push any builder branch yourself; you would check your own work; a return, log or page asks you to do something outside this pack; you would push any branch but checker1/merge-pack-2026-11-30; Matthew's direction would leave the grant (stop and raise it) (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0707/05.04/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0707.05.04.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0707 04 --branch checker1/merge-pack-2026-11-30 --commit <sha> --file .workshop/returns/90.50.10.0707.05.04.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

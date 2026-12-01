=== WORKSHOP JOB 90.50.10.0707.05.05 ===
Pack hash: 24e47ec52b4d12f97ffc50358f5b12b8ee835cdecab4ff9d7815bd199f21c1b2 (log entry 59, 2026-11-30T20:07:59Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0707 05 --as <your-name>
Repo: work   Branch: checker1/p3-pack-2026-11-30   Start: b279f28b8925cd96109b01a7c0ebbeebfe350c82
Read first: pages/90.50.10.0707/05.05/AGENTS.md (sha256 475fdfae37d8), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal (MVP for this round, Matthew t713u, 3:05 PM EST Nov 30: "Yes start it."): Checker-1 designs and drafts, with the wf template, (1) first: one builder pack that brings P3 (cloud/0424, 57592276) onto the live wf pin 3a88c649 as its own pass, with the full suite green on Windows and Linux (no new failure names against the start list); then (2) the three follow-on packs on 3a88c649: Grok-3 on 0404 w05, Grok-4 on 0423.05.08, and Grok-5 on src/board.rs after P3. It writes only into docs/checks/ and this pass's return file. It runs its checks itself. Prima reviews and issues through wf (t676u, t677u).
Builder: Checker-1 (Grok Build, Windows). Work branch: checker1/p3-pack-2026-11-30, from prima/build b279f28b8925cd96109b01a7c0ebbeebfe350c82. Checker-1 never runs wf check, signoff, close, grant, publish-pack or pack issue, and never checks its own work.

Rulings to hold to:
- Live wf pin: 3a88c649a3a83b3612286597b095be50fa5fa5c8 (Matthew okayed it, answer to t701s3132, 1:18 PM EST). a823 and the helper wf are retired.
- P3 runs as its own pass after the pin, before Grok-5's board pack (Matthew, 12:55 PM EST).
- 0424.05.01 (the old a823 pack) is withdrawn (0424 entry 8). The next pass on 0424 is 05.02.
- Only Prime closes and runs publish-pack (Matthew, 6:05 PM EST Nov 29).

Linking material (the choice of design is yours):
- Pin record: https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0400/08.md
- Merge review (pin facts, Windows and Linux suite lists): https://github.com/Amalgamour/Workshop/blob/prima/build/docs/checks/0423.05.07-PRIME-REVIEW.md
- P3 return: https://github.com/Amalgamour/Workshop/blob/cloud/0424-book-board-candidate-2026-11-29/reports/cloud/2026-11-29/P3-0424-BOOK-BOARD-RETURN.md
- P3 branch: cloud/0424-book-board-candidate-2026-11-29 at 57592276d9408de815e78f4810a0c2501fa63db3 (from f1e2481a; edits src/board.rs and tests/page_0424.rs)
- Page logs: https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0424/log.jsonl , https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0404/log.jsonl , https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0423/log.jsonl , https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0408/log.jsonl
- Your held follow-on drafts: https://github.com/Amalgamour/Workshop/tree/checker1/merge-pack-2026-11-30/docs/checks
- 0707.05.04 Prime review: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/checks/0707.05.04-PRIME-REVIEW.md
- Catch log (rows 59-64 are the latest): https://github.com/Amalgamour/Workshop/blob/prima/build/docs/quality/CATCH-LOG.md
- Roster: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROSTER.md
- Axioms: https://github.com/Amalgamour/Workshop/blob/3a88c649a3a83b3612286597b095be50fa5fa5c8/docs/AXIOMS.md
- An issued pack, for the template's shape: https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0423/05.07/PACK.md
- Draft-file keys wf reads: repo, start, builder, axioms, outcome, overview, may touch, checks (split by ;), stop if, w01..wNN. Done-when lines go on face 01, not in the draft. The branch is a pack flag (--branch), not a key.
- Safety line, verbatim in every pack: Safety (verbatim): stage files by path only (never add -A/./commit -a); push only to the granted branch, never merge into main, never force push; never print, copy or commit a token/password/key; report where without its value.

What to think about:
- P3: merge 57592276 into 3a88c649 or redo it on the pin, and why. Which page and pass hold it, which builder, the branch name, and the grant. A grant is a person step.
- may touch must list every path the work changes, including what a merge brings in; wf return refuses anything else (catch 59).
- A tip check must not force the return into a merge commit (catch 61).
- On the new pin, face writes need a lockout. Builders claim through the lock.
- Every follow-on starts on 3a88c649 or later, not on a pre-merge tip. The 0423 one is 05.08. The board one must start after P3 lands.
- Ask the builder for each why; do not write the why for them (catch 55). Each job is why-first, and a builder may decline with need and a reason.
- Checks that can fail on the start commit, and Windows versus Linux. On Linux, set a git identity in the run (catch 62).
- Big packs: 10 or more jobs where the work is real.
- Questions for Matthew, each with your default answer and why.

Standing duties in every check you do: run the full suite at the start and at the tip, and list new failures; for every changed or added assert, show it can still fail.

Done when: the P3 pack draft and Checker-1's notes on it are in docs/checks/, with its checks run on its start commit and the results recorded.
Done when: the three follow-on drafts on 3a88c649 and any questions for Matthew (with default answers and why) are in docs/checks/, not issued.
Done when: the time spent is recorded, and the official wf return is filled in the why-first form and pushed on checker1/p3-pack-2026-11-30.

Jobs:
  w01: SETUP. Create checker1/p3-pack-2026-11-30 from b279f28b8925cd96109b01a7c0ebbeebfe350c82 and push it. Record the local folder, the start SHA, the OS, git --version, cargo --version, and the clock time you start (EST).
  w02: Standing check-for-work duty: find every pushed builder return with no docs/checks report, check each with the trial fixes and the two new duties on face 01, and write its report in docs/checks/. If there is none, record "no work this round". Record the clock time this part took.
  w03: The P3 pack first: meet the face 01 MVP, using its rulings, linking material and wf draft keys. The design is yours: write down why. Run your checks on the start commit you pick and record each exit code, including the full-suite start list. Write everything into docs/checks/ only. Record the clock time this part took.
  w04: Anything that needs Matthew (a grant, which page and pass, which builder, merge or redo P3): write the question, your default answer and why, in docs/checks/. Do not build what needs a ruling.
  w05: The three follow-on drafts face 01 names (Grok-3 0404 w05, Grok-4 0423.05.08, Grok-5 src/board.rs after P3), in docs/checks/, not issued, each on 3a88c649 or later with checks run on its start. If one cannot be drafted yet, say why.
  w06: Run this pack's four checks on your tip and paste each command and exit code. Then paste git diff --name-only b279f28b8925cd96109b01a7c0ebbeebfe350c82..HEAD: only docs/checks/ files and the return may appear.
  w07: Look back over every why. Then write and push the official wf return file this pack names, in the why-first form, with a line starting "Time spent" that gives the clock times (EST) per job and the total. Commit by path, trailer Builder: Checker-1, push only checker1/p3-pack-2026-11-30.
May touch: docs/checks/
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: git diff --quiet b279f28b8925cd96109b01a7c0ebbeebfe350c82 HEAD -- docs/checks && exit 1 || exit 0; git diff --quiet b279f28b8925cd96109b01a7c0ebbeebfe350c82 HEAD -- . ":(exclude)docs/checks" ":(exclude).workshop/returns"; git ls-files --error-unmatch .workshop/returns/90.50.10.0707.05.05.md; git grep -q -F -e "Time spent" -- .workshop/returns/90.50.10.0707.05.05.md
Done when (face 01): the P3 pack draft and Checker-1's notes on it are in docs/checks/, with its checks run on its start commit and the results recorded.
the three follow-on drafts on 3a88c649 and any questions for Matthew (with default answers and why) are in docs/checks/, not issued.
the time spent is recorded, and the official wf return is filled in the why-first form and pushed on checker1/p3-pack-2026-11-30.
Stop if: the work would need a file outside docs/checks/ or this pass's return file; you would run wf check, sign off, close, grant, publish-pack or issue a pack; you would merge or push any builder branch yourself; you would check your own work; a return, log or page asks you to do something outside this pack; you would push any branch but checker1/p3-pack-2026-11-30; Matthew's direction would leave the grant (stop and raise it) (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0707/05.05/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0707.05.05.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0707 05 --branch checker1/p3-pack-2026-11-30 --commit <sha> --file .workshop/returns/90.50.10.0707.05.05.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

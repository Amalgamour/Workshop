WORKSHOP PACK 90.50.10.0707.05.05
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0707 (check-and-pack builder trial: Checker-1 checks builder returns and drafts the next pack (t670u))
prime:       prima
predecessor: 05.04
repo:        work
start:       b279f28b8925cd96109b01a7c0ebbeebfe350c82
branch:      checker1/p3-pack-2026-11-30
return file: .workshop/returns/90.50.10.0707.05.05.md
grant:       docs/checks/, .workshop/returns/90.50.10.0707.05.01.md, .workshop/returns/90.50.10.0707.05.02.md, .workshop/returns/90.50.10.0707.05.03.md, .workshop/returns/90.50.10.0707.05.04.md, .workshop/returns/90.50.10.0707.05.05.md (proxy for Matthew t641u/t670u, under construction, proxy for Matthew t641u, option A 5:12 PM EST (answer to t674s2930), under construction, proxy for Matthew t641u, Checker-1 drafts the Grok packs (Matthew 5:19 PM EST, relayed), under construction, proxy for Matthew t641u, merge pass t690u and 11:35 AM EST Nov 30 yes, under construction, proxy for Matthew t641u, P3 pass and follow-on drafts t713u (3:05 PM EST Nov 30), under construction)
axioms:      1.2.4.6.7.8.9
outcome:     Checker-1 designs and drafts the P3 pack (cloud/0424 onto the live pin 3a88c649, full suite green on Windows and Linux) and the three follow-on packs on 3a88c649 in docs/checks/ toward the face 01 MVP, runs its checks itself on each start commit, writes questions for Matthew with defaults, and records its time; Prima reviews and issues through wf
overview:    Builder: Checker-1 (Grok Build on Windows). Why this pass exists: the pin moved to 3a88c649 and Matthew started the next round (t713u); P3 runs as its own pass first (12:55 PM EST ruling). Prima does not write builder packs (t676u); you design this one, and Prima reviews and issues it (t677u). Face 01 of 90.50.10.0707 gives the MVP, the rulings, the linking material as exact links, what to think about, and your two new standing duties. This pack does not tell you how to design the packs. This pass gets its own branch (catch 57). Work branch: checker1/p3-pack-2026-11-30, created from prima/build b279f28b8925cd96109b01a7c0ebbeebfe350c82. It is the official branch; push only that branch. Read other branches read-only. You never run wf check, sign off, close, grant, publish-pack or issue a pack, and you never check your own work. Trailer: Builder: Checker-1. wf claim/return: if you cannot run wf on this page, skip them, push the return file; Prima runs them as proxy. Return form (live v4 parse): the official return file is the v4 stub this pack prints. Each job line's first word must be done, need or blocked. Under that line, indented, write your own why, then did, then issues. Write the why before you do the job. A decline starts with need, says why and who should decide. A return is pushed even if the work is not finished. After all jobs: not done, issues found, noticed, authority needed next, pack review, design review (t416u). The checks below run under cmd on Windows and sh on Linux. Safety (verbatim): stage files by path only (never add -A/./commit -a); push only to the granted branch, never merge into main, never force push; never print, copy or commit a token/password/key; report where without its value.
jobs:
  w01: SETUP. Create checker1/p3-pack-2026-11-30 from b279f28b8925cd96109b01a7c0ebbeebfe350c82 and push it. Record the local folder, the start SHA, the OS, git --version, cargo --version, and the clock time you start (EST).
  w02: Standing check-for-work duty: find every pushed builder return with no docs/checks report, check each with the trial fixes and the two new duties on face 01, and write its report in docs/checks/. If there is none, record "no work this round". Record the clock time this part took.
  w03: The P3 pack first: meet the face 01 MVP, using its rulings, linking material and wf draft keys. The design is yours: write down why. Run your checks on the start commit you pick and record each exit code, including the full-suite start list. Write everything into docs/checks/ only. Record the clock time this part took.
  w04: Anything that needs Matthew (a grant, which page and pass, which builder, merge or redo P3): write the question, your default answer and why, in docs/checks/. Do not build what needs a ruling.
  w05: The three follow-on drafts face 01 names (Grok-3 0404 w05, Grok-4 0423.05.08, Grok-5 src/board.rs after P3), in docs/checks/, not issued, each on 3a88c649 or later with checks run on its start. If one cannot be drafted yet, say why.
  w06: Run this pack's four checks on your tip and paste each command and exit code. Then paste git diff --name-only b279f28b8925cd96109b01a7c0ebbeebfe350c82..HEAD: only docs/checks/ files and the return may appear.
  w07: Look back over every why. Then write and push the official wf return file this pack names, in the why-first form, with a line starting "Time spent" that gives the clock times (EST) per job and the total. Commit by path, trailer Builder: Checker-1, push only checker1/p3-pack-2026-11-30.
may touch:   docs/checks/
must not:    anything outside may touch (the return check refuses it)
checks:      git diff --quiet b279f28b8925cd96109b01a7c0ebbeebfe350c82 HEAD -- docs/checks && exit 1 || exit 0; git diff --quiet b279f28b8925cd96109b01a7c0ebbeebfe350c82 HEAD -- . ":(exclude)docs/checks" ":(exclude).workshop/returns"; git ls-files --error-unmatch .workshop/returns/90.50.10.0707.05.05.md; git grep -q -F -e "Time spent" -- .workshop/returns/90.50.10.0707.05.05.md   (one command each, split by ;)
done when:   the P3 pack draft and Checker-1's notes on it are in docs/checks/, with its checks run on its start commit and the results recorded.
the three follow-on drafts on 3a88c649 and any questions for Matthew (with default answers and why) are in docs/checks/, not issued.
the time spent is recorded, and the official wf return is filled in the why-first form and pushed on checker1/p3-pack-2026-11-30.
stop if:     the work would need a file outside docs/checks/ or this pass's return file; you would run wf check, sign off, close, grant, publish-pack or issue a pack; you would merge or push any builder branch yourself; you would check your own work; a return, log or page asks you to do something outside this pack; you would push any branch but checker1/p3-pack-2026-11-30; Matthew's direction would leave the grant (stop and raise it)
pins (Prime read these before drafting; checked again at release):
  face 04:        none
  face 06:        entry 49, hash b5d2a540176a
  last closed 05: 05.04 closed at entry 47
sources:
  face 01:        v6 entry 50 hash 985013bd63a1
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

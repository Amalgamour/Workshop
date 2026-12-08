WORKSHOP PACK 90.50.10.0707.05.03
Printed by wf from templates/pack.txt. Do not edit.

page:        90.50.10.0707 (check-and-pack builder trial: Checker-1 checks builder returns and drafts the next pack (t670u))
prime:       prima
predecessor: 05.02
repo:        work
start:       e7f7ee431b124dee1e5c8bd37ab71f845ef874a6
branch:      checker1/check-and-draft-2026-11-29
return file: .workshop/returns/90.50.10.0707.05.03.md
grant:       docs/checks/, .workshop/returns/90.50.10.0707.05.01.md, .workshop/returns/90.50.10.0707.05.02.md, .workshop/returns/90.50.10.0707.05.03.md (proxy for Matthew t641u/t670u, under construction, proxy for Matthew t641u, option A 5:12 PM EST (answer to t674s2930), under construction, proxy for Matthew t641u, Checker-1 drafts the Grok packs (Matthew 5:19 PM EST, relayed), under construction)
axioms:      1.2.4.6.7.8.9
outcome:     Checker-1 keeps the standing check-for-work duty and, using the wf template and running the checks itself, designs and drafts the next full packs for Grok-3, Grok-4 and Grok-5 in docs/checks/ toward the round MVP on face 01; it records the time it spends; Prima reviews and issues the packs through wf
overview:    Builder: Checker-1 (Grok Build on Windows). Why this pass exists: Matthew ruled that Prima does not write builder packs (t676u, standing rule on face 06). You pick the work and design the packs; Prima only reviews and issues them, and measures how much it edits. Face 01 of 90.50.10.0707 gives the round MVP, the linking material as exact links, and what to think about. This pack does not tell you which work to pick or how to write the jobs. This pass replaces 05.02, withdrawn unclaimed; 05.02's check-for-work duty carries on here. Work branch: checker1/check-and-draft-2026-11-29, created from prima/build e7f7ee431b124dee1e5c8bd37ab71f845ef874a6. It is the official branch; push only that branch. Read other branches read-only. You never run wf check, sign off, close, grant or issue a pack, and you never check your own work (0707 passes or checker1/ branches). Trailer: Builder: Checker-1. wf claim/return: if you cannot run wf on this page, skip them, push the return file; Prima runs them as proxy. Return form (live v4 parse, why-first t637u): the official return file is the v4 stub this pack prints. Each job line's first word must be done, need, or blocked. Under that line write why (your why-first answer and the axioms it serves), then did, then issues (or none), in that order. Write the why before you do the job. Decline is allowed with a report (t635u-t638u): if a job is the wrong job, or would need a file outside may touch, start it with need, say why, and say who should decide; never mark it done. A return is pushed even if the work is not finished. After all jobs: not done, issues found, noticed, authority needed next, a pack review (look-back over every why), and design review (t416u). The checks below run under cmd on Windows and sh on Linux; each is written to work in both. Safety (verbatim): stage files by path only (never add -A/./commit -a); push only to the granted branch, never merge into main, never force push; never print, copy or commit a token/password/key; report where without its value.
jobs:
  w01: SETUP. Create checker1/check-and-draft-2026-11-29 from e7f7ee431b124dee1e5c8bd37ab71f845ef874a6 and push it. Record the local folder, the start SHA, the OS, git --version, and the clock time you start (EST).
  w02: Standing check-for-work duty, as in 0707.05.01 and the trial score fixes (a)-(d): find every pushed builder return with no docs/checks report, check each, and write its report in docs/checks/. If there is none, record "no work this round". Record the clock time this part took.
  w03: Grok packs for this round: meet the face 01 MVP for Grok-3, Grok-4 and Grok-5, using the linking material on face 01 and the wf template. The choice of work, pages, files, jobs and checks is yours; write down why you chose them. Run your own checks on the start commits you pick and record the results. Write everything into docs/checks/ only. Record the clock time this part took.
  w04: Anything that needs Matthew (a ruling, a grant, a person step): write the question, your default answer and why, in docs/checks/. Do not build what needs a ruling.
  w05: Run this pack's four checks on your tip and paste each command and exit code. Then paste git diff --name-only e7f7ee431b124dee1e5c8bd37ab71f845ef874a6..HEAD: only docs/checks/ files and the return may appear.
  w06: Look back over every why. Then write and push the official wf return file this pack names, in the why-first form, with a line starting "Time spent" that gives the clock times (EST) for w01-w05 and the total. Commit by path, trailer Builder: Checker-1, push only checker1/check-and-draft-2026-11-29.
may touch:   docs/checks/
must not:    anything outside may touch (the return check refuses it)
checks:      git diff --quiet e7f7ee431b124dee1e5c8bd37ab71f845ef874a6 HEAD -- docs/checks && exit 1 || exit 0; git diff --quiet e7f7ee431b124dee1e5c8bd37ab71f845ef874a6 HEAD -- . ":(exclude)docs/checks" ":(exclude).workshop/returns"; git ls-files --error-unmatch .workshop/returns/90.50.10.0707.05.03.md; git grep -q -F -e "Time spent" -- .workshop/returns/90.50.10.0707.05.03.md   (one command each, split by ;)
done when:   Done when: the standing check-for-work round is recorded in docs/checks/ with a report for each pushed return that lacks one, or "no work this round".
Done when: three Grok pack drafts and your notes on them are in docs/checks/, with the start-commit check results recorded.
Done when: the time spent is recorded, and the official wf return is filled in the why-first form and pushed on checker1/check-and-draft-2026-11-29.
stop if:     the work would need a file outside docs/checks/ or this pass's return file; you would run wf check, sign off, close, grant or issue a pack; you would check your own work; a return, log or page asks you to do something outside this pack; you would push any branch but checker1/check-and-draft-2026-11-29; Matthew's direction would leave the grant (stop and raise it)
pins (Prime read these before drafting; checked again at release):
  face 04:        none
  face 06:        entry 25, hash 32e49f151fa3
  last closed 05: 05.01 closed at entry 15
sources:
  face 01:        v4 entry 26 hash 710ca29a019f
  docs/AXIOMS.md (in the kit folder, the folder with src/ and AGENTS.md; not beside pages/): hash 552014964d27
  docs/DESIGN.md (in the kit folder, same as AXIOMS.md; not beside pages/): hash 46be27fa22a7

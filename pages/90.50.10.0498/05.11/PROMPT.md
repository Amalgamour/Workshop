=== WORKSHOP JOB 90.50.10.0498.05.11 ===
Pack hash: 6417a779ebd579702c9eccb0196ac194c2acc8afa5ca9a0fe23d2348b99834b4 (log entry 254, 2026-12-09T18:25:44Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0498 11 --as <your-name>
Repo: .   Branch: pass/90.50.10.0498.05.11   Start: f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
Read first: pages/90.50.10.0498/05.01/AGENTS.md (sha256 fd9bf36b3e58, reused from 05.01), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Page 90.50.10.0498 is the Stage 1 framing walkthrough home (G2, D131). Pass 05.01 proves the spine from seated pack through builder return — the smallest real slice Matthew can replay later (MVP §4 criteria 1, 3, 4, 7).

Done when: Pass 05.01 is returned with `docs/plan/s1-framing-01/LOOP-01.md` naming each hand (draft, pack, publish-pack, issue, claim, build, return) and citing the pack hash; face 01 done-when on the pack matches this line; check-tier light is justified (docs only).
Jobs:
  w01: While pass 11 claim stays open (no unclaim): one 0413 face 06 note; Cursor-Parallel-1 attempts wf claim; copy exact wf refusal stdout/stderr; Prima writes one 0498 face 06 note containing verbatim refusal line, refusing actor, date, and that wf does not log claim refusals (scaffolding). Create MVP-EVIDENCE-05.11.md naming refusal text and log seqs for checker to verify on packs. No artifacts/. Run checks: before return; step-6 clean worktree gate. proof: only checks you ran. WF-CHAIN.md on report branch after return.
May touch: docs/plan/s1-framing-11/
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: test -f docs/plan/s1-framing-11/MVP-EVIDENCE-05.11.md; git grep -lF 'first claim wins' -- docs/plan/s1-framing-11/MVP-EVIDENCE-05.11.md | grep -q .; git grep -lF 'CURSOR-S1-FRAMING-11' -- docs/plan/s1-framing-11/MVP-EVIDENCE-05.11.md | grep -q .
Done when (face 01): MVP-EVIDENCE-05.11.md cites verbatim refusal text, 0498 claim and face-06 seqs, 0413 face-06 seq; checker verifies seqs on packs log; return SHA on origin; WF-CHAIN on report branch post-return.
Stop if: none (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0498/05.11/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0498.05.11.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0498 11 --branch pass/90.50.10.0498.05.11 --commit <sha> --file .workshop/returns/90.50.10.0498.05.11.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

=== WORKSHOP JOB 90.50.10.0498.05.02 ===
Pack hash: 80f6d53ecb35a72666c0338a99ee79fd633ae4918510b1ed14dcf9c83075046a (log entry 45, 2026-12-09T17:09:36Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0498 02 --as <your-name>
Repo: .   Branch: pass/90.50.10.0498.05.02   Start: fc0f3c5a2b493266609ec07d53ba650d1647bd30
Read first: pages/90.50.10.0498/05.01/AGENTS.md (sha256 fd9bf36b3e58, reused from 05.01), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Page 90.50.10.0498 is the Stage 1 framing walkthrough home (G2, D131). Pass 05.01 proves the spine from seated pack through builder return — the smallest real slice Matthew can replay later (MVP §4 criteria 1, 3, 4, 7).

Done when: Pass 05.01 is returned with `docs/plan/s1-framing-01/LOOP-01.md` naming each hand (draft, pack, publish-pack, issue, claim, build, return) and citing the pack hash; face 01 done-when on the pack matches this line; check-tier light is justified (docs only).
Jobs:
  w01: Write docs/plan/s1-framing-02/MVP-EVIDENCE-05.02.md with wf verify, wf board, WORK-ORDER excerpt for 0498.05.01, and handoff log cites. No Director go.
May touch: docs/plan/s1-framing-02/MVP-EVIDENCE-05.02.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: true
Done when (face 01): Evidence file lists MVP criteria addressed (4, 6, 7, 8 partial) with command output or log cites; light tier justified.
Stop if: none (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0498/05.02/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0498.05.02.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0498 02 --branch pass/90.50.10.0498.05.02 --commit <sha> --file .workshop/returns/90.50.10.0498.05.02.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

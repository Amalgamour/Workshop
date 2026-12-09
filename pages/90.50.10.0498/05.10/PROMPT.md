=== WORKSHOP JOB 90.50.10.0498.05.10 ===
Pack hash: 9c26cb3d3df5a4602f23918de9a50f4e3c990846efb6e48376d451b516eb8c89 (log entry 203, 2026-12-09T18:18:12Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0498 10 --as <your-name>
Repo: .   Branch: pass/90.50.10.0498.05.10   Start: f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
Read first: pages/90.50.10.0498/05.01/AGENTS.md (sha256 fd9bf36b3e58, reused from 05.01), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Page 90.50.10.0498 is the Stage 1 framing walkthrough home (G2, D131). Pass 05.01 proves the spine from seated pack through builder return — the smallest real slice Matthew can replay later (MVP §4 criteria 1, 3, 4, 7).

Done when: Pass 05.01 is returned with `docs/plan/s1-framing-01/LOOP-01.md` naming each hand (draft, pack, publish-pack, issue, claim, build, return) and citing the pack hash; face 01 done-when on the pack matches this line; check-tier light is justified (docs only).
Jobs:
  w01: Capture refusal text and 0413 parallel log excerpt in artifacts/; MVP-EVIDENCE-05.10.md cites seq ids 190+ on 0498 and the 0413 face step. While face 05 held via open claim, sub-lead advances 0413 one step without opening a new 0413 pass if possible. Attempt second claim on 0498 as a different actor; save wf stdout/stderr to refusal-excerpt.txt. Run all checks: before push; step-6 clean worktree gate before return. proof: only checks you ran. WF-CHAIN.md on report branch after return (not may touch).
May touch: docs/plan/s1-framing-10/
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: test -f docs/plan/s1-framing-10/MVP-EVIDENCE-05.10.md; test -f docs/plan/s1-framing-10/artifacts/refusal-excerpt.txt; test -f docs/plan/s1-framing-10/artifacts/parallel-0413-log-excerpt.txt; git grep -lF 'second claim is refused' -- docs/plan/s1-framing-10/artifacts/refusal-excerpt.txt | grep -q .; git grep -lF 'CURSOR-S1-FRAMING-10 parallel 0413' -- docs/plan/s1-framing-10/artifacts/parallel-0413-log-excerpt.txt | grep -q .; git grep -lF '"seq":' -- docs/plan/s1-framing-10/artifacts/parallel-0413-log-excerpt.txt | grep -q .; git grep -lF '90.50.10.0498' -- labs/stage1-route/ ':!docs/plan/s1-framing-*' | grep -q .; git grep -lF 'CURSOR-S1-FRAMING-10' -- docs/plan/s1-framing-10/MVP-EVIDENCE-05.10.md | grep -q .
Done when (face 01): MVP-EVIDENCE-05.10.md names refusal text, 0498 and 0413 log seq ids, and parallel 0413 lines; live checks pass at return; log binds return SHA; WF-CHAIN on report branch post-return.
Stop if: none (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0498/05.10/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0498.05.10.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0498 10 --branch pass/90.50.10.0498.05.10 --commit <sha> --file .workshop/returns/90.50.10.0498.05.10.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

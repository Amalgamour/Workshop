=== WORKSHOP JOB 90.50.10.0498.05.09 ===
Pack hash: 9479520a2e4cbf577d84108968383ebc33079f29d38a2b61018d0b186b06de19 (log entry 176, 2026-12-09T18:08:29Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0498 09 --as <your-name>
Repo: .   Branch: pass/90.50.10.0498.05.09   Start: f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
Read first: pages/90.50.10.0498/05.01/AGENTS.md (sha256 fd9bf36b3e58, reused from 05.01), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Page 90.50.10.0498 is the Stage 1 framing walkthrough home (G2, D131). Pass 05.01 proves the spine from seated pack through builder return — the smallest real slice Matthew can replay later (MVP §4 criteria 1, 3, 4, 7).

Done when: Pass 05.01 is returned with `docs/plan/s1-framing-01/LOOP-01.md` naming each hand (draft, pack, publish-pack, issue, claim, build, return) and citing the pack hash; face 01 done-when on the pack matches this line; check-tier light is justified (docs only).
Jobs:
  w01: Create docs/plan/s1-framing-09/MVP-EVIDENCE-05.09.md naming three searchable records (path + title) present at return commit and why you chose them; no artifacts/git-grep-full.txt and no wf-session transcript on the pass branch. Run all checks: on the pushed commit before return; if step-5 re-run fails, STOP without return. Push then wf return --commit HEAD; builder wf release. proof: only checks you actually ran. Crit 9 deferred. WF-CHAIN.md is written on the report branch after return (not may touch).
May touch: docs/plan/s1-framing-09/
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: test -f docs/plan/s1-framing-09/MVP-EVIDENCE-05.09.md; git grep -lF '90.50.10.0498' -- labs/stage1-route/ | grep -q .; git grep -lF '90.50.10.0498' -- labs/mvp-plan/ | grep -q .; git grep -lF 'CURSOR-S1-FRAMING-09' -- docs/plan/s1-framing-09/ | grep -q .
Done when (face 01): MVP-EVIDENCE-05.09.md documents three named searchable records and passes live grep checks at return; log binds return SHA on origin; WF-CHAIN on report branch post-return (not sealed on pass).
Stop if: none (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0498/05.09/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0498.05.09.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0498 09 --branch pass/90.50.10.0498.05.09 --commit <sha> --file .workshop/returns/90.50.10.0498.05.09.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

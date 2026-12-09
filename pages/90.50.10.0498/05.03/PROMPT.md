=== WORKSHOP JOB 90.50.10.0498.05.03 ===
Pack hash: 80e6e01748894b2282eaed8c723f59705e98c026e72fdf7c7012cc8743dbd82c (log entry 66, 2026-12-09T17:23:17Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0498 03 --as <your-name>
Repo: .   Branch: pass/90.50.10.0498.05.03   Start: f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
Read first: pages/90.50.10.0498/05.01/AGENTS.md (sha256 fd9bf36b3e58, reused from 05.01), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Page 90.50.10.0498 is the Stage 1 framing walkthrough home (G2, D131). Pass 05.01 proves the spine from seated pack through builder return — the smallest real slice Matthew can replay later (MVP §4 criteria 1, 3, 4, 7).

Done when: Pass 05.01 is returned with `docs/plan/s1-framing-01/LOOP-01.md` naming each hand (draft, pack, publish-pack, issue, claim, build, return) and citing the pack hash; face 01 done-when on the pack matches this line; check-tier light is justified (docs only).
Jobs:
  w01: Under docs/plan/s1-framing-03/: write MVP-EVIDENCE-05.03.md and artifacts/ (seqaddr-validate-0498.txt from `seqaddr validate 90.50.10.0498` before claim; wf-board-snapshots.txt; run-transcript-next-lines.md listing each wf Next: followed; return-refused-excerpt.txt from log after intentional bad return; git-grep-hits.txt; cold-session-0498.md with file:line cites). Submit one intentional bad return (omit design review), then fixed return. No Director go line.
May touch: docs/plan/s1-framing-03/
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: test -f docs/plan/s1-framing-03/MVP-EVIDENCE-05.03.md; test -f docs/plan/s1-framing-03/artifacts/seqaddr-validate-0498.txt; grep -q '"ok": true' docs/plan/s1-framing-03/artifacts/seqaddr-validate-0498.txt; test -f docs/plan/s1-framing-03/artifacts/return-refused-excerpt.txt; grep -q return-refused docs/plan/s1-framing-03/artifacts/return-refused-excerpt.txt
Done when (face 01): MVP-EVIDENCE-05.03.md maps MVP section 4 criteria 1-8 to artifacts; artifacts hold real command output; builder ran seqaddr validate before claim; one return-refused then successful return in log; Next-line transcript included.
Stop if: none (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0498/05.03/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0498.05.03.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0498 03 --branch pass/90.50.10.0498.05.03 --commit <sha> --file .workshop/returns/90.50.10.0498.05.03.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

=== WORKSHOP JOB 90.50.10.0498.05.04 ===
Pack hash: eb6fcd96952fc5a21c599a4b99df0d15a750ed716a1f3931abed42bec1be9c62 (log entry 86, 2026-12-09T17:29:37Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0498 04 --as <your-name>
Repo: .   Branch: pass/90.50.10.0498.05.04   Start: f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
Read first: pages/90.50.10.0498/05.01/AGENTS.md (sha256 fd9bf36b3e58, reused from 05.01), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Page 90.50.10.0498 is the Stage 1 framing walkthrough home (G2, D131). Pass 05.01 proves the spine from seated pack through builder return — the smallest real slice Matthew can replay later (MVP §4 criteria 1, 3, 4, 7).

Done when: Pass 05.01 is returned with `docs/plan/s1-framing-01/LOOP-01.md` naming each hand (draft, pack, publish-pack, issue, claim, build, return) and citing the pack hash; face 01 done-when on the pack matches this line; check-tier light is justified (docs only).
Jobs:
  w01: Create docs/plan/s1-framing-04/ with MVP-EVIDENCE-05.04.md and artifacts/wf-session-transcript.txt (append every builder wf stdout from lockout through release after return); artifacts/git-grep-full.txt (full git grep on pass branch tip, record line count); artifacts/handoff-log-excerpt.txt (jsonl lines for this pass handoffs including builder release); artifacts/cold-session-0498.md (file:line cites at packs@1a6d4cb2 or pass tip). Builder MUST run wf release immediately after successful return. No person/mat/Director wf actors.
May touch: docs/plan/s1-framing-04/
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: test -f docs/plan/s1-framing-04/artifacts/wf-session-transcript.txt; grep -c '^=== \$ wf ' docs/plan/s1-framing-04/artifacts/wf-session-transcript.txt | awk '$1>=8'; test -f docs/plan/s1-framing-04/artifacts/git-grep-full.txt; test $(wc -l < docs/plan/s1-framing-04/artifacts/git-grep-full.txt) -ge 40; test -f docs/plan/s1-framing-04/artifacts/handoff-log-excerpt.txt; grep -q '"kind":"release"' docs/plan/s1-framing-04/artifacts/handoff-log-excerpt.txt
Done when (face 01): MVP-EVIDENCE-05.04.md maps criteria 3,4,7,8 to artifacts; wf-session-transcript.txt is raw stdout (Next: lines verbatim); builder release logged after return; git-grep-full is complete; cold-session cites use commit@path:line.
Stop if: none (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0498/05.04/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0498.05.04.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0498 04 --branch pass/90.50.10.0498.05.04 --commit <sha> --file .workshop/returns/90.50.10.0498.05.04.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

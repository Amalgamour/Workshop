=== WORKSHOP JOB 90.50.10.0498.05.05 ===
Pack hash: ada09faab4be108d36fa2c9bba928684101bc2204197e52e29f9aef1855f516b (log entry 105, 2026-12-09T17:40:24Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0498 05 --as <your-name>
Repo: .   Branch: pass/90.50.10.0498.05.05   Start: f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
Read first: pages/90.50.10.0498/05.01/AGENTS.md (sha256 fd9bf36b3e58, reused from 05.01), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Page 90.50.10.0498 is the Stage 1 framing walkthrough home (G2, D131). Pass 05.01 proves the spine from seated pack through builder return — the smallest real slice Matthew can replay later (MVP §4 criteria 1, 3, 4, 7).

Done when: Pass 05.01 is returned with `docs/plan/s1-framing-01/LOOP-01.md` naming each hand (draft, pack, publish-pack, issue, claim, build, return) and citing the pack hash; face 01 done-when on the pack matches this line; check-tier light is justified (docs only).
Jobs:
  w01: Create docs/plan/s1-framing-05/MVP-EVIDENCE-05.05.md and artifacts/wf-session-transcript.txt (exactly 16 wf blocks, wf binary only, each command follows the prior wf Next: line); artifacts/git-grep-full.txt byte-copy of git grep -nE '90.50.10.0498|stage1-framing|s1-framing-0' docs/plan/s1-framing-05/ at return. Builder wf release immediately after return. No mat/Director actors.
May touch: docs/plan/s1-framing-05/
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: test -f docs/plan/s1-framing-05/artifacts/wf-session-transcript.txt; test $(grep -c '^=== \$ wf ' docs/plan/s1-framing-05/artifacts/wf-session-transcript.txt) -eq 16; test -f docs/plan/s1-framing-05/artifacts/git-grep-full.txt; git grep -nE '90.50.10.0498|stage1-framing|s1-framing-0' docs/plan/s1-framing-05/ | cmp -s - docs/plan/s1-framing-05/artifacts/git-grep-full.txt
Done when (face 01): wf-session-transcript.txt has exactly 16 wf command blocks (wf only) at return commit; git-grep-full.txt byte-identical to live git grep at return.
Stop if: none (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0498/05.05/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0498.05.05.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0498 05 --branch pass/90.50.10.0498.05.05 --commit <sha> --file .workshop/returns/90.50.10.0498.05.05.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

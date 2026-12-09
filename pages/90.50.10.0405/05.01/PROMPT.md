=== WORKSHOP JOB 90.50.10.0405.05.01 ===
Pack hash: deaa1961cd72b4dbd98a4ba1d69272f8d0b8007ccf0c1b4a0abef45fc574e049 (log entry 21, 2026-12-09T18:31:32Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0405 01 --as <your-name>
Repo: .   Branch: pass/90.50.10.0405.05.01   Start: f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
Read first: pages/90.50.10.0405/05.01/AGENTS.md (sha256 127aa1e2136f), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Deliver the Cursor cloud agent setup SOP on page 90.50.10.0405 (MVP section 4 criterion 10 — second-field trial).

Why: Exercise one small non-code job through the same page, faces, passes, and board grammar without growing 0498.

Done when: Pass 05.01 is returned with docs/plan/s1-crit10-0405/CURSOR-CLOUD-AGENT-SETUP-SOP.md, a misfit list in the return file, live pack checks pass at origin SHA, and packs log seqs named in evidence for checker verification.
Jobs:
  w01: Write docs/plan/s1-crit10-0405/CURSOR-CLOUD-AGENT-SETUP-SOP.md (clone, build wf pin f8ae3863, GIT_CONFIG_GLOBAL=/dev/null, packs refspec, stage by path, granted branches only, no force, no merge main, secret scan, stop at return). Write MVP-EVIDENCE-05.01.md naming packs log seqs (draft/pack/issue/claim/return) and board verification command. Return must include misfit list (grammar gaps or none). Run all checks: before push; step-6 gate. proof: only checks you ran.
May touch: docs/plan/s1-crit10-0405/
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: test -f docs/plan/s1-crit10-0405/CURSOR-CLOUD-AGENT-SETUP-SOP.md; test -f docs/plan/s1-crit10-0405/MVP-EVIDENCE-05.01.md; git grep -lF '90.50.10.0405' -- labs/stage1-route/ ':!docs/plan/s1-framing-*' | grep -q .; git grep -lF '## Build wf' -- docs/plan/s1-crit10-0405/CURSOR-CLOUD-AGENT-SETUP-SOP.md | grep -q .; git grep -lF 'CURSOR-S1-CRIT10-01' -- docs/plan/s1-crit10-0405/MVP-EVIDENCE-05.01.md | grep -q .
Done when (face 01): SOP delivered; misfit list in return; live checks pass at return SHA; checker verifies packs log seqs named in MVP-EVIDENCE; WF-CHAIN and board line on report branch post-return.
Stop if: none (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0405/05.01/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0405.05.01.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0405 01 --branch pass/90.50.10.0405.05.01 --commit <sha> --file .workshop/returns/90.50.10.0405.05.01.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===

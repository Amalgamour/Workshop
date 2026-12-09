# Sub-lead wf test run log — CURSOR-WF-SUBLEAD-TEST-01

Scratch: `/tmp/wf-sublead-test` (packs branch, never pushed). WF: target-sublead/release/wf.

## Loop 1

Start (CST): 2026-12-09 10:38:44 CST

End (CST): 2026-12-09 10:42:06 CST

Steps: 90/90 expected exit codes matched.


### setup-door (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf init-page 90.50.10.0400 --title door --person mat --prime Prima --grant src/ --grant-ref t0 --system --system-ref tdoor --as mat
page 90.50.10.0400 started. Next: Prime writes 01 and 04 goals.
exit:0
```

### setup-work (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf init-page 90.50.10.0401 --title sublead-test --person mat --prime Prima --grant src/ --grant-ref t1 --as mat
page 90.50.10.0401 started. Next: Prime writes 01 and 04 goals.
exit:0
```

### setup-blank (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf init-page 90.50.10.0402 --title blank --person mat --prime Prima --grant src/ --grant-ref tb --as mat
page 90.50.10.0402 started. Next: Prime writes 01 and 04 goals.
exit:0
```

### verify-door (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf verify 90.50.10.0400 --fix
reprinted from the log: 00.md
exit:0
```

### lock-goals (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 04 --reason scope --as Prima
locked face 04. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### face04 (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf face-write 90.50.10.0401 04 --section goals --text sublead test --as Prima

exit:0
```

### rel-goals (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as Prima
released face 04. The page has no holder.
exit:0
```

### lock-01 (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 01 --reason scope --as Prima
locked face 01. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### face01 (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf face-write 90.50.10.0401 01 --text Goal: sub-lead wf trial.
Done when: checks pass. --as Prima

exit:0
```

### face06 (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf face-write 90.50.10.0401 06 --text read 04 --as Prima

exit:0
```

### rel-01 (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as Prima
released face 01. The page has no holder.
exit:0
```

### verify-door2 (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf verify 90.50.10.0400 --fix
ok: log chain holds (1 entries, head 922978ec90c0); every view matches the log
exit:0
```

### lock-set (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 04 --reason set --as Prima
locked face 04. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### assign-set (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf assign-set 90.50.10.0400 --sub-lead SubLead --pages 90.50.10.0401 --blanks 90.50.10.0402 --blank-paths src/ --ref tset --as Prima
page-set on 90.50.10.0400 names sub-lead SubLead for 1 page(s).
exit:0
```

### rel-set (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as Prima
released face 04. The page has no holder.
exit:0
```

### verify-door3 (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf verify 90.50.10.0400 --fix
ok: log chain holds (2 entries, head b9e8581ace97); every view matches the log
exit:0
```

### grant-docs (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf grant 90.50.10.0401 --paths docs/ --ref tdocs --as mat

exit:0
```

### grant-tests (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf grant 90.50.10.0401 --paths tests/ --ref ttests --as mat

exit:0
```

## Item A pass 05.01

### a1-note (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 04 --reason note --as Prima
locked face 04. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### a1-note-w (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf face-write 90.50.10.0401 06 --text item A (Prima proxy note) --as Prima

exit:0
```

### a1-note-r (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as Prima
released face 04. The page has no holder.
exit:0
```

### a1-session (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 05 --reason issue-a --session issue --as SubLead
locked issue session on face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### a1-draft (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf draft 90.50.10.0401 --file /tmp/wf-sublead-pack-a.txt --as SubLead
drafted 05.01. Next: wf pack 90.50.10.0401 1 --as SubLead
exit:0
```

### a1-pack (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf pack 90.50.10.0401 1 --as SubLead
=== WORKSHOP JOB 90.50.10.0401.05.01 ===
Pack hash: 4768270dd9561dbdfb89a4c45888fbd1e3e1c75eac5d6b14fb1fef6da3623db4 (log entry 18, 2026-12-09T16:41:33Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0401 01 --as <your-name>
Repo: .   Branch: pass/90.50.10.0401.05.01   Start: f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
Read first: pages/90.50.10.0401/05.01/AGENTS.md (sha256 cc98a1769174), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: sub-lead wf trial.
Done when: checks pass.
Jobs:
  w01: fix docs/plan/cursor-wf-build/REVIEW.md removed-asserts text
May touch: docs/plan/cursor-wf-build/REVIEW.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: true
Done when (face 01): item A docs consistent
Stop if: none (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0401/05.01/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0401.05.01.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0401 01 --branch pass/90.50.10.0401.05.01 --commit <sha> --file .workshop/returns/90.50.10.0401.05.01.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
exit:0
```

### a1-issue (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf issue 90.50.10.0401 1 --as SubLead
issued 05.01. Next: a builder runs wf claim 90.50.10.0401 1 --as <name>
exit:0
```

### a1-bprompt (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf builder-prompt 90.50.10.0401 1
=== WORKSHOP JOB 90.50.10.0401.05.01 ===
Pack hash: 4768270dd9561dbdfb89a4c45888fbd1e3e1c75eac5d6b14fb1fef6da3623db4 (log entry 18, 2026-12-09T16:41:33Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0401 01 --as <your-name>
Repo: .   Branch: pass/90.50.10.0401.05.01   Start: f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
Read first: pages/90.50.10.0401/05.01/AGENTS.md (sha256 cc98a1769174), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: sub-lead wf trial.
Done when: checks pass.
Jobs:
  w01: fix docs/plan/cursor-wf-build/REVIEW.md removed-asserts text
May touch: docs/plan/cursor-wf-build/REVIEW.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: true
Done when (face 01): item A docs consistent
Stop if: none (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0401/05.01/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0401.05.01.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0401 01 --branch pass/90.50.10.0401.05.01 --commit <sha> --file .workshop/returns/90.50.10.0401.05.01.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
exit:0
```

### a1-publish (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf publish-pack 90.50.10.0401 1 --as SubLead
published 90.50.10.0401.05.01 to packs (0232b0e)
exit:0
```

### a1-sess-end (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --session issue --as SubLead
released the issue session. The page has no holder.
exit:0
```

### Item A refusal drills

### a1-ref-claim-lock (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 05 --reason drill --as SubLead
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### a1-ref-claim (expected exit 1, actual 1)
```
$ /agent/repos/Workshop/target-sublead/release/wf claim 90.50.10.0401 1 --as SubLead
wf: refused: a page-set sub-lead may not claim; workers build inside the set
exit:1
```

### a1-ref-claim-r (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as SubLead
released face 05. The page has no holder.
exit:0
```

### a1-ref-check-lock (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 05 --reason drill2 --as SubLead
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### a1-ref-check (expected exit 1, actual 1)
```
$ /agent/repos/Workshop/target-sublead/release/wf check 90.50.10.0401 1 --as SubLead
wf: refused: 05.01 is at 'pack', this needs return or review
exit:1
```

### a1-ref-check-r (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as SubLead
released face 05. The page has no holder.
exit:0
```

### a1-claim-lock (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 05 --reason work --as Builder-1
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### a1-claim (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf claim 90.50.10.0401 1 --as Builder-1
claimed 05.01. Read pages/90.50.10.0401/05.01/PROMPT.md and pages/90.50.10.0401/05.01/AGENTS.md
exit:0
```

### a1-return (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf return 90.50.10.0401 1 --branch pass/90.50.10.0401.05.01 --commit 992a42216dfc1a9ba745fa4269cd7d2851c80062 --file .workshop/returns/90.50.10.0401.05.01.md --as Builder-1
return filed on 05.01. Next: a checker runs wf check 90.50.10.0401 1 --as <checker>
exit:0
```

### a1-build-rel (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as Builder-1
released face 05. The page has no holder.
exit:0
```

### a1-check-lock (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 05 --reason check --as Checker-1
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### a1-check (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf check 90.50.10.0401 1 --as Checker-1
check 05.01: pass
  check ok: true
  frame ok: changed A .workshop/returns/90.50.10.0401.05.01.md, M docs/plan/cursor-wf-build/REVIEW.md
  job w01: done why: align removed-asserts text with checker count did: fixed four-line wording in REVIEW.md issues: none
  done when (01): item A docs consistent -> checks ok; the checker judges the rest
exit:0
```

### a1-check-rel (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as Checker-1
released face 05. The page has no holder.
exit:0
```

### a1-sign-lock (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 05 --reason sign --as Prima
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### a1-signoff (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf signoff 90.50.10.0401 1 --outcome passed --as Prima
signed off 05.01 passed. Next: wf close 90.50.10.0401 1
exit:0
```

### a1-sign-rel (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as Prima
released face 05. The page has no holder.
exit:0
```

### a1-close-lock (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 05 --reason close --as Prima
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### a1-close (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf close 90.50.10.0401 1 --as Prima
close record 90.50.10.0401.05.01
pack:       4768270dd9561dbdfb89a4c45888fbd1e3e1c75eac5d6b14fb1fef6da3623db4
return:     b52286de068718ab4a5e6ec5308e22efd3b91e7cf3e7d38f1b38e169e43f9570
commit:     992a42216dfc1a9ba745fa4269cd7d2851c80062 on pass/90.50.10.0401.05.01 (not merged by wf v0)
check:      by Checker-1: pass (true ok)
signed off: Prima, face 00 prime at entry 33
outcome:    passed
cards:      w01 accepted
note:       none
git: A .workshop/returns/90.50.10.0401.05.01.md, M docs/plan/cursor-wf-build/REVIEW.md
exit:0
```

### a1-close-rel (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as Prima
released face 05. The page has no holder.
exit:0
```

## Item B pass 05.02

### b2-note (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 04 --reason note2 --as Prima
locked face 04. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### b2-note-w (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf face-write 90.50.10.0401 06 --text item B after 05.01 --as Prima

exit:0
```

### b2-note-r (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as Prima
released face 04. The page has no holder.
exit:0
```

### b2-session (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 05 --reason issue-b --session issue --as SubLead
locked issue session on face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### b2-draft (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf draft 90.50.10.0401 --file /tmp/wf-sublead-pack-b.txt --as SubLead
drafted 05.02. Next: wf pack 90.50.10.0401 2 --as SubLead
exit:0
```

### b2-pack (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf pack 90.50.10.0401 2 --as SubLead
=== WORKSHOP JOB 90.50.10.0401.05.02 ===
Pack hash: 96bc5b394c0f8b83063262ec93c750512a2cd2cbbcd4baa8caff6f03643cea99 (log entry 43, 2026-12-09T16:41:34Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0401 02 --as <your-name>
Repo: .   Branch: pass/90.50.10.0401.05.02   Start: f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
Read first: pages/90.50.10.0401/05.01/AGENTS.md (sha256 cc98a1769174, reused from 05.01), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: sub-lead wf trial.
Done when: checks pass.
Jobs:
  w01: add sublead_issue_outside_set_refused integration test
May touch: tests/page_set.rs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: bash -lc 'cd /agent/repos/Workshop && o=$(CARGO_TARGET_DIR=target-sublead cargo test --test page_set sublead_issue_outside_set_refused -- --exact 2>&1) && echo "$o" && echo "$o" | grep -qE "test result: ok\. 1 passed"'
Done when (face 01): item B test green
Stop if: none (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0401/05.02/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0401.05.02.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0401 02 --branch pass/90.50.10.0401.05.02 --commit <sha> --file .workshop/returns/90.50.10.0401.05.02.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
exit:0
```

### b2-issue (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf issue 90.50.10.0401 2 --as SubLead
issued 05.02. Next: a builder runs wf claim 90.50.10.0401 2 --as <name>
exit:0
```

### b2-bprompt (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf builder-prompt 90.50.10.0401 2
=== WORKSHOP JOB 90.50.10.0401.05.02 ===
Pack hash: 96bc5b394c0f8b83063262ec93c750512a2cd2cbbcd4baa8caff6f03643cea99 (log entry 43, 2026-12-09T16:41:34Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0401 02 --as <your-name>
Repo: .   Branch: pass/90.50.10.0401.05.02   Start: f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
Read first: pages/90.50.10.0401/05.01/AGENTS.md (sha256 cc98a1769174, reused from 05.01), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: sub-lead wf trial.
Done when: checks pass.
Jobs:
  w01: add sublead_issue_outside_set_refused integration test
May touch: tests/page_set.rs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: bash -lc 'cd /agent/repos/Workshop && o=$(CARGO_TARGET_DIR=target-sublead cargo test --test page_set sublead_issue_outside_set_refused -- --exact 2>&1) && echo "$o" && echo "$o" | grep -qE "test result: ok\. 1 passed"'
Done when (face 01): item B test green
Stop if: none (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0401/05.02/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0401.05.02.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0401 02 --branch pass/90.50.10.0401.05.02 --commit <sha> --file .workshop/returns/90.50.10.0401.05.02.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
exit:0
```

### b2-publish (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf publish-pack 90.50.10.0401 2 --as SubLead
published 90.50.10.0401.05.02 to packs (9c17dd5)
exit:0
```

### b2-sess-end (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --session issue --as SubLead
released the issue session. The page has no holder.
exit:0
```

### b2-ref-light-lock (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 05 --reason light --as Checker-1
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### b2-ref-light (expected exit 1, actual 1)
```
$ /agent/repos/Workshop/target-sublead/release/wf check 90.50.10.0401 2 --as Checker-1
wf: refused: 05.02 is at 'pack', this needs return or review
exit:1
```

### b2-ref-light-r (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as Checker-1
released face 05. The page has no holder.
exit:0
```

### b2-claim-lock (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 05 --reason work --as Builder-1
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### b2-claim (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf claim 90.50.10.0401 2 --as Builder-1
claimed 05.02. Read pages/90.50.10.0401/05.02/PROMPT.md and pages/90.50.10.0401/05.01/AGENTS.md
exit:0
```

### b2-return (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf return 90.50.10.0401 2 --branch pass/90.50.10.0401.05.02 --commit 6c3e720d6feb9342ff8261ae37d6c6420519ad51 --file .workshop/returns/90.50.10.0401.05.02.md --as Builder-1
return filed on 05.02. Next: a checker runs wf check 90.50.10.0401 2 --as <checker>
exit:0
```

### b2-build-rel (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as Builder-1
released face 05. The page has no holder.
exit:0
```

### b2-check-lock (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 05 --reason check --as Checker-1
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### b2-check (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf check 90.50.10.0401 2 --as Checker-1
check 05.02: pass
  check ok: bash -lc 'cd /agent/repos/Workshop && o=$(CARGO_TARGET_DIR=target-sublead cargo test --test page_set sublead_issue_outside_set_refused -- --exact 2>&1) && echo "$o" && echo "$o" | grep -qE "test result: ok\. 1 passed"'
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.01s
         Running tests/page_set.rs (target-sublead/debug/build/wf/dd33217dc32d216c/out/page_set-dd33217dc32d216c)
    
    running 1 test
    test sublead_issue_outside_set_refused ... ok
    
    test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 14 filtered out; finished in 0.14s
  frame ok: changed A .workshop/returns/90.50.10.0401.05.02.md, M tests/page_set.rs
  job w01: done why: D153 sub-lead must not issue outside set did: added sublead_issue_outside_set_refused issues: none
  done when (01): item B test green -> checks ok; the checker judges the rest
exit:0
```

### b2-check-rel (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as Checker-1
released face 05. The page has no holder.
exit:0
```

### b2-sign-lock (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 05 --reason sign --as Prima
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### b2-signoff (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf signoff 90.50.10.0401 2 --outcome passed --as Prima
signed off 05.02 passed. Next: wf close 90.50.10.0401 2
exit:0
```

### b2-sign-rel (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as Prima
released face 05. The page has no holder.
exit:0
```

### b2-close-lock (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 05 --reason close --as Prima
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### b2-close (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf close 90.50.10.0401 2 --as Prima
close record 90.50.10.0401.05.02
pack:       96bc5b394c0f8b83063262ec93c750512a2cd2cbbcd4baa8caff6f03643cea99
return:     cccaabf3f975dca5f136635f7c2cb15d500f284096610035e1dfb689f7729282
commit:     6c3e720d6feb9342ff8261ae37d6c6420519ad51 on pass/90.50.10.0401.05.02 (not merged by wf v0)
check:      by Checker-1: pass (bash -lc 'cd /agent/repos/Workshop && o=$(CARGO_TARGET_DIR=target-sublead cargo test --test page_set sublead_issue_outside_set_refused -- --exact 2>&1) && echo "$o" && echo "$o" | grep -qE "test result: ok\. 1 passed"' ok)
signed off: Prima, face 00 prime at entry 56
outcome:    passed
cards:      w01 accepted
note:       none
git: A .workshop/returns/90.50.10.0401.05.02.md, M tests/page_set.rs
exit:0
```

### b2-close-rel (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as Prima
released face 05. The page has no holder.
exit:0
```

## Extra refusal drills (pass 05.03)

### d-note (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 04 --reason drill3 --as Prima
locked face 04. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### d-note-w (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf face-write 90.50.10.0401 06 --text drills pass3 --as Prima

exit:0
```

### d-note-r (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as Prima
released face 04. The page has no holder.
exit:0
```

### d-sess (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 05 --reason issue-d --session issue --as SubLead
locked issue session on face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### d-draft (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf draft 90.50.10.0401 --file /tmp/wf-sublead-pack-a.txt --as SubLead
drafted 05.03. Next: wf pack 90.50.10.0401 3 --as SubLead
exit:0
```

### d-pack (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf pack 90.50.10.0401 3 --as SubLead
=== WORKSHOP JOB 90.50.10.0401.05.03 ===
Pack hash: eed3d7352a9be35224caece78631b70ed506400d590d18425757352871ceb819 (log entry 66, 2026-12-09T16:41:47Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0401 03 --as <your-name>
Repo: .   Branch: pass/90.50.10.0401.05.03   Start: f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
Read first: pages/90.50.10.0401/05.01/AGENTS.md (sha256 cc98a1769174, reused from 05.01), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: sub-lead wf trial.
Done when: checks pass.
Jobs:
  w01: fix docs/plan/cursor-wf-build/REVIEW.md removed-asserts text
May touch: docs/plan/cursor-wf-build/REVIEW.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: true
Done when (face 01): item A docs consistent
Stop if: none (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0401/05.03/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0401.05.03.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0401 03 --branch pass/90.50.10.0401.05.03 --commit <sha> --file .workshop/returns/90.50.10.0401.05.03.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
exit:0
```

### d-issue (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf issue 90.50.10.0401 3 --as SubLead
issued 05.03. Next: a builder runs wf claim 90.50.10.0401 3 --as <name>
exit:0
```

### d-sess-r (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --session issue --as SubLead
released the issue session. The page has no holder.
exit:0
```

### d-pub (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf publish-pack 90.50.10.0401 3 --as SubLead
published 90.50.10.0401.05.03 to packs (cd227d9)
exit:0
```

### d-claim-b (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 05 --reason work --as Builder-1
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### d-claim (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf claim 90.50.10.0401 3 --as Builder-1
claimed 05.03. Read pages/90.50.10.0401/05.03/PROMPT.md and pages/90.50.10.0401/05.01/AGENTS.md
exit:0
```

### d-unclaim-sub (expected exit 1, actual 1)
```
$ /agent/repos/Workshop/target-sublead/release/wf unclaim 90.50.10.0401 3 --why stuck (t1) --as SubLead
wf: refused: only the prime (Prima) may do this, not SubLead
exit:1
```

### d-claim-rel (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as Builder-1
released face 05. The page has no holder.
exit:0
```

### d-unclaim-lock (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf lockout 90.50.10.0401 05 --reason unclaim --as Prima
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0
```

### d-unclaim-nowhy (expected exit 1, actual 1)
```
$ /agent/repos/Workshop/target-sublead/release/wf unclaim 90.50.10.0401 3 --as Prima
wf: missing --why
exit:1
```

### d-unclaim-ok (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf unclaim 90.50.10.0401 3 --why Prima proxy clears stuck claim (t1) --as Prima
unclaimed 05.03. Another builder may claim after issue.
exit:0
```

### d-unclaim-rel (expected exit 0, actual 0)
```
$ /agent/repos/Workshop/target-sublead/release/wf release 90.50.10.0401 --as Prima
released face 05. The page has no holder.
exit:0
```

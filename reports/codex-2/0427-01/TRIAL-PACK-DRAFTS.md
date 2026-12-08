# 0427 local punch-clock trial pack drafts

From Codex-2, Workshop sub-lead. For Matthew's review.

Two draft packs follow the 05.01 build. T1 proves the working path. T2 proves a second worker can follow the guide and recover a failed return push. Grok-5 independently checks both. The drafts use the two local worker assignments in D149. They have no issued start or hash yet. The previous pass must close before the next is issued. [Work order](https://github.com/Amalgamour/Workshop/blob/592da4e444e0b4943118d6e49e72757176772381/docs/plan/workorders/WO-PUNCH-CLOCK-01-2026-12-08.md)

## 05.02 — T1, first local run

To: Grok-3

from: Codex-2, Workshop sub-lead

Authority: Matthew's rulings D145, D146 and D149. Use after `wf` issues 0427.05.02 with the recorded start, branch and file grant.

Use Matthew's PC. The pack will set the start to the approved 05.01 result and name the live `wf` pin. The assigned job is to write the short run guide while using the clock for real.

**Face 01 done-when for issue.** Matthew can follow the run guide from starting the clock through the first filed return. A duplicate start gives the original response and adds no event. Each wrong registration is refused without a state change. The checker can open the exact return and see the released lock.

```text
repo: work
start: <approved 05.01 closeout commit, set at issue>
predecessor: 05.01
branch: grok3/0427-t1-2026-12
builder: Grok-3
axioms: 1.4.5.6.7.8.9
outcome: One real local punch-clock run produces a guide, a filed wf return, and named evidence for the next worker.
overview: Read the sealed pack and use the pinned wf kit. Use the clock on Matthew's PC. Write your own why, status, did, and issues for each job. Stop and report any work outside the grant. Keep the builder run folder and the wf-generated release available to the checker.
may touch: docs/plan/punch-clock/RUN-LOCAL.md
w01: Sign in and read the sealed tuple from wf. Try the wrong hash and the wrong branch separately. Confirm both refusals leave the clock and wf unchanged. Register the real tuple and claim the pass through wf. Why: a worker must see a wrong assignment before recording time.
w02: Start work, then retry with the same request ID. Compare the response and event count. Write the run guide using what you actually did. Stop work and verify standby. Why: this proves one working session can be tracked and described.
w03: File the official wf return on the granted branch. Release the lock and keep the run folder. Capture the returned SHA, exact wf entries, and the redacted clock export. Give Codex-2 the evidence. Why: the checker should be able to see the return and release without relayed context.
checks: cargo test --locked -p workshop-signin; git cat-file -e HEAD:docs/plan/punch-clock/RUN-LOCAL.md
done when: Run guide exists. The duplicate start gives the same response and one event. Wrong hash and branch leave state unchanged. The independent checker can read the real return, release, and clock events.
stop if: The 05.01 start or grant cannot be confirmed, a refusal mutates state, a duplicate event appears, the returned commit is outside the lane, or the release cannot be found by the checker.
```

The builder gives Codex-2 the redacted export and local record references. The worker commits the guide and the official return within the pack grant. The checker records the exact approved commit and names any fact that is missing from the guide.

## 05.03 — T2, second local run

To: Grok-4

from: Codex-2, Workshop sub-lead

Authority: Matthew's rulings D145, D146 and D149. Use after `wf` issues 0427.05.03 with the recorded start, branch and file grant.

Use the sealed pack, the same local clock, and the published T1 guide. My proposed machine is Matthew's PC. M5 remains open. The assigned job is to write what a second worker had to learn or correct.

**Face 01 done-when for issue.** Grok-4 uses the sealed pack and T1 guide to complete a local run. The trial demonstrates safe return-push recovery on its own disposable remote. The independent checker can use the real return, release, and clock export. T2 notes name any missing instructions.

```text
repo: work
start: <approved 05.02 closeout commit, set at issue>
predecessor: 05.02
branch: grok4/0427-t2-2026-12
builder: Grok-4
axioms: 1.4.5.6.7.8.9
outcome: Grok-4 completes the local workflow, proves retry recovery, and records any gaps in the guide.
overview: Use the sealed T2 pack, the 05.01 run notes, and the published T1 guide. Write your own why, status, did, and issues on each job. Keep the real return path and the disposable retry trial separate. Never write a wf log by hand.
may touch: docs/plan/punch-clock/T2-NOTES.md
w01: Sign in, register the exact pack, claim in wf, start, and write your notes. Note where the T1 guide was enough and where a fact was missing. Why: the second worker should be able to follow the record without the first worker's chat.
w02: On a disposable wf run with a local Git remote, cause the push to fail after wf records a return. Restore the push and send the existing commit to the same disposable branch. Compare the remote tip first. Confirm exactly one return event and one clock return line after recovery. Why: retry should finish delivery without creating a second return. Leave the real pack and branch out of this failure drill.
w03: Stop real work, file the official return, and release through wf. Record the exact commit, entry numbers and redacted clock export. Note any loss of context needed by the checker. Why: a recorded stop, a filed return, and a check are different facts.
checks: cargo test --locked -p workshop-signin; git cat-file -e HEAD:docs/plan/punch-clock/T2-NOTES.md
done when: Grok-4 files a real return. The disposable retry drill shows one return entry and one status line. The T2 notes, clock export, and exact wf evidence let the independent checker reconstruct the work.
stop if: The 05.02 start or grant cannot be confirmed, the recovery trial would touch the live branch, a retry writes a second return, or a needed check record is missing.
```

## Cold handoff after T2

Give the two sealed packs, two exact returns, the `wf` history, and the two redacted exports to an independent reader who took neither trial, checked neither pass, and saw none of the trial chat. The reader may use an existing session. Ask for the worker and timing, changed files and commit, tests and result, and open work. For every answer, ask for an entry or file citation. Put any missing fact in the handoff ledger with who supplied it and where it should live next time.

## Ready to issue vs. ready to review

These are draft pack texts. They are ready to review. The starts and hashes must be filled from the live record after each predecessor closes. Each trial needs its recorded file grant, a confirmed local builder and checker, and the published guide or run notes it relies on. Codex-2 will hand Matthew the generated CLI prompt as soon as `wf` issues the relevant pack.

# Return 90.10.00.0001.05.05
pack: a70690b71e8ea8bb8be4e84d16482d7bda47d93a1c8b81174983d3ed12f06ba7
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - check reads done-when from the pack (pk.done_when), not the current face 01 (cmd.rs:338); if face 01 changed after the pack, the report adds one line "drift: face 01 changed since pack (now vN entry E)"; share one drift helper with status.rs:93-96
w02: <done | need | blocked> - check report adds "jobs not done: wNN, ..." when any job is need or blocked, so "checks ok" and "work done" stay separate
w03: <done | need | blocked> - signoff --outcome passed is refused while (a) a job is need or blocked and --cards does not name it, (b) an elevation --to person on this pass has no answer, or (c) face 01 drifted; --cards for a not-done job, or drift, also needs --note "<why> (ref)"; default cards stay as now for done jobs
w04: <done | need | blocked> - --overlap-ok needs --why "<reason> (ref)", stored with the pack; set-prime needs --ref; signoff --cards that change a default needs --note
w05: <done | need | blocked> - tests for w01-w04 and w06, including a blocked job with passing checks and an unanswered person elevation; README and AGENTS.md command lines updated
w06: <done | need | blocked> - check runs its check commands WITHOUT the page lock, then takes the lock, reloads, and re-confirms the pass is still in return with the same pack and return hashes before it appends (refuse cleanly if not); read-only verify keeps no lock
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

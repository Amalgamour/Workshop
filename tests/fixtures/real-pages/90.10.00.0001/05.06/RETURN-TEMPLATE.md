# Return 90.10.00.0001.05.06
pack: 7e840049aa2f6d56d7b54ba72e91d75183e60ef0fd74c59fcfe16f853d4dae8d
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - one helper decides a valid "<why> (ref)": the why and the ref must both have non-blank text after trimming; use it for --why, --note where required, and set-prime --ref (refuse blank or spaces)
w02: <done | need | blocked> - answer --text must have non-blank text after trimming; a blank answer does not count as an answer
w03: <done | need | blocked> - close re-runs the signoff refusals (unfinished jobs not named, unanswered person question on this pass, face 01 drift without a note) when the outcome is passed, so a question raised after signoff stops the close
w04: <done | need | blocked> - check builds its report (including the drift line) after it takes the lock and reloads, so the filed check shows drift that happened during the check
w05: <done | need | blocked> - replace the weak w06 lock test with one that fails on fbd8fd1: during a check whose command sleeps 2s, assert no .wf-lock exists and a writer finishes in well under 1s; tests for w01-w04
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

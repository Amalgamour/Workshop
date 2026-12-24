# Return 90.10.00.0001.05.03
pack: 9da75b3eae9697ed2506a7f24a3d4e4d6c408b6971064a9d374e427c361363e1
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - done_when_lines finds "done when:" anywhere in a line (case-insensitive) and takes the text from there to the end of that line; test with this page's real one-line face 01 text
w02: <done | need | blocked> - pack warns on stderr when face 01 has no done-when (still packs); test it
w03: <done | need | blocked> - AGENTS.md and README: the wf you run must be a pinned build of the last merged commit kept apart from where builders build; builders set their own CARGO_TARGET_DIR and never build into the pinned copy; README setup shows the two-step (build once, copy binary)
w04: <done | need | blocked> - check stores at most the last 40 lines of each check command's output in the log entry (note how many lines were cut); test it
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

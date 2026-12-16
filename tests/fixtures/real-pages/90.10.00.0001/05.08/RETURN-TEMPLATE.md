# Return 90.10.00.0001.05.08
pack: b51b1d4a7fbe2365bb095a884d7743305f5a4293e4b80dfd7ff9039e4a219c91
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - log::read refuses a non-empty log that does not end in a newline, naming it like a torn line ("last line has no newline: entry N; nothing was changed"); every command refuses, verify --fix included; no repair
w02: <done | need | blocked> - log::append writes the JSON line and its newline in one write call, then syncs the file; when append creates log.jsonl it also syncs the page folder
w03: <done | need | blocked> - a view path that is a symlink counts as changed (verify reports it); verify --fix and every reprint replace the symlink with a regular file and never write through it
w04: <done | need | blocked> - git::changed uses -z with --name-status --no-renames and splits on NUL, so names with spaces, tabs, newlines or non-ASCII are exact; tests run with core.quotepath=true
w05: <done | need | blocked> - tests for w01-w04, each shown to fail on d9de6cf
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

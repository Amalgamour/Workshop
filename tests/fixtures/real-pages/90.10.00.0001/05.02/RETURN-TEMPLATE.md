# Return 90.10.00.0001.05.02
pack: c6f5d5096428f78f09c5e2fc88a9bcbd6da463ea25827f85a7ce0704983636fd
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - printed job and AGENTS.md: say "commit on your pass branch, created from the start commit; push only where your setup says"; say the return file under .workshop/returns/ is always allowed and must be listed in changed; say hashes are sha256 (12-char prefix); say pass numbers may be written 1 or 01
w02: <done | need | blocked> - AGENTS.md fixes: remove or explain the "cold set 1.7.8" line; fix empty "Axioms named by this pack:" (name the axioms or drop the line); tell the checker to read the return file and the diff and where "done when" lives; carry the face 01 done-when lines into the pack and printed job
w03: <done | need | blocked> - define open tails once in code and docs (pack, open/claimed, return, review all hold files); --overlap-ok refuses a pass that is not open; help text in main.rs and the README table list --overlap-ok, check --note/--fail
w04: <done | need | blocked> - wf check --dry-run runs the checks and prints full output, writes nothing; check output keeps the full test summary (not only the last line)
w05: <done | need | blocked> - pin text prints 05.01 not 05.1; stale-pin refusal says to write a new 06 note and redraft
w06: <done | need | blocked> - tests for w03, w04, w05
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

# Return 90.30.00.0001.05.01
pack: 9e63fc487814efc9646634ddb05276bca20d3d586b91293df9cf170e2a442d26
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - add `wf halt <page> --note T` (prime or person) and `wf resume <page> --note T` (prime or person); both are log entries with a non-blank note and a (ref); halt is refused while a pass is open (pack, open, return or review)
w02: <done | need | blocked> - on a halted page, status NOW shows "halted" with who, when and the note, and next says who can resume; draft, pack and claim are refused with a message that says the page is halted and how to resume; observe does not report a stall on a halted page
w03: <done | need | blocked> - wf draft is refused while any earlier pass is drafted, packed, open, returned or in review and not yet closed, with a message naming that pass and the next step for it (today draft is accepted and the pack is later refused as a stale pin)
w04: <done | need | blocked> - tests for each that run the wf binary on a temp page (no reading of source text); each fails on 8eb1fdb for the expected reason; README command table and AGENTS.md get the two commands in one line each
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

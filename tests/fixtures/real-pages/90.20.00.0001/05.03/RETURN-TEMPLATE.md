# Return 90.20.00.0001.05.03
pack: 6638ad299bd0c29dfb2f6c250a865c3ae521adc6cbdc93893d3285af301c407a
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - same writer + same delivery id + different content is refused (409) and the answer names the first write's fingerprint (a hash of the first proposal's content) and its book; nothing new is booked; identical content still replays the original answer (+0); a test for each, before and after a restart
w02: <done | need | blocked> - Tester 05.02 follow-up 1: when the same writer and id are in two different books, the rebuild keeps the entry written first (by commit order the compute can prove from what is on disk, e.g. timestamp then book order, named in BUILD-LOG), not the lowest book id; the first write's resend gets its original 200 after restart; a test that fails on 800ea5e
w03: <done | need | blocked> - decide and record as draft choices in BUILD-LOG ("draft choice, not a ruling; awaits Matthew's K4 ruling", marked 7): (a) a proposal with an id on some ops and none on others; (b) whether a refused (non-200) answer is remembered for its id or the id stays free; add a test that pins each choice
w04: <done | need | blocked> - rebuild queue_id after restart from .queue (store.rs keeps every record there) if it needs no new file and no format change; else name why in BUILD-LOG; findings may stay [] if they cannot be rebuilt, named in BUILD-LOG
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

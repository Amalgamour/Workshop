# Return 90.20.00.0001.05.02
pack: 48c585e21987b1c0b8eb62b0e2e34f054770befd248d7b553af97d3610652cee
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - at start-up, rebuild the (writer, delivery id) index from the book log (the receipt is the id on the booked entry, written with the edit); the first entry wins if a book already holds duplicates from before; the replayed answer after restart must match the original answer's book, status and entries (any field that cannot be rebuilt is named in BUILD-LOG, marked 7)
w02: <done | need | blocked> - lost-reply test: commit a write with an id, drop the reply, restart the compute on the same write dir, resend: the book has one edit and the retry returns the original result; also a restart test where the book holds two lines with the same writer and id (first wins); each new test fails on f3ed48d because a second edit is booked
w03: <done | need | blocked> - auth first: a resend with a known id but a missing or wrong token gets the auth refusal, not the replay; another writer's same id is not a replay; a test for each
w04: <done | need | blocked> - Tester 05.01 follow-ups: refuse a delivery id longer than 128 chars or holding control characters (400); refuse a proposal whose ops carry different delivery ids (400); BUILD-LOG lines say "draft choice, not a ruling; awaits Matthew's K4 ruling" and mark them 7
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

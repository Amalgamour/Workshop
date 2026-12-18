# Return 90.20.00.0001.05.01
pack: deb6491af8001253b12361fdb4316973deeedb066eb3e6d53f4becda37a57088
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - /propose request takes an optional delivery id field (seqaddr-core request shape, crates/seqaddr-core/src/validate.rs:16-43); the id is stored on the book entry; field name is a draft choice, marked 7 in BUILD-LOG
w02: <done | need | blocked> - the compute gate (crates/compute) keeps an in-memory index of id+writer to the first answer; same id, writer and content returns the first answer with no new entry
w03: <done | need | blocked> - tests: one write sent twice with one id grows the book by one change and both replies match; a write with no id behaves as today; each new test fails on f3ed48d
w04: <done | need | blocked> - BUILD-LOG line for the pass with the draft choices marked 7
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

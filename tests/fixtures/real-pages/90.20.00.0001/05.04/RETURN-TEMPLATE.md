# Return 90.20.00.0001.05.04
pack: 9372e8101b42e5ac2e2a28b9823d8db6891b52a51130f58e0d962b3bb17c4ccc
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - CONTRACT.md: append an addendum (do not edit earlier sections) for delivery ids on POST /propose: field name and where it goes, per-writer scope, the 128-char and control-char limits (400), mixed ids in one proposal (400), replay (200, same answer, +0, which fields come back after a restart and which do not: findings), other content (409, first_fingerprint and first_book, how the fingerprint is made), refused answers not remembered, auth first; each line cites the code (file:line) and the test that pins it
w02: <done | need | blocked> - crates/seqaddr-core/API.md: check it matches the crate's public API at this commit; fix any mismatch, or record "no change needed" in BUILD-LOG with how it was checked; no code change to seqaddr-core unless a doc test proves the doc wrong
w03: <done | need | blocked> - BUILD-LOG: append a 05.04 section: (a) forward risk: a line booked under 05.01 with an id over 128 chars or holding a newline now gets 400 on resend, because the id check runs before the replay (store.rs ~750), marked 7 draft choice with the options; (b) the stale-binary trap: with a shared CARGO_TARGET_DIR, clean plus touch between old and new builds; (c) a short list of every draft choice on this page (05.01-05.04) with its line, all marked "draft choice, not a ruling; awaits Matthew's K4 ruling"
w04: <done | need | blocked> - a doc test or test that fails if CONTRACT.md's status codes for delivery ids (400, 409, 200 replay) drift from the code; keep it small; it must fail on a deliberately wrong doc line (show this once, then restore)
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

# Return 90.20.00.0001.05.05
pack: 71cd1f081527d0c9efbe5a00be1843336f6ea4ce815abc719f55212c412e4a54
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - BUILD-LOG: append a 05.05 section that marks 7 ("draft choice, not a ruling; awaits Matthew's K4 ruling") and names in one complete list every draft choice on this page, including: the 409 code and body (conflict, K4); the fingerprint method; first write wins across books, equal time goes to the lower book id; queue_id rebuilt from .queue; ids per writer; ids trimmed; non-ASCII ids get 422 (R4) and ids are case-sensitive; the 05.01 choices at :455 and every earlier marked line; do not rewrite old sections
w02: <done | need | blocked> - BUILD-LOG 05.05: record Tester's risk notes for Matthew as 7 notes, no code change: a hand-edited book line replays as booked (no tamper check, v0 trust line); a lost .queue drops queue_id on replays and a forged .queue line hands its queue_id to a replay; about 6 KB memory per unique id with no cap or eviction
w03: <done | need | blocked> - CONTRACT.md: append a short "05.05 corrections" addendum (do not edit the 2026-11-18 addendum above it): non-ASCII id gives 422 (R4); ids are trimmed and case-sensitive; 409 and 400 carry no queue_id; the 400 body shape; what a client should do on 409 (do not resend; the first write stands; send a new id for new content); correct cites lib.rs:190-193, store.rs:1192, delivery.rs:343
w04: <done | need | blocked> - replace the body of contract_delivery.rs's check with one that starts the compute and checks behaviour against the doc: the pinned 400/409/200 line, plus 401 for a missing token, 128 ok and 129 refused; it reads the pinned line from the newest addendum and fails if two pinned lines disagree; keep it small; show once that it fails on a wrong doc line, then restore
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

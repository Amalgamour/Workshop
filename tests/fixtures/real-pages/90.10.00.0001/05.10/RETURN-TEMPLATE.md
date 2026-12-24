# Return 90.10.00.0001.05.10
pack: 1a6ef49bf6d11555c373913fee701ea1a68ed0d96952343998fc39dda52f085d
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - draft refuses a new pass number above 98 with "counter 98 reached: after 98 is open (QD16); ask Prime"; refuses pass 0 (R9, DIRECTOR-RULINGS.md:38)
w02: <done | need | blocked> - README Not-in-v0 and docs/DESIGN.md: wf v0 page ids are temporary labels, not checked as SeqAddr; a SeqAddr check comes later through seqaddr-core
w03: <done | need | blocked> - tests: drafting a 99th pass is refused; a reprint failure after append gives the logged-as message
w04: <done | need | blocked> - Tester 05.09 follow-ups: when the log append succeeded but a reprint failed, the error says "logged as entry N; views not reprinted; run wf verify --fix" instead of "nothing was changed"; write_atomic opens its temp file with create_new
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

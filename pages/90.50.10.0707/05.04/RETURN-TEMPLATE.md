# Return 90.50.10.0707.05.04
pack: 241e0c99226d20ad62c536b9100183a1d98711f491bc790be7ed1c01de284fe4
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - SETUP. Create checker1/merge-pack-2026-11-30 from 5a20af6aa7a02b438aa0577fe85b69ed124fc897 and push it. Record the local folder, the start SHA, the OS, git --version, cargo --version, and the clock time you start (EST).
w02: <done | need | blocked> - Standing check-for-work duty: find every pushed builder return with no docs/checks report, check each with the trial fixes and the two new duties on face 01, and write its report in docs/checks/. If there is none, record "no work this round". Record the clock time this part took.
w03: <done | need | blocked> - The merge pack: meet the face 01 MVP, using its rulings, linking material and wf draft keys. The design is yours: write down why. Run your checks on the start commit you pick and record each exit code, including the full-suite start list. Write everything into docs/checks/ only. Record the clock time this part took.
w04: <done | need | blocked> - Anything that needs Matthew (the pin okay, a grant, which builder, the line face 01 says is in none of the three tips): write the question, your default answer and why, in docs/checks/. Do not build what needs a ruling.
w05: <done | need | blocked> - Optional: the follow-on drafts face 01 names, in docs/checks/, not issued, each with checks run on its start. If you skip them, say why.
w06: <done | need | blocked> - Run this pack's four checks on your tip and paste each command and exit code. Then paste git diff --name-only 5a20af6aa7a02b438aa0577fe85b69ed124fc897..HEAD: only docs/checks/ files and the return may appear.
w07: <done | need | blocked> - Look back over every why. Then write and push the official wf return file this pack names, in the why-first form, with a line starting "Time spent" that gives the clock times (EST) per job and the total. Commit by path, trailer Builder: Checker-1, push only checker1/merge-pack-2026-11-30.
proof: <commits, tests run and what they showed>
design review: <the design files you compared your work against (at least docs/AXIOMS.md and docs/DESIGN.md in the kit), what matched, and any place it differs; t416u>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

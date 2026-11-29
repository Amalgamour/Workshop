# Return 90.50.10.0706.05.04
pack: 5193071895484a4e8af4850c43e6f8e293f08648efa07db455cb661c294e55b4
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - SETUP. Create claude-build/template-fields-cites-2026-11-29 from 9fee543fcc2a4dbf99c0ee0c359e1b6be6b38d07 and push it. The return records the local folder, the start SHA, the OS and git --version.
w02: <done | need | blocked> - Read, read-only: catch rows 44, 46 and 47 in docs/quality/CATCH-LOG.md and docs/checks/0707-TRIAL-SCORE.md on origin/prima/build; docs/checks/90.50.10.0706.05.03-CHECK.md on origin/checker1/check-and-pack-2026-11-29; seqAddr.md §8 (grammar) and §5.3 (cards); STAGE-PAGE-SPACES.md §1.3 lines 60-67 and seqAddr.md line 328, at 67726e03; face00.md line 47. Quote, in the return, the exact §8 grammar lines and the §1.3 DROPPED line you rely on.
w03: <done | need | blocked> - Find every spot. Run git grep across docs/spec/template-fields/ for the space form (" 02 <", "> 02 ", and any other field or card pointer that is not the §8 dotted form) and for every NN02 mention. List each hit with file:line and say whether it is a field id, a different thing, or a correct use. If a hit is in a file outside may touch, do not edit it: end this job need with the exact replacement line.
w04: <done | need | blocked> - IDENTITY.md §1 (line 13). Write field identity as <template address>.02.<card-key>, with one example such as 90.50.10.NNNN.02.job-why, and cite seqAddr.md §8 for the address form and §5.3 for the card key. Keep the rest of the paragraph.
w05: <done | need | blocked> - IDENTITY.md §5 (line 58). Remove the claim that SPS §1.3 gives NN02-NN98. Say the job range inside a new band is open: SPS §1.3 dropped the NN02-NN98 proposal and says where job pages sit is not closed, and seqAddr.md §10.1 rule 4 says NN01-NN98. Leave Q9 and the hundreds digit open. Do not add a new default.
w06: <done | need | blocked> - SEQADDR-FIT.md §2 (line 42). Change the field pointer to <address>.02.<card-key> and cite seqAddr.md §8 for it, not only §5.3.
w07: <done | need | blocked> - FORK-CHECK.md. Change R2's fix to the dotted form. Add one row for this fix: the old space-separated field pointer was a second pointer grammar beside seqAddr §8 (found in the 05.03 check, catch 46), now fixed. Describe the old form in words (space-separated address, face and key); do not write it out literally anywhere in the folder, so the space-form check stays a clean check. Keep every other row as it is.
w08: <done | need | blocked> - Run the nine pack checks on your tip, one command each, and paste each command and its exit code in the return. Then run the same nine on the start commit 9fee543f in a separate worktree and paste the exit codes: the space-form check, the NN02 check, the three dotted-form checks and the two §8 checks should fail at the start, and the F00:47 and DRAFT checks should pass. Remove that worktree after.
w09: <done | need | blocked> - Diff check. Paste git diff --name-only 9fee543fcc2a4dbf99c0ee0c359e1b6be6b38d07..HEAD. Only the three may-touch files and the return may appear. Paste git diff --stat for them, and say in one line per hunk why it changed.
w10: <done | need | blocked> - Look back over every why, then write and push the official wf return file this pack names, in the why-first form. Commit by path, trailer Builder: Claude, push only claude-build/template-fields-cites-2026-11-29.
proof: <commits, tests run and what they showed>
design review: <the design files you compared your work against (at least docs/AXIOMS.md and docs/DESIGN.md in the kit), what matched, and any place it differs; t416u>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

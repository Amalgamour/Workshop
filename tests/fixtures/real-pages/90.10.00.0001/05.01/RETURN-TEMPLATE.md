# Return 90.10.00.0001.05.01
pack: ebd6e87d26fb0c56bae2756c332013593ee0851e2ebc79e4a19a124bc468e10e
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - in pack, find other open (packed, claimed or returned, not closed) passes on the page; refuse if any may-touch path overlaps (same file, or one is a folder prefix of the other); print the overlapping pass and paths
w02: <done | need | blocked> - add --overlap-ok NN to pack; record it in the pack event; still refuse overlaps with any pass not named
w03: <done | need | blocked> - tests in tests/ for refuse, allowed-with-flag, and no overlap after the other pass closes; update README command table line for pack
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

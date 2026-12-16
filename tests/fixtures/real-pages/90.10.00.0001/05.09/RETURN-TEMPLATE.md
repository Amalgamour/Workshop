# Return 90.10.00.0001.05.09
pack: b2c16300a8ce9b784cdb7eb423b7c1461a5df429b44ffa3df9f7b0d0657aad3d
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - edited checks every part of each view path below the page folder with symlink_metadata; any link at any part counts as changed (verify names it); --fix and reprints refuse a linked folder by naming it, never writing through it
w02: <done | need | blocked> - reprint writes each view to a temp file in the same folder, syncs it, then renames it over the view, so a hard-linked or symlinked view file is replaced, not written through
w03: <done | need | blocked> - tests for w01 (05.NN folder linked to an outside folder) and w02 (hard-linked view), each shown to fail on 6e364d1
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

# Return 90.50.10.1704.05.02
pack: 168c48eabaac7094eb93e47d073b52a38a61daf3ae5ee5bc7e4cd9857957d0a6
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - Fix the horn check to use one time origin. Test the 12 ms wall crossing with 16 ms left and with 20 ms left. Test equal and late crossings, left and right walls, and one tick versus split ticks. Test earlier round transitions as well as the final result.
w02: <done | need | blocked> - Gate Dev Mode by an explicit setting in the single HTML, off by default. Remove address activation. Use an isolated dev copy with the setting on. Test normal release with #contest and ?test and stale dev settings. Verify normal history and test match isolation.
w03: <done | need | blocked> - Run the packed tests, show both new tests fail on 05.01 at the intended assertions, and verify both builds from disk in Edge. Return instructions for building the dev copy. Write your own why before editing.
proof: <commits, tests run and what they showed>
design review: <the design files you compared your work against (at least docs/AXIOMS.md and docs/DESIGN.md in the kit), what matched, and any place it differs; t416u>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>

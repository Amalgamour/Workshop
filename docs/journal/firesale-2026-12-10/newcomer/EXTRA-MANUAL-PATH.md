# Extra phase — follow the job box, not the prompts

The practice job text says to claim by hand, copy the return template, commit, and run `wf return`. A newcomer who obeys "Read first" does that instead of staying in `wf work`. This phase did that, on a fresh kit from `setup-practice.sh`, and wrote the transcript to `transcripts/extra-manual-return.txt`.

## Where it stops

1. The pass `AGENTS.md` says stop if `docs/AXIOMS.md`, `docs/DESIGN.md`, or kit `AGENTS.md` cannot be opened. The game folder has none of them. A careful person stops before any command.

2. The job box's claim line is:

```text
wf claim 10.10.10.9091 01 --as <your-name>
```

Running that prints `wf: refused: lockout first`. The job box does not mention lockout. The branch is still `main`. Nothing named `pass/10.10.10.9091.05.01` exists yet.

3. After `wf lockout ... 05 --reason claim --as Matthew` (taken from `wf` help, not from the job box), `wf claim` succeeds. It still does not create the pass branch. The sentence "I made your branch" is only printed by `wf work`. `wf claim` does not call that step. `ensure_branch` lives in `src/work.rs` and is used by the prompt session. On the reset path its git error is ignored (`let _ = git::git(...)`), so "I made your branch" can be printed even when git failed. That is a report, not a code change.

4. The hand-back commit therefore landed on `main`. The job box says to commit on the pass branch.

5. `wf return` with the branch name from the job box prints:

```text
wf: return refused (recorded): branch pass/10.10.10.9091.05.01 not found (fetch it first)
```

There is no remote on this practice kit. "Fetch it first" does not tell you to run `wf work`, which is the command that creates the branch.

## What this means

The prompt session and the job box are two procedures. Only the prompt session creates the branch and files the return without these refusals. The proposed HOWTO tells the newcomer to stay in the prompts. It does not teach the manual path, because that path does not work from the words on the job box alone.

## Framing

Do not add a new lock. The useful fix is words: the job box should say that `wf work` does the claim and the branch, or the claim command should create the same branch and the error should not say "fetch it first" on a local kit. Either change needs a small pass of its own. This fire sale does not make it.

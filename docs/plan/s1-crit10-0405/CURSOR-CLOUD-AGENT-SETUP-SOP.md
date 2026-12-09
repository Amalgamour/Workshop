# Cursor cloud agent setup SOP (Workshop wf)

Page **90.50.10.0405** · pass **05.01** · run **CURSOR-S1-CRIT10-01**

Short checklist for a Cursor cloud agent preparing to do Workshop **wf** work.

## Clone

1. Clone `https://github.com/Amalgamour/Workshop.git` into a granted workspace path.
2. Use only branches named in the page grant (pass branch + report branch); do not merge default trunk.

## Build wf

1. Check out the **workflow** branch ref containing pin **`f8ae3863`** for the kit (`src/`, `AGENTS.md`).
2. Build release binary, e.g. `cargo build --release` in the wf crate; use the resulting `wf` on `PATH` for all commands below.
3. Do **not** use the `packs` branch tip as the wf source — binary comes from **workflow** pin.

## Run wf (isolated git config)

For every `wf` invocation:

```bash
export GIT_CONFIG_GLOBAL=/dev/null
export GIT_CONFIG_SYSTEM=/dev/null
```

This is the current cloud recipe (**S1-LATER-A**) until wf can scope config itself.

## Fetch packs

In the packs worktree (branch `packs`), fetch with an explicit refspec — no credential tokens in URLs:

```bash
git fetch origin '+refs/heads/packs:refs/remotes/origin/packs'
```

Read page logs under `pages/<address>/log.jsonl` on **packs**, not on the pass branch.

## Stage by path only

- `git add -- <explicit paths>`
- Never `git add -A`, `git add .`, or `git commit -a`.

## Push rules

- Push only granted branches for this page/run.
- **Never** `git push --force` or force-with-lease unless Prime explicitly reopens the pass.
- **Never** merge `main` (or repo default trunk) from the agent.

## Secret scan before commit

Before each commit, scan staged content for credential patterns (`x-access-token`, `ghs_`, `ghp_`, `github_pat_`, etc.). Stop and remediate on any hit — report location without printing the secret.

## Stop at return

The builder returns on the pass branch with `wf return`; the agent does **not** run `wf check`, signoff, or close unless assigned as checker/Prime in a separate hand.

Model: Cursor (sub-lead/planner/checker)
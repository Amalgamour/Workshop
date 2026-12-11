# Survey return — 2026-12-11

## What I did

- Read-only survey of `Amalgamour/Workshop` as sub-prime for Prima / Director Matthew.
- Listed all remote heads via `git ls-remote --heads` (**447**).
- Fetched all **non-firesale** heads (batched `+refs/heads/<b>:refs/remotes/origin/<b>`); sampled **20** firesale tips.
- Pulled open PRs (62) and closed PRs (2) via GitHub API.
- Parsed packs pass tails from `origin/packs` logs (`data.pass`) and listed `pages/*/05*`.
- Classified each branch/pack as KEEP / MINE / CLOSE-OUT / SUPERSEDED / JUNK / REVIEW (proposals only).
- Wrote `docs/survey/REPO-SURVEY-2026-12-11.md`, `docs/survey/CLEANUP-PLAN.md`, and this return.
- Hard rules kept: no change/rebase/merge/close/delete of existing branches, PRs, issues, or tags; did not touch `wf` or `prima/build`; only write was this new branch.

## What I could not check (or checked only lightly)

- Full tip fetch + file inventory for all **297** firesale branches (lean: PR/title heuristics + 20 samples). Dates/authors/trailers missing for unfetched firesale tips.
- Exact ahead/behind vs `prima/build` for tips with **no merge-base** (pre-rewrite lineage). Those are unrelated histories; content judged via tip walks / two-dot tree diffs (noisy on `.workshop/logs`).
- Whether every MINE path is absent from `wf` tip object-wise (`wf` also lacks merge-base with many cursor tips).
- Closed PR list may be incomplete outside the API window (only #1 and #10 returned).
- Did not open HOLD PR discussion threads or CI beyond listing.
- Did not verify binary/Drive research fidelity beyond paths on `research/reference`.

## Branch tip

- Branch: `cursor/repo-survey-2026-12-11`
- Based on: `prima/build` @ `97c6309af4b7995376455df3591ea1a86e78a019`
- Tip: reported in the job return; on the branch run `git rev-parse HEAD`.
- Trailer: `Model: Cursor (sub-lead)`

## Paths delivered

- `docs/survey/REPO-SURVEY-2026-12-11.md`
- `docs/survey/CLEANUP-PLAN.md`
- `docs/survey/RETURN.md`

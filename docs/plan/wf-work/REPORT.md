# wf work / wf show — report

Branch: `cursor/wf-work-session-2026-12-09`

## Round 5 (D1)

`paths_changed_since_snapshot` no longer merges raw `git status --porcelain` directory entries into the diff. Only expanded file paths from `worktree_snapshot` at start and now are compared, so collapsed `docs/`, `docs/sub/`, or `.workshop/` lines do not false-trigger warnings or bulk-commit untouched untracked files.

## Round 4 (summary)

Empty snapshot pinned on resume; untracked-dir walk at snapshot; job status / pack-typo validation; HOWTO steps.

## Tests

`work_session`: **21** tests (collapsed untracked exclusion, no `.workshop/` warning on first filing, session file inside untracked dir, plus prior cases).

`CARGO_TARGET_DIR=target-builder cargo test --tests`:

- **With identity:** **372** passed, **0** failed
- **Without global identity** (`HOME=/tmp/wf-empty-home`, `--no-fail-fast`): **369** passed, **3** failed (known baseline: two `page_0423` push tests, one `lab_0423`)

## Matthew (Windows)

[HOWTO.md](https://github.com/Amalgamour/Workshop/blob/cursor/wf-work-session-2026-12-09/docs/plan/wf-work/HOWTO.md) — Steps 1–3 in order; resume via “after setup only”; **`yes`** at resume and at File it?
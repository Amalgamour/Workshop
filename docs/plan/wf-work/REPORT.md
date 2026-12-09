# wf work / wf show — report

Branch: `cursor/wf-work-session-2026-12-09`

## Round 4

| Item | Fix |
|------|-----|
| Empty snapshot on resume | Session stores `tree_snapshot` key (even `{}`); resume does **not** re-snapshot when that key exists |
| Untracked directories | `worktree_snapshot` walks files inside untracked dirs |
| `.workshop/` false warning | Skip warnings for return-file parent dir and `.workshop/work-sessions/` |
| Doc resume blank line | `append_doc_lines` trims leading newlines; typed-line join only adds `\n` when needed |
| Invalid job status | Re-ask until `done` / `partly-done` / `declined` / `need` / `blocked` |
| Invalid pack-typo | `validate_pack_typo_answer` at entry; invalid saved values cleared on resume |
| HOWTO | Steps 1–3 order, resume vs `run-practice.ps1`, prompts, show/verify |

## Tests

`work_session`: 19 tests including stop/resume clean-start file commit, doc mid-typing commit, untracked-subdir file, status/pack-typo validation.

Run: `CARGO_TARGET_DIR=target-builder cargo test --tests`

Per-target counts are recorded in the agent log after each full run (`/opt/cursor/artifacts/cargo-test-r4-identity.log`).

## Matthew (Windows)

See [HOWTO.md](https://github.com/Amalgamour/Workshop/blob/cursor/wf-work-session-2026-12-09/docs/plan/wf-work/HOWTO.md) on this branch — Steps 1–3 in order, then resume via “after setup only” commands.
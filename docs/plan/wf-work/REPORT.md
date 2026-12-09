# wf work / wf show — report (Prima follow-up)

Branch: `cursor/wf-work-session-2026-12-09`

## Third review fixes

| Item | Change |
|------|--------|
| `git.rs` run docs | Restored the long bare/safe `git grep` doc comment above `run_check` / `run` (fixes `lab_0419`, `page_0419`). |
| Snapshot commits | `worktree_snapshot` at claim/resume; at filing, `return_commit_paths` commits only paths whose fingerprint changed since that snapshot plus the return file (no `add -A`, `commit --only` paths). |
| Others' in-scope edits | Pre-session dirty/staged in-scope files not touched during work are excluded from the return commit. |
| Unnamed in-scope files | New paths under `may touch` created during the session are included even when no job names them. |
| Stray out-of-scope | Unchanged paths outside `may touch` do not block filing; session changes outside scope get a plain warning and stay uncommitted. |
| Git identity | `repo_has_identity` uses any resolved `user.email` / `user.name` (local, global, or system); worker `-c` fallback only when neither is set; sanitized `@wf.work.local` email. |
| Resume mid-typing | `append_doc` / `append_doc_lines` add more typed lines after resume without duplicating flushed text (HOWTO documents this). |
| Windows setup | `git init -q` + `git checkout -q -b main`; `run-practice.ps1` one-liner; `.wf-path.txt`; `practice-wf-work/` + `target-builder/` in `.gitignore`; ExecutionPolicy Bypass documented. |
| `lab_0423` | `failed_build_bin` uses `env_remove("CARGO_TARGET_DIR")` so the historical `wf` binary lands in `target/debug/`. |

## Tests

`tests/work_session.rs` (14 tests): snapshot commit scope, pre-staged decoy, pre-existing dirty `src/a.rs`, unnamed `src/extra-unnamed.rs`, outside-`may touch` warning, global vs fallback identity, resume typing, prior session behaviour.

Unit tests in `src/git.rs`: `worker_email_sanitizes_special_characters`, `snapshot_diff_excludes_unchanged_preexisting_dirty_file`.

### `cargo test --tests` (`CARGO_TARGET_DIR=target-builder`)

**With git identity** (VM default `HOME`):

| Target | Result |
|--------|--------|
| lib (wf) | 73 passed |
| lab_0404 | 2 passed |
| lab_0408 | 1 passed |
| lab_0415 | 1 passed |
| lab_0419 | 1 passed |
| lab_0423 | 4 passed |
| page_0407 | 1 passed |
| page_0408 | 9 passed |
| page_0419 | 3 passed |
| page_0423 | 17 passed |
| page_0424 | 12 passed |
| page_check_tier | 6 passed |
| page_issue | 3 passed |
| page_issue_session | 4 passed |
| page_pack_delegate | 6 passed |
| page_render_withdrawn | 7 passed |
| page_set | 14 passed |
| page_status_withdrawn | 5 passed |
| page_unclaim | 3 passed |
| page_why_first | 18 passed |
| wf | 160 passed |
| work_session | 14 passed |

**Without global identity** (`HOME=/tmp/wf-empty-home`, no `~/.gitconfig`): all `work_session` identity/snapshot tests pass; `wf` and other page tests use per-command `-c user.name=…` in harness git. One `lab_0423` case (`divergent_push_is_refused_and_a_valid_extension_is_accepted`) expects a prefix refusal string but gets a merge refusal when git has no global identity — use normal `HOME` for that lab, or set git identity for practice. Log: `/opt/cursor/artifacts/cargo-test-without-identity-full.log`.

## Windows one-liner (Matthew)

From `D:\Git\Workshop` on branch `cursor/wf-work-session-2026-12-09`:

```powershell
.\docs\plan\wf-work\run-practice.ps1
```

If scripts are blocked:

```powershell
powershell -ExecutionPolicy Bypass -File .\docs\plan\wf-work\run-practice.ps1
```

Build first if needed:

```powershell
$env:CARGO_TARGET_DIR = "target-builder"
cargo build --release -p wf
```

**REPORT link:** https://github.com/Amalgamour/Workshop/blob/cursor/wf-work-session-2026-12-09/docs/plan/wf-work/REPORT.md  
*(Replace with commit SHA in the URL after push if you want an immutable blob link.)*
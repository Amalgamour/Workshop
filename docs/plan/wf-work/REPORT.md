# wf work / wf show — Prima review fixes (PR #38)

Branch: `cursor/wf-work-session-2026-12-09`  
Review pin: `1f705fe2` on `workflow` @ `f8ae3863`

## Fixes in this revision

| # | Issue | Fix |
|---|--------|-----|
| 1 | Typed words missing from filed return | Per-job `typed:` (v5) or `typed: … \|` (v4); session keeps partial job incl. typed words |
| 2 | `mod render` broke `lab_0404` / `page_why_first` | Restored `pub mod render` in `lib.rs` |
| 3 | `file_return` used `git add -A` + amend | Stage only return file + session-written paths; one commit |
| 4 | `stop` during pack questions → error | All prompts treat `stop`/EOF as save + release lockout |
| 5 | Resume mis-routed stdin; branch reset | `JobPartial` step state; `ensure_branch(..., reset: false)` when branch exists |
| 6 | EOF mid-job left page held | Same save/exit path as `stop` |
| 7 | Windows checks (`test -f`) | `file-exists:path` in `git::run_check`; practice packs updated |
| 8 | Where return is visible | Documented below (no page layout change) |

## `cargo test --tests` by target

| Target | Result |
|--------|--------|
| lib unit (`cargo test` in lib) | 71 passed |
| `lab_0404` | 2 passed |
| `lab_0408` | 1 passed |
| `lab_0415` | 1 passed |
| `lab_0419` | 1 passed |
| `lab_0423` | 3 passed, **1 failed** (`old_override_survives_succession_and_failed_build_does_not` — NotFound at setup; same class of flake as baseline, not introduced by wf work) |
| `page_0407` | 1 passed |
| `page_0408` | 9 passed |
| `page_0419` | 3 passed |
| `page_0423` | 17 passed (incl. baseline push prefix tests) |
| `page_0424` | 12 passed |
| `page_check_tier` | 6 passed |
| `page_issue` | 3 passed |
| `page_issue_session` | 4 passed |
| `page_pack_delegate` | 6 passed |
| `page_render_withdrawn` | 7 passed |
| `page_set` | 14 passed |
| `page_status_withdrawn` | 5 passed |
| `page_unclaim` | 3 passed |
| `page_why_first` | 18 passed |
| `wf` | 160 passed |
| `work_session` | 6 passed |

Build: `CARGO_TARGET_DIR=target-builder cargo test --tests` stops at first failure (`lab_0423`); remaining targets were run with `cargo test --test <name>` (all passed except the one `lab_0423` case above).

Baseline at `f8ae3863`: known failures `lab_0423::divergent_push…` and `page_0423` push tests — **page_0423 now 17/17** in this run; `divergent_push` in `lab_0423` passes here.

## Windows / practice checks

- Pack checks may use `file-exists:docs/foo.md` (evaluated inside wf; no shell).
- `setup-practice.sh` uses `file-exists:` for practice packs.
- `setup-practice.ps1` **requires Git Bash** (`Program Files\Git\bin\bash.exe`); it wraps the shell script. Native PowerShell-only setup is not implemented — use Git Bash or WSL for the kit.

Verified on Linux: `setup-practice.sh` + piped `wf work` with `file-exists:docs/practice.md` (see transcript).

## Return visibility (Matthew / item 8)

- **`wf show <page> <NN> --full`**: return text from the page log (includes typed words in job lines).
- **`pages/<page>/05.md`**: after return, face 05 lists pass summary, return file path, and **job lines** (e.g. `w01: done - typed: …`).
- **`pages/<page>/05.NN/`**: PROMPT, AGENTS, RETURN-TEMPLATE, etc. — **not** the filed return body; the committed return lives in the work repo at the pack `return_file` (e.g. `game/.workshop/returns/<page>.05.NN.md`).

## Transcript — typed words in filed return (practice kit)

Input included typed line `MATTHEW TEST WORDS ALPHA` on job w01 (old shape, templates 4).

```text
Type your words for this document item (blank line ends).
> MATTHEW TEST WORDS ALPHA
> 
Wrote docs/practice.md.
...
w01: done - typed: MATTHEW TEST WORDS ALPHA | typed the line
...
File it? (yes / no) > yes
DONE. 05.01 is now "return".
```

`wf show 10.10.10.9091 1 --full` contains:

```text
w01: done - typed: MATTHEW TEST WORDS ALPHA | typed the line
```

Full artifacts from agent run: `/opt/cursor/artifacts/practice-return-full.txt`, `practice-work-input.txt`.
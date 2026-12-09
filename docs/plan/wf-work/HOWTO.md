# wf work — Matthew's quick start (Windows)

**One command from the repo root** (after `.\docs\plan\wf-work\setup-practice.ps1` once):

```powershell
$env:WF_ROOT = Join-Path $PWD "practice-wf-work"; .\target-builder\release\wf.exe work
```

`setup-practice.ps1` builds a local kit under `practice-wf-work\` and uses **`target-builder\release\wf.exe`** when present (else `debug\wf.exe`, then `bin\wf.exe`). It picks the first path that exists and prints `Using wf: ...`.

## 1. Get this branch

```powershell
cd D:\Git\Workshop
git fetch origin cursor/wf-work-session-2026-12-09
git checkout cursor/wf-work-session-2026-12-09
```

## 2. Build wf (once per change)

```powershell
$env:CARGO_TARGET_DIR = "target-builder"
cargo build --release -p wf
```

## 3. Practice page (optional)

```powershell
.\docs\plan\wf-work\setup-practice.ps1
```

Linux / Git Bash: `bash docs/plan/wf-work/setup-practice.sh`

The kit leaves page **10.10.10.9091** issued with **05.01** ready. Set **`WF_ROOT`** to the kit directory (see one-liner above); `wf` does not use the Workshop tree for page data unless `WF_ROOT` points there.

## 4. Start work

Same as the one-liner at the top, or:

```powershell
$env:WF_ROOT = Join-Path $PWD "practice-wf-work"
.\target-builder\release\wf.exe work
```

You will see plain prompts, one at a time:

| Step | What wf asks | You type |
|------|----------------|----------|
| Sign in | Name? Role? | Your name and role (e.g. Matthew, worker) |
| Page | Which page? | Page address, e.g. `10.10.10.9091` |
| Ready pack | Next ready pack: 05.NN. Take it? | `yes` or `no` |
| Goal | GOAL and THIS PACK | read |
| Each job | JOB k of n, why, work, status, did, issues | answers; `stop` saves and exits |
| Note job | doing / did not work / learned / stopped / next | answers (saved in the **return**, not face 06) |
| Whole pack | noticed, not done, unprompted, overflow, reviews | answers |
| Checks | Running the checks... | wf runs the pack checks |
| Return | Here is your return. File it? | `yes` to commit and log the return |

When finished:

```text
DONE. 05.NN is now "return".
To see it: wf show <page> 05.NN
```

## 5. View a returned pass

Summary:

```powershell
$env:WF_ROOT = Join-Path $PWD "practice-wf-work"
.\target-builder\release\wf.exe show 10.10.10.9091 01
```

Full return text:

```powershell
.\target-builder\release\wf.exe show 10.10.10.9091 01 --full
```

## 6. Verify the page

```powershell
.\target-builder\release\wf.exe verify 10.10.10.9091
```

## Tips

- **Resume:** type `stop` at any prompt; answers go to `.workshop/work-sessions/`. Next `wf work` on that page offers to resume; whole-pack and note answers already given are skipped.
- **Old packs:** job lines like `w01: Write ...` still work (backward compatibility).
- **Code jobs:** edit the file, then type `ready` at the `>` prompt. The return commit includes your edits under `may touch`.
- **Document jobs:** type your words; wf appends them to `.md` / `.txt` when configured and **always** records them on the return.
- **Checks on Windows:** packs should use `file-exists:path/to/file` for file presence; shell-only `test -f` fails under `cmd /C`.
- **Git identity:** wf does not write git config. If the work repo has no local `user.name` / `user.email`, the return commit uses `git -c user.name=<worker> -c user.email=<worker>@wf.work.local` for that commit only.
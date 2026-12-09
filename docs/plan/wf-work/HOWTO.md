# wf work — Matthew's quick start (Windows)

This branch adds **`wf work`** (worker session) and **`wf show`** (read-only pass view).

## 1. Get this branch

```powershell
cd D:\Git\Workshop
git fetch origin cursor/wf-work-session-2026-12-09
git checkout cursor/wf-work-session-2026-12-09
```

## 2. Build wf (once per change)

Use a builder target dir so you do not overwrite a pinned wf:

```powershell
$env:CARGO_TARGET_DIR = "target-builder"
cargo build --release -p wf
copy target-builder\release\wf.exe bin\wf.exe
```

Or run from the build dir:

```powershell
.\target-builder\release\wf.exe work
```

## 3. Practice page (optional)

From the repo root (Linux, Git Bash, or WSL):

```bash
bash docs/plan/wf-work/setup-practice.sh
```

On Windows PowerShell, the wrapper requires **Git Bash**:

```powershell
.\docs\plan\wf-work\setup-practice.ps1
```

That makes a **local-only** scratch kit under `practice-wf-work/` (nothing pushed). The script releases lockouts so the next step is only `wf work`.

## 4. Start work (one command)

```powershell
cd D:\Git\Workshop
.\bin\wf.exe work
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
.\bin\wf.exe show 10.10.10.9091 01
```

Full return text:

```powershell
.\bin\wf.exe show 10.10.10.9091 01 --full
```

## 6. Verify the page

```powershell
.\bin\wf.exe verify 10.10.10.9091
```

## Tips

- **Resume:** type `stop` at any prompt; answers go to `.workshop/work-sessions/`. Next `wf work` on that page offers to resume.
- **Old packs:** job lines like `w01: Write ...` still work (backward compatibility).
- **Code jobs:** edit the file, then type `ready` at the `>` prompt. Typed words are not added to code files.
- **Document jobs:** type your words; wf appends them to `.md` / `.txt` when configured and **always** records them on the return (`typed:` in v5, `typed: … |` in older shapes).
- **Checks on Windows:** packs should use `file-exists:path/to/file` for file presence; shell-only `test -f` fails under `cmd /C`.
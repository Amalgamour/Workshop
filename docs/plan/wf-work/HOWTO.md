# wf work — Matthew's quick start (Windows)

**One command from `D:\Git\Workshop`** (builds the practice kit and starts `wf work`):

```powershell
.\docs\plan\wf-work\run-practice.ps1
```

If PowerShell blocks scripts:

```powershell
powershell -ExecutionPolicy Bypass -File .\docs\plan\wf-work\run-practice.ps1
```

`setup-practice.ps1` writes the resolved `wf.exe` path to `practice-wf-work\.wf-path.txt` (searches `target-builder\release\wf.exe`, then `debug\wf.exe`, then `bin\wf.exe`). `run-practice.ps1` uses that same path.

After setup only:

```powershell
$env:WF_ROOT = Join-Path $PWD "practice-wf-work"
$wf = Get-Content .\practice-wf-work\.wf-path.txt
& $wf work
```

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

## 3. Practice page

```powershell
.\docs\plan\wf-work\setup-practice.ps1
```

Linux / Git Bash: `bash docs/plan/wf-work/setup-practice.sh`

Set **`WF_ROOT`** to `practice-wf-work` (see one-liners above). Page data is not read from the Workshop tree unless `WF_ROOT` points at the kit.

## 4. Tips

- **Resume:** `stop` saves to `.workshop/work-sessions/`; filled note/pack answers are skipped; mid-typing resume accepts **more lines** after your saved words.
- **Code jobs:** edit the file, type `ready`; return commit includes in-scope changes made **during this session** (snapshot at claim/resume).
- **Checks:** use `file-exists:path` in packs on Windows.
- **Git identity:** wf never writes git config; if git has **no** identity at all, the return commit uses `git -c user.name=<worker> -c user.email=<sanitized>@wf.work.local` for that commit only.

## 5. View return / verify

```powershell
$env:WF_ROOT = Join-Path $PWD "practice-wf-work"
$wf = Get-Content .\practice-wf-work\.wf-path.txt
& $wf show 10.10.10.9091 1 --full
& $wf verify 10.10.10.9091
```
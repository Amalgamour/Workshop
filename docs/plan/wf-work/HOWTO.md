# wf work — Matthew's quick start (Windows)

Do these steps **in order**. The one-command shortcut in step 3 only works after steps 1 and 2.

## Step 1 — Get this branch

```powershell
cd D:\Git\Workshop
git fetch origin cursor/wf-work-session-2026-12-09
git checkout cursor/wf-work-session-2026-12-09
```

## Step 2 — Build wf

```powershell
$env:CARGO_TARGET_DIR = "target-builder"
cargo build --release -p wf
```

## Step 3 — One command (setup + `wf work`)

```powershell
.\docs\plan\wf-work\run-practice.ps1
```

If PowerShell blocks scripts:

```powershell
powershell -ExecutionPolicy Bypass -File .\docs\plan\wf-work\run-practice.ps1
```

`run-practice.ps1` runs `setup-practice.ps1` then starts `wf work`. **Re-running `run-practice.ps1` deletes and recreates `practice-wf-work`**, so a stopped session there is wiped. To **resume** after setup, use the commands below instead of running `run-practice.ps1` again.

`setup-practice.ps1` writes the resolved `wf.exe` path to `practice-wf-work\.wf-path.txt` (searches `target-builder\release\wf.exe`, then `debug\wf.exe`, then `bin\wf.exe`).

### After setup only (resume or second session)

```powershell
$env:WF_ROOT = Join-Path $PWD "practice-wf-work"
$wf = (Get-Content .\practice-wf-work\.wf-path.txt).Trim()
& $wf work
```

Linux / Git Bash: `bash docs/plan/wf-work/setup-practice.sh`

Set **`WF_ROOT`** to `practice-wf-work`. Page data is not read from the Workshop tree unless `WF_ROOT` points at the kit.

## What to type at the prompts

1. **Name:** `Matthew`
2. **Role:** `worker`
3. **Page:** `10.10.10.9091`
4. Take the pass: **`yes`**
5. Follow each job (type words for document items, `ready` after editing code, answer status questions with **`done`**, **`need`**, **`blocked`**, **`partly-done`**, or **`declined`** only).
6. When asked **File it?**, type **`yes`** to commit the return.

**Stop and resume:** type **`stop`** (or end input) anytime; answers save under `.workshop/work-sessions/`. Run **`& $wf work`** again with the same `WF_ROOT`. Type **name**, **role**, and **page** again, then **`yes`** at **Resume where you stopped?**; you can add more typed lines after a mid-typing stop. At the end, **`yes`** again at **File it?**

## View the return

```powershell
$env:WF_ROOT = Join-Path $PWD "practice-wf-work"
$wf = (Get-Content .\practice-wf-work\.wf-path.txt).Trim()
& $wf show 10.10.10.9091 01 --full
& $wf verify 10.10.10.9091
```

## Try `wf build` (Prime)

Same **Step 1** and **Step 2** as above, then from `D:\Git\Workshop`:

```powershell
$env:WF_ROOT = Join-Path $PWD "practice-wf-work"
$wf = (Get-Content .\practice-wf-work\.wf-path.txt).Trim()
& $wf build
```

Sign in as **Prime** (`Name` / `Role` per your page). Type the page address when asked. Follow the overview and item prompts; type **`yes`** at **Seal it?** `wf build` does not yet save mid-session the way `wf work` does — finish in one sitting when you can.

## Tips

- **Return commit:** includes in-scope files that changed **during this session** (tree snapshot is taken once at the start of `wf work`, not again on resume).
- **Checks:** use `file-exists:path` in packs on Windows.
- **Git identity:** wf never writes git config; if git has **no** identity at all, the return commit uses `git -c user.name=<worker> -c user.email=<sanitized>@wf.work.local` for that commit only.
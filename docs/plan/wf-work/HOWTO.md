# wf work — Matthew's quick start (Windows)

Do these steps **in order**. The one-command shortcut in step 3 only works after steps 1 and 2.

## Step 1 — Get the current wf files

The current version of wf is on the branch named `wf`.

Download the zip. You do not need git commands for this.

[Download the wf branch](https://github.com/Amalgamour/Workshop/archive/refs/heads/wf.zip)

Unzip it. The folder is named `Workshop-wf`. Open PowerShell in that folder.

The branch page is [wf on GitHub](https://github.com/Amalgamour/Workshop/tree/wf).

If you want git instead, use the full GitHub address. Do this from `D:\Git\test`, or from any folder. It does not need a remote named `origin`.

```powershell
git clone --branch wf --single-branch https://github.com/Amalgamour/Workshop.git Workshop-wf
cd Workshop-wf
```

Do not run `git fetch origin ...` in a folder that has no `origin`. That is what fails with `'origin' does not appear to be a git repository`.

Do not use the old commands that fetch `cursor/wf-work-session-2026-12-09`. Use the branch `wf`.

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

For **`wf build`** practice (page with faces 01/04 but **no pack yet**), use `setup-practice-build` instead — see **Try `wf build` (Prime)** below. The usual `setup-practice.sh` / `run-practice.ps1` kit still issues **05.01** for `wf work`.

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

Same **Step 1** and **Step 2** as above.

**Sign-in:** use the page **Prime** name exactly (`pri` on the practice page). The **Role** line is not checked against the log — any short role text is fine.

**Kit:** do **not** use the default `practice-wf-work` folder from `run-practice.ps1` (that page already has **05.01** issued). Use the **no-pack** setup:

```powershell
powershell -ExecutionPolicy Bypass -File .\docs\plan\wf-work\setup-practice-build.ps1
$env:WF_ROOT = Join-Path $PWD "practice-wf-build"
$wf = (Get-Content .\practice-wf-build\.wf-path.txt).Trim()
& $wf build
```

**Empty `docs/`:** the no-pack kit has no files under `docs/` yet (only `src/a.rs` is committed). The **File** step therefore shows **no numbered list** — type the path, e.g. **`docs/new.md`** (wf creates it when the worker runs `wf work`).

**Linux** (tested here; **Windows steps above are untested** on this branch):

```bash
cd /path/to/Workshop
CARGO_TARGET_DIR=target-builder cargo build --release -p wf
bash docs/plan/wf-work/setup-practice-build.sh
export WF_ROOT=$PWD/practice-wf-build
export WF=$PWD/target-builder/release/wf
$WF build
$WF work
$WF show 10.10.10.9091 01 --full
$WF verify 10.10.10.9091
```

### Sample answers (`wf build`, prompt order)

Use these with the no-pack kit when faces **01** and **04** are already written (setup script). **May touch** lists grant dirs (`1` = `src/`, `2` = `docs/`). **Repo folder** and **Start branch or commit** accept **Enter** for defaults (`game`, `main`).

| Prompt | Answer |
|--------|--------|
| Name? | `pri` |
| Role? | `prime` |
| Which page? | `10.10.10.9091` |
| Outcome (do)? | `Make a doc` |
| Stop if? | `none` |
| May touch? (comma-separated paths, or pick by number) | `2` |
| Checks? | `file-exists:docs/new.md` |
| Done when? | `checks pass` |
| Repo folder (game)? | *(Enter)* |
| Start branch or commit (main)? | *(Enter)* |
| Kind? build / write / prove / judge | `write` |
| Title? | `Write doc` |
| Reason? | `learn` |
| How? | `type words` |
| File? (path or number) | `docs/new.md` |
| Size? | `small` |
| Done when? | `exists` |
| Check? | `file-exists:docs/new.md` |
| Another item? (yes / no) | `no` |
| Seal it? (yes / no) | `yes` |

When **docs/** already has files, wf lists them under **Files under may touch** and you may pick by number instead of typing a path.

**Existing packs** (at the start of **`wf build`**) lists each pass with a display tail: **`packed`** = sealed but Prime has not run **`wf issue`** yet; **`ready`** = issued and waiting for a builder **`wf claim`**. The log still stores tail **`pack`** for both until someone claims.

After **05.01** is **closed**, a second **`wf build`** asks **`06 note? >`** (before the pack overview) with the text you type appended to face 06. That note is required before the next draft.

### Sample answers (`wf work`, same kit, after `wf build`)

Template **5** pack from `wf build` includes a **note** job and asks **Pack review (whys and responses)?** with the other whole-pack questions.

| Prompt | Answer |
|--------|--------|
| Name? | `Matthew` |
| Role? | `worker` |
| Which page? | `10.10.10.9091` |
| Take it? (yes / no) | `yes` |
| Why does this job exist? | any words |
| `>` (typed words; blank line ends) | one or more lines, then blank |
| How did it go? done / partly-done / declined / need / blocked | `done` |
| What did you do? | any words |
| Any issues? | `none` |
| What were you doing? | any words |
| What did not work? | any words |
| What did you learn? | any words |
| Where did you stop? | any words |
| What comes next? | any words |
| What did you notice? | `none` |
| What is not done? | `none` |
| Anything unprompted? | `none` |
| Anything that did not fit? | `none` |
| Design review (files compared and result)? | any words |
| Pack review (whys and responses)? | any words |
| Pack done summary? | any words |
| Pack-typo (none or wNN \| blocking=yes/no \| note: ...)? | `none` |
| File it? (yes / no) | `yes` |

`wf build` does not yet save mid-session the way `wf work` does — finish build in one sitting when you can.

After **`wf work`** files the return, wf prints a **Next** line that names **`wf lockout`** on face **05** before **`wf check`**. The checker must **not** be the builder who claimed the pass. **`wf signoff`** and **`wf close`** are **Prime only** (`pri` on the practice page).

## Finish the loop (check, signoff, close)

Use **`chk`** (or any name that is **not** the worker who claimed **05.01**). Prime is **`pri`**.

**Linux / bash:**

```bash
export WF_ROOT=$PWD/practice-wf-build   # or practice-wf-work after wf work
export WF=$PWD/target-builder/release/wf
PAGE=10.10.10.9091

$WF lockout $PAGE 05 --reason check --as chk
$WF check $PAGE 1 --note "looks fine" --as chk
$WF release $PAGE --as chk

$WF lockout $PAGE 05 --reason signoff --as pri
$WF signoff $PAGE 1 --outcome passed --note "practice loop ok" --as pri
$WF close $PAGE 1 --as pri
$WF release $PAGE --as pri

$WF show $PAGE 05.01
$WF status $PAGE
$WF verify $PAGE
```

**PowerShell** (same steps; **untested** on Windows in this branch):

```powershell
$env:WF_ROOT = Join-Path $PWD "practice-wf-build"
$wf = (Get-Content .\practice-wf-build\.wf-path.txt).Trim()
$page = "10.10.10.9091"

& $wf lockout $page 05 --reason check --as chk
& $wf check $page 1 --note "looks fine" --as chk
& $wf release $page --as chk

& $wf lockout $page 05 --reason signoff --as pri
& $wf signoff $page 1 --outcome passed --note "practice loop ok" --as pri
& $wf close $page 1 --as pri
& $wf release $page --as pri

& $wf show $page 05.01
& $wf status $page
& $wf verify $page
```

Then run **`wf build`** again as **`pri`**; answer **`06 note?`** before drafting **05.02**.

## Tips

- **Return commit:** includes in-scope files that changed **during this session** (tree snapshot is taken once at the start of `wf work`, not again on resume).
- **Checks:** use `file-exists:path` in packs on Windows.
- **Git identity:** wf never writes git config; if git has **no** identity at all, the return commit uses `git -c user.name=<worker> -c user.email=<sanitized>@wf.work.local` for that commit only.
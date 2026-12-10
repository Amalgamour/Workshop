# Phase 3 — PowerShell scripts on Windows PowerShell 5.1

Scripts reviewed: `docs/plan/wf-work/run-practice.ps1`, `setup-practice.ps1`, `setup-practice-build.ps1`.

This machine cannot run Windows PowerShell 5.1. The scripts were run under PowerShell 7.5.4 (`pwsh`). Encoding facts for 5.1 are from Microsoft's Set-Content page for PowerShell 5.1 (the default `-Encoding` value is `Default`, and `Default` is the system code page, usually ANSI). The 5.1 page also lists `-NoNewline`, so that switch is not a 7-only feature.

Raw test text: `transcripts/phase3-ps-tests.txt`.

## What is in the files

| Script | BOM | Line endings in git | Non-ASCII bytes |
|---|---|---|---|
| `run-practice.ps1` | no | LF only (9 lines) | 0 |
| `setup-practice.ps1` | no | LF only (90 lines) | 0 |
| `setup-practice-build.ps1` | no | LF only (76 lines) | 0 |

All three are plain ASCII. Windows PowerShell 5.1 misreads a UTF-8 script that has no BOM when the text is not ASCII. These three files have no such characters, so that trap is not live today.

## Encoding

The scripts write files with `Set-Content`. They do not use `Out-File` or `>`.

On Windows PowerShell 5.1, `Set-Content` with no `-Encoding` uses `Default` (the ANSI code page). It does not write a UTF-16 file and it does not write a BOM. The pack text is ASCII, so those bytes are the same as UTF-8.

On PowerShell 7, the same `Set-Content -NoNewline` wrote `repo: game` as bytes `114,101,112,111,58,32,103,97,109,101,10` (ASCII, line feed, no BOM).

`wf draft` was tried on three pack files:

| Pack file | Result |
|---|---|
| CRLF (what a here-string becomes if Git checks the script out with Windows line endings) | Drafted. Exit 0. |
| UTF-16 LE with a BOM (what `Out-File` writes on Windows PowerShell 5.1) | `cannot read ... stream did not contain valid UTF-8` |
| UTF-8 with a BOM | `--field cannot contain control characters` |

The scripts do not write those last two shapes. A CRLF pack is safe with today's `wf draft`.

`src\a.rs` is written as `Set-Content -Value "a = 1`n"` without `-NoNewline`. That stores the line, then `Set-Content` adds one more newline. The practice file was `a = 1` plus a blank line. Git still commits it. Not a stuck point.

## Line endings

Git stores the scripts as LF. Git for Windows often checks them out as CRLF (`core.autocrlf`). PowerShell 5.1 runs a CRLF script. The here-string would then contain CRLF. The CRLF draft test above passed.

## Execution policy

`pwsh` on this machine reported `ExecutionPolicy=Unrestricted`. A direct `-File` run worked.

A stock Windows PowerShell session is often `Restricted`, which refuses every script. The HOWTO already gives the bypass:

```powershell
powershell -ExecutionPolicy Bypass -File .\docs\plan\wf-work\run-practice.ps1
```

That is the right form for 5.1. `RemoteSigned` also blocks a script that Windows has marked as downloaded. A git checkout usually does not get that mark. A copy from a browser zip can.

## Path separators

The scripts use backslashes (`game\src`, `target-builder\release\wf.exe`). On Windows that is the normal separator.

Under pwsh 7 on Linux, `Join-Path` still found `target-builder/release/wf`. `setup-practice.ps1` and `setup-practice-build.ps1` both finished and issued or prepared the page. So the backslashes did not block this Linux run, and they are what Matthew's Windows session wants.

## What did fail, and what did not

Re-running the setup deletes the practice folder with `Remove-Item -Recurse -Force`. The scripts set `$ErrorActionPreference = "Stop"`, so a failed delete stops the script.

On this machine, that delete failed when the git files were not writable:

```text
REMOVE_FAILED: Access to the path '/tmp/git-ro/.git/logs/refs/heads/master' is denied.
```

The folder was still there. On Windows, `-Force` is documented to clear the ReadOnly flag, so this Linux result is not proof that a normal Windows git folder will fail. A re-run can still stop if a file is open (Explorer, `wf`, another git) or if the shell's current folder is inside `practice-wf-work`. `run-practice.ps1` does `Set-Location` to the repo root before setup, which avoids the second case when you start from the repo root.

`git init` then `git checkout -b main` was tried with `init.defaultBranch=main` on git 2.43, before any commit. `checkout -b main` succeeded. The "branch main already exists" failure did not happen on this git. It is not a stuck point here.

## Runs under pwsh 7.5.4

| Command | Result |
|---|---|
| `setup-practice.ps1` | Exit 0. Page issued 05.01. |
| `setup-practice-build.ps1` | Exit 0. Faces 01 and 04, no pack. |
| `run-practice.ps1` | Setup finished and `wf work` started. `stop` saved a session. |
| `setup-practice.sh` | Exit 0. Same issued kit, from bash. |

The first `run-practice.ps1` attempt looked stuck because pwsh asked the terminal for the cursor position (`ESC[6n`) and the test harness did not answer. A normal Windows console answers that. It is not a script bug.

## Stuck points that remain for a Windows newcomer

1. The HOWTO's bypass line is required on a Restricted policy. The happy path without it fails before any prompt. The HOWTO does mention this. Keep it at the top, not only after an error.

2. Do not rewrite these scripts to use `>` or `Out-File`. Those write UTF-16 on Windows PowerShell 5.1, and `wf draft` refuses that file. `Set-Content` is the right cmdlet. Leave it.

3. Re-running `run-practice.ps1` deletes the kit. If the delete fails, the script stops and does not say why in its own words. PowerShell prints the access error. The HOWTO should say: if delete fails, close anything using that folder, or delete `practice-wf-work` yourself, then run it again. And: do not run it again when you only want to resume.

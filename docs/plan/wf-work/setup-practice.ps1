# Windows helper: runs setup-practice.sh via Git Bash (required on Windows).
# Without Git Bash, run setup-practice.sh from WSL or a Linux VM instead.
$ErrorActionPreference = "Stop"
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = Resolve-Path (Join-Path $here "..\..\..")
$sh = Join-Path $env:ProgramFiles "Git\bin\bash.exe"
if (-not (Test-Path $sh)) {
    Write-Error "Git Bash not found. Run docs/plan/wf-work/setup-practice.sh from Git Bash instead."
}
& $sh (Join-Path $here "setup-practice.sh") $args
Write-Host "Then: cd practice-wf-work; `$env:WF_ROOT='.'; ..\target-builder\release\wf.exe work"
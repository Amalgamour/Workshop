# One command: (re)build practice kit and start wf work. Run from repo root.
$ErrorActionPreference = "Stop"
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = (Resolve-Path (Join-Path $here "..\..\..")).Path
Set-Location $root
& (Join-Path $here "setup-practice.ps1")
$wfLine = Get-Content (Join-Path $root "practice-wf-work\.wf-path.txt") -Raw
$wf = $wfLine.Trim()
$env:WF_ROOT = Join-Path $root "practice-wf-work"
& $wf work
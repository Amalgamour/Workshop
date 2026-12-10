# Practice kit for wf work (local only). Does not push. No Git Bash required.
$ErrorActionPreference = "Stop"
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = (Resolve-Path (Join-Path $here "..\..\..")).Path
$prac = if ($args.Count -gt 0) { $args[0] } else { Join-Path $root "practice-wf-work" }

function Find-Wf {
    $candidates = @(
        (Join-Path $root "target-builder\release\wf.exe"),
        (Join-Path $root "target-builder\release\wf"),
        (Join-Path $root "target-builder\debug\wf.exe"),
        (Join-Path $root "target-builder\debug\wf"),
        (Join-Path $root "bin\wf.exe")
    )
    foreach ($c in $candidates) {
        if (Test-Path $c) { return $c }
    }
    throw "Build wf first: `$env:CARGO_TARGET_DIR='target-builder'; cargo build --release -p wf"
}

$wf = Find-Wf
Write-Host "Using wf: $wf"

if (Test-Path $prac) { Remove-Item -Recurse -Force $prac }
New-Item -ItemType Directory -Force -Path (Join-Path $prac "game\src"), (Join-Path $prac "game\docs") | Out-Null
Push-Location (Join-Path $prac "game")
git init -q
git checkout -q -b main
Set-Content -Path "src\a.rs" -Value "a = 1`n"
git add .
git -c user.name=wf-practice -c user.email=wf-practice@wf.work.local commit -q -m start
Pop-Location
Set-Content -Path (Join-Path $prac ".wf-path.txt") -Value $wf -NoNewline

$env:WF_ROOT = $prac
$page = "10.10.10.9091"
$gitId = @("-c", "user.name=wf-practice", "-c", "user.email=wf-practice@wf.work.local")

& $wf init-page $page --title practice --person mat --prime pri --grant "src/,docs/" --grant-ref t1 --as mat
& $wf lockout $page 04 --reason practice --as pri
& $wf face-write $page 04 --section goals --text "practice wf work" --as pri
& $wf release $page --as pri
& $wf lockout $page 01 --reason practice --as pri
& $wf face-write $page 01 --text "Goal: practice wf work.`nDone when: checks pass." --as pri
& $wf face-write $page 06 --text "practice note" --as pri
& $wf release $page --as pri

$packOld = Join-Path $prac "pack-old.txt"
@'
repo: game
templates: 4
start: main
outcome: practice old shape
w01: Write docs/practice.md line one
w02: kind: note | title: learned | reason: close | how: answer | file: none | done when: done | check: none
may touch: docs/
checks: file-exists:docs/practice.md
stop if: none
done-when: checks pass.
'@ | Set-Content -Path $packOld -NoNewline

$packNew = Join-Path $prac "pack-new.txt"
@'
repo: game
start: main
outcome: practice new shape
w01: kind: build | title: Doc | reason: learn | how: type words | file: docs/new.md | done when: exists | check: file-exists:docs/new.md
w02: kind: note | title: note | reason: r | how: h | file: none | done when: d | check: n
may touch: docs/
checks: file-exists:docs/new.md
stop if: none
done-when: checks pass.
'@ | Set-Content -Path $packNew -NoNewline

& $wf lockout $page 04 --reason pack --as pri
& $wf draft $page --file $packOld --as pri
& $wf release $page --as pri
& $wf lockout $page 05 --reason pack --as pri
& $wf pack $page 1 --as pri
& $wf issue $page 1 --as pri
& $wf release $page --as pri

Write-Host ""
Write-Host "Practice kit ready at: $prac"
Write-Host "From repo root ($root), one command:"
Write-Host '  .\docs\plan\wf-work\run-practice.ps1'
Write-Host "If scripts are blocked:"
Write-Host '  powershell -ExecutionPolicy Bypass -File .\docs\plan\wf-work\run-practice.ps1'
Write-Host "Or after setup only:"
Write-Host "  `$env:WF_ROOT = Join-Path `$PWD 'practice-wf-work'; & '$wf' work"
Write-Host "Page: $page has issued 05.01."
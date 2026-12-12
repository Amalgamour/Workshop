# Result: OS bench (Windows)

```text
test_or_lab: tests/{loop-01,fail-blocked,s1-c2-refuse-retry,s1-c5-two-pass,s1-report-override,practice-01}
workstation_sha: 1fed70ee8b73e0e5cc0b14a25c4cdc7df0a74c9d
date_cst: 2026-12-12 04:39 PM CST
os: Windows (windows-latest GitHub Actions) — REAL Windows, not Wine
kind: test
verdict_or_note: pass
```

Real Windows runner via workflow `workstation-os` on branch `workstation`.
Run: https://github.com/Amalgamour/Workshop/actions/runs/49035223871
Windows binary artifact: `workstation-windows-latest` (contains `workstation.exe`).
Harness: `scripts/os_bench_run.py`.

| Test | Verdict |
| --- | --- |
| loop-01 | pass |
| fail-blocked | pass |
| s1-c2-refuse-retry | pass |
| s1-c5-two-pass | pass |
| s1-report-override | pass |
| practice-01 (accept_check.py) | pass |

Model: Cursor (sub-prime)

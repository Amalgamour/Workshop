# Pass C gaps finish — worker stop ready for independent check

**Branch:** `practice/2026-12-24-lockup-and-stop`  
**Prior tip:** `1a10b321ce7a230bb4e62a60c8c5c68c225333d1`  
**Gaps code tip:** `3cbf623020fe19d0c2efeb1e8584d01ac1bd53f8`  
**Tip checked:** `29ccd9d95a9beea6fe4174d2c2c5f871240ba048`  
**Base / old product:** `60662a298c4cba89055dc7998b07c09e5780c08c`  
**Date:** 2026-12-24 (America/Chicago)  
**Cores (read-only):** Workstation v3.2 + LI v2.1 on `prima/build` via `docs/design/cores/INDEX.md`

## Checker and Windows (tip `29ccd9d95a9beea6fe4174d2c2c5f871240ba048`)

The Checker passed all 7 card items at this tip, with its own runs. No code faults.

Windows job: https://github.com/Amalgamour/Workshop/actions/runs/51634299679/job/159601052195 — **success**, 594 passed, 0 failed.

Windows ran only **2 of the 4** worker-stop tests. `passc_stop_old_style_launch_without_setpgid` and `passc_stop_when_wrapper_dead_but_orphan_worker_alive` are Linux only (`#[cfg(not(windows))]` in `tests/pass_c_worker_stop.rs`), so those two cases are unproven on Windows. The Checker’s report says 4 passed on Windows; the test file and the job log show 2.

## What Matthew needs

After `workers stop`, the OS agrees the worker tree is gone, or Workstation refuses and says plainly why (including pid-reuse). Lock-up recovery from Pass A/B is unchanged. The Checker has now passed this tip. Windows is quoted from the windows-latest job above.

## Done / why

| Gap | Fix | Test | Fail on old |
| --- | --- | --- | --- |
| **1** Old launch (no setpgid) | Always kill pid + re-scan children; orphan sweep by `WS_WORKER_*` environ; zombies ≠ alive | `passc_stop_old_style_launch_without_setpgid` | FAIL on `60662a29` |
| **2** Wrapper dead / real worker alive | Do not mark Failed/Paused while environ-orphans live; stop sweeps orphans; resume single copy | `passc_stop_when_wrapper_dead_but_orphan_worker_alive` | FAIL (orphan still alive) |
| **3** Foreign reused pid | Fail-closed ownership; append `worker.stale_pid` (clear bookmark, foreign left alone); refuse; not stuck Running | `passc_refuse_stop_when_pid_reused_by_foreign_process` | FAIL (no reuse refuse / wrong path) |
| **4** Windows ownership | Drop wmic + 120s fail-open; `.ws-ownership.json` at spawn + create-time within 2s; no record → not ours | same foreign-pid test (Windows) | Expected refuse on new; was ok:true Paused on run `51627239771` |
| **5** Windows stop/resume vs old | **Named:** tree-kill via `taskkill /T` was already on `60662a29`; Pass C Windows delta is ownership refuse. Stop/resume harness still OS-checks wrapper + tick file; foreign-pid is the fail-on-old Windows proof | foreign-pid + note below | Tree-kill already green on old Windows |

Also: original `passc_stop_kills_real_worker_and_resume_is_single` still PASS on fixed / FAIL on old.

## Not done / why

| Item | Why |
| --- | --- |
| Windows job quoted | Done — job URL and 594/0 above |
| Linux-only worker-stop cases on Windows | `passc_stop_old_style_launch_without_setpgid` and `passc_stop_when_wrapper_dead_but_orphan_worker_alive` did not run on Windows |
| Real power-cut | Forbidden; we only ask the OS to flush / stop processes |
| Command lock (two ws at once) | Waiting on Matthew; not fixed |
| PR #74 merge | Matthew decides; Checker passed this tip |

## Proposed checklist rows (not written into matrix)

| ID | Text |
| --- | --- |
| **C-GAP-1** | Stop ends workers launched without process-group leadership (descendant + environ sweep) |
| **C-GAP-2** | Wrapper-dead with live worker orphans: no Paused until orphans gone; resume one copy |
| **C-GAP-3** | Foreign reused pid: refuse kill; clear stale pid; foreign survives |
| **C-GAP-4** | Windows ownership fail-closed (spawn ownership file + create-time); no wmic fail-open |
| **C-STOP-1..6** | As in prior passc report |

## Proposed Workstation core section (proposal only — not edited into the core)

**Crash / forced-stop recovery (draft for WS core):**

1. Gate log remains truth; meta is rebuildable and recovered when one-behind.
2. A forced stop mid-write must leave the project openable (verify/rebuild) or refuse closed with bytes unchanged (torn line).
3. `workers stop` must make the OS agree the worker tree is gone, or refuse with a plain reason and must not record Paused while writers live.
4. A saved pid that is not ours must never be killed; clear the bookmark and say so.
5. Do not claim power-safe from flush alone; say what was asked of the OS.

## Checker card (forward unchanged)

```
CHECKER CARD — Pass A lock-up + Pass C worker-stop (gaps finish)
From: C-Prime
To: fixed Checker session (via Prima)
Branch: practice/2026-12-24-lockup-and-stop
Prior tip checked by Prima: 1a10b321ce7a230bb4e62a60c8c5c68c225333d1
This tip: 29ccd9d95a9beea6fe4174d2c2c5f871240ba048

You must not have built any of this. Independently verify:

Lock-up (Pass A/B):
1) cargo test --test pass_a_lockup_recovery
2) cargo test --test pass_b_windows_forced_stop
3) Confirm viewing/verify does not invent power-safety claims in docs you read

Worker stop (Pass C + gaps):
4) cargo test --test pass_c_worker_stop
5) On Linux: confirm orphans die when wrapper was killed first; old-style (no setpgid) tree dies; foreign pid refused and survives; worker not left Running with that pid
6) Confirm no wmic fail-open in src/gate/store.rs process_is_our_worker Windows path
7) Quote windows-latest job for this tip from Prima’s run (not workflow summary alone)

Fail-without-fix spot check (optional): same pass_c tests on 60662a298c4cba89055dc7998b07c09e5780c08c should fail.

Return: pass/fail per item, SHA checked, surprises.
```

## Surprises

- Zombies still pass `kill -0`; treating state `Z` as not alive was required or stop never finished when the parent forgot the Child.
- Reparented orphans after wrapper death must be found via environ, not ppid.
- Windows CI run `51627239771` showed overall workflow success while windows-latest failed — always read the job.

## Effort

C-Prime session on the practice tip; no new cloud sessions; WS04 untouched.

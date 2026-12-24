# Pass C — worker stop ends the whole process group

**Branch:** `practice/2026-12-24-lockup-and-stop`  
**Cut from:** `origin/work/cursor` @ `7531f3a460ed3849e6afd4b2c2c11f51e4912d17` (practice stack; Pass C product tip below)  
**Pass C tip:** `bdfed0572aeed1dd921100d723af9f9bca8966d3`  
**Old-code comparison branch:** `practice/2026-12-24-passc-old-code` @ `4b1651a8a0b8eec0a1ecac69e0feaa9113f8a28a`  
(= `60662a298c4cba89055dc7998b07c09e5780c08c` + `tests/pass_c_worker_stop.rs` only)  
**Date:** 2026-12-24 (America/Chicago)  
**Cores checked (read-only):** `origin/prima/build` @ `e9b8b4eb6164030aa7ea2bc132caf85787149c92` — Workstation v3.2 (`docs/design/cores/workstation/Workstation Core Design.html`); Layered Intelligence v2.1 (`docs/design/cores/layered-intelligence/Layered Intelligence Core Design.html`). INDEX: `docs/design/cores/INDEX.md`.  
**Prime failures log (context only):** `origin/prima/recovery` @ `384e28ee35b270a4589b10a5a15791998960806d` (`docs/prime/PRIME-FAILURES-LOG.md`).  
**Builder A row 2.16:** tip `5b5e804f257b974a48fd89386462dda069075b19` — passes while the real worker is still alive; **not** used as Pass C proof.

## Done / why

| Item | Status | Why |
| --- | --- | --- |
| Process-group stop (Linux) | **Done** | `spawn_worker_process` `pre_exec` `setpgid(0,0)`; `stop_worker_process` signals `kill(-pgid, SIGTERM)` then **always** escalates to `SIGKILL` on the group while `process_group_live` (do not return early when only the sh wrapper dies). |
| Ownership before kill / Paused | **Done** | `process_is_our_worker`: Linux `/proc/pid/environ` must carry matching `WS_WORKER_ID` + `WS_WORKER_ROOT`; Windows creation-time vs `last_launch_unix` plus wmic command-line best-effort. **Replaced** at the gaps tip: Windows ownership uses `.ws-ownership.json` written at spawn plus process create-time within 2 seconds (no wmic). See `passc-gaps-finish.md`. Foreign live pid → refuse; **no** `worker.stop` / Paused append. |
| Fail closed if stop incomplete | **Done** | `stop_worker_process` Err or wrapper still alive → do not append Paused (`workers_stop` / `workers_pause`). |
| OS-level regression test | **Done** | `tests/pass_c_worker_stop.rs`: asks OS (`kill -0` / tasklist), not status alone; TERM-ignoring worker + writing child; output file stops growing; resume → old wrapper dead, new pid live, file grows again. |
| Fail-on-old (Linux) | **Done** | Same test on `60662a29` + test-only branch fails: `child pid … must be gone after stop`. |
| Old-code practice branch | **Done** | `practice/2026-12-24-passc-old-code` pushed for Prima’s Windows A/B. |
| Windows stop tree | **Coded** | `taskkill /PID /T /F` + ownership via create-time/wmic. **Replaced** at the gaps tip: tree-kill stays `taskkill /PID /T /F`; ownership is the spawn file plus process create-time within 2 seconds. See `passc-gaps-finish.md`. |

## Not done / why

| Item | Status | Why |
| --- | --- | --- |
| **Windows Pass C proof** | **Partly proven** | Windows job https://github.com/Amalgamour/Workshop/actions/runs/51634299679/job/159601052195 ran 2 of the 4 worker-stop tests and passed (`passc_stop_kills_real_worker_and_resume_is_single`, `passc_refuse_stop_when_pid_reused_by_foreign_process`). `passc_stop_old_style_launch_without_setpgid` and `passc_stop_when_wrapper_dead_but_orphan_worker_alive` are Linux only and remain unproven on Windows. |
| Command lock | **Out of scope** | Matthew decides; report-only elsewhere. |
| Builder A 2.16 as proof | **Not used** | Passes while real worker alive — wrong oracle. |
| Concurrent same-`n` writers / pack-view half-write | **Report only** | Unrelated faults; not fixed. |

## Core check (read-only)

- **Workstation v3.2:** guided stop/resume is part of the worker-folder loop; screen/status must not lie about a paused worker that still writes. Log remains truth for gate events; process ownership is OS fact, not a second SoT.
- **Layered Intelligence v2.1:** stop → new process / fresh worker on resume; status and claims must match what is actually running. Recording Paused while a writer continues would break trust in what the screen says — the card’s WHY.

No core design files were edited.

## Evidence (Linux)

### Fixed tip

```
cargo test --test pass_c_worker_stop -- --nocapture
→ passc_stop_kills_real_worker_and_resume_is_single … ok
→ passc_refuse_stop_when_pid_reused_by_foreign_process … ok
```

### Old tip (`60662a298c4cba89055dc7998b07c09e5780c08c` + same test)

```
passc_stop_kills_real_worker_and_resume_is_single … FAILED
  child pid <n> must be gone after stop
```

(Wrapper-only SIGTERM left the TERM-trapping real worker and its writing child alive.)

## Test shape

`tests/pass_c_worker_stop.rs`:

1. **`passc_stop_kills_real_worker_and_resume_is_single`** — throwaway project; register script that traps TERM and spawns a writing child; launch; prove tick file grows; `workers stop`; OS-check wrapper + recorded children gone; tick size stable; resume; old pid dead, new pid live, tick grows; stop again.
2. **`passc_refuse_stop_when_pid_reused_by_foreign_process`** — short worker exits; plant a live foreign pid into the last launch event; stop must refuse; foreign process still alive; events.jsonl unchanged (no new `worker.stop`).

Tests only stop processes they started (plus the planted foreign pid, which must survive).

## Proposed checklist rows (not written into matrix)

| ID | Text |
| --- | --- |
| **C-STOP-1** | `workers stop` ends the whole process group (wrapper + real worker + children); OS probes show them gone. |
| **C-STOP-2** | After stop, the worker’s output file does not keep growing. |
| **C-STOP-3** | Resume after stop leaves exactly one live worker copy (old pid gone). |
| **C-STOP-4** | A saved pid that now belongs to another program is refused; that program survives; Paused is not recorded. |
| **C-STOP-5** | If the OS stop cannot complete, do not record Paused. |
| **C-STOP-6** | Regression: the OS-level Pass C harness fails on pre-fix tip `60662a29` and passes on the Pass C tip. |

## Overflow / Unprompted

- First Pass C attempt returned early when the wrapper died on SIGTERM before group SIGKILL — children that `trap '' TERM` survived; fixed by `process_group_live` + always escalate.
- Windows not claimed green until Prima’s hand run.
- Comparison branch is intentionally **not** a seating merge.

## Card notes

**Helped:** DONE WHEN (OS oracle, fail-on-old SHA, passc-old-code branch, polite-ignore + foreign-pid cases); Builder A 2.16 warning; separate Pass C report; cores on prima/build.  
**Got in the way:** Little — early-return-on-wrapper-death was the only local trap.

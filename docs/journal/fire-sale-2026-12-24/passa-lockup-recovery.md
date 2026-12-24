# Pass A — gate lock-up recovery (meta one-behind + durable meta write)

**Branch:** `practice/2026-12-24-lockup-and-stop`  
**Cut from:** `origin/work/cursor` @ `7531f3a460ed3849e6afd4b2c2c11f51e4912d17`  
**Pass A tip (checked by Prima):** `7358f5e906169b1e63498a3bbd859a7c5b391b57`  
**This tip (A2 + Pass B):** `3479ab4bae2d5c8c7ce28cb548fe279f8eba3db4`  
**Date:** 2026-12-24 (America/Chicago)  
**Cores checked (read-only):** `origin/prima/build` @ `1c45d00d` — Workstation v3.2 §2d “Log remains truth”; Layered Intelligence v2.1.  
**Failures log read:** `origin/prima/recovery` @ `384e28ee`.

## Done / why

| Item | Status | Why |
| --- | --- | --- |
| (1) Open recovers when `meta.next_event` is **exactly one** behind a whole, valid last `events.jsonl` line; appends `gate.meta_recovered` | **Done** | `check_meta_vs_log` → `RecoverOneBehind`; open/rebuild append audit event. |
| (1b) Every other mismatch still refuses | **Done** | ≥2 behind, meta ahead, torn/malformed last line, empty/unreadable meta — refuse. Damaged SoT bytes left on disk. |
| (2) `meta.json` only via temp + rename | **Done** | `write_meta_atomic` → `meta.json.tmp` then `rename`. |
| (3) Ask OS to flush: log before meta; temp before rename; sync folder where supported | **Done** | `File::sync_all` + `crate::log::sync_dir`. **Not** “power safe.” |
| **A2.1** Joined line | **Done** | Before any append, `ensure_events_trailing_newline`: if file lacks trailing `\n` and last line is whole event JSON → write `\n` only; if not whole → refuse, every byte unchanged. Stops `gate.meta_recovered` from gluing onto the previous object. |
| **A2.2** Weak source-search test | **Done** | Replaced with `passa_meta_tmp_is_not_source_of_truth` (behavior: tmp ignored; empty live + valid tmp still refuses). |
| **A2.3** Lost recovery record | **Done** | Open/rebuild now **append recovery first** (append ends in `write_views`); bare aligned `write_views` only on the non-recover path. A stop after the recovery line is synced still leaves the record in the log. |
| **Pass B** Forced-stop test | **Done on Linux** | `tests/pass_b_windows_forced_stop.rs` — force-kill mid-submit + SIM one-behind; both open. Windows CI needs Prima’s hand `workflow_dispatch` (practice push does not start checks). |
| Kill sweep ≥250 (rerun after A2) | **Done** | Raw counts below — still **0** locks. |
| Full `cargo test` + matrix check | **Done** | **572 passed / 0 failed**; matrix PASS 185. Matrix **not** edited. |

## Not done / why

| Item | Status | Why |
| --- | --- | --- |
| Real power-cut proof | **Not done** | No test cuts host power. |
| Windows CI job result for Pass B | **Waiting on Prima** | Practice branches do not auto-run `workstation-os`; hand-start and quote the Windows job’s own result. |
| Pass C worker process-group stop | **Not started** | Per card. |
| Half-written pack JSON view (~6390+) | **Reported, not fixed** | Per stop rule. |
| Concurrent writers same `n` | **Reported, not fixed** | Two `ws` commands at once can both take the same event number on `7531f3a4` and on this branch — no lock added; Matthew decides. |

## Known tradeoff

A **whole, valid** hand-added log line that advances the log by exactly one (known event kind) while meta stays behind **will be accepted** via recovery.

## Tests

`tests/pass_a_lockup_recovery.rs` — recovery + refuses + **A2.1** + **A2.2** behavior.

`tests/pass_b_windows_forced_stop.rs`:

- `passb_forced_stop_during_submit_project_still_opens` (Linux SIGKILL / Windows `taskkill /F`)
- `passb_sim_one_behind_opens_after_verify`

### A2.1 fail-first

On `7358f5e9`: one-behind + strip final `\n` → first `gate verify` returned ok but joined `}{` on disk; second open → `trailing characters`. After fix: both lines whole; second verify ok. Incomplete last line without `\n` still refuses with bytes unchanged.

## Kill sweep (raw counts) — A2 binary

`SWEEP_TRIALS=250` after A2.1–A2.3.

**SIM:** verify=0 rebuild=0.

**random (250):**

| n | bucket |
| ---: | --- |
| 102 | killed, lastline ok, events 5, meta 6, verify 0, rebuild 0, verify2 0, retry 0 |
| 78 | finished, lastline ok, events 6, meta 7, verify 0, rebuild 0, verify2 0, retry 6 |
| 53 | killed, lastline ok, events 6, meta 6, verify 0, rebuild 0, verify2 0, retry 6 |
| 17 | killed, lastline ok, events 6, meta 7, verify 0, rebuild 0, verify2 0, retry 6 |

**on-log-change (250):**

| n | bucket |
| ---: | --- |
| 250 | killed, lastline ok, events 6, meta 6, verify 0, rebuild 0, verify2 0, retry 6 |

**Locks:** **0** / **0**. **0** torn tips in this sweep.

## Bench (unchanged from Pass A — still valid)

| Build | Small mean/median/p95 (ms) | 400-pack mean/median/p95 (ms) |
| --- | --- | --- |
| Before `7531f3a4` | 1.255 / 1.251 / 1.398 | 22.159 / 22.046 / 22.579 |
| After Pass A | 2.205 / 2.081 / 3.379 | 26.757 / 26.887 / 28.039 |

## Proposed checklist rows (not written into matrix)

| ID | Text |
| --- | --- |
| **A-LOCK-1** | One-behind recover + `gate.meta_recovered`; else refuse. |
| **A-LOCK-2** | `meta.json` temp + rename only. |
| **A-LOCK-3** | Log/meta flush ordering via `sync_all` / `sync_dir`. |
| **A-LOCK-4** | Before append: ensure trailing newline when last line is whole JSON; otherwise refuse and leave bytes. |
| **A-LOCK-5** | On recover: append recovery record before (or as part of) writing the aligned index — never leave aligned meta without the record in the log. |

## Proposed core note (not edited into cores)

> **Gate index recovery.** Log remains truth. Single-step meta lag after kill may realign with `gate.meta_recovered`. Append must not join onto a last line missing `\n`. OS flush ≠ power-cut proof. Concurrent writers assigning the same `n` are a separate Matthew decision.

## Overflow / Unprompted

- Concurrent same-`n` writers (report only; no lock).
- Pack-view half-write (~6390+) still unconfirmed / unfixed.
- `hand_added_whole_line` in `refusals.py` still refuses on unknown kind `gate.note`.
- Practice CI still does not auto-fire; Pass B Windows result needs hand dispatch.

## Card notes

**Helped:** Exact A2.1 join repro; “log is truth”; A2.3 order ask; Pass B hand-start clarity; report-only concurrent race.  
**Got in the way:** Little.

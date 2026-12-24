# Pass A — gate lock-up recovery (meta one-behind + durable meta write)

**Branch:** `practice/2026-12-24-lockup-and-stop`  
**Cut from:** `origin/work/cursor` @ `7531f3a460ed3849e6afd4b2c2c11f51e4912d17`  
**Date:** 2026-12-24 (America/Chicago)  
**Cores checked (read-only):** `origin/prima/build` @ `1c45d00d` — Workstation v3.2 §2d “Log remains truth”; Layered Intelligence v2.1.  
**Failures log read:** `origin/prima/recovery` @ `384e28ee` (`PRIME-FAILURES-LOG.md` — lock-up detail lives in phase3 + durability memo, not as a numbered F-row there).

## Done / why

| Item | Status | Why |
| --- | --- | --- |
| (1) Open recovers when `meta.next_event` is **exactly one** behind a whole, valid last `events.jsonl` line; appends `gate.meta_recovered` | **Done** | `check_meta_vs_log` → `RecoverOneBehind`; `Store::open` / `rebuild_views` realign views then append audit event. |
| (1b) Every other mismatch still refuses | **Done** | ≥2 behind, meta ahead, torn/malformed last line, empty/unreadable meta — refuse. Damaged SoT bytes left on disk. |
| (2) `meta.json` only via temp + rename | **Done** | `write_meta_atomic` → `meta.json.tmp` then `rename`. |
| (3) Ask OS to flush: log before meta; temp before rename; sync folder where supported | **Done** | `append`: line+newline one write → `File::sync_all` → `crate::log::sync_dir(gate)`; then views; meta: create temp → `sync_all` → `sync_dir` → rename → `sync_dir`. Reuses page-log `sync_dir`. |
| Fail-first tests on tip | **Done** | On unfixed tip: 3 fail (recover + kill-sim + atomic naming), 4 refuse already green. After fix: 7/7. |
| Kill sweep ≥250 | **Done** | See raw counts below. |
| Fsync cost before/after | **Done** | See bench table. |
| Full `cargo test` ×2 + matrix check | **Done** | 568 passed / 0 failed twice; matrix PASS 185 rows. **Did not edit** the requirements matrix (Builder B owns it today). |

## Not done / why

| Item | Status | Why |
| --- | --- | --- |
| Real power-cut proof | **Not done** | No test cuts host power. We only ask the OS for `sync_all` / directory flush. **Do not call this power-safe.** |
| Windows kill sweep | **Not Pass A** | Pass B. |
| Worker process-group stop | **Not Pass A** | Pass C. |
| Half-written pack JSON view missed by verify (~6390+) | **Reported, not fixed** | Per stop rule. |
| Making all view JSON files atomic/fsync | **Out of scope** | Pass A scoped to `meta.json` + log flush before meta. |

## Known tradeoff (as required)

A **whole, valid** hand-added log line that advances the log by exactly one (with a known event kind) while meta stays behind **will be accepted** via the same recovery path. That is intentional for kill-window recovery and must stay visible to Directors.

## Tests

`tests/pass_a_lockup_recovery.rs`:

- `passa_index_one_behind_whole_line_recovers_with_record`
- `passa_kill_during_index_write_leaves_openable_project`
- `passa_refuses_meta_two_or_more_behind`
- `passa_refuses_meta_ahead_of_log`
- `passa_refuses_torn_last_line_and_does_not_drop_it`
- `passa_refuses_empty_or_unreadable_meta`
- `passa_meta_write_uses_temp_then_rename`

## Kill sweep (raw counts) — fixed binary `/tmp/ws-passa-after-ws`

`SWEEP_TRIALS=250` via `jobs/2026-12-23-interrupted-recovery/phase3-kill-window/sweep.py`.

**SIM** (submit then rewind meta one step): `verify=0 rebuild=0` (opens; was locked on tip).

**random (250):**

| n | bucket |
| ---: | --- |
| 87 | killed, lastline ok, events 5, meta 6, verify 0, rebuild 0, verify2 0, retry 0 |
| 83 | finished, lastline ok, events 6, meta 7, verify 0, rebuild 0, verify2 0, retry 6 |
| 60 | killed, lastline ok, events 6, meta 6, verify 0, rebuild 0, verify2 0, retry 6 |
| 20 | killed, lastline ok, events 6, meta 7, verify 0, rebuild 0, verify2 0, retry 6 |

**on-log-change (250):**

| n | bucket |
| ---: | --- |
| 250 | killed, lastline ok, events 6, meta 6, verify 0, rebuild 0, verify2 0, retry 6 |

**Locks (verify≠0):** **0** in random; **0** in on-log-change. **0** torn last lines. Empty-meta refuse still holds (`more.py` / `refusals.py`).

## Bench — ask-OS-to-flush cost (`projects pause`/`resume` ×25)

| Build | Small project mean / median / p95 (ms) | 400-pack project mean / median / p95 (ms) |
| --- | --- | --- |
| Before (`7531f3a4`, no gate fsync) | 1.255 / 1.251 / 1.398 | 22.159 / 22.046 / 22.579 |
| After (Pass A) | 2.205 / 2.081 / 3.379 | 26.757 / 26.887 / 28.039 |

Approx delta: small **+0.95 ms** mean; 400-pack **+4.6 ms** mean per mutation (dominantly `write_views` rewriting many pack files; fsync adds a smaller share).

## Proposed checklist rows (IDs — do **not** edit matrix in this pass)

| Proposed ID | Text |
| --- | --- |
| **A-LOCK-1** | On open/rebuild: if `meta.next_event` is exactly one less than a whole valid last `events.jsonl` line, realign meta from the log and append `gate.meta_recovered`; otherwise refuse mismatches (ahead, ≥2 behind, torn/unreadable last line, empty/unreadable meta). |
| **A-LOCK-2** | Write `meta.json` only via same-folder temp + rename; never in-place truncate of the live file. |
| **A-LOCK-3** | After appending an events.jsonl line, call `File::sync_all` on the log and `sync_dir` on `.ws/gate` before updating meta; on meta temp, `sync_all` then `sync_dir` before rename, then `sync_dir` again where the OS supports directory flush. |

## Proposed core design note (do **not** edit cores)

Short crash-recovery subsection for Workstation §2d / LI L2 Clerk:

> **Gate index recovery.** `events.jsonl` remains SoT. Rebuildable `meta.json` may lag by at most one whole line after a process kill between log flush and meta rename. Open/rebuild may realign that single-step lag and must record `gate.meta_recovered`. Larger lags, torn tips, and unreadable meta still refuse. Asking the OS to flush (`sync_all` / directory sync) reduces kill-window loss; it is not a claim of power-cut survival on every medium.

## Overflow / Unprompted

- `refusals.py` `hand_added_whole_line` still refuses on this build because the planted kind is `gate.note` (unknown), not because meta recovery failed — distinct from the known one-behind tradeoff.
- Missing `meta.json` file still opens (pre-existing); empty file refuses (tightened message).
- Phase3 `more.py` log-to-meta window grew with pack count (1.26→7.93 ms at 0→400 packs) even after fsync — `write_views` cost dominates.
- Unconfirmed: verify may miss a half-written pack JSON view (~6390+); not fixed here.
- PR #73 until-green dropped per Prima; CI for practice branches does not run under `workstation-os.yml` (push triggers only `workstation` / `work/cursor`).

## What in the card helped / got in the way

**Helped:** Exact Pass A scope (1)(2)(3); fail-first wording; “never write power safe”; known tradeoff; pointer to phase3 harness + durability memo; stop rule on the pack-view fault; “do not edit checklist.”  
**Got in the way:** Little — branch name vs cloud `cursor/…-35c6` prefix is a procedural mismatch only (user-named practice branch used as instructed).

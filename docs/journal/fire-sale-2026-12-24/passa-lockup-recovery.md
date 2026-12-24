# Pass A — gate lock-up recovery (meta one-behind + durable meta write)

**Branch:** `practice/2026-12-24-lockup-and-stop`  
**Cut from:** `origin/work/cursor` @ `7531f3a460ed3849e6afd4b2c2c11f51e4912d17`  
**Pass A tip (checked by Prima):** `7358f5e906169b1e63498a3bbd859a7c5b391b57`  
**A2 tip (checked by Prima):** `02404800bcba66acd775e19ee9aac429d2500c07`  
**This tip (Pass B harness rewrite):** `994892c34120f1ae444ead75688ae511418485b2`  
**B2 tip:** `712949f5a2ba3797e007805e08514fc935d6bc44`  
**Old-code comparison branch:** `practice/2026-12-24-passb-old-code` @ `b586b61d8eddfd091831200dff48c77b30c6d411` (= `60662a298c4cba89055dc7998b07c09e5780c08c` + Pass B test only)  
**Date:** 2026-12-24 (America/Chicago)  
**Cores checked (read-only):** `origin/prima/build` @ `1c45d00d` — Workstation v3.2 §2d “Log remains truth”.

## Done / why

| Item | Status | Why |
| --- | --- | --- |
| Pass A + A2.1–A2.3 | **Done** | Prima checked: 572/572, joined-line opens twice, 500 forced stops → 0 lock-ups. |
| **Pass B harness (Linux)** | **Done** | Multi-trial on-log-change: busy-wait until log grows, `Child::kill()` immediately (TerminateProcess on Windows — **not** taskkill), classify from disk **before** any `ws`, print counts, **fail if zero `log_ahead_of_index`**, then verify each ahead snap opens. |
| **B2 open-every-trial** | **Done** | After classify, open **every** trial (not only `log_ahead_of_index`). All must open except `torn_last_line` (refuse + every byte unchanged). Empty-meta / `other` lock-ups are no longer invisible. Keep zero-in-window failure. Counts printed via `print!` (visible with `--nocapture`); also written to a temp counts file. |
| Fail-on-old / pass-on-fixed (Linux) | **Done** | See raw counts below. Prima: 100/100 in-window on both tips; fixed opens, old fails. |
| Old-code practice branch pushed | **Done** | For Prima’s hand Windows run of both tips. |

## Not done / why

| Item | Status | Why |
| --- | --- | --- |
| **Windows Pass B proof** | **Not yet proven** | Practice CI does not auto-run. Prima hand-starts both tips; if Windows `log_ahead` count is zero, that is a **finding**, not a pass. |
| Pass C | **Separate report** | See `passc-worker-stop.md` on this branch. |
| Concurrent same-`n` writers | **Report only** | No lock; Matthew decides. |
| Pack-view half-write (~6390+) | **Report only** | Unconfirmed. |
| Real power-cut proof | **Not done** | We only ask the OS to flush. |
| Workflow `--nocapture` for Pass B counts | **Proposed only** | Practice workflow uses `cargo test -q`; counts are hidden on pass unless `--nocapture`. **Propose** (do not edit workflow): for the Pass B job/step, run `cargo test --test pass_b_windows_forced_stop -- --nocapture` (or drop `-q` for that test only) so CI logs show the count summary on green. |

## Pass B — Linux raw counts (PASSB_TRIALS=100)

### Fixed tip (`practice/2026-12-24-lockup-and-stop`)

```
PASSB_TRIALS=100 counts:
   100 log_ahead_of_index
  log_ahead_snaps=100
→ verify/rebuild on all ahead snaps: ok (test PASS)
```

### Old tip (`60662a298c4cba89055dc7998b07c09e5780c08c` + same test)

```
PASSB_TRIALS=100 counts:
   100 log_ahead_of_index
  log_ahead_snaps=100
→ verify on ahead snap 0: meta deflated lock-up (test FAIL) — harness catches the fault
```

## Pass B test shape

`tests/pass_b_windows_forced_stop.rs` — `passb_forced_stop_during_submit_project_still_opens`:

1. One prepared base (book + pulled pack + Blocked RETURN file).
2. N trials (default 100, `PASSB_TRIALS` env): copy base → spawn submit → busy-wait until `events.jsonl` size grows → `child.kill()` with **no sleep**.
3. Classify **before** any `ws`: `finished` / `stopped_before_log_write` / `log_ahead_of_index` / `torn_last_line` / `other`.
4. Print counts (`print!` + temp file).
5. Assert `log_ahead_of_index > 0` (zero-in-window failure kept).
6. **B2:** `gate verify` + `rebuild` on **every** trial snap. Torn must refuse with bytes unchanged; all other classes must open.

Companion: `passb_sim_one_behind_opens_after_verify` (SIM rewind).

### Workflow propose (not applied)

Practice CI runs `cargo test -q`, which hides `print!` on pass. To make Pass B counts visible in the green CI log without editing the workflow in this card: change (or add) the Pass B invocation to:

```
cargo test --test pass_b_windows_forced_stop -- --nocapture
```

## Earlier Pass A evidence (unchanged substance)

A2.1 newline-before-append; A2.3 recovery before aligned meta; kill sweep 250+250 → 0 locks; bench before/after as previously recorded. Full prior detail kept in git history of this file @ `02404800`.

## Proposed checklist rows (not written into matrix)

| ID | Text |
| --- | --- |
| **A-LOCK-1..5** | As previously proposed. |
| **B-STOP-1** | Forced-stop harness must hit `log_ahead_of_index` at least once and prove those projects open (or fail closed on unfixed code). |
| **B-STOP-2** | After classify, open every trial; torn refuses with bytes unchanged; empty-meta/`other` lock-ups must not pass unseen. |
| **B-STOP-3** | Pass B count summary visible in CI on pass (`--nocapture` or equivalent). |

## Overflow / Unprompted

- Prior single-trial Pass B passed 30/30 on old code — missed the window; rewrite required.
- On Linux debug builds, on-log-change hits **100/100** log-ahead (submit ~ms; kill is immediate).
- Windows may hit zero in-window if scheduling differs — treat as finding.
- Comparison branch is intentionally **not** a seating merge.

## Card notes

**Helped:** Fail-on-old requirement; on-log-change pointer; classify-before-ws; no taskkill; old-code branch for Windows A/B.  
**Got in the way:** Little.

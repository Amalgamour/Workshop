# Sub-prime proving: F-017 rows 9.13 and 2.33

**Branch:** `practice/fire-sale-2026-12-24-matrix-gaps` (from `origin/work/cursor` @ `79d889e`)  
**Date:** 2026-12-24 (America/Chicago)  
**Cores checked:** `origin/prima/build` @ `1c45d00` — Workstation Core Design v3.2 official; Layered Intelligence Core Design v2.1 official; `docs/design/cores/INDEX.md`.  
**Artifact:** `tests/fire_sale_2026_12_24_matrix_gaps.rs`  
**Matrix:** 2.33 + 9.13 → `built` → summary **99 / 75 / 10 / 1 / 185**.

## What was proved

### 9.13 — abandoned processes, stale locks, duplicate assignments, incomplete returns

Four dedicated tests; **no `src/` bug found** — existing gate behavior already matches the policy surface that software can prove.

| Test | Claim |
| --- | --- |
| `row_9_13_abandoned_process_reconciled_on_status` | Launched worker whose OS process exits is reconciled on `workers status`: `process_alive=false`, `state=Failed`, exit code recorded, `worker.exit` in `.ws/gate/events.jsonl`. |
| `row_9_13_stale_lock_files_do_not_block_gate` | Leftover `*.lock` / `.gate.lock` debris next to the SoT does **not** block `gate verify`, `gate rebuild`, or a mutating `returns submit`. Official state remains `events.jsonl`. |
| `row_9_13_duplicate_assignment_refused_for_non_builder` | Non-builder `packs pull` → refuse exit **3**. Builder re-pull rematerializes; Pass 20 tip RETURN preserved; builder stays single assignee. |
| `row_9_13_incomplete_return_refused_and_truncated_log_fail_closed` | Empty Did (all items `done:false`) → refuse **3**, no `return.submit`. Truncated last line of `events.jsonl` → verify fails closed. |

### 2.33 — non-interactive JSON CLI (no screen scraping / fragile terminal state)

Three dedicated tests on the **Stage 0.5 gate** path (`--json`, closed or piped stdin).

| Test | Claim |
| --- | --- |
| `row_2_33_json_cli_works_without_tty_or_stdin` | Closed stdin + no `TERM`: `workers list`, `packs create`/`issue`, duplicate create → exit **6** `already_done` JSON, non-builder pull → exit **3** JSON; no ANSI screen chrome required. |
| `row_2_33_piped_empty_stdin_does_not_hang` | Empty pipe EOF completes within 10s (no keyboard wait). |
| `row_2_33_json_shape_stable_across_two_invocations` | Two closed-stdin `workers list --json` calls share command field and worker count. |

`ws init --json` still prints **page-engine prose**, not a JSON envelope. Row 2.33 is scoped to the gate CLI (the surface clients automate). Book bootstrap in the harness uses the normal helper; that init quirk is noted under Overflow, not treated as a 2.33 fail.

## Verification

```
cargo test --test fire_sale_2026_12_24_matrix_gaps
# run 1: 7 passed; 0 failed
# run 2: 7 passed; 0 failed

python3 scripts/requirements_matrix_check.py
# PASS … (185 rows)
```

No `src/` fix landed on this practice branch. Policy choice below is parked for Matthew rather than decided.

## Parked for Matthew (4-part)

**1. Observation**  
Builder re-pull of an already-pulled pack succeeds (exit 0), appends another `pack.pull` event, and rematerializes the assignment tree while Pass 20 preserves a filled tip RETURN. Non-builder pull is refuse=3. Duplicate `packs create` for the same id is already_done=6.

**2. Why it matters**  
9.13 names “duplicate assignments.” Software today blocks a *second worker* from taking the pack, but does **not** treat the rightful builder’s second pull as already_done. Callers that assume “one pull event per pack” or “re-pull = exit 6” will mis-handle recovery and interrupted-assignment paths.

**3. Options**  
- **A.** Keep current: builder re-pull allowed (fence refresh / rematerialize); document as intentional recovery.  
- **B.** Builder re-pull after a live tip → already_done=6 unless an explicit `--force` / rematerialize flag.  
- **C.** Distinguish states: re-pull allowed only when assignment tree missing or reconcile says abandoned; otherwise already_done=6.

**4. Recommendation**  
Prefer **A** for now (matches Pass 20 tip-preserve recovery and interrupted-assignment work), and add a one-line Codex/matrix note that “duplicate assignment” means *second assignee*, not *second pull by the builder*. Choose **B** or **C** only if Directors want strict single-pull semantics for automation.

## Overflow / Unprompted

- After this upgrade, remaining matrix `not built` rows are mostly §1 organizational (1.1–1.9) plus **6.12** (provider/app limits catalog) — likely the last software-provable gap of the original “three.”  
- `ws init --json` ignores `--json` for stdout shape (prose only). Harmless for humans; worth a small follow-up if directors want every top-level command to share one machine envelope.  
- Leftover `.lock` files are ignored rather than deleted; debris can accumulate. Fine for SoT purity; a future `gate doctor` could offer cleanup without making debris authoritative.  
- Practice-branch matrix counts in the summary table are authoritative for the checker; do not confuse with “base Codex 174-row” counts in older journal notes.

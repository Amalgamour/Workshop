# Builder A — partly row proofs (2026-12-24)

**Branch:** `practice/fire-sale-2026-12-24-partly-proofs`  
**Base:** `origin/work/cursor` @ `79d889e2` (UTF-8 F-017 fix)  
**Artifact:** `tests/fire_sale_2026_12_24_partly_proofs.rs`  
**Matrix:** six rows on this branch only (`WORKSTATION-REQUIREMENTS-MATRIX.md`)

## What we did

Added six dedicated `#[test]` functions (one per former `partly` row) that exercise the **Codex requirement in plain language**, not only that a command exists inside `stage05_gate_acceptance`.

| Row | Test | What it proves |
| --- | --- | --- |
| **2.11** | `row_2_11_packs_supersede_notifies_and_blocks_stale_pull` | `pack.supersede` on the log; builder notice + inbox; `SUPERSEDED.md` on pulled assignment; pull refused (exit 3); idempotent supersede (6); inbox survives `gate rebuild`. |
| **2.15** | `row_2_15_workers_resume_continues_session` | `workers resume` with `--can-resume`; same `session_id`; `MODE=resume` in worker evidence; `worker.resume` event; `resume_count` 1. |
| **2.16** | `row_2_16_workers_stop_halts_process_and_is_idempotent` | `workers stop` after launch; `Paused` + `process_alive` false; `worker.stop` on log; second stop → already_done 6. |
| **4.6** | `row_4_6_return_artifact_identifiable_provenance` | On `return.submit` / `returns inspect`: `worker`, `pack_id`, `pack_hash`, `content_hash`, `event_seq`, `collected_evidence`; rebuild restores return on pack view. |
| **4.7** | `row_4_7_failed_experiment_stays_recoverable_in_archive` | Blocked return; `workers cleanup` **renames** tree to `.ws/gate/archive/...`; failed artifact still readable; gate return inspect still works; `ensure-layout` recreates worker tree. |
| **4.8** | `row_4_8_cleanup_cannot_destroy_accepted_work` | After accept: `accepted_baseline` + pack `Accepted` survive cleanup; `returns inspect` intact; `gate rebuild` restores Accepted state from log. |

## Matrix upgrades (this branch)

All six rows → **`built`** with proving commands pointing at `fire_sale_2026_12_24_partly_proofs`. Summary counts: **103 built / 69 partly / 12 not built / 1 ruled deferred / 185**.

Nothing kept at `partly` among these six — each test is stronger than “command appears in aggregate acceptance” and matches the scoped Codex/BUILD-PLAN behavior already implemented in `src/gate/store.rs` (supersede notice, resume session, stop process, return provenance fields, cleanup archive, accepted baseline in project view).

**Residual gaps (honest):**

- **4.6** does not prove every on-disk artifact worldwide — only gate-recorded return provenance (appropriate for Stage 0.5 SoT).
- **4.7** “when useful” is operational judgment; we prove **recoverable archive**, not that Prime will ever replay it.
- **2.15/2.16** use shell workers under Git Bash on CI (same pattern as `pass13_lifecycle`).

## Verification

- `cargo test --test fire_sale_2026_12_24_partly_proofs` — **6** passed  
- `cargo test` (full workspace integration + unit) — **two consecutive runs**, all crates green (including `stage05_gate_acceptance_twice_clean` path via full suite)  
- `python3 scripts/requirements_matrix_check.py` — PASS (185 rows, counts match)

## Core design alignment

Checked against official cores on `origin/prima/build` @ `1c45d00d`: Workstation v3.2 (gate SoT, no punch clock, session stop/resume intent) and Layered Intelligence v2.1 (human Director authority unchanged). Tests stay in gate/worker isolation; no Worldcraft book edits.

## Overflow / Unprompted

- Practice branch tracks `origin/work/cursor`; matrix count bump is **not** on `work/cursor` until someone merges this practice branch.
- Row **2.12** remains `built` via `pass13_lifecycle` launch — distinct from **2.15/2.16** resume/stop, which now have their own row proofs.
- If Matthew wants **4.8** to also assert **Integrated** landed commits survive cleanup, extend with `packs integrate` after accept (not required for “accepted work” wording).

Model: Cursor (Builder A)
# Fire sale — Builder B flake & concurrency audit (2026-12-24)

**Branch:** `practice/fire-sale-2026-12-24-flake-audit`  
**Kit under test:** `work/cursor` @ `79d889e22b4b3a90edc000eab73988abbebe8079` (`fix(ci): read matrix as UTF-8 on Windows F-017 pass line`)  
**Role:** read-only on `src/` and `tests/` for this job; no product fixes.  
**Build:** `CARGO_TARGET_DIR=target-flake-audit-2026-12-24`, one `cargo build --tests` before the run matrix (~21s).  
**Host:** Ubuntu Linux (cloud agent VM), Dec 24 2026.

## Why

Matthew asked whether `79d889e` is genuinely flake-free under concurrency before the next Workstation phase. The Dec 17 hunt on an older commit saw ~2.5% failure on `stop_resume_clean_start_puts_session_file_in_commit` at `--test-threads=32` inside the full suite ([`docs/journal/fire-sale-2026-12-17/builderB-flake-hunt.md`](../fire-sale-2026-12-17/builderB-flake-hunt.md)).

## Method

| Block | Runs | Command shape |
| --- | ---: | --- |
| Full suite, default parallelism | 5 | `cargo test` |
| Full suite, high in-process concurrency | 5 | `cargo test -- --test-threads=16` |
| Targeted: historic flake suspect | 20 | `cargo test --test work_session stop_resume_clean_start_puts_session_file_in_commit -- --test-threads=16` |
| Targeted: Phase 4 + WS03 portability | 20 | `cargo test --test phase4_checker_discovery --test phase4_ready_research_closeout --test ws03_path_containment -- --test-threads=16` |

**Counted tests (one representative full suite):** 561 `test result:` passes summed across all integration binaries, doctests, and lib unit tests; **0** failures. Largest single crates at this commit include `wf` (163), `work_session` (23), lib (87).

**Phase 4 + WS03 block (per iteration):** 6 checker-discovery + 5 ready/research/closeout + 6 path-containment (Linux; `ws03_verbatim_prefix_windows` is `#[cfg(windows)]` only) = **17** tests × 20 runs = **340** executions, all pass.

**Artifacts (not committed):** `/opt/cursor/artifacts/flake-audit-results/*.log`, `summary.tsv`, `flake-audit-console.log`.

## Pass / fail matrix

| Block | Runs | Pass | Fail | Suite / test failures |
| --- | ---: | ---: | ---: | --- |
| Full suite (default) | 5 | 5 | 0 | — |
| Full suite (`--test-threads=16`) | 5 | 5 | 0 | — |
| `stop_resume_clean_start_puts_session_file_in_commit` @ t16 | 20 | 20 | 0 | — |
| Phase 4 + `ws03_path_containment` @ t16 | 20 | 20 | 0 | — |
| **Total scheduled runs** | **50** | **50** | **0** | **No flaky tests observed** |

No `test ... FAILED` lines in any log. No non-zero `cargo test` exits on the successful audit pass.

## Timing (wall clock per block)

| Config | Runs | Total wall (s) | Min (s) | Max (s) | Notes |
| --- | ---: | ---: | ---: | ---: | --- |
| Full default | 5 | 1380 | 275 | 278 | ~4.6 min each |
| Full `--test-threads=16` | 5 | 1285 | 256 | 258 | ~4.3 min each |
| `stop_resume` targeted | 20 | 29 | 0* | 19 | *0s = sub-second cargo startup when binaries warm |
| Phase 4 + WS03 targeted | 20 | 611 | 30 | 31 | Dominant cost: discovery crate ~26s first in each iteration |

**Total audit wall time (50 runs):** ~3305 s (~55 min) after a good build.

**Latency outlier (not a failure):** `stop-resume-13` reported `finished in 19.09s` for the single test while neighbors finished in ~0.4s; the assertion still passed. Likely scheduling / git or IO contention on the shared runner, not a deterministic product bug at this sample size.

## Flakes and root cause

**None reproduced** in this matrix at `79d889e` on Linux.

Therefore **no new root-cause proof** beyond the Dec 17 write-up. That hunt’s failure mode was: return commit contained only `.workshop/returns/…md`, not `src/new.rs`, after stop → create file on clean tree → resume — consistent with return staging using a stop-time `tree_snapshot` and `paths_changed_since_snapshot` (`src/work.rs`, `src/git.rs`) under heavy **full-suite** `--test-threads=32` parallelism.

**Coverage gap (explicit):** this job did **not** re-run the full suite at `--test-threads=32`. Targeted `stop_resume` stress used **t16** only. A residual risk at t32 inside the full 561-test mix cannot be ruled out from these 50 runs alone.

## Core design alignment (spot check)

Per Director pointer `origin/prima/build` @ `1c45d00` — [`docs/design/cores/INDEX.md`](../../design/cores/INDEX.md) (fetched from `prima/build`): **Workstation v3.2** and **Layered Intelligence v2.1** are the seated official cores. The audited tests exercise workstation path containment (WS03), checker discovery / ready-for-check / research closeout (Phase 4), and interactive `work` stop/resume staging — all consistent with workstation lifecycle and authority boundaries described in those designs; this audit did not re-read the full HTML specs line-by-line.

## Overflow / Unprompted

1. **First harness mistake (not counted in matrix):** an initial runner passed the run label into `cargo test` as a bogus test name (`unexpected argument 'default'`). Fixed argument shifting and re-ran the full 50-run matrix; no 2-strike environment stop.
2. **`79d889e` itself** only touches `scripts/requirements_matrix_check.py` (UTF-8 read on Windows). Flake behavior vs Dec 17 is unlikely to be explained by that commit; any improvement is more likely from earlier `work/cursor` work (session snapshot handling in `src/work.rs` is richer than the Dec 17 “hunch” text).
3. **Windows-only coverage:** `ws03_verbatim_prefix_windows` and other `#[cfg(windows)]` branches were not executed on this Linux audit. Windows portability proof still belongs to `windows-latest` CI.
4. **Phase 4 iteration count:** each of the 20 runs is **17** tests (not 6); log summarization that only keeps the last `test result:` line under-counts — see Method above.

---

**Builder:** Cursor (Builder B) · audit complete 2026-12-24.
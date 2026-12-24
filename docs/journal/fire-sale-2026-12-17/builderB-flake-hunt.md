# Fire sale — Builder B flake hunt (2026-12-17)

**Kit:** `work/cursor` @ `cb72758b3abd053d8b01a9ed2ce01179116dbfff`  
**Scope:** read-only on `src/` and `tests/`; no code changes.  
**Build:** `CARGO_TARGET_DIR=target-flake-hunt`, `cargo clean` then `cargo build --tests` once before the run matrix.

## Method

1. Twelve full `cargo test` runs (default + `--test-threads=1|8|32` + two runs under CPU load).
2. Follow-up: eighty targeted runs of the suspect test at `--test-threads=32` after run 10 failed.
3. Compared with **Pass 13** pattern (`tests/pass13_lifecycle.rs`: env waiter uses temp file + `mv` so partial writes are not observed; **Pass 20** @ this commit: concurrent isolation + RETURN preservation).

Full suite at this commit: **186** tests (163 integration across many `tests/*.rs` crates + 23 `work_session` + lib tests).

## Run matrix

| Run | Config | Exit | Failed test(s) | Duration (s) |
| --- | --- | ---: | --- | ---: |
| 01 | default parallel | 0 | — | 111 |
| 02 | default parallel | 0 | — | 122 |
| 03 | default parallel | 0 | — | 121 |
| 04 | `--test-threads=1` | 0 | — | 167 |
| 05 | `--test-threads=1` | 0 | — | 158 |
| 06 | `--test-threads=1` | 0 | — | 158 |
| 07 | `--test-threads=8` | 0 | — | 128 |
| 08 | `--test-threads=8` | 0 | — | 105 |
| 09 | `--test-threads=32` | 0 | — | 120 |
| 10 | `--test-threads=32` | 101 | `stop_resume_clean_start_puts_session_file_in_commit` | 106 |
| 11 | CPU load + default | 0 | — | 125 |
| 12 | CPU load + `--test-threads=1` | 0 | — | 190 |

**CPU load:** four background `stress-ng --cpu 4` workers (runs 11–12).

**Totals:** 12 full-suite runs; **1** suite failure (**8.3%** suite-level failure rate).  
**Targeted stress** (`work_session` only, `--test-threads=32`): **2** failures in **80** runs (**2.5%**).

Artifacts (not committed): `.flake-hunt-results/run-*.log`, `.flake-hunt-results/fail-10.snippet`.

## Flaky tests found

### 1. `stop_resume_clean_start_puts_session_file_in_commit` (`tests/work_session.rs`)

| Metric | Value |
| --- | --- |
| Full-suite failure rate | 1 / 12 runs when this test ran under suite-wide `--test-threads=32` |
| Targeted failure rate | 2 / 80 runs at `--test-threads=32` (~2.5%) |
| Observed under `--test-threads=1` (full suite) | 0 / 4 |
| Observed under default / 8 threads (full suite) | 0 / 7 |

**Captured failure output** (run 10 / targeted; identical symptom):

```text
test stop_resume_clean_start_puts_session_file_in_commit ... FAILED

thread 'stop_resume_clean_start_puts_session_file_in_commit' panicked at tests/work_session.rs:930:5:
file created after stop on clean tree must be in return commit: .workshop/returns/10.10.10.9091.05.01.md
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

test result: FAILED. 22 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 30.66s
```

**What the test expects:** After `work` stop, the builder creates `game/src/new.rs` on a clean tree, resumes, and files a return; the return commit must include `src/new.rs`, not only `.workshop/returns/…05.01.md`.

**Likely cause (hunch):** Session **`tree_snapshot`** taken at stop is reused on resume (`src/work.rs`: `session_has_snapshot` skips refreshing). Return staging uses `git::paths_changed_since_snapshot` (`src/git.rs`) to decide what to `git add`. Under high **in-process** parallelism (`--test-threads=32`), an intermittent ordering or fingerprint/status race leaves `src/new.rs` out of the staged set, so the return commit contains only the return markdown. Same *class* as Pass 13’s partial-file observation (fixed with **tmp + rename** on env), but here the suspect surface is **snapshot diff + `file_return` staging**, not the launch script. Not reproduced under single-threaded full suite runs.

**Suggested fix (read-only recommendation; do not implement in this job):**

1. **Product:** Refresh `worktree_snapshot` immediately before `return_commit_paths` / `file_return`, or union explicit session `written_files` / `code_touched` with snapshot diff so post-stop file creates cannot be missed.
2. **Test harness:** Mark `work_session` tests `serial` (e.g. `serial_test` crate) when run with high thread count, if the flake is accepted as cross-test CPU/git scheduling noise.
3. **Persistence:** If session JSON is written non-atomically, use the same **write-temp + `fsync` + `rename`** pattern as `render::write_atomic` (`src/render.rs`) and Pass 13’s env waiter.

## Other flakes

None observed in 12 full-suite runs aside from the test above. No compile flakes, no harness errors.

## Parked question (Director ruling not assumed)

**Should `work_session` integration tests run serially in CI by default?**

| | |
| --- | --- |
| **Question** | Should `cargo test` always run `tests/work_session.rs` with `--test-threads=1` (or `serial_test`), even when the rest of the suite uses high parallelism? |
| **Why it matters** | One ~2.5% flake under 32 threads can make CI and fire-sale hunts noisy without indicating product bugs in production wf usage (each session uses its own `WF_ROOT` temp tree). |
| **Options** | **A)** Serialize only `work_session` in CI. **B)** Keep full parallelism and fix product snapshot/staging. **C)** Both. **D)** Accept rare flakes. |
| **Trade-offs** | A is fast to adopt but may hide real races. B is correct but needs Pass ownership. C is safest CI, more CI time. D erodes trust in `cargo test`. |
| **Recommendation** | **C** for CI: serialize `work_session` until B is proven with a focused regression test that hammers stop → create file → resume → return under parallel load. |

## Reflections (5)

1. **High thread count matters more than CPU load here.** Failures appeared at suite or test `--test-threads=32`, not during CPU-stress runs at default or single-threaded configs.
2. **Targeted reruns are necessary.** One failure in twelve full suites would be easy to dismiss; eighty extra iterations showed a low but real ~2.5% rate.
3. **Pass 13 / Pass 20 are the right lens.** The kit already documents tmp+mv and isolation fixes; this flake looks like another **observe partial state** problem, but in git snapshot/return staging rather than launch env files.
4. **Harness temp dirs are per-PID, not per-test thread** (`tests/common/mod.rs` `Env::new`), so collision is unlikely; the flake is more plausibly timing inside one env than two tests sharing a directory.
5. **Twelve full runs is a minimum, not a ceiling.** A 2.5% flake needs on the order of hundreds of runs for a tight CI confidence interval; this hunt is enough to **name** the flake and point fix owners, not to certify “zero flakes.”
# Research: `lab_0423` vs Sub-prime 483×2 — why Checker and Sub-prime disagree

**Date:** 2026-12-17  
**Author:** Cursor (researcher)  
**Investigation pin:** `work/cursor` @ `60c5991c8038b019b00e6d7e93450e4d9e7e2a6d` (Pass 20b docs mark; implementation `bf281db0…`)  
**Scope:** Read-only (no edits to `src/` or `tests/`). Reproduced behavior in shell only.

---

## Short answer (two lines)

**Cause:** Checker’s full `cargo test` ran with a **leaked ambient `WORKSTATION_ROOT`** (typical after hostile `ws` probes export it). `workstation` resolves the book root as `WORKSTATION_ROOT` **before** `WF_ROOT` (`src/lib.rs`), but `tests/lab_0423.rs` only sets `WF_ROOT` on child `Command`s — so all four tests hit a **persistent foreign book** where page `10.20.30.0401` already exists and fail with “stale” page errors.

**Not a 20b regression:** Sub-prime’s **483×2** is a **clean-environment** full-crate run (sum of every integration binary’s `N passed`); the **78-test gate bundle** (what Builder A ran) **does not include** `lab_0423`. Gate isolation code is green; the disagreement is **suite boundary + env hygiene**, not conflicting binaries at the same commit.

---

## What each party actually ran

| Actor | Command / scope | Crate | Approx. tests | Includes `lab_0423`? |
| --- | --- | --- | ---: | --- |
| **Sub-prime** (fire-sale log) | Full workspace `cargo test`, twice, clean env | Single package `workstation` (bins `workstation` + `ws`; **no** Cargo workspace members) | **483** passed per run (summed `test result: ok. N passed` lines) | **Yes** (4 tests in `tests/lab_0423.rs`) |
| **Checker** ([checker-verify-pass20b.md](./checker-verify-pass20b.md)) | (1) Gate bundle 2×: `--test stage05_gate_acceptance` … `--test pass20b_busy_peer` (2) **Full** `cargo test` 2× | Same `workstation` crate | **78** gate integration tests; full run **479** other binaries’ tests **+** `lab_0423` **4 failed** each time | **Yes** on full run only |
| **Builder A** ([builderA-matrix-audit.md](./builderA-matrix-audit.md)) | Subset through `pass20_defects` only | Same | **75** passed | **No** |

**Targets:** All integration tests are `[[test]]` binaries under `tests/*.rs` plus unit tests in `src/`. Full `cargo test` at `60c5991c` builds **38** integration test executables (names visible via `ls tests/*.rs`) and runs lib tests; the **483** figure counts **passed test functions** across all `test result:` lines, not 483 binaries.

**Checker session context:** Hostile Pass 20 work ([checker-hostile-pass20.md](./checker-hostile-pass20.md), [probes-hostile-pass20.sh](./probes-hostile-pass20.sh)) sets `export WORKSTATION_ROOT="$ROOT"` for every probe. If the same shell later runs `cargo test` without unsetting it, **`lab_0423` fails deterministically** (reproduced below).

---

## Does `lab_0423` belong to the “Workstation / Worldcraft” suite?

**Dual membership — by design in CI, split by fire-sale stop rules.**

| Layer | Role |
| --- | --- |
| **Worldcraft gate MVP stop rule** (Sub-prime 20b, Builder A matrix, Checker gate bundle) | `stage05_gate_acceptance_twice_clean`, `project_init`, `pass11`–`pass20b` — **legacy wf page trial not required** |
| **Full `workstation` crate / CI** ([`.github/workflows/workstation-os.yml`](../../../.github/workflows/workstation-os.yml)) | Explicitly runs `cargo test --test lab_0423` and `page_0423` **before** `cargo test -q`; Prima comment: prefix refusal must run in CI |
| **Test identity** (`tests/lab_0423.rs` header) | Independent trial of **released `workstation` binary** against **wf/page** semantics (pages `10.20.30.*`), bare remotes, published log prefix — **not** `ws` JSON gate CLI |

So: **`lab_0423` is part of the Workstation *product* test matrix and CI**, but **not** part of the **78-test Worldcraft gate acceptance bundle** cited for Pass 20b. Sub-prime “483×2” intentionally means **entire crate green**, which **strictly superset** gate-only counts.

---

## What “stale page `10.20.30.0401`” means here

Checker and logs describe failures as **`page 10.20.30.0401 already exists`** during `init-page` in `lab_0423` setup — not a wrong git fixture at `60c5991c`.

| Hypothesis | Verdict on pin |
| --- | --- |
| **Code regression at 20b** | **Ruled out** — clean env: `cargo test --test lab_0423` → **4/4 pass** at `60c5991c`; gate suites green |
| **Committed fixture / pin content** | **Ruled out** — tests use per-run temp dirs (`lab0423-{pid}-…`); `PAGE` constant is expected fresh per root |
| **Environment: leaked root** | **Confirmed** — parent shell `WORKSTATION_ROOT=/path/with/pages/10.20.30.0401` → **4/4 fail** with same messages as Checker |
| **Environment: `WF_ROOT` alone in parent** | **Insufficient** — child `Command` `.env("WF_ROOT", temp)` overrides for normal cases; **does not clear** `WORKSTATION_ROOT` |

**Mechanism** (read-only trace):

```237:239:src/lib.rs
    let root = std::env::var("WORKSTATION_ROOT")
        .or_else(|_| std::env::var("WF_ROOT"))
        .map(PathBuf::from)
```

```71:75:tests/lab_0423.rs
fn run_bin(bin: &Path, root: &Path, args: &[&str]) -> (bool, String) {
    let o = Command::new(bin)
        .env("WF_ROOT", root)
        .env_remove("WF_AS")
        .env_remove("WF_NOW")
```

`tests/common/mod.rs` already documents the fix pattern for newer wf harness tests — pin **both** roots (`wf_at` sets `WORKSTATION_ROOT` and `WF_ROOT` to the sandbox). **`lab_0423` predates / bypasses that helper.**

**Reproduction (investigation VM, pin `60c5991c`):**

```bash
rm -rf /tmp/stale-ws-book
mkdir -p /tmp/stale-ws-book/pages/10.20.30.0401
export WORKSTATION_ROOT=/tmp/stale-ws-book
cargo test --test lab_0423    # → 0 passed, 4 failed
unset WORKSTATION_ROOT
cargo test --test lab_0423    # → 4 passed
```

Full crate with clean env: `cargo test -q` → sum of passed = **483** (same methodology as Sub-prime).

---

## Since which commit?

| Event | Commit | Notes |
| --- | --- | --- |
| **`WORKSTATION_ROOT` preferred over `WF_ROOT`** | `3a7c43e8` (2026-12-12) | Grammar-walk / unified `workstation` entry; ambient `WORKSTATION_ROOT` wins |
| **Harness pin “both roots” for gate/wf tests** | `d6d236c3` (2026-12-15) | `tests/common/mod.rs` comment: ambient `WORKSTATION_ROOT=.` must not leak |
| **`lab_0423` child env** | Unchanged through `60c5991c` | Still sets only `WF_ROOT` — **latent footgun** once (1) landed |

This is **not** “lab broke on bf281db0”; it is **exposed when full `cargo test` shares a shell with gate probe scripts** after `3a7c43e8`. A **code fix** belongs in `tests/lab_0423.rs` (and likely `page_0423` peers) — **out of scope** for this read-only job; recommendation below.

Secondary note (Linux CI): `Root::drop` in `lab_0423` uses `cmd /C rmdir` (Windows-oriented); can leave temp dirs on Linux — **orthogonal** to Checker’s `already exists` symptom unless a human reuses a polluted path (fixed dir `lab0423-failed-1b0d2c1` exists for historical build-id tests).

---

## Plain recommendation

### Case A — Operator / Checker / Sub-prime **agree** (clean env)

- **Interpretation:** **483×2** and full CI green on `ubuntu-latest` are the **product** bar; **78×2** gate bundle is the **Worldcraft MVP** bar. Both can be true at the same SHA.
- **Action:** **Document** in fire-sale / CHECKER playbook: after any script that `export WORKSTATION_ROOT=…`, run `unset WORKSTATION_ROOT WF_ROOT` (or fresh shell) before `cargo test`.
- **Pass 20b verdict:** Do **not** downgrade 20b for `lab_0423` alone when gate bundle + hostile reruns pass.

### Case B — **Checker keeps failing** full `cargo test` in a sticky shell

- **Interpretation:** Failing four tests are **env contamination**, not stale pin content.
- **Action (code, future pass): **Fix** — mirror `common/mod.rs`: set `WORKSTATION_ROOT` to the same temp root as `WF_ROOT` (or `env_remove("WORKSTATION_ROOT")` before spawn) in `lab_0423` / related legacy wf integration tests.
- **Alternative:** **Move** legacy page trials to a CI job that scrubs env (only if Director wants separation); **do not** remove from CI without ruling — `.github/workflows/workstation-os.yml` requires them today.

**Parked Director question (four parts)** — suite boundary vs env pin:

1. **Question:** Should the **Worldcraft “stop rule”** mean **gate bundle only** (≈78 + stage05 twice) or **strict sum-483 full crate** including legacy `lab_0423` / `page_0423`?
2. **Why it matters:** Fire-sale roles disagree when Checker runs **full** `cargo test` in probe-polluted shells; Sub-prime and CI use **clean** runners — different fail signatures for the same commit.
3. **Options:** (a) **Document** dual bars and require clean env for full run; (b) **Fix tests** to pin both roots (align all legacy wf bins with `wf_at`); (c) **Split CI jobs** — gate job vs legacy page job with env scrub.
4. **Recommendation:** **(b) + (a)** — pin roots in legacy tests (small, durable fix) and document that **78×2** is MVP gate acceptance while **483×2** is full crate; use **(c)** only if page trials must share runners with hostile `ws` exports.

---

## Artifacts consulted

- [FIRE-SALE-2026-12-17.md](../FIRE-SALE-2026-12-17.md) — Sub-prime 483×2, session IDs  
- [checker-verify-pass20b.md](./checker-verify-pass20b.md) — Checker full-run failures  
- [builderA-matrix-audit.md](./builderA-matrix-audit.md) — 75-test subset  
- [researcher-review-pass20b.md](./researcher-review-pass20b.md) — 20b scope  
- `tests/lab_0423.rs`, `src/lib.rs`, `tests/common/mod.rs`, `.github/workflows/workstation-os.yml`

---

## Five reflections

1. **The disagreement is methodological, not statistical** — summing 483 passed lines vs reading four failures at the end of a long full run answers different questions unless env is controlled.  
2. **`WORKSTATION_ROOT` precedence was the right product choice** for `ws`; legacy subprocess tests that only set `WF_ROOT` are now **second-class** citizens.  
3. **Checker’s hostile scripts are doing their job** — they **should** export roots; the gap is **not** resetting env before Rust integration tests.  
4. **CI ordering (`lab_0423` before full `cargo test`)** helps catch page regressions but does **not** protect against a **pre-exported** root in a non-CI ad-hoc shell.  
5. **Pass 20b remains orthogonal** — path-hash fence tests never touch page `10.20.30.0401`; conflating them slowed the fire-sale narrative.

---

Model: Cursor (researcher)
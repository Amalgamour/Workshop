# Research survey: per-worker write isolation (Workstation / Linux)

**Date:** 2026-12-17  
**Author:** Cursor (researcher)  
**Branch:** `work/cursor` (fire-sale job; input for Pass 20b / later passes, not a blocker)  
**Scope:** Linux only (`sh` worker launch, plain Ubuntu CI). Windows out of scope.

## Problem statement

When Workstation (`ws`, Rust CLI) launches concurrent workers under the same book, **worker A must not be able to write into `workers/<B>/`** (including uncommitted files) while both are active. Today the gate enforces **detection at return** (Pass 16 / Pass 20), not **kernel-level prevention** during the worker process lifetime.

Relevant design/code anchors:

- **WS-D6 / gate SoT:** official state is append-only `.ws/gate/events.jsonl`; pack fields such as `isolation_fence` and `isolation_fence_n` are rebuilt from the log (`ASSUME-GATE-RECORD` in `src/gate/store.rs`).
- **Pull fence:** on assignment pull, the gate snapshots peer worker tree fingerprints into the pack (`isolation_fence`) and records the event sequence `n` (`isolation_fence_n`).
- **Return check:** `verify_isolation_fence` refuses exit 3 if an **idle** peer tree changed without attribution; Pass 20 allows changes when the peer has gate events after the fence or an open Claimed/Running/Blocked pack (mid-work).
- **Launch path:** `spawn_worker_process` runs `sh -c` with `cwd = workers/<id>/`, same host UID as `ws`, env `WORKSTATION_ROOT` pointing at the full book — so a malicious or buggy shell can still `echo > ../peer/...` unless the OS blocks it.

This survey compares **preventive** mechanisms vs **attribution-only** (current + Pass 20).

---

## Evaluation axes (used in each section)

| Axis | Meaning |
| --- | --- |
| **Enforces** | What is actually blocked vs only observed |
| **Setup cost** | Engineering + ops burden in `ws` and CI |
| **Privileges** | What the host user / runner must have |
| **CI fit** | Typical `ubuntu-24.04` / `ubuntu-latest` GitHub Actions |
| **If unavailable** | Degrade path; must align with WS-D6 honesty |
| **events.jsonl** | How violations / policy appear in the append-only log |

---

## 1. Landlock LSM

**What it is:** Stackable Linux LSM for **unprivileged** sandboxes: a process restricts **its own** (and descendant) filesystem/network rights via `landlock_create_ruleset` / `landlock_add_rule` / `landlock_restrict_self`. Introduced in Linux 5.13; ABI versions accrue with newer kernels ([kernel Landlock docs](https://docs.kernel.org/7.2/userspace-api/landlock.html)).

### Kernel / ABI (summary)

| Kernel (upstream) | Landlock ABI (typical) | Notes |
| --- | --- | --- |
| &lt; 5.13 | — | `ENOSYS` |
| 5.13–5.14 | 1 | FS sandbox basics |
| 5.15–6.3 | 2–3 | More FS access bits |
| 6.4–6.14 | 3–6 | Progressive ABI bumps ([go-landlock kernel matrix](https://github.com/landlock-lsm/go-landlock/blob/main/.github/workflows/kernels.yml)) |
| 6.15–6.x | 7 | Refer, etc. |
| 7.0 | 8 | `all_threads` restrict flags ([`RestrictSelfAttr`](https://docs.rs/landlock/latest/landlock/trait.RestrictSelfAttr.html)) |
| 7.1 | 9 | |
| 7.2+ | 10 | UDP bind/connect/send restrictions ([ABI 10 issue on runners](https://github.com/actions/runner-images/issues/15467)) |

**GitHub-hosted Ubuntu runners (Dec 2026):**

- [`ubuntu-24.04`](https://github.com/actions/runner-images/issues/14748): kernel **6.17.0-1022-azure** (image migration notes).
- [`ubuntu-latest`](https://github.com/actions/runner-images/issues/14748): moving to **Ubuntu 26.04**, kernel **7.0.0-1012-azure**.
- Practical implication: **Landlock is available** on standard hosted runners; ABI is roughly **7–8** today, **not ABI 10** on 7.0 kernels ([runner issue #15467](https://github.com/actions/runner-images/issues/15467)). Network lockdown beyond ABI 8 may warn or be partial.

Landlock must be enabled in the kernel (`CONFIG_SECURITY_LANDLOCK=y`, in `CONFIG_LSM`); Ubuntu cloud images generally ship it. If disabled: `EOPNOTSUPP` / absent from `dmesg` “landlock: Up and running” ([kernel docs](https://docs.kernel.org/7.2/userspace-api/landlock.html)).

### Rust crate

- Crate: [`landlock`](https://crates.io/crates/landlock) (0.4.x, [rust-landlock](https://github.com/landlock-lsm/rust-landlock)).
- Pattern: `Ruleset::default().handle_access(...)? .create()? .add_rule(PathBeneath::new(...))? .restrict_self()?` ([`Ruleset`](https://docs.rs/landlock/latest/landlock/struct.Ruleset.html), [`RulesetCreated::restrict_self`](https://docs.rs/landlock/latest/landlock/struct.RulesetCreated.html)).
- Use **`CompatLevel::BestEffort`** + inspect `RestrictionStatus` in CI probes; use **`HardRequirement`** only when Director mandates fail-closed on unsupported kernels.
- **Multithreaded workers:** prefer `all_threads(true)` (ABI ≥ 8) when the child may spawn threads ([warning in docs](https://docs.rs/landlock/latest/landlock/trait.RestrictSelfAttr.html)).
- Integration point for `ws`: `std::os::unix::process::CommandExt::pre_exec` in the child **after** `fork`, **before** `exec` of `sh`, applying rules:
  - Allow read/write under `workers/<self>/` (and may-touch grant paths under book root).
  - Allow read-only under shared read areas (e.g. `.ws/gate` views if needed, docs, git objects per grant).
  - **Deny** `WriteFile`/`RemoveFile`/`Refer`** on `workers/<peer>/` for all peers ≠ self.
  - Careful with `LANDLOCK_ACCESS_FS_REFER` (rename across hierarchies) on newer ABIs.

| Axis | Landlock |
| --- | --- |
| **Enforces** | **Preventive** FS (and partial network at high ABI) for restricted process tree |
| **Setup cost** | Medium: policy builder in Rust, ABI probe, tests on CI matrix; tune grants vs `file-permissions` |
| **Privileges** | **None** for unprivileged user if rules applied in child with `no_new_privs` |
| **CI fit** | Good on `ubuntu-24.04` / `ubuntu-latest`; probe ABI at test start |
| **If unavailable** | Skip restriction; log `isolation.mode=attribution_only`; rely on fence (document in event) |
| **events.jsonl** | On pull: existing `isolation_fence`. On spawn: optional `worker.sandbox_applied` `{ landlock_abi, compat, paths }`. On failed pre_exec: `worker.spawn_failed` with reason. Landlock denials are usually **silent** unless auditd; optional `worker.sandbox_self_test_failed` during CI |

**Caveats:** Does not stop **other host users**; same-UID **non-descendants** (sibling `ws` threads) unaffected. Does not replace git sparse-checkout or grant checks. Policy must include every writable path the worker legitimately needs (build caches, `/tmp`, toolchains).

---

## 2. Bubblewrap (`bwrap`) + mount / user namespaces

**What it is:** Low-level sandbox CLI constructing a fresh mount namespace (tmpfs root) plus optional user/pid/ipc/net/uts namespaces ([bubblewrap README](https://github.com/containers/bubblewrap/blob/main/README.md), [bwrap(1)](https://manpages.debian.org/trixie/bubblewrap/bwrap.1.en.html)).

Typical worker pattern (conceptual):

- `--unshare-user --unshare-pid --die-with-parent`
- `--ro-bind` system roots (`/usr`, `/lib`, `/etc` minimal)
- `--bind` `WORKSTATION_ROOT` → same path **read-write at book root**, then **`--ro-bind`** each `workers/<peer>/` (or hide peers entirely with `--bind` only `workers/<self>/` + shared areas)
- `--dev /dev`, `--proc /proc`, `--tmpfs /tmp` as needed

Reference layouts: [MXC bwrap backend](https://github.com/microsoft/mxc/blob/main/docs/backends/bwrap/bubblewrap-backend.md), [Codex `linux-sandbox`](https://github.com/openai/codex/blob/9a8730f3/codex-rs/linux-sandbox/src/bwrap.rs).

| Axis | Bubblewrap |
| --- | --- |
| **Enforces** | **Strong preventive** FS visibility (peers not mounted writable or not visible) |
| **Setup cost** | Medium–high: mount graph for each book layout; keep in sync with grants; subprocess `bwrap` before worker `sh` |
| **Privileges** | Unprivileged on Ubuntu when `kernel.unprivileged_userns_clone=1` (default on Debian/Ubuntu); no setuid needed |
| **CI fit** | `bubblewrap` package on runner images; CI must assert `bwrap --version` |
| **If unavailable** | Fall back to Landlock or attribution-only; log `isolation.mode=bwrap_missing` |
| **events.jsonl** | `worker.sandbox_applied` `{ backend: "bwrap", binds_summary }`; spawn failures as `worker.spawn_failed` |

**Caveats:** Security **is** the argument list — one wrong `--bind` exposes the book. Harder to express dynamic **per-pack** may-touch than Landlock path rules in-process. Overlaps with Landlock: many deployments pick **one** primary FS sandbox.

---

## 3. Plain Unix permissions (per-worker UID/GID or ACLs)

**Model A — separate Linux users per worker:**  
`workers/grok-01` owned `grok-01:ws`, mode `0750`; spawn worker with `setuid`/`setresuid` to `grok-01`. Peer dirs owned by other users → DAC denies writes.

**Model B — groups:** single `ws` user, per-worker supplementary group `w_grok01` with ACL `g:w_grok01:rwX` only on that tree.

| Axis | Unix DAC |
| --- | --- |
| **Enforces** | Preventive **only between different UIDs**; **no isolation** if all workers share the same UID as Prime |
| **Setup cost** | High ops: user provisioning, id mapping on CI, `chown` on register; fragile on shared runners |
| **Privileges** | **Often requires root or CAP_SETUID** helper to drop privileges — poor fit for default GitHub Actions user |
| **CI fit** | Poor unless CI creates ephemeral users and fixes ownership each test |
| **If unavailable** | N/A on shared UID hosts |
| **events.jsonl** | `worker.registered` could record `{ unix_user, gid }`; denials are not logged unless wrapped |

**Fit for Workshop:** conceptually clean for **dedicated hosts**, awkward for **unprivileged CI** and for books where Prime and workers share one checkout user (current `spawn_worker_process` model).

---

## 4. seccomp(-bpf)

**What it is:** Filters **syscalls**, not path arguments. Can block `openat`, `unlink`, etc. globally but **cannot** express “writable only under `workers/A`” without a supervising process and `SECCOMP_RET_USER_NOTIF` ([seccomp(2)](https://man7.org/linux/man-pages/man2/seccomp.2.html)).

| Axis | seccomp |
| --- | --- |
| **Enforces** | Coarse (e.g. no `mount`, no `ptrace`); **not** path-level peer isolation alone |
| **Setup cost** | Medium if paired with supervisor; high for correct FS policy |
| **Privileges** | `no_new_privs` + seccomp for self; some filters need CAP |
| **CI fit** | Fine as **hardening layer**, not primary isolation |
| **If unavailable** | Rare on Linux/x86 CI |
| **events.jsonl** | Only if supervisor logs denials → `worker.seccomp_trap` |

**Fit:** Complement Landlock/bwrap (reduce syscall attack surface), not a substitute for cross-worker write goal.

---

## 5. fanotify / inotify (after the fact)

**fanotify:** Filesystem-wide or mount-wide events (`FAN_MODIFY`, `FAN_OPEN`, …). Modes may require **mount-wide marks** and sufficient capability depending on class ([fanotify(7)](https://man7.org/linux/man-pages/man7/fanotify.7.html)).

**inotify:** Per-directory watches on `workers/*/`; sees creates/writes **after** they occur.

| Axis | fanotify / inotify |
| --- | --- |
| **Enforces** | **Detective only** — does not block writes (unless combined with fanotify `FAN_DENY` / permission events where supported) |
| **Setup cost** | Medium: watcher thread, debounce, map pid→worker (inotify does not give writer pid; fanotify can with `FAN_REPORT_PID_FID` on newer kernels) |
| **Privileges** | fanotify mount listener often needs **CAP_SYS_ADMIN** or FUSE-style setup — **weak on default CI user** |
| **CI fit** | Poor for mandatory enforcement; OK for experiments |
| **If unavailable** | Skip watcher |
| **events.jsonl** | Natural fit: `isolation.observe` `{ peer, path, op, pid? }` appended when a peer tree mutates during assignment |

**Fit:** Audit trail + Prime alerting; **does not meet “must not write”** unless paired with a preventive layer or immediate kill (still racy).

---

## 6. Attribution-only (current gate + Pass 20)

**What it is:** Fingerprint peer trees at pull; on `returns submit`, reject if idle peer trees changed; allow concurrent peer activity when attributed ([`verify_isolation_fence`](https://github.com/Amalgamour/Workshop/blob/work/cursor/src/gate/store.rs) + Pass 16/20 tests).

| Axis | Attribution-only |
| --- | --- |
| **Enforces** | **Policy at return**, not at write time; cross-write may exist on disk until submit |
| **Setup cost** | **Already shipped**; Pass 20 reduced false positives |
| **Privileges** | None |
| **CI fit** | Excellent |
| **If unavailable** | N/A |
| **events.jsonl** | **Native:** `isolation_fence` on pull; refusal returns JSON error to CLI — consider explicit `return.refused` event if not already logged |

**Gap vs goal:** A worker **can** still read/write peer files during the assignment (exfiltration, sabotage, race before submit). Detection helps accountability, not containment.

---

## 7. Hybrid recommendations (engineering note)

Practical stacks:

1. **Landlock in child `pre_exec`** (primary) + keep **isolation_fence** (safety net + WS-D6 narrative).
2. **bwrap** instead of Landlock when mount hiding is simpler than path rules (smaller books).
3. **seccomp** trim syscalls after FS sandbox is in place.
4. **fanotify** optional on dedicated hosts for observability → `events.jsonl`.

`events.jsonl` discipline (WS-D6): any new mechanism should emit **one append-only fact** per spawn (policy applied / degraded) and per refusal (already exit 3); avoid mutating pack views without a log line.

---

## Ranked recommendation (for Sub-prime / Director review)

1. **Landlock via Rust `landlock` crate in worker child `pre_exec`** — best CI fit, unprivileged, path rules match `workers/<id>/` vs peers; degrade with logged `attribution_only` on `ENOSYS`/`EOPNOTSUPP` unless Director orders hard-fail.
2. **Keep Pass 16/20 isolation_fence** — cheap backstop and documents attribution in the log; catches bypass of sandbox or non-worker tools touching the book.
3. **Bubblewrap wrapper** — alternative if Landlock policy becomes unwieldy (dynamic grants); treat mount list as security-critical code reviewed per release.
4. **seccomp hardening** — additive; syscall shrink for worker children only.
5. **fanotify/inotify observers** — optional audit to `events.jsonl`; not sufficient alone.
6. **Per-worker Unix users** — reserve for hardened single-tenant hosts; defer for standard Ubuntu CI.
7. **Attribution-only** — necessary baseline but **insufficient** for “must not write while active” without a preventive layer.

---

## Open questions for the Director (four-part format)

### DQ-1 — Fail-closed vs degrade when Landlock is missing

**Question:** On spawn, if Landlock is unsupported on the kernel, should `ws` **refuse to start** the worker, or **start with attribution-only** and append a explicit log event?

**Why it matters:** Workshop tests run on GitHub-hosted Ubuntu (Landlock usually present), but developers on older VMs or misconfigured kernels would hit this path; fail-closed protects the invariant; degrade preserves usability.

**Options:**

- **A — Fail-closed:** exit non-zero on `workers start` / assignment run; CI probes Landlock once per job.
- **B — Degrade:** spawn anyway; log `worker.sandbox_degraded`; rely on isolation_fence; Prime sees policy gap in the log.
- **C — Director flag:** `--require-sandbox` / config per book (strict in CI, degrade locally).

**Recommendation:** **C** defaulting to **fail-closed in CI** (`WORKSTATION_ROOT` test jobs) and **B** locally until Landlock probe is ubiquitous — record which mode applied in every spawn event.

---

### DQ-2 — Prevent writes to active peer trees, or only idle peers

**Question:** Should kernel sandbox **deny all writes** to `workers/<peer>/` even when peer B is mid-assignment, or mirror Pass 20 (allow peer’s own mid-work mutations)?

**Why it matters:** Strict deny matches the literal “A must not write into B’s folder”; Pass 20 allows B’s tree to change while B works, but **A** writing there is never legitimate.

**Options:**

- **A — Strict FS deny:** Landlock/bwrap never allows worker A to write any `workers/B/**` regardless of B’s state (simplest rule).
- **B — Match Pass 20 semantics:** only attribute B’s changes; still block A via sandbox (same as A in practice).
- **C — Attribution-only for active peers:** no kernel block; rely on fence (status quo for live writes).

**Recommendation:** **A/B equivalent for enforcement:** sandbox **always** blocks cross-worker writes; keep Pass 20 fence for **non-sandboxed** actors (Prime shell, bugs, `ws` itself).

---

### DQ-3 — Sandbox scope vs `file-permissions` / git may-touch

**Question:** Should Landlock/bwrap policy be derived **only** from `workers/<self>/` + grant paths, or **whole book minus peer workers**?

**Why it matters:** Workers legitimately write outside their tree (e.g. `src/` per pack grant); peers must stay forbidden; `.ws/gate/events.jsonl` is append-only via Prime, not worker.

**Options:**

- **A — Grant-derived rules:** compile may-touch + `WS_WORKER_ROOT` + tmp; minimal exposure.
- **B — Book-wide RW except `workers/*/peer`:** simpler but broader blast radius.
- **C — Worker tree only:** breaks normal builder flows that edit repo paths.

**Recommendation:** **A**, generated from the same structure as return-time `file-permissions` checks, with tests shared between grant validator and sandbox compiler.

---

### DQ-4 — Bubblewrap vs Landlock as the supported backend

**Question:** Should Workshop standardize on **one** external sandbox backend or support both?

**Why it matters:** Two backends double test matrix and documentation; bwrap hides paths Landlock must enumerate.

**Options:**

- **A — Landlock only** (Rust dependency, no `bwrap` binary).
- **B — bwrap only** (subprocess, no crate).
- **C — Landlock default, bwrap opt-in** for constrained environments.

**Recommendation:** **A** for `ws` core (fits Rust spawn, CI Landlock present); document **bwrap** as a reference pattern for operators who wrap `ws` externally.

---

## Five reflections (researcher)

1. **The gap is preventive, not forensic:** Pass 20 fixed attribution for concurrent workers, but `{WORKSTATION_ROOT}` still makes peer paths reachable from `sh` — the survey question is which sandbox fits `pre_exec` before that `sh`.
2. **Landlock matches CI reality:** GitHub Ubuntu kernels ship Landlock ABI 7–8 today; ABI 10 network rules are not required for the cross-worker **write** goal ([runner-images #15467](https://github.com/actions/runner-images/issues/15467)).
3. **WS-D6 wants honesty about degrade:** any spawn without sandbox should be an explicit log fact next to `isolation_fence`, not silent fallback.
4. **DAC per-user is the wrong default for shared-UID CI**, even though it reads well on paper; mount/LSM hiding matches how `spawn_worker_process` already works.
5. **Keep isolation_fence after sandbox:** kernels and policies have bugs; return-time refusal remains the contractual guarantee aligned with existing tests (`pass16_isolation.rs` must stay unweakened).

---

## Sources (URLs)

- Landlock kernel documentation: https://docs.kernel.org/7.2/userspace-api/landlock.html  
- Landlock ABI / kernel CI matrix: https://github.com/landlock-lsm/go-landlock/blob/main/.github/workflows/kernels.yml  
- Rust `landlock` crate: https://crates.io/crates/landlock , https://docs.rs/landlock/latest/landlock/  
- GitHub Actions Ubuntu kernel versions: https://github.com/actions/runner-images/issues/14748  
- Landlock ABI 10 on hosted runners (discussion): https://github.com/actions/runner-images/issues/15467  
- Bubblewrap README: https://github.com/containers/bubblewrap/blob/main/README.md  
- bwrap(1): https://manpages.debian.org/trixie/bubblewrap/bwrap.1.en.html  
- Example bwrap mount policy: https://github.com/microsoft/mxc/blob/main/docs/backends/bwrap/bubblewrap-backend.md  
- Codex linux-sandbox bwrap bindings: https://github.com/openai/codex/blob/9a8730f3/codex-rs/linux-sandbox/src/bwrap.rs  
- seccomp(2): https://man7.org/linux/man-pages/man2/seccomp.2.html  
- fanotify(7): https://man7.org/linux/man-pages/man7/fanotify.7.html  

Model: Cursor (researcher)
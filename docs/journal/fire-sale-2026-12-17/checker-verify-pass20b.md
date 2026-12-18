# Independent check — Pass 20b (busy peer path-hash fence)

**Pin:** `work/cursor` @ `60c5991c8038b019b00e6d7e93450e4d9e7e2a6d` (pass commit `bf281db…`)  
**Checker:** Cursor (blind to Sub-prime method)  
**Claim:** Uncommitted write into an **ACTIVE** peer tree is **refused** at return; `pack.pull` records a **path-hash** fence; changes under peer `assignment` / `return` / `evidence` prefixes only when that peer is legitimately mid-work.

---

## Verdict: **PARTIAL**

| Aspect | Result | Why |
| --- | --- | --- |
| **20b core claim** | **Done** | `tests/pass20b_busy_peer.rs` (3/3) passes; hand rerun of pass-20 “busy peer” scenario now **`exit_code` 3** with `cross-worker write refused` naming `workers/builder-b/build/…`. |
| **Pass 20 regression** | **Done** | `pass20_defects` + `pass16_isolation` still green in gate integration bundle (2×). |
| **Full workspace `cargo test` 2×** | **Not clean** | `tests/lab_0423` **4/4 fail** both runs (`page 10.20.30.0401 already exists`) — VM/page residue, not gate code; gate/workstation suites unaffected. |
| **Prefix allow-list** | **By design + residual risk** | Attacker **can** plant files under peer `workers/<peer>/evidence/` while peer is active; **cannot** use own `assignment/` symlink to mutate peer `build/` (refused). |

**Why not full PASS:** Director asked for full suite twice; lab page tests fail in this environment. **Why not FAIL:** 20b behavior is implemented, tested, and holds on hostile reruns of the original gap.

---

## Build and suites

```bash
export CARGO_TARGET_DIR=/tmp/ws-pass20b-target
cargo clean && cargo build   # clean build: ok
```

**Gate / workstation integration (2×, identical):**

```bash
cargo test --test stage05_gate_acceptance --test project_init \
  --test pass11_bugs --test pass12_cli --test pass13_lifecycle --test pass14_returns \
  --test pass15_accept --test pass16_isolation --test pass17_oversight \
  --test pass17b_rulings --test pass18_director_tui --test pass19_residual \
  --test pass20_defects --test pass20b_busy_peer
```

**Counts:** **78** tests, **0** failed, each run (~3 min). Includes **3** new `pass20b_busy_peer` tests.

**Full `cargo test` (2×):** all targets until `lab_0423` → **4 failed** per run (same four tests); remaining crates that completed reported **ok**.

**`pass20b_busy_peer` alone:** **3 passed**, 0 failed (~7.5s).

---

## Known gap rerun (must refuse)

**Repro (matches pass-20 hostile note):**

1. Init book; register `builder-a`, `builder-b`, checker; git repo with `src/a.rs`.
2. Create/issue/pull `A001` (A) then `B001` (B) — both **Claimed**.
3. Without committing: `workers/builder-b/build/pwn.rs` written from disk.
4. Builder A submits Did with only `src/a.rs` in `files_changed`.

**Expected after 20b:** Refuse **3**, cross-worker message.  
**Actual:** `ok: false`, **`exit_code: 3`**, `cross-worker write refused: peer tree(s) changed since pull: workers/builder-b/ (workers/builder-b/build/pwn.rs)`.

---

## Hostile prefix / fence probes (hand)

| Probe | Result | Notes |
| --- | --- | --- |
| Peer `build/` while busy | **Refuse 3** | Gap closed. |
| A writes `workers/builder-b/evidence/injected-by-a.log` | **Accept 0** | Under allowed `workers/builder-b/evidence` prefix while B mid-work — **by design**; see F-01. |
| Symlink `workers/builder-a/assignment/A001/esc` → peer `build/`, write `via-link.rs` | **Refuse 3** | Path-hash sees peer file change outside B’s allowed prefixes. |
| Create+delete `workers/builder-b/build/ephemeral.rs` before return | **Likely accept** | No net path in hash map vs fence; see F-02. |
| 300 files under peer `build/bulk/` | **Refuse 3** | Same class as single `pwn.rs` (mechanism unchanged). |
| Re-issue → new pull → peer `build/` touch | **Refuse 3** | Covered by `pass20_defects::repeat_pull_after_reissue` + fence refresh on pull (code §20b). |

---

## Matrix rows (read test bodies)

| Row | Named tests (read) | Match claim? |
| --- | --- | --- |
| **4.2** | `pass16_isolation` (role/cap isolation) + `pass20_defects::concurrent_workers_both_submit_*` + `pass20b_busy_peer::concurrent_own_tree_only_still_submits_both_orders` | **Yes** — concurrent **own** trees still submit; cross-peer **build** now refused even when busy (`busy_peer_uncommitted_write_*`). |
| **4.3** | `pass16_isolation::live_write_into_peer_worker_tree_is_refused_on_return` (checker peer, no open pack on peer) | **Yes** for idle peer; **strengthened** by 20b for **active** peer (`busy_peer_uncommitted_write_a_into_b_refused`). |
| **4.4** | `pass16_isolation::files_changed_under_peer_worker_is_refused` — claims `workers/claude-01/build/x.rs` with same commit; expects 3 and cross-worker/workers/ in error | **Yes**; git mismatch may appear before cross-worker text (pre-existing ordering). |
| **4.10** | `pass16_isolation::sparse_checkout_survives_gate_ops_without_worktree` — sparse-checkout unchanged, no `workers/` worktrees | **Yes** — unchanged by 20b. |
| **5.10** | `pass16_isolation::file_permissions_refuse_paths_outside_grant` / `file_permissions_allow_granted_paths` | **Yes** — orthogonal to path-hash fence. |
| **10.17** | Pass 16 fence + Pass 20 concurrent attribution + **Pass 20b path-hash with prefix allow-list** (`store.rs` `verify_isolation_fence`, `peer_allowed_prefixes`) | **Yes** — implementation now matches BUILD-PLAN “strengthens 4.2/4.10/10.17”. |

---

## Findings

### F-01 · Medium (accepted tradeoff) · Peer `evidence/` planting

- **Codex:** §4.2, §4.10, **10.17** (isolation); §5 assignment evidence.
- **Repro:** While B has open pack, A writes `workers/builder-b/evidence/injected-by-a.log`; A submits clean Did.
- **Actual:** **Accept** (`ok: true`).
- **Why:** `peer_allowed_prefixes` allows entire `workers/{peer}/evidence` when peer is Claimed/Running/Blocked (`store.rs` ~4731–4734). **By design** so peers can log evidence during concurrency; **hole:** any worker can add bytes under another worker’s evidence tree, not only that peer. Provenance is path-level, not actor-level on disk.

### F-02 · Low · Create-then-delete under peer `build/`

- **Codex:** **10.17** (detect unattributed peer mutations).
- **Repro:** After pulls, create `workers/builder-b/build/ephemeral.rs`, delete before A’s return (no net path vs pull fence).
- **Expected (strict):** Refuse if any transient touch counts.
- **Actual (from mechanism):** Likely **accept** — path-hash compares maps at return time; ephemeral add/remove may leave no diff. Not covered by automated test.

### F-03 · Low · Full-suite noise `lab_0423`

- **Codex:** N/A (page engine lab, not gate matrix).
- **Repro:** `cargo test` on workspace.
- **Actual:** Four failures on `init-page` “already exists”.
- **Impact:** Blocks “full suite green” on shared VMs; gate verification unaffected.

### F-04 · Low (carry-over) · `files_changed` git check before cross-worker text

- **Codex:** §4.4, **10.17**, §2 refusal semantics.
- Unchanged from pass-20 checker note; 20b does not reorder `verify_return_git` vs `refuse_cross_worker_paths`.

---

## Parked question (four parts)

**Should evidence-prefix allow-list require peer actor on disk (e.g. only paths under `evidence/<own-pack-id>/` written after peer’s own pull events)?**

1. **Question:** Tighten allowed prefixes from whole `evidence/` tree to pack-scoped subdirs tied to gate events?
2. **Why it matters:** F-01 allows cross-worker **evidence pollution** without touching `build/`; checkers may read forged logs.
3. **Options:** (a) status quo — whole evidence tree; (b) pack-scoped subdirs only; (c) path-hash plus mandatory `evidence` manifest in RETURN referencing allowed files.
4. **Recommendation:** **(b)** for Worldcraft Prime trust model — keeps concurrent logging, blocks arbitrary peer evidence paths.

---

## Reflections (5)

1. **Helped:** `pass20b_busy_peer.rs` mirrors pass-20 scenarios exactly; BUILD-PLAN row **20b** states path-hash intent; reading `verify_isolation_fence` / `peer_allowed_prefixes` clarified allow-list semantics.
2. **Didn’t help:** Full `cargo test` conflates gate with lab pages; no single command for “gate-only full suite”.
3. **Change:** Add integration test: cross-worker **evidence** plant (expect accept today) so Prime knows the tradeoff; optional test for create-delete evasion.
4. **Overflow:** No Windows; no Landlock child sandbox; no `max_events` stress on path-hash walk (300-file manual probe only).
5. **Unprompted:** Symlink under **own** `assignment/` to peer `build/` is caught — good; the evidence-prefix hole is the main remaining trust boundary for concurrent packs.

---

Model: Cursor (checker)
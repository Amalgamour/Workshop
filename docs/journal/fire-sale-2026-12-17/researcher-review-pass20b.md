# Design review: Pass 20b vs write-isolation survey

**Date:** 2026-12-17  
**Author:** Cursor (researcher)  
**Survey baseline:** `ab496efb` — [researcher-write-isolation-survey.md](./researcher-write-isolation-survey.md)  
**Pass 20b reviewed:** `work/cursor` @ `60c5991c8038b019b00e6d7e93450e4d9e7e2a6d` (implementation commit `bf281db0`, BUILD-PLAN row, `tests/pass20b_busy_peer.rs`, `tests/pass20_defects.rs` on same branch)  
**Note:** `START.md` (Codex layout doc cited in BUILD-PLAN) is not present on this branch; alignment is taken from BUILD-PLAN Pass 20b text and `src/gate/store.rs` gate notes (not edited in this review).

---

## What Pass 20b shipped

On **`pack.pull`**, the gate logs **`isolation_fence`** as per-peer **`path_hash_v1`** maps (relative path → SHA-256), plus legacy **`fp`** string fingerprint (`snapshot_peer_worker_trees` in `store.rs` @ `bf281db`).

On **`returns submit`**, `verify_isolation_fence`:

1. Diff each peer’s path map against the fence at pull time.
2. Build **`peer_allowed_prefixes`** from gate **`events.jsonl`** after `isolation_fence_n`: peer **`pack.pull`** / **`return.submit`** dirs, plus when the peer is mid-assignment (`Claimed`/`Running`/`Blocked`), broad roots `workers/<peer>/{assignment,return,evidence}`.
3. **Refuse exit 3** if any new/changed/deleted path under a peer tree is **not** under that peer’s allowed prefixes (names offending paths, up to six).
4. Legacy fences (string-only) still use Pass 20’s coarser “peer logged → whole tree OK” rule.

Tests: **`pass20b_busy_peer.rs`** — live `fs::write` into **`workers/builder-b/build/`** while B has an open pull still refuses A’s submit; own-tree evidence only still allows both submit orders. **`pass20_defects.rs`** retains idle-peer and concurrent-submit coverage from Pass 20.

---

## Case for the Sub-prime choice (return-time path attribution, not Landlock-first)

1. **Harness parity:** Pass 16/20/20b tests (and hostile probes) inject cross-writes with **`std::fs`** or shell, not only `ws`-launched workers. **Landlock in `spawn_worker_process` does not block those actors** — only descendants of the sandboxed child. Return-time verification is what actually fails the same tests the matrix requires (4.2 / 10.17).
2. **WS-D6 fit:** The fence is **materialized on `pack.pull` in the append-only log** and replayed into pack views; refusal stays a **gate policy** outcome with stable exit 3, without kernel capability probes in CI.
3. **Busy-peer gap closed in software:** Pass 20 wrongly treated “peer mid-work” as permission to change the **whole** peer tree; path-hash + prefix allow-list **narrows** legitimate concurrent mutation to assignment/return/evidence-shaped areas and **refuses `build/`** (and other) cross-writes while B is active — exactly what `pass20b_busy_peer` encodes.
4. **Operational cost:** No `landlock` dependency, no `bwrap` mount graphs, no fail-closed debates on ABI 7 vs 10 ([runner ABI discussion](https://github.com/actions/runner-images/issues/15467)); one code path for all Linux hosts.

---

## Case against (limits and trade-offs)

1. **Detective, not preventive:** A cross-write **succeeds on disk** until **`returns submit`** (or never, if the worker never returns). Exfiltration, sabotage, or poisoned files can exist for the whole assignment window.
2. **Actors outside `ws` spawn:** Prime shell, editors, second terminal, CI fixtures — same as tests — are **only** bound by return policy, not by kernel sandbox.
3. **Cost at scale:** Each submit re-hashes peer worker file trees (`path_hash_tree` walks all files). Large `build/` trees under peers (even idle) add latency; not kernel cost but real gate work.
4. **Legacy fence path:** Old string fingerprints + “peer logged → allow whole tree” remain looser for books created before `path_hash_v1`; migration is implicit on next pull with new fence shape.
5. **Checker pass 20** already noted **refusal ordering** (git mismatch before cross-worker text) — messaging, not policy ([checker-hostile-pass20.md](./checker-hostile-pass20.md)).

---

## Complementary? What Landlock would add on top

| Layer | Pass 20b (primary) | + Landlock on worker child |
| --- | --- | --- |
| **Enforces** | All writers eventually caught at return if they change peer paths outside allow-list | **Live** deny for `ws`-spawned `sh` and children on forbidden paths |
| **Harness / Prime** | Caught at return | **Not** caught live unless also sandboxed |
| **Cost** | Path diff + hash on submit | `pre_exec` policy build, ABI probe, grant sync, multithread `all_threads` ([`landlock` crate](https://docs.rs/landlock/latest/landlock/)) |
| **Host without Landlock** | Works | `ENOSYS` / disabled LSM — must **degrade** to 20b-only ([kernel docs](https://docs.kernel.org/7.2/userspace-api/landlock.html)); survey’s fail-closed vs degrade choice still applies **only if** Landlock is added |
| **events.jsonl** | `isolation_fence` on pull | Optional `worker.sandbox_applied` / `worker.sandbox_degraded` on spawn (survey DQ-1 territory) |

**Verdict on complementarity:** **Yes — defense in depth**, not substitutes. Pass 20b is the **contractual** enforcement that matches tests and non-`ws` writers; Landlock would **shrink the blast radius** for buggy or hostile **worker processes** between pull and submit. Sub-prime is right to ship 20b first; Landlock remains a **later optional layer**, not redundant.

---

## Prefix allow-list: residual holes (not “build/” only)

**Closed (proven by 20b tests):** Cross-worker writes into an active peer’s **`workers/<peer>/build/`** (and any path outside allowed prefixes) refuse exit 3.

**Residual design tension — writer vs path:**

- `peer_allowed_prefixes` is keyed to **which paths may change on the peer tree**, not **which OS user/actor wrote them**.
- When `peer_mid`, the list includes **broad roots** `workers/<peer>/assignment`, `…/return`, `…/evidence` (not only pack-specific subdirs from `pack.pull` body).
- Therefore, while B is active, **A can still place bytes under e.g. `workers/builder-b/evidence/B001/…` or `workers/builder-b/assignment/…`** and A’s submit may **accept** those changes as “attributed to peer activity,” even though B did not write them.

**Not a bypass for:**

- **`files_changed`** claiming `workers/<other>/…` (still refused separately).
- **`build/`**, `process.stdout`, `PROMPT.md`, peer `workers/<other>/` top-level junk outside the three prefixes.
- **Idle peer** trees (no mid-work): unchanged paths → refuse as before.

**Mitigations (design space, not decided here):** tighten to **pack-scoped** dirs from pull events only; require **gate log line per evidence write**; or add **Landlock** so A’s process cannot create files under B’s roots regardless of prefix algebra.

---

## Survey verdict (two sentences)

Pass 20b is the right **primary** enforcement for Workshop’s **return-time, log-backed** model and closes the **active-peer `build/`** hole Pass 20 opened; Landlock-first would **not** have satisfied harness-style tests without **still** keeping 20b. Optional Landlock remains valuable for **live containment** of `ws`-launched workers, with explicit degrade logging to `events.jsonl`.

---

## Updated Director questions (post-20b)

Prior **DQ-1–DQ-4** from the survey; items **dropped** where Pass 20b / BUILD-PLAN settled the primary direction.

### ~~DQ-2 (dropped)~~ — Active vs idle peer writes

**Settled by Pass 20b:** cross-worker changes outside **assignment/return/evidence** prefixes refuse even when the peer is active; idle peers remain strict. No further ruling needed unless policy is weakened.

### ~~DQ-4 (dropped as primary)~~ — Landlock vs bubblewrap as *the* backend

**Settled for now:** neither is primary; **path-hash return attribution** is the software enforcement (`bf281db` message, BUILD-PLAN Pass 20b). Bubblewrap/Landlock remain **optional future layers**.

---

### NQ-1 — Optional Landlock layer (replaces survey DQ-1)

**Question:** Should a later pass add **Landlock in the worker child** with **logged degrade** when unsupported, or explicitly **never** add kernel sandboxing?

**Why it matters:** 20b catches all writers at return; Landlock only changes **time-to-detection** and **disk side-effects** for `ws`-spawned processes.

**Options:**

- **A:** Add Landlock later; CI `HardRequirement` or probe; log `worker.sandbox_*` on spawn.
- **B:** Stay return-only permanently (simpler; accept disk window).
- **C:** Landlock only on dedicated hosts; CI stays 20b-only.

**Recommendation:** **C** for CI stability; **A** on opt-in `WS_REQUIRE_SANDBOX=1` jobs once policy compiler shares `file-permissions`.

---

### NQ-2 — Prefix granularity for mid-work peers (replaces survey DQ-2 tail / new)

**Question:** Should mid-work allow-list use **only** pull-recorded `assignment_dir` / `evidence_dir` / `return_dir` per pack, or keep **whole-tree** `workers/<peer>/evidence` roots?

**Why it matters:** Whole-tree prefixes fix concurrent evidence but allow **cross-worker poisoning** under those dirs (see §Prefix allow-list above).

**Options:**

- **A:** Pack-scoped prefixes only (stricter; may false-refuse if peers write shared evidence layout creatively).
- **B:** Keep 20b broad roots; rely on trust + return narrative.
- **C:** Broad roots + require append-only **evidence events** in the log for each file.

**Recommendation:** **A** or **C** if Codex 10.17 is read as “peer A must not write peer B’s tree”; **B** only if “must not” is interpreted as **build/repo** only.

---

### NQ-3 — Sandbox scope vs grants (survey DQ-3, still open if Landlock added)

**Question:** If Landlock is added, compile rules from **`file-permissions` + worker root** only, or **book minus peer workers**?

**Why it matters:** Miscompiled policy either breaks builds or re-opens peer writes.

**Options:** Survey DQ-3 options A/B/C unchanged.

**Recommendation:** **A** (grant-derived), shared with return-time checks — unchanged from survey.

---

### NQ-4 — Accept disk exposure until submit (new)

**Question:** Is **refuse-on-return** sufficient for Director security goals, or is **live prevention** a requirement for worker-launched processes?

**Why it matters:** 20b explicitly allows live writes that are later refused; Landlock/bwrap change the story only for sandboxed children.

**Options:**

- **A:** Return-only is sufficient (20b + Pass 16).
- **B:** Live prevention required for workers → Landlock/bwrap mandatory when `workers start` runs a command.
- **C:** Live prevention for production books only.

**Recommendation:** **A** matches shipped 20b; **B** if hostile worker models are in scope for Worldcraft MVP.

---

## Sources

- Pass 20b implementation: `bf281db0` on `work/cursor`  
- Survey: `ab496efb` — [researcher-write-isolation-survey.md](./researcher-write-isolation-survey.md)  
- Hostile Pass 20: [checker-hostile-pass20.md](./checker-hostile-pass20.md)  
- Fire sale log: [FIRE-SALE-2026-12-17.md](../FIRE-SALE-2026-12-17.md)  
- Landlock: https://docs.kernel.org/7.2/userspace-api/landlock.html  
- Rust landlock crate: https://docs.rs/landlock/latest/landlock/  

---

## Five reflections

1. **20b answers the survey’s “busy peer” scenario** in software; my ranked list’s #2 (“keep isolation_fence”) was the right backbone — Pass 20b ** upgraded** the fence from coarse fingerprint to path-hash + prefixes.  
2. **Landlock-first would not have closed the checker’s harness class** without identical return logic; the Sub-prime’s argument matches how the repo already tests isolation.  
3. **Complementarity is real:** Landlock is optional **narrowing** for `spawn_worker_process`, not a replacement for `events.jsonl` fences.  
4. **Prefix allow-list is the subtle part:** blocking `build/` is tested; **whole `evidence/` roots** may still admit cross-worker bytes until a Director choice on NQ-2.  
5. **START.md** should eventually restate Pass 20b semantics for humans; until it lands on the branch, BUILD-PLAN + gate inline notes are the standing design record.

Model: Cursor (researcher)
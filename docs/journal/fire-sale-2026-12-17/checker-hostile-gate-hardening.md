# Hostile check — gate hardening prototype

**Prototype pin (fixed):** `97606b529aa5dde7e78e312a5ee96ae402c00185` on `practice/fire-sale-2026-12-17-gate-hardening`  
**Checker review:** read-only on that commit (worktree build); **no** edits to prototype `src/` / `tests/`.  
**Refs:** Sub-prime README `docs/practice/fire-sale-2026-12-17-gate-hardening/README.md`; tests `tests/practice_gate_hardening.rs`; targets Checker F-01, F-03, F-04, F-02 option (b).

---

## Verdict: **PARTIAL**

| Area | Result | Why |
| --- | --- | --- |
| **F-01 / F-03 / F-04 (as tested)** | **Done** | Four practice tests pass 2×; truncation **without** meta sync → list + inspect + rebuild all refuse with truncated/incomplete wording; malformed tail refuses loudly. |
| **F-02 option (b)** | **Done** | Peer `files_changed` surfaces **`cross-worker`** text (not git-only). |
| **Honest path** | **Done** | Fresh bootstrap: list / inspect / events / rebuild all succeed; no false refusal in control probe. |
| **Hostile edges** | **Not done** | Coordinated log+meta tamper reopens list/inspect split; out-of-order `n` passes **`gate rebuild`**; `gate verify` catches sequence breaks only when invoked. |
| **Suite 2×** | **Done (scoped)** | `practice_gate_hardening` **4/4** twice; gate regression bundle **24/24** once (see below). `lab_0423` **4/4** on this VM (isolated count). |

**Why not PASS:** F-01’s goal is “no ghost success on list”; **synced truncation bypass** returns `ok: true` with **zero packs** while inspect still fails — Prime can read a healthy empty project. **Why not FAIL:** Core Checker scenarios from the journal are fixed and tested; gaps need Director/Q2-level choices, not a revert.

---

## Build and test counts

Environment: `unset WORKSTATION_ROOT`; `CARGO_TARGET_DIR=/tmp/gh-target`; build at prototype commit.

| Suite | Run 1 | Run 2 |
| --- | --- | --- |
| `cargo test --test practice_gate_hardening` | **4 passed**, 0 failed (~15s) | **4 passed**, 0 failed (~5s) |
| Gate regression bundle (`stage05_gate_acceptance`, `pass16_isolation`, `pass20_defects`, `pass20b_busy_peer`, `practice_gate_hardening`) | **24 passed**, 0 failed | *(single run logged; practice re-run above)* |
| `cargo test --test lab_0423` (page lab, **not** gate) | **4 passed**, 0 failed | — |

**Practice tests (bodies match F-xx):**

- `f01_truncated_log_list_and_inspect_agree_fail_closed` — truncate to 2 lines, assert list **and** inspect non-zero + truncated/incomplete text.
- `f03_rebuild_refuses_truncated_log` — rebuild non-zero; pack view file still on disk.
- `f04_malformed_tail_refuses_rebuild_loudly` — bad tail; malformed/repair message.
- `f02_cross_worker_files_changed_message_not_only_git_mismatch` — exit 3 + `cross-worker` in error.

---

## What held

- Truncation at line boundaries **keep=1..3** (of 4-line log): list and inspect **both** shell **1**, `ok: false`, same-fail.
- Mid-line JSON chop: list and inspect both fail closed.
- **Inflate** `meta.json` `next_event`: refuse with `truncated or incomplete` (meta ahead of log).
- Malformed appended event (Checker F-04 shape): rebuild refuses with repair guidance (practice test).
- Honest control after full workflow: **no** false refusal on list / inspect / rebuild.
- F-02 cross-worker message on peer `files_changed` path.

---

## Findings

### G-01 · High · Truncation + synced `meta.json` bypasses F-01/F-03

- **Maps to:** F-01, F-03 (original journal).
- **Repro:**
  1. Bootstrap through `packs pull` (pack `A001` exists; 4 event lines).
  2. Truncate `events.jsonl` to **first 2 lines**.
  3. Set `meta.json` `next_event` to **last kept `n` + 1** (matches short log).
  4. `ws packs list --json` → **`ok: true`**, shell **0**, **`packs: []`**.
  5. `ws packs inspect --id A001` → **`ok: false`**, `pack not found: A001`.
  6. `ws gate rebuild --json` → **`ok: true`** (rebuild from short log; stale view removed).
- **Expected:** Same fail-closed as unsynced truncation (list must not succeed while inspect cannot see the pack).
- **Actual:** **List succeeds with an empty project** — rediscovery of list/inspect disagreement under attacker-synced meta.
- **Severity:** High for automation that trusts `packs list` alone.

### G-02 · Medium · Out-of-order event `n` passes `gate rebuild`

- **Maps to:** F-04 / WS-D6 replay integrity.
- **Repro:** Swap `n` on first two JSONL lines (valid JSON, wrong sequence). `gate rebuild` → **`ok: true`**, shell **0**. `gate verify` → **`ok: false`**, sequence break.
- **Expected:** Rebuild/open should refuse unreplayable or sequence-broken logs (same as malformed tail).
- **Actual:** **Rebuild materializes views** without sequence check; verify is opt-in.

### G-03 · Low · Deflated `meta.next_event` does not alarm

- **Repro:** Set `meta.next_event` to **1** while full log remains.
- **Actual:** `packs list` succeeds (`ok: true`). Open replays full log and rewrites views — may be benign, but meta is not a integrity checksum.

### G-04 · Low · Concurrent activity during rebuild

- **Repro:** Thread appends `workers message` while main thread runs `gate rebuild`.
- **Actual:** Rebuild **ok**; no corruption observed in quick probe (`workers message` may not append gate events — inconclusive race, not a confirmed bug).

### G-05 · Info · Boundary keep=4

- With a **4-line** log, `keep=4` is full length; probes treated same as partial in script — full log honest path covered under **What held** separately.

---

## Parked question (four parts) — meta vs log integrity

**Beyond README Q2 (force rebuild):**

1. **Question:** Should `assert_log_complete_vs_meta` require a **cryptographic or counted checksum** (event count + last `n`) so truncating the log **and** editing meta cannot both align?
2. **Why it matters:** G-01 defeats the F-01 fix for any attacker with disk access to both files (or restore mistakes).
3. **Options:** (a) checksum/sidecar written only on append; (b) refuse when replayed pack count ≠ pack view file count even if meta matches; (c) list must error if `packs/` view files exist but replay yields zero packs.
4. **Recommendation:** **(c)** short term — if replay has 0 packs but `packs/*.json` exists, refuse; **(a)** for Stage 0.5 hardening.

---

## Reflections (5)

1. **Helped:** Practice tests encode the exact F-01–F-04 journal reproducers; README documents option (b) and parked Q1/Q2.
2. **Didn’t help:** Completeness check is **one-sided** (meta ahead of log only); hostile suite had to go beyond the four tests.
3. **Change:** Add practice test `truncate_and_sync_meta_list_must_fail` once Director picks G-01 policy.
4. **Overflow:** No Windows; no fuzz of append fsync; concurrent append test weak.
5. **Unprompted:** `gate verify` as the only sequence guard after rebuild is a footgun — document or fold verify into rebuild.

---

Model: Cursor (checker)
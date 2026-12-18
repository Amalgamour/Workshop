# Hostile test pass 20 — Checker report

**Target:** `work/cursor` @ `cb72758b3abd053d8b01a9ed2ce01179116dbfff` (Sub-prime pass 20)  
**Environment:** Linux, `sh`, `WS_BIN=target/debug/ws`, scratch roots under `/tmp` with `WORKSTATION_ROOT` set  
**Scope:** Probes only; no edits to `src/` or `tests/`. Throwaway script: `probes-hostile-pass20.sh` in this folder.

---

## Findings summary

| Sev | Count | One-line |
| --- | --- | --- |
| **High** | 1 | Truncated `events.jsonl` leaves stale pack **views** while `packs inspect` already fails — list/inspect disagree. |
| **Medium** | 2 | Cross-worker `files_changed` paths refused as **git mismatch** before isolation message; `gate rebuild` on truncated log **succeeds** and drops packs silently. |
| **Low** | 1 | Hand-appended invalid `pack.issue` tail line leaves `gate rebuild` in error until manual repair. |
| **Known (20b)** | 1 | Unattributed write into **ACTIVE** peer tree during concurrent open assignments — submit **accepts** (documented; not a new defect). |

**Total new findings:** 4 (excluding known 20b).

---

## F-01 · High · Stale pack view vs live store after `events.jsonl` truncation

**Codex:** §8 (gate record / rebuildable views), §2 (machine-readable truth; action vs state), BUILD-PLAN gate SoT (`events.jsonl` authoritative).

**Repro**

1. Bootstrap: `ws init`, register `builder-a` + checker, `git init` + empty commit, `packs create/issue/pull` for `A001`.
2. Copy `.ws/gate/events.jsonl` to backup; replace file with **first 2 lines only** (`head -n 2`).
3. `ws packs list --as codex-prime --json` → `ok: true`, pack still listed (count ≥ 1).
4. `ws packs inspect --id A001 --as codex-prime --json` → `ok: false`, **`exit_code: 2`**, `error: pack not found: A001` (shell exit **2**).
5. `ws events list --as codex-prime --json` → `ok: true` with **partial** event list (no error).

**Expected:** Any command that exposes pack state should agree; corruption of SoT should yield a single **refused/error** path (or force `gate rebuild` with explicit divergence), not “pack exists” in one API and “not found” in another.

**Actual:** **View file** used by `packs list` is stale; **store replay** used by `inspect` cannot find the pack. Prime automation can believe a pack is live while inspect/dispatch paths fail.

**Recovery:** Restore full `events.jsonl` from backup, then `ws gate rebuild --json`.

---

## F-02 · Medium · Cross-worker path in `files_changed` surfaces as git mismatch (check ordering)

**Codex:** §4 / §4.10 / requirement **10.17** (cross-worker isolation); §2 (stable refusal semantics for automation).

**Repro**

1. Two builders `builder-a`, `builder-b`; issue/pull `A001` for `builder-a` only; create `workers/builder-b/build/inject.rs` on disk (no git commit).
2. Build Did return with `files_changed: ["workers/builder-b/build/inject.rs"]` and valid commits matching repo (or same commit for empty diff).
3. `ws returns submit --id A001 --disposition Did --file … --as builder-a --json`.

**Expected:** Refusal **`exit_code: 3`** citing **cross-worker** / peer tree (per Pass 16 tests and 10.17).

**Actual:** **`exit_code: 3`** but `error` is **`files_changed does not match git diff … claimed=["workers/builder-b/…"] git=[]`** — git verification runs **before** `refuse_cross_worker_paths` in `returns_submit` (`store.rs`).

**Impact:** Security outcome is still refuse, but **message and classification drift** for Codex clients that key on `cross-worker` text; harder to distinguish grant violations from isolation violations.

---

## F-03 · Medium · `gate rebuild` succeeds on truncated SoT without corruption alarm

**Codex:** §8; GATE-RECORD (`ws gate rebuild`); §2 exit codes.

**Repro**

1. Same truncation as F-01 (keep 2 lines of `events.jsonl` after full workflow through `packs pull`).
2. `ws gate rebuild --as codex-prime --json` → **`ok: true`**, shell **0**.
3. `ws packs list --json` → pack count **0**.

**Expected:** Rebuild should **refuse** or return **error** when the event log is incomplete/truncated (checksum, tail event, or explicit “log corrupt”), not quietly materialize an empty project.

**Actual:** Rebuild treats partial log as **complete**; pack knowledge **vanishes** with success JSON.

---

## F-04 · Low · Invalid appended event breaks rebuild

**Codex:** §8; §2.

**Repro**

1. Normal pack issue; append one line to `events.jsonl`:  
   `{"kind":"pack.issue","actor":"codex-prime","seq":999999,"time":"2099-01-01T00:00:00Z","data":{"id":"ZZTOP"}}`
2. `ws gate rebuild --json` → `ok: false`, **`exit_code: 1`**, `pack.issue missing pack `.

**Expected:** Refuse append on write, or rebuild skips/quarantines bad tail with recoverable error.

**Actual:** SoT file can be poisoned from disk; rebuild fails until manual edit (acceptable but sharp edge for operators).

---

## Known gap (pass 20b) — not counted as new

**Concurrent ACTIVE peer tree write**

**Repro:** Issue/pull `A001` (`builder-a`) and `B001` (`builder-b`); while both open, write `workers/builder-b/build/inject.rs`; submit clean Did for `A001` with `files_changed: ["src/a.rs"]` only.

**Actual:** Submit **`ok: true`** (exit 0). `verify_isolation_fence` treats peer mid-work (`Claimed`/`Running`/`Blocked`) as allowed peer activity.

**Note:** Aligns with BUILD-PLAN pass 20 attribution fix for **false refusals**; pass **20b** addresses **uncommitted** peer writes. No new angle beyond “still accepts” — only reconfirmed.

---

## What held (selected)

| Area | Result |
| --- | --- |
| Concurrent submit **B then A** (peer evidence dirs touched) | Both **`exit 0`** |
| Repeat `packs pull` with filled `RETURN.json` | Byte-identical; `return_preserved: true` |
| Re-issue (`packs reject` → `issue`) + pull | Stale hash **refused**; fresh template `return_preserved: false` |
| Stale `pack_hash` in body without re-pull | **`exit_code: 3`** pack_hash mismatch |
| `return --file` outside `workers/<id>/` (incl. symlink to `/tmp`) | **`exit_code: 3`** path layout |
| Malformed JSON in worker assignment dir | **`exit_code: 4`** parse error |
| Did with all items `done: false` | **`exit_code: 3`** empty return |
| Idle peer tree write (no open pack for peer) | **`exit_code: 3`** cross-worker / peer tree changed |
| Wrong `--as` on submit | **`exit_code: 3`** only builder |
| Non-JSON extension for return file | **`exit_code: 4`** (per existing tests) |
| Garbage non-JSON line in `events.jsonl` | **`exit_code: 1`** on list/events (fail-closed) |
| Process exit codes | Match JSON `exit_code` when stdout not piped (e.g. empty Did → shell **3**) |

---

## Parked question (no Director ruling)

**Should `refuse_cross_worker_paths` run before `verify_return_git` for Did returns?**

1. **Question:** When `files_changed` names another worker’s tree, should isolation refusal win over git-diff mismatch?
2. **Why it matters:** Codex §4.10 automation and incident triage rely on stable refusal **text** and cause codes; false “git mismatch” obscures isolation attacks or mistakes.
3. **Options:** (a) Reorder checks — cross-worker first; (b) Keep order but add explicit `cross-worker` clause when claimed paths match `workers/<peer>/`; (c) Document git-first as intentional (clients must parse `claimed=` paths).
4. **Recommendation:** **(b)** — minimal change, preserves git integrity messaging while restoring 10.17-visible semantics.

---

## Reflections (5)

1. **Helped:** Pass 20 integration tests (`pass20_defects.rs`) plus BUILD-PLAN pass 20 notes gave exact concurrent/re-pull expectations; `EXIT-CODES.md` / JSON `exit_code` field made shell scripting verifiable.
2. **Didn’t help:** No single “hostile matrix” doc mapping probes → Codex row IDs (had to cross-walk BUILD-PLAN + requirements §4).
3. **Change:** Add an operator-visible **view/SoT divergence** check (or make `packs list` replay from `events.jsonl` like inspect) after any detected log read error.
4. **Overflow:** Did not run Windows, TUI, or process launch/stop; did not fuzz `max_events` cap or handoff export; no `git worktree` tricks (ASSUME-GATE-WORKTREE-1).
5. **Unprompted:** `packs list` vs `packs inspect` inconsistency after truncation is the highest-risk surprise for unattended Prime loops — worse than many return-file malformations because it presents **success** on list.

---

Model: Cursor (checker)
# Practice: gate hardening (fire sale Dec 17)

**Branch:** `practice/fire-sale-2026-12-17-gate-hardening`  
**Base:** `work/cursor` @ `60c5991…` (+ journal kickoff)  
**Nature:** PROTOTYPE for Director review — not a Stage 0.5 pass. Feature pause still holds on `work/cursor`.

Fixes the Checker’s hostile findings from `docs/journal/fire-sale-2026-12-17/checker-hostile-pass20.md` (commit `affe728`).

## What this prototype does

| ID | Finding | Prototype behavior |
| --- | --- | --- |
| **F-01** | `packs list` vs `inspect` disagree after `events.jsonl` truncation | `Store::open` refuses when `meta.json` `next_event` is ahead of the log (truncated SoT). List and inspect both fail closed with the same class of error — no ghost success on list. |
| **F-03** | `gate rebuild` succeeds on truncated log and drops packs | Same completeness check runs before views are wiped; rebuild refuses; pack view files remain. |
| **F-04** | Malformed tail breaks rebuild until hand repair | **Decision: refuse loudly** (non-zero exit, clear “malformed / repair events.jsonl” message). Why: the log is the only SoT (WS-D6); skipping a bad tail would silently diverge. Exit stays in the existing error path (open/rebuild → exit 1). |
| **F-02** | Cross-worker `files_changed` surfaces as git mismatch | Prototype shows **recommended option (b)** below; full reorder (a) parked for Director. |
| **Job3 / Checker verify F-01 / NQ-2** | Broad `workers/<peer>/evidence` roots allow A to plant bytes while B is active | **Prototype:** pack-scoped allow-list only (`workers/<peer>/{assignment,return,evidence}/<pack-id>/` from open packs + pull/return events in `events.jsonl`). Foreign paths under `evidence/` refuse exit 3. |
| **Job3 / create-then-delete** | Create then delete under peer `build/` leaves no net path-hash diff | **Stated limit** (not silently “fixed”): see Q4. Test documents accept-on-no-net-diff. |
| **G-01** | Truncate log **and** sync `meta.next_event` → list empty-ok, inspect miss, rebuild accepts | **Fixed:** before rewrite/wipe, refuse if pack/worker **view files** exist that a dry-replay of `events.jsonl` cannot produce (orphan views ⇒ log shorter than last honest materialization). Views remain rebuildable (WS-D6) — not a second work list. |
| **G-02** | Out-of-order event `n` passes `gate rebuild` | **Fixed:** `open` / `rebuild` run the same sequence check as `gate verify` and refuse with a sequence/repair message. |
| **G-03** | Deflated `meta.next_event` does not refuse | **Fixed:** `meta.next_event` must **equal** `last_n+1` (ahead = truncated; behind = deflated/incomplete). |
| **G-04** | Concurrent append during rebuild | **Parked / inconclusive** in Checker report — not claimed fixed here. |

**Why orphan views (not a second SoT):** Detection is a **count/presence check derived from replaying the one append-only record** against rebuildable view files that `write_views` already maintains. No parallel work list. Residual: truncate + sync meta **and** delete orphan views before open looks like an empty honest book (Q5).

## Parked Director questions

### Q1 — F-02 check ordering / refusal text

1. **Question:** When `files_changed` names `workers/<other>/…`, should isolation refusal win over (or replace) a git-diff mismatch message?
2. **Why it matters:** Codex §4.10 / 10.17 automation and triage key on stable refusal text; a pure git mismatch obscures isolation mistakes.
3. **Options:**
   - **(a)** Reorder: run `refuse_cross_worker_paths` before `verify_return_git` (changes which message appears when both would fire).
   - **(b)** Keep git-check order; if git fails *and* claimed paths include a peer `workers/<other>/` path, emit the existing cross-worker refusal text instead.
   - **(c)** Document git-first as intentional; clients parse `claimed=`.
4. **Recommendation:** **(b)** — this prototype implements (b). Minimal semantic change, restores 10.17-visible wording without reordering the whole Did pipeline. Adopt (a) only if the Director wants isolation to short-circuit git entirely.

### Q2 — Forced rebuild after acknowledged truncation

1. **Question:** After an operator confirms the log is intentionally short, should `gate rebuild --force` be allowed to rebuild views from the short log?
2. **Why it matters:** Recovery today is “restore the log”; some disaster drills may want an explicit force path.
3. **Options:** (a) no force — restore-only; (b) `--force` with a logged warning event; (c) separate `gate accept-truncated` Director command.
4. **Recommendation:** **(a)** for Stage 0.5 — keep fail-closed; force is a later ruling.

### Q3 — Pack-scoped vs whole evidence roots (Checker verify F-01 / Researcher NQ-2)

1. **Question:** While a peer is mid-assignment, may isolation allow changes under the whole `workers/<peer>/evidence` (and assignment/return) roots, or only under pack-scoped dirs recorded in the gate log / open packs?
2. **Why it matters:** Whole roots let worker A plant forged evidence under B’s tree without touching `build/`; checkers may trust polluted logs. Pack-scoped dirs keep concurrent own-pack evidence but refuse foreign paths.
3. **Options:**
   - **(a)** Pack-scoped prefixes only (stricter; may false-refuse creative shared layouts).
   - **(b)** Keep whole roots (Pass 20b tip) — concurrent easy, cross-worker evidence pollution allowed.
   - **(c)** Pack-scoped + require append-only `evidence.record` events per file (actor attribution in the log).
4. **Recommendation:** **(a)** — this job prototypes (a). Adopt (c) only if the Director wants actor-level evidence provenance beyond path prefixes.

### Q4 — Create-then-delete under a peer tree (Checker verify)

1. **Question:** Is create-then-delete under a peer’s `build/` (or other disallowed path) worth catching at return when the path-hash fence sees no net diff?
2. **Why it matters:** Ephemeral writes can still harm a live peer process or confuse operators; return-time hashing cannot see files that no longer exist.
3. **Options:**
   - **(a)** Stated limit: return-time fence cannot see ephemeral create+delete; rely on live prevention (Landlock) or accept the gap.
   - **(b)** Require per-write / inotify-style events in `events.jsonl` (new event kinds — second stream of truth unless carefully designed as the same log).
   - **(c)** Periodic peer digests appended to the log (still misses gaps between digests).
4. **Recommendation:** **(a)** for this prototype — document the limit honestly. Detection that invents a second write-log would violate WS-D6 unless every write is a first-class gate event (Director ruling). Landlock remains the live-prevention path (still deferred).

### Q5 — Meta integrity beyond orphan-view detection (Checker parked question)

1. **Question:** Should `meta.json` also carry a **checksum/count derived from `events.jsonl`** (e.g. sha256 of the log bytes, or last `n` + line count) so truncating the log *and* deleting view files still fails closed?
2. **Why it matters:** G-01’s orphan-view check stops list/inspect split when views remain; an attacker who truncates, syncs meta, **and** removes `packs/*.json` still gets an empty-looking project.
3. **Options:**
   - **(a)** Store `events_sha256` (or count+last_n) in meta on every append — still derived from the one log; attacker must recompute. Empty-after-delete still looks honest unless the digest is also sealed inside the last event.
   - **(b)** Hash-chain each event (`prev_hash` in the append-only record) — stronger; bigger format change.
   - **(c)** Keep orphan-view check only (this prototype); document residual when views are deleted with the log.
4. **Recommendation:** **(c)** for this job (fixes the Checker repro as written); **(a)** next if Director wants meta to be a derived integrity seal without a format bump; **(b)** only with an explicit Codex/WS-D6 ruling.

## Tests

`tests/practice_gate_hardening.rs`:

- `f01_truncated_log_list_and_inspect_agree_fail_closed`
- `f03_rebuild_refuses_truncated_log`
- `f04_malformed_tail_refuses_rebuild_loudly`
- `f02_cross_worker_files_changed_message_not_only_git_mismatch`
- `g01_synced_truncation_list_inspect_rebuild_fail_closed`
- `g02_out_of_order_n_refuses_rebuild`
- `g03_deflated_meta_next_event_refuses`

`tests/practice_concurrency_holes.rs` (job 3):

- `evidence_plant_outside_peer_open_pack_dir_is_refused`
- `own_pack_scoped_evidence_still_submits_both_orders`
- `create_then_delete_under_peer_build_is_stated_limit_no_net_diff`

## Not in scope

Landlock, new Codex rows, merging into `work/cursor` / `prima/build`, PR creation.

Model: Cursor (sub-prime)

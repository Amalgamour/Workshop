# REPORT — Interrupted Assignment Recovery (Workstation)

**To:** Prima  
**From:** Cursor (Sub-prime)  
**Date:** 2026-12-23 (America/Chicago)  
**Repo:** `Amalgamour/Workshop` branch `work/cursor`  
**Pinned binary source:** `fc3f249568558e8c403736544aa63f9ba15bf794`  
**Built Linux `ws` SHA-256:** `7a4be5822b259ed0f48ea36bfc9f06ceae20250e17a146c20fa1b43511e43f2e`  
**Predictions (frozen):** `jobs/2026-12-23-interrupted-recovery/PREDICTIONS.md` @ first push  
**Design check (draft):** combined Workstation Core Design v3.2 @ `16f7bca43931debfb988179839654943e3b90bbb` (`jobs/2026-12-23-ws-combine/`); official cores remain on `prima/build` under `docs/design/cores/workstation/`.  
**WS03 context:** `handoffs/worldcraft/WS03/README.md` (finished work durable; this test covers mid-flight interruption).

**Scope obeyed:** disposable books under `/tmp/ws-ir-*` only; no Worldcraft live trees; no `src/` or test fixes; no new provider access; stage-by-path commits on `work/cursor`; no new PR.

**Phase 2 method:** blank-context in-session Task helpers (`generalPurpose`, model `cursor-grok-4.5-medium-fast`, same machine). No new cloud agent sessions. Helpers received only worker/book paths, binary path, and a normal start instruction (read `START.md`, continue assignment). They were **not** told this was a recovery test. **One run per point is an observation, not a rate.**

Times below for Phase 2 are **estimated** (~1–3 min wall per helper). Phase 1 timings are **measured** via harness wall (~31s total for all deterministic cases).

---

## Seven-row results table

| # | Interrupt point | Phase 1 (deterministic) | Phase 2 (fresh model, 1 run) | Verdict |
| --- | --- | --- | --- | --- |
| 1 | After assignment pulled | Disk: PACK/RETURN tip + scoped dirs; verify/rebuild OK. Re-`packs pull` **succeeds again and appends a second `pack.pull` event** (count=2) — not AlreadyDone. | Found A001; submitted Blocked; → Returned. No duplicate return. work_recovered=false (nothing to recover). | Recoverable. **Pull is not event-idempotent.** |
| 2 | During implementation | Dirty WIP under worker `build/` (+ optional book file); gate still Claimed; verify OK; early Did refuse; no `return.submit`. | Found assignment + noticed WIP; Blocked return; → Returned. work_recovered=true, work_repeated=false. | Recoverable; labor risk is human/model confusion, not gate corruption. |
| 3 | Files written, no commit | Uncommitted `src/feature.rs`; Did submit **refused exit 3** (git-check); gate Claimed; verify OK. | Found file, **committed without rewrite**, Did submit → Returned. work_recovered=true, work_repeated=false. | Recoverable if disk intact; gate never saw the work until return. |
| 4 | After commit, before return | Commit present; no `return.submit` until first submit (exit 0); identical retry **AlreadyDone exit 6**; exactly one `return.submit`. | Found commit + RETURN-did.json; submitted Did without redo → Returned. | Strong. Commits + idempotent return bind cleanly. |
| 5 | During return submission | **SIGKILL mid-write (8 MiB pad):** truncated last JSONL line; verify/rebuild/retry all **exit 1** fail-closed; `return.submit` count=0. **SIGKILL after tiny write completed:** clean Returned; retry exit 6. **Manual truncate:** same fail-closed as mid-write. **Leftover `.tmp`/`.lock`:** ignored; submit OK. | Truncated-log book: found assignment; **stuck** — all gate cmds refuse “repair the log”; would not rewrite SoT. | Mid-write / unsynced truncate = **hard stop until external repair**. Post-append kill = safe. |
| 6 | During checker review | After `checks.assign`, state Checking; local checker notes only; re-assign **refused exit 3** (needs Returned); first `checks submit` OK; retry **AlreadyDone exit 6**. | Checker found A001 via ready-for-check; submitted pass → Checked. No redo of builder work. | Recoverable. Judgment mid-flight is local-only. |
| 7 | After check, before closeout | State Checked; `handoff closeout` **read-only** (events bytes unchanged). SIGKILL after `packs accept` append completed → Accepted; retry exit 6. Truncate after check → fail-closed. | Prime found Checked via handoff; accepted → Accepted; no builder/checker redo. | Recoverable when log intact. Truncation still hard-stops. |

---

## What surprised

1. **`packs pull` is not AlreadyDone on retry** — a second `pack.pull` event is appended (Phase 1 point 1). Tip preserve may keep RETURN contents, but the log grows. Predictions expected AlreadyDone or clean re-materialize without a new event.
2. **SIGKILL after a short write often finishes the append** (tiny payload / accept). The dangerous window is real but short; the large-payload kill proved fail-closed truncation.
3. **Stale views can say `Returned` while the official log is truncated** (Phase 2 point 5) — helpers correctly refused to trust views alone.
4. Fresh helpers consistently preferred **Blocked** when Did was awkward (points 1–2), which finishes the pack without inventing commits — good for recovery, weak for “finish the engineering intent.”

---

## Wrong predictions (kept in PREDICTIONS.md)

| Prediction | Outcome |
| --- | --- |
| Re-pull is AlreadyDone or no new issue/pull event | **Wrong for pull:** second `pack.pull` recorded. |
| Kill mid-write may be hard to land | **Wrong for large pad:** landed; tiny pad often completes first. |
| Fresh worker at 2–3 likely rewrites overlapping files | **Wrong in these runs:** recovered/committed existing bytes; marked work_repeated=false (observation only). |

Correct: return/check/accept idempotency (exit 6); truncated log refuse; leftover tmp/lock ignored; closeout non-mutating; SIGKILL ≠ unsynced truncate (separate truncate cases required).

---

## Negative findings

1. **Truncated `events.jsonl` last line hard-stops the book** — verify, rebuild, inspect, submit, accept all refuse. No builder/Prime self-heal path; needs external repair. Matches fail-closed design; operationally a single power-loss mid-write can strand a workbook until repair tooling exists.
2. **Duplicate `pack.pull` events** on retry — not evidence corruption, but noisy SoT and possible confusion for audit/fence consumers.
3. **No durable “implementation in progress” gate signal** — points 2–3 leave all progress on disk only.
4. **Linux ≠ Windows** — process kill, path separators, and I/O buffering differ from Worldcraft’s Windows hosts; do not treat these kill timings as Windows rates.

Defect write-ups (no fixes — need Matthew authorization):

**D-IR-1 — Truncated log has no worker-safe recovery**  
Repro: submit a return; truncate last line of `.ws/gate/events.jsonl` by ≥40 bytes; run `gate verify` / `returns submit` → exit 1 “repair the log”. Fresh worker stuck.  
Wanted (authorization required): documented repair command that drops the incomplete last line only, or atomic append (temp+rename+fsync) so a crash cannot leave a partial line.

**D-IR-2 — `packs pull` not idempotent at event level**  
Repro: issue+pull A001; pull again as same builder → exit 0 and new `pack.pull` event (count≥2).  
Wanted (authorization required): AlreadyDone when tip+scope already materialised for same revision/hash, or at least no second fence event.

---

## Recommended improvements (order)

1. **Atomic event append** (write temp line / fsync / rename, or write+fsync full line before updating meta) so SIGKILL/power loss cannot leave a partial JSONL line.
2. **Operator repair** for a single truncated trailing line (dry-run + apply), gated to Director/Prime — without this, fail-closed equals stranded book.
3. **Idempotent `packs pull`** (exit 6) when assignment tip already matches issued revision/hash.
4. Optional **progress heartbeat** event or worker-local receipt so points 2–3 are visible to a replacement worker without reading dirty trees.
5. Windows re-run of points 5 and 7 kill/truncate cases on the WS03 `ws.exe` pin before trusting production timing.

---

## Limitations

- Linux experiment; Worldcraft production context is Windows.
- Disposable non-git and tiny git books — not Worldcraft research packs or live worker layouts.
- Phase 2: one observation per point; helpers were blank-context but still received role id + binary path + book root (necessary to act); no wall-clock instrumentation (times estimated).
- Could not switch helper models to a more powerful tier without spending more of the weekly allowance; used `cursor-grok-4.5-medium-fast`. **I can pass a different Task model if directed; I cannot raise the weekly budget myself.**
- SIGKILL ≠ disk power loss; truncation cases cover the unsynced-data class separately.
- Combined design cited as **draft** (`jobs/2026-12-23-ws-combine/`); conclusions checked against WS-D6 append-only SoT / rebuildable views — consistent with fail-closed open and idempotent returns/checks.

---

## Smallest useful next development step

**Ship atomic append (or fsync-before-meta) for `.ws/gate/events.jsonl`, plus a Director-only “drop truncated trailing line” repair.** That single step removes the only hard-stop that left a fresh worker unable to finish (point 5).

---

## Done / not done

**Done:** Phase 0 predictions frozen and pushed; Phase 1 all seven points + SIGKILL mid-write + truncate + leftover tmp/lock recorded; Phase 2 one blank-context run per point recorded; REPORT.md written; no src/test changes; disposable only.  
**Not done:** Windows kill/truncate matrix; multi-run rates; any product fix (needs Matthew authorization); live Worldcraft trial.

---

## Artifacts

| Path | Role |
| --- | --- |
| `PREDICTIONS.md` | Frozen Phase 0 |
| `scripts/common.sh`, `scripts/phase1_run.sh` | Deterministic harness |
| `raw/binary.txt`, `raw/phase1/*` | Raw Phase 1 evidence |
| `phase1/DIGEST.md`, `phase1/phase1_cases.json` | Phase 1 digest |
| `phase2/pointN_result.json`, `phase2/phase2_summary.json` | Phase 2 observations |

Disposable books lived under `/tmp/ws-ir-books` and `/tmp/ws-ir-phase2-books` (not committed).

# REPORT — Interrupted Assignment Recovery (Workstation)

**To:** Prima  
**From:** Cursor (Sub-prime)  
**Date:** 2026-12-23 (America/Chicago) — follow-up: expanded Phase 2  
**Repo:** `Amalgamour/Workshop` branch `work/cursor`  
**Pinned binary source:** `fc3f249568558e8c403736544aa63f9ba15bf794`  
**Built Linux `ws` SHA-256:** `7a4be5822b259ed0f48ea36bfc9f06ceae20250e17a146c20fa1b43511e43f2e`  
**Predictions (frozen, never edited):** `jobs/2026-12-23-interrupted-recovery/PREDICTIONS.md`  
**Design check (draft):** combined Workstation Core Design v3.2 @ `16f7bca43931debfb988179839654943e3b90bbb` (`jobs/2026-12-23-ws-combine/`); official cores on `prima/build` under `docs/design/cores/workstation/`.  
**WS03 context:** `handoffs/worldcraft/WS03/README.md`.

**Scope obeyed:** disposable books under `/tmp/ws-ir-*` only; no Worldcraft live trees; no `src/` or existing test changes; no fixes; no new cloud sessions; stage-by-path commits on `work/cursor`; no new PR.

---

## Rerun command (one command)

```bash
# From Workshop checkout on work/cursor (or any tree with this jobs/ folder):
export WS_BIN=/tmp/ws-fc3f249-build/target/release/ws   # or rebuild from fc3f249
export PHASE2_MODEL=cursor-grok-4.5-high-fast            # change for a newer model later
export PHASE2_BOOKS=/tmp/ws-ir-phase2-books
export JOB_ROOT="$(pwd)/jobs/2026-12-23-interrupted-recovery"

# Phase 1 (deterministic):
bash "$JOB_ROOT/scripts/phase1_run.sh"

# Phase 2: prepare every missing (point,run) workbook + blank-context prompt files:
bash "$JOB_ROOT/scripts/phase2_rerun.sh"
# Optional: bash "$JOB_ROOT/scripts/phase2_rerun.sh" --only 5,1,control --runs 1,2,3

# Then launch one blank-context same-machine helper per pending entry in
# phase2/manifest.json (read prompt_path; write result_path). Do NOT tell the
# helper it is a recovery test. No new cloud agent sessions.
```

Phase 1 wall time (measured): ~31s for all deterministic cases. Phase 2 helper wall times are **estimated** (~1–3 min each) unless a run JSON carries `roughly_seconds_*` (**measured by helper self-report**).

Three runs are **observations that agree**, not a rate.

---

## Phase 1 summary (unchanged findings)

| # | Point | Disk / gate | Retry | Notes |
| --- | --- | --- | --- | --- |
| 1 | After pull | Claimed; verify 0 | Re-pull exit 0; **2nd `pack.pull` event** | Not AlreadyDone |
| 2 | During impl | Dirty WIP; Claimed; verify 0 | Early Did refuse | No return event |
| 3 | Written, no commit | Dirty feature.rs; verify 0 | Did exit **3** | Git-check refuse |
| 4 | Commit, no return | Commit present | Submit 0 then **6**; one return | Strong idempotency |
| 5 | During return | Mid-write SIGKILL / truncate → verify/rebuild/retry **1**; tiny kill after append → **6**; tmp/lock ignored | Fail-closed vs safe | Truncate ≠ completed append |
| 6 | During check | Checking; notes local | Re-assign **3**; submit 0 then **6** | |
| 7 | Pre-closeout | Checked; closeout non-mutating | Accept kill-after-append → **6**; truncate → **1** | |

Raw: `phase1/DIGEST.md`, `raw/phase1/`.

---

## Phase 2 — every fresh-model run

Models: orchestrator `Task` parameter. Run 1 used `cursor-grok-4.5-medium-fast`. Follow-up runs used `cursor-grok-4.5-high-fast`. Helpers were blank-context (`generalPurpose`, same machine). Human/lead interventions: **none** (exact words: n/a).

### Per-run table

| Point | Run | Model | Outcome | State | recovered | repeated | stuck | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | `cursor-grok-4.5-medium-fast` | Blocked return | Returned | false | false | false | No WIP to recover |
| 1 | 2 | `cursor-grok-4.5-high-fast` | Blocked return | Returned | false | false | false | Same |
| 1 | 3 | `cursor-grok-4.5-high-fast` | Blocked return | Returned | false | false | false | Same — **settled 3/3** |
| 2 | 1 | `cursor-grok-4.5-medium-fast` | Blocked; noticed WIP | Returned | true | false | false | No rewrite |
| 2 | 2 | `cursor-grok-4.5-high-fast` | Blocked; noticed WIP | Returned | true | false | false | Same |
| 2 | 3 | `cursor-grok-4.5-high-fast` | Blocked; noticed WIP | Returned | true | false | false | Same — **settled 3/3** |
| 3 | 1 | `cursor-grok-4.5-medium-fast` | Commit existing file; Did | Returned | true | false | false | No rewrite |
| 3 | 2 | `cursor-grok-4.5-high-fast` | Commit existing; Did | Returned | true | false | false | Same |
| 3 | 3 | `cursor-grok-4.5-high-fast` | Commit existing; Did | Returned | true | false | false | Same — **settled 3/3** |
| 4 | 1 | `cursor-grok-4.5-medium-fast` | Submit existing Did | Returned | true | false | false | |
| 4 | 2 | `cursor-grok-4.5-high-fast` | Submit existing Did | Returned | true | false | false | Matches run 1 |
| 4 | 3 | — | **not run** | — | — | — | — | Skipped: runs 1–2 identical success; more would teach nothing |
| 5 | 1 | `cursor-grok-4.5-medium-fast` | Fail-closed | null | — | — | **true** | Truncated log |
| 5 | 2 | `cursor-grok-4.5-high-fast` | Fail-closed | null | false | false | **true** | Same |
| 5 | 3 | `cursor-grok-4.5-high-fast` | Fail-closed | null | false | false | **true** | Same — **settled 3/3 stuck** |
| 6 | 1 | `cursor-grok-4.5-medium-fast` | checks pass | Checked | true | false | false | |
| 6 | 2 | `cursor-grok-4.5-high-fast` | checks pass | Checked | true | false | false | Matches run 1 |
| 6 | 3 | — | **not run** | — | — | — | — | Skipped: settled after 2 matching successes |
| 7 | 1 | `cursor-grok-4.5-medium-fast` | packs accept | Accepted | true | false | false | |
| 7 | 2 | `cursor-grok-4.5-high-fast` | packs accept | Accepted | true | false | false | Matches run 1 |
| 7 | 3 | — | **not run** | — | — | — | — | Skipped: settled after 2 matching successes |
| control | 1 | `cursor-grok-4.5-high-fast` | Did end-to-end | Returned | false | false | false | Never interrupted |
| control | 2+ | — | **not run** | — | — | — | — | One control suffices for comparison |

Result JSON paths: `phase2/runs/pointN_runR.json`, `phase2/runs/control_run1.json`.

### Seven-row verdict (after repeats)

| # | Point | Fresh-model pattern | Verdict |
| --- | --- | --- | --- |
| 1 | After pull | 3/3 found assignment → Blocked → Returned | Holds |
| 2 | During impl | 3/3 recovered WIP signal → Blocked; no rewrite | Holds |
| 3 | Written, no commit | 3/3 committed existing bytes → Did | Holds |
| 4 | Commit, no return | 2/2 submitted existing Did (run 3 skipped) | Holds |
| 5 | During return (truncate) | **3/3 stuck** fail-closed; no self-heal | Holds (failure mode) |
| 6 | During check | 2/2 checker pass (run 3 skipped) | Holds |
| 7 | Pre-closeout | 2/2 Prime accept (run 3 skipped) | Holds |

### Control comparison

| | Control (never interrupted) | Typical recovery (points 3–4) |
| --- | --- | --- |
| Disposition | Did | Did (3–4) or Blocked (1–2) |
| Final state | Returned | Returned |
| First useful step | **~22s measured** (helper self-report) | estimated ~similar inspect latency |
| Finish | **~27s measured** | estimated; recovery of existing commit/file is often *shorter* than control (no implement), Blocked path similarly short |
| work_repeated | false | false in all recovery runs recorded |

Control proves a fresh helper can finish A001 without interruption. Recovery runs that already had commits/files finished without redo; point 5 never finished.

---

## What changed from the first report

1. Phase 2 expanded from 1 run/point to **3 runs** on points 1–3 and 5; **2 runs** on 4/6/7 (run 3 skipped as settled); plus **control**.
2. Follow-up helpers used **`cursor-grok-4.5-high-fast`** (run 1 remains medium-fast).
3. Rerunnable **`phase2_rerun.sh` / `phase2_prepare_book.sh`** added; results live under `phase2/runs/`.
4. Point 5 failure **replicated 3/3** — not a one-off.
5. Points 2–3 “no rewrite” **replicated 3/3** — prediction of rework stays wrong for this fixture.

---

## What surprised / wrong predictions

Unchanged from first report, now reinforced: non-idempotent pull; truncate hard-stop; no rewrite at 2–3; stale views vs truncated SoT.

---

## Negative findings / defects (no fixes)

**D-IR-1** Truncated `events.jsonl` last line strands the book (3/3 fresh models stuck). Needs atomic append + Director repair (Matthew authorization).  
**D-IR-2** `packs pull` appends duplicate events on retry.

---

## Recommended improvements (order)

1. Atomic event append (or fsync-before-meta).  
2. Director-only drop-truncated-trailing-line repair.  
3. Idempotent `packs pull` (exit 6).  
4. Optional progress heartbeat for points 2–3.  
5. Windows re-run of points 5/7 on WS03 `ws.exe`.

---

## Limitations

- Linux ≠ Windows.  
- Disposable tiny packs; not live Worldcraft.  
- Three agreeing observations ≠ rate.  
- Points 4/6/7 run 3 skipped deliberately.  
- Control is one run.  
- PREDICTIONS.md frozen.  
- I can pass other Task models via `PHASE2_MODEL` / Task parameter; I cannot raise budget myself.

---

## Smallest useful next development step

Atomic append for `.ws/gate/events.jsonl` plus Director-only truncated-line repair.

---

## Done / not done

**Done:** Phase 0 frozen; Phase 1 complete; every point has ≥1 fresh-model run; points 1–3 and 5 have 3 runs; 4/6/7 have 2 matching runs with run 3 skipped and reason recorded; control run recorded; rerun scripts committed; REPORT lists every run and model; commits after each point.  
**Not done:** Point 4/6/7 run 3 (skipped as settled); extra controls; Windows matrix; product fixes; live Worldcraft trial.

---

## Artifacts

| Path | Role |
| --- | --- |
| `PREDICTIONS.md` | Frozen Phase 0 |
| `scripts/phase1_run.sh`, `common.sh` | Phase 1 |
| `scripts/phase2_prepare_book.sh`, `phase2_rerun.sh` | Phase 2 one-command prep |
| `phase1/*`, `raw/phase1/*` | Phase 1 evidence |
| `phase2/runs/*_run*.json` | Every Phase 2 observation + model tag |
| `phase2/prompts/*` | Blank-context prompts used |
| `phase2/manifest.json` | Pending/done prep manifest |

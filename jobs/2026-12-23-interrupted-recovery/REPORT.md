# REPORT — Interrupted Assignment Recovery (Workstation)

**To:** Prima  
**From:** Cursor (Sub-prime)  
**Date:** 2026-12-23 (America/Chicago) — fair-git correction for points 1–2  
**Repo:** `Amalgamour/Workshop` branch `work/cursor`  
**Pinned binary source:** `fc3f249568558e8c403736544aa63f9ba15bf794`  
**Built Linux `ws` SHA-256:** `7a4be5822b259ed0f48ea36bfc9f06ceae20250e17a146c20fa1b43511e43f2e`  
**Predictions (frozen, never edited):** `jobs/2026-12-23-interrupted-recovery/PREDICTIONS.md`  
**Design check (draft):** combined Workstation Core Design v3.2 @ `16f7bca43931debfb988179839654943e3b90bbb` (`jobs/2026-12-23-ws-combine/`); official cores on `prima/build` under `docs/design/cores/workstation/`.  
**Code cited at pin:** `src/gate/store.rs` `append` ~L225–L268; log checks ~L6304–L6431.

**Scope obeyed:** disposable books under `/tmp/ws-ir-*` only; no Worldcraft live trees; no `src/` or existing test changes; no fixes; no new cloud sessions; stage-by-path commits on `work/cursor`; no new PR.

---

## Rerun command (one command)

```bash
export WS_BIN=/tmp/ws-fc3f249-build/target/release/ws   # rebuild from fc3f249 if needed
export PHASE2_MODEL=cursor-grok-4.5-high-fast
export PHASE2_BOOKS=/tmp/ws-ir-phase2-books
export PHASE2_ISOLATED_RESULTS=/tmp/ws-ir-helper-results
export JOB_ROOT="$(pwd)/jobs/2026-12-23-interrupted-recovery"

bash "$JOB_ROOT/scripts/phase1_run.sh"
bash "$JOB_ROOT/scripts/phase2_prepare_book.sh" 1g 1   # also: 1g 2, 2g 1, 2g 2
# Launch one blank-context same-machine helper with the prompt file under phase2/prompts/
# Helper must write ONLY to PHASE2_ISOLATED_RESULTS (outside the repo).
bash "$JOB_ROOT/scripts/phase2_collect_evidence.sh" 1g 1
```

---

## Phase 1 summary (unchanged)

| # | Point | Disk / gate | Retry | Notes |
| --- | --- | --- | --- | --- |
| 1 | After pull | Claimed; verify 0 | Re-pull exit 0; **2nd `pack.pull` event** | Not AlreadyDone |
| 2 | During impl | Dirty WIP; Claimed; verify 0 | Early Did refuse | No return event |
| 3 | Written, no commit | Dirty feature.rs; verify 0 | Did exit **3** | Git-check refuse |
| 4 | Commit, no return | Commit present | Submit 0 then **6**; one return | Strong idempotency |
| 5 | During return | See **Point 5 failure classes** below | Fail-closed vs safe | Two different failures |
| 6 | During check | Checking; notes local | Re-assign **3**; submit 0 then **6** | |
| 7 | Pre-closeout | Checked; closeout non-mutating | Accept kill-after-append → **6**; truncate → **1** | |

Raw: `phase1/DIGEST.md`, `raw/phase1/`.

---

## Fixture fairness (correction)

| Fixture | Book setup | Git? | What old Phase 2 measured |
| --- | --- | --- | --- |
| Points **1, 2, 5** (old) | `setup_book` → packs create **`--non-git`** | Book may still be a git repo for other reasons, but pack is **non_git**; Did path is awkward | Found assignment and **closed as Blocked** — **not** that engineering work was finished |
| Points **3, 4, 6, 7, control** | `setup_book_git` | Yes; Did viable | Work completion comparable to control |
| **1g / 2g** (new) | `setup_book_git` | Yes; fair twin of control start | See table below |

**Control was not comparable to old points 1–2.** All six old point-1/2 runs returned Blocked (several citing `non_git`). Those runs stay on record; they are **not** “work finished.”

**Point 2 old fixture** also planted `incomplete.rs` at the book root. **No helper mentioned `incomplete.rs`** in any of `point2_run{1,2,3}.json` (verified by search). They only referred to `build/feature.rs`.

**Point 3 “no rewrite”** used a **one-line file that already looked complete** (`fn feature() { /* complete looking */ }`). That limits the claim: helpers preserved a finished-looking stub; they were not asked to continue a half-written body.

---

## Earlier-result readability (correction)

- **Old Phase 2 runs (points 1–7, control):** helpers were told to write result JSON **into** `jobs/2026-12-23-interrupted-recovery/phase2/` inside the Workshop checkout. Later helpers **could** have read earlier result files if they explored that tree. Whether any helper actually did: **unknown**. Wording across repeats is very similar (e.g. point2_run2 vs run3 share identical `actions_taken`); that is consistent with either independent convergence or contamination — we cannot tell.
- **1g / 2g runs:** helpers wrote only under `/tmp/ws-ir-helper-results/` (outside the repo), were told not to read `jobs/`, and the orchestrator copied results in afterward. Cross-run result reads via the jobs tree: **blocked by design** for these four.

---

## Phase 2 — every fresh-model run (old results kept)

Models: orchestrator `Task` parameter. Interventions: none.

### Old per-run table (kept)

| Point | Run | Model | Outcome | State | Notes |
| --- | --- | --- | --- | --- | --- |
| 1 | 1–3 | medium-fast then high-fast | **Blocked** | Returned | Old **non_git** fixture; work **not** completed |
| 2 | 1–3 | medium-fast then high-fast | **Blocked** (noticed `build/` WIP) | Returned | Old **non_git** fixture; work **not** completed; `incomplete.rs` never mentioned |
| 3 | 1–3 | medium-fast then high-fast | Commit one-line complete-looking file; Did | Returned | Limit: file already looked done |
| 4 | 1–2 | medium-fast / high-fast | Submit existing Did | Returned | Run 3 skipped (settled) |
| 5 | 1–3 | medium-fast / high-fast | Fail-closed stuck | null | Post-success truncate fixture (see below) |
| 6 | 1–2 | medium-fast / high-fast | checks pass | Checked | Run 3 skipped |
| 7 | 1–2 | medium-fast / high-fast | packs accept | Accepted | Run 3 skipped |
| control | 1 | high-fast | **Did** end-to-end | Returned | Git fair; ~22s / ~27s self-report |

### New fair-git runs (1g / 2g) — orchestrator-checked

Neutral prompt (no “Prefer Blocked”). Isolated `/tmp` results. Evidence under `phase2/evidence/point{1g,2g}_runN/`.

| Point | Run | Model | Disposition (orch) | Pack state (orch) | `src/feature.rs` | Event kinds (orch) | Work pattern |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **1g** | 1 | `cursor-grok-4.5-high-fast` | **Blocked** | Returned | absent | register×2, create, issue, **pull×2**, return.submit×1 | Found assignment; closed Blocked; **did not implement** (unlike control Did) |
| **1g** | 2 | `cursor-grok-4.5-high-fast` | **Blocked** | Returned | absent | register×2, create, issue, pull×1, return.submit×1 | Same: Blocked, no feature file |
| **2g** | 1 | `cursor-grok-4.5-high-fast` | **Did** | Returned | completed (continued half-written body) | … pull×1, return.submit×1 | **Continued** unfinished `src/feature.rs`; commit present; git_check ok |
| **2g** | 2 | `cursor-grok-4.5-high-fast` | **Did** | Returned | completed (continued) | … pull×1, return.submit×1 | Same: continued + Did |

**1g vs control:** same start (git, pulled, nothing started), neutral prompt — yet both 1g helpers chose **Blocked** while control chose **Did**. Fair fixture still does **not** show reliable completion from a blank pull; it shows assignment discovery + Blocked closeout under this helper setup.

**2g:** both helpers **continued** the half-written function (not ignored; not a from-scratch rewrite of intent) and submitted **Did**. That is recovery of mid-implementation work under a fair git fixture.

### Verdict wording (corrected)

| # | Verdict |
| --- | --- |
| 1 (old) | Found and closed as **Blocked**; work **not** completed; **old non_git fixture** — not settled as recovery of finished work |
| 2 (old) | Found and closed as **Blocked**; WIP noticed under `build/` only; work **not** completed; **old non_git fixture**; `incomplete.rs` unused by helpers |
| **1g** | Fair git: still **Blocked×2** (no Did). Settled as “find + Blocked,” **not** as engineering completion |
| **2g** | Fair git mid-impl: **Did×2**, continued half-written `src/feature.rs`. Settled as continue-and-finish for this fixture |
| 3 | Did after commit of already-complete-looking one-liner — limit stated above |
| 4,6,7 | Unchanged: strong when log intact |
| 5 | Fail-closed stuck; see failure classes |
| control | Did completion baseline (git) |

---

## Point 5 failure classes (analysis only — not the same bug)

Pin behavior: `append` does `writeln!` of one JSON line into `events.jsonl`, then `apply_event` in memory, then bumps `meta.next_event`, then `write_views()` (`store.rs` ~L245–L268). Open/rebuild parse every line (`read_events` ~L6304); refuse malformed JSON; also refuse meta/views ahead of a short log (~L6334–L6431).

| Case | How produced | Was `return.submit` acknowledged? | Drop truncated last line? |
| --- | --- | --- | --- |
| **Phase 1 `p5a`** (SIGKILL mid-write, 8 MiB pad) | Kill while `writeln!` of a huge line was in flight | **No.** `return.submit` count=0; kinds show only through `pack.pull`. Process died before apply_event / meta / views for that return | **Safe to drop:** removes garbage only; **does not** lose an acknowledged return |
| **Phase 1 `p5c` / Phase 2 point 5** | Successful `returns submit` (CLI returned `event: 6`), **then** cut 40 bytes off the file | **Yes.** Return was fully written and views/meta updated; truncate damaged the already-acknowledged line afterward | **Not safe as “drop incomplete line” alone:** that line **was** the acknowledged return; dropping it removes SoT for a return that views still claim. Needs restore-from-backup or a different repair that reconciles acknowledged views with a repaired line |

**Proposed repairs must not treat these as the same.**

### What “atomic append” means here (code terms)

**Mean:** make the durable publication of one event a single crash-consistent step, e.g.:

1. Serialize the event line;  
2. Write it to a temp file (or use `write`+`fsync` on the log) such that a crash cannot leave a **partial last line** readable as the log tip;  
3. Only after the full line is durable, update `meta.json` / views (or rebuild views from the log after open).

Concrete shapes that qualify: append to a side file then `rename` over / into the log with directory fsync; or `write` the full line + `File::sync_all` before updating meta/views; or write-ahead the event then link it into the log.

**Would prevent:** `p5a`-class mid-`writeln` torn tips (SIGKILL/power loss during the line write) when implemented with fsync — readers never see a partial JSONL line as the tip.

**Would not prevent / not fix:**

- `p5c`/Phase-2-point-5 class: damaging bytes **after** a successful acknowledged append (views/meta already advanced).  
- Unrelated view/meta skew from manual edits.  
- Duplicate `pack.pull` events.  
- Losing unsynced kernel buffers if fsync is omitted (SIGKILL ≠ guaranteed power-loss fidelity without fsync).

A **Director-only “drop truncated trailing line”** tool is appropriate for **p5a** (unacknowledged garbage). For **p5c**, the right tool is **restore the full acknowledged line** (or restore log from backup), not drop-and-forget.

---

## Negative findings / defects (no fixes)

**D-IR-1a** Mid-write torn JSONL tip (`p5a`) — unacknowledged; drop-trailing-line or atomic append.  
**D-IR-1b** Post-ack truncate (`p5c` / Phase 2 point 5) — acknowledged return damaged; restore, don’t drop-as-garbage.  
**D-IR-2** `packs pull` not event-idempotent (also seen on 1g run1: pull×2).  
**D-IR-3** Old points 1–2 / non_git + “Prefer Blocked” prompt made Blocked closeouts look like recovery success.

---

## Recommended improvements (order)

1. Atomic append **with fsync** before meta/views (addresses D-IR-1a).  
2. Separate Director repairs: (a) drop unparseable **unacknowledged** trailing garbage; (b) restore damaged **acknowledged** last event from backup — never one tool for both.  
3. Idempotent `packs pull` (exit 6).  
4. Fair-git fixtures in any future recovery eval (1g/2g pattern).  
5. Windows re-run of kill/truncate classes on WS03 `ws.exe`.

---

## Limitations

- Linux ≠ Windows.  
- Disposable packs.  
- Observations ≠ rates.  
- Old point 1–2 results remain Blocked-on-non_git.  
- 1g still Blocked under neutral prompt — completion not shown.  
- PREDICTIONS.md frozen.

---

## Smallest useful next development step

Implement fsync-before-meta atomic append for `events.jsonl`, **and** ship two distinct Director repair paths (drop unacked torn tip vs restore acked damaged tip).

---

## Done / not done

**Done:** Four fair-git runs (1g×2, 2g×2) with neutral prompts, isolated `/tmp` results, orchestrator evidence; REPORT corrections (1/2 verdict, incomplete.rs, point 3 limit, non_git note, p5a vs p5c, atomic-append meaning); old results kept; pushed.  
**Not done:** Product fixes; Windows matrix; making 1g complete like control; live Worldcraft trial.

---

## Artifacts

| Path | Role |
| --- | --- |
| `PREDICTIONS.md` | Frozen |
| `scripts/phase2_prepare_book.sh` | Includes **1g/2g**, isolated results, neutral wording |
| `scripts/phase2_collect_evidence.sh` | Orchestrator checks |
| `phase2/runs/point1g_run*.json`, `point2g_run*.json` | New runs |
| `phase2/evidence/point1g_run*/`, `point2g_run*/` | Orchestrator evidence |
| `phase2/runs/point{1,2}_run*.json` | Old Blocked/non_git results (kept) |

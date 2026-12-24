# Cursor independent kill-window run (Dec 24 2026 UTC)

**Recorded by:** Cursor (Checker)  
**Subject repo pin for handoff job:** `550c068df52ec5885183603b412dea272c1bc712` (`work/cursor`)  
**Binary built from:** `fc3f249568558e8c403736544aa63f9ba15bf794` (detached worktree `/tmp/ws-fc3f249-build`, `cargo build --release --bin ws --target-dir /tmp/ws-fc3f249-build/target`)  
**Harness:** `prep.sh` + `sweep.py` + `more.py` (this folder)  
**Throwaway roots only:** `/tmp/ws-pk-cursor/*` — no Worldcraft trees touched  
**Prima reference:** [`PRIMA-RUN.md`](PRIMA-RUN.md)

---

## Part A — Kill test replay

### Build

```bash
git worktree add --detach /tmp/ws-fc3f249-build fc3f249568558e8c403736544aa63f9ba15bf794
cd /tmp/ws-fc3f249-build && cargo build --release --bin ws --target-dir /tmp/ws-fc3f249-build/target
export WS_BIN=/tmp/ws-fc3f249-build/target/release/ws
```

### Run

```bash
export PK_BASE=/tmp/ws-pk-cursor/base PK_TRIAL=/tmp/ws-pk-cursor/trial PK_BIG=/tmp/ws-pk-cursor/big
export SWEEP_TRIALS=250 PHASE3_OUT=/tmp/ws-pk-cursor/CURSOR-SWEEP.txt
bash jobs/2026-12-23-interrupted-recovery/phase3-kill-window/prep.sh
python3 jobs/2026-12-23-interrupted-recovery/phase3-kill-window/sweep.py
python3 jobs/2026-12-23-interrupted-recovery/phase3-kill-window/more.py
```

### `sweep.py` — SIM (meta rewound one step after successful submit)

| Field | Cursor | Prima |
| --- | --- | --- |
| Last line whole JSON | yes | yes |
| verify / rebuild / retry | all **1** | (same class) |
| Error | `meta next_event=6 but log would next be 7` … **meta deflated** | same |

**Same lock class and message** as Prima.

### `sweep.py` — random SIGKILL during `returns submit` (250 trials)

**Prima buckets:** finished 63 · killed before log 122 · killed after (retry 6) 34 · **locked 31** · torn 0  

**Cursor buckets** (same probe keys):

| Outcome | Count |
| --- | --- |
| Killed before log grew (`events` 5); verify **0** | 108 |
| Finished first; retry **6** | 60 |
| Killed after complete submit; retry **6** | 42 |
| **Locked meta-lag** (`events` 6, `meta` 6, verify/rebuild/retry **1**) | **35** |
| **Locked empty `meta.json`** (`UNREADABLE(0 bytes)`, EOF parse) | **5** (1+4) |
| Torn last line | **0** |

Counts differ (faster host: `normal submit secs 0.001` vs Prima ~3.4 ms scaled run); **locked meta-lag still appears** with the same error string. Cursor additionally saw **5/250** kills that left **zero-byte `meta.json`** (Prima: “not seen on real kill”).

### `sweep.py` — kill on log size change (250 trials)

| Outcome | Cursor | Prima |
| --- | --- | --- |
| Locked meta-lag | **250** | **250** |

### `more.py` — log-to-meta window

| Extra packs | Cursor log→meta ms | Prima |
| --- | --- | --- |
| 0 | 0.2 | ~1.0 |
| 100 | 1.61 | ~7.4 |
| 400 | 6.35 | ~25.5 |

Same scaling shape; faster absolute times.

### Non-submit command — `packs pull` (50 random kills, throwaway script)

`pull_timing_secs ~0.0018` · finished 24 · ok_after_kill 23 · **locked_meta_deflated 3**  

Meta-lag lock **can** occur off submit, but the window is much smaller; submit remains the dominant exposure.

---

## Part B — Suspects (evidence)

### B1 — Tradeoff wording (hand line vs meta rewind)

**Hand-append test** (forged whole `gate.note` line on `events.jsonl`, `meta.json` untouched):

```text
events.jsonl appears incomplete or meta deflated: meta next_event=6 but log would next be 7; restore meta from the log
```

**Disproved** that the failure mode is *only* “someone rewrote meta back one”: **appending one valid line without updating meta reproduces the same refusal** today. After Matthew’s proposed open recovery, that hand-append would be treated like a real interrupted submit (same shape as kill window).

**Protection lost if meta-lag recovery ships:** anyone with disk access can leave (or create) **exactly-one** lag with a whole last line and get auto-repair — but they could already set `meta.json` arbitrarily; the change does **not** make `events.jsonl` append-only against a malicious editor.

### B2 — SIM vs acceptance list

- **`sweep.py` SIM** = successful submit, then rewrite `meta.json` to pre-submit bytes → **same state as kill window** (meta one behind, whole last line). Return’s “still refuse” cases are **not** SIM; they are different tamper classes.
- **Committed scripts do not automate:** truncated log, meta **ahead** of log, sequence break.  
  **Manual throwaway probes** @ fc3f249:
  - `meta_ahead` → refuse truncated SoT message  
  - `sequence_break` (duplicate `n`) → refuse sequence break  
  - `trunc20` chars off last line → `gate verify` **1** with malformed line error (when base copy succeeded)  
  **Verdict:** Return’s acceptance criteria **require tests that are not in repo scripts**; those tests **must be written** before patched-build sign-off (or run manually each time).

### B3 — `write_json` / empty `meta.json`

`write_json` uses `fs::write` (`store.rs` ~6296–6301). Cursor sweep saw **5** random kills with **0-byte** `meta.json` and EOF parse on open — **real kill can produce empty meta**, not only “one short.” Proposed **one-step lag recovery does not cover empty meta** (still refuses today). **Atomic write + rename for `meta.json` only** would narrow that class; return already scopes recovery to lag-by-one.

### B4 — Kill during `write_views` / half pack JSON

`assert_views_not_ahead_of_log` checks **orphan view filenames**, not JSON validity (`store.rs` ~6390–6430). **Manual half-truncated `packs/A001.json`:** `gate verify` returned **0** on this host. A torn view file with the expected name is **not** detected by current asserts; **open after meta-lag recovery would `write_views` and replace views from replay** — stale content matters only if open succeeds without rebuild. Meta-lag lock prevents that path today.

### B5 — Recovery on open (proposed, not built)

Code @ fc3f249: **`open` always calls `write_views` after replay** (~94–117) — any successful open rewrites views; there is **no** `gate.meta_recovered` yet. A future open-time recovery would append an audit event on **every** open unless gated — **read-only commands that call `Store::open` would mutate the log** unless recovery is narrowly scoped and idempotent. **Kill during recovery append** is the same append/meta window class as submit. **Left open** until patch exists; design question for Matthew, not disproved.

---

## Part C — Return vs studies (spot check)

| # | Return claim | Study / evidence | Match? |
| --- | --- | --- | --- |
| 1 Interrupted recovery | Phase3 numbers, p5b caveat, meta-lag primary | `REPORT.md`, `PRIMA-RUN.md`, this replay | **Yes** (counts differ; mechanism yes) |
| 2 Checker visibility | Derivability; late-start **unconfirmed** | `jobs/2026-12-23-checker-visibility/STUDY.md` | **Yes** |
| 3 Paired experiments | No paired-set in gate | `jobs/2026-12-23-paired-experiments/STUDY.md` | **Yes** |
| 4 Time/usage | Usage unknown; Dec 16 hook empty | `jobs/2026-12-23-time-and-usage/STUDY.md` | **Yes** |
| 5 Provenance | Bytes/actors not ideas | `jobs/2026-12-23-invention-provenance/STUDY.md` | **Yes** |

**WC-prime shape:** findings, recommendations, limitations, one next step; surprises/negatives section present. **Evidence ≠ approval** stated. No private Worldcraft paths quoted in public README.

---

## Mismatches (ranked)

### Must fix (before Matthew acts)

| Item | Why |
| --- | --- |
| Acceptance list cites truncate / meta-ahead / sequence-break refusal on **patched** build, but **no committed script** runs those cases on baseline or patched | Matthew cannot verify acceptance from repo alone |
| Return “**Not done:** Checker’s independent full 250×2 replay” — **done after this file**; README status line should be updated when publishing | Avoid stale “not done” |

### Should fix

| Item | Why |
| --- | --- |
| Prima/README: “empty meta **not seen on real kill**” | Cursor saw **5/250** empty-meta kills |
| Tradeoff paragraph emphasizes **meta rewind**; add **hand-append whole line** as equivalent today | Suspect 1 — clearer for Matthew |
| **LI-R1** / cross-core items | N/A this return |

### Note

| Item | Why |
| --- | --- |
| Kill counts will vary by machine | Same mechanism |
| `packs pull` rarely locks | Do not generalize submit rates |
| Half-written view JSON not caught by verify | Separate hardening, not meta-lag patch |

---

## Verdict — return ready for Matthew?

**Conditionally ready:** the **meta-lag lock** finding is **independently reproduced** (250/250 on-log-change; same error text; SIM matches). **Authorize/defer framing and five-study structure are sound.**

**Why not fully ready without edits:** (1) acceptance criteria need **automated** negative tests or an explicit “manual only” runbook attached; (2) one sentence on **empty-meta kills** and **hand-append equivalence** would prevent misread of the tradeoff; (3) README “not done” Checker replay is now outdated.

---

## Not tested

- Patched `ws` build (recovery not authorized)  
- Windows / power loss  
- Production Worldcraft workbooks  
- Full Phase 1/2 helper reruns  
- `check submit` kill sweep (only `packs pull` sample)

---

## Unprompted

- Build **`WS_BIN` path**: README default `/tmp/ws-fc3f249-build/target/release/ws` requires `cargo build --target-dir` in worktree or binary lands in main repo `target/`.  
- Empty-meta kills imply **meta-only atomic write** is a sensible follow-on, not in the one-step recovery ask.

---

Model: Cursor (Checker)
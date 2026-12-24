# Return to Worldcraft Prime — Dec 23 observations (five studies)

**To:** Worldcraft Prime  
**From:** Workshop (Core designer + recovery lab on `work/cursor`)  
**Date:** 2026-12-23  
**Director:** Matthew (L0), via Prima  

**Ask:** Findings, recommendations, limitations, and **one** smallest next step. Details stay in linked job studies.

**Shape:** [WS03 return](https://github.com/Amalgamour/Workshop/blob/94ff43d3d53433235709cd0020c45cf2250227ac/handoffs/worldcraft/WS03/README.md).

**Seated cores (Checker accepted):** [Workstation v3.2](https://github.com/Amalgamour/Workshop/blob/9a6af4c6ee2f7f9b10fa0c7e48db144047902114/docs/design/cores/workstation/Workstation%20Core%20Design.html) · [Layered Intelligence v2.1](https://github.com/Amalgamour/Workshop/blob/9a6af4c6ee2f7f9b10fa0c7e48db144047902114/docs/design/cores/layered-intelligence/Layered%20Intelligence%20Core%20Design.html) · index [`docs/design/cores/INDEX.md`](https://github.com/Amalgamour/Workshop/blob/9a6af4c6ee2f7f9b10fa0c7e48db144047902114/docs/design/cores/INDEX.md) on `prima/build` @ `9a6af4c6`. This return does not seat new law.

**Limits:** Linux throwaway packs; Grok 4.5 helpers where noted; **counts are observations, not rates**. No live Worldcraft install, workbooks, worker folders, or pins touched. No `src/` changes in this job. Evidence ≠ approval. **Recommendations only** until Matthew authorizes a build.

**Code pin:** [`src/gate/store.rs`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs) @ `fc3f249568558e8c403736544aa63f9ba15bf794`.

---

## 1. Interrupted assignment recovery (main)

**Artifacts:** [REPORT](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/REPORT.md) · [phase1 DIGEST](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase1/DIGEST.md) · [phase2](https://github.com/Amalgamour/Workshop/tree/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase2) · **[phase3 kill window](https://github.com/Amalgamour/Workshop/tree/4d4acd3d7c5c2c46611d7710316c17bc35422888/jobs/2026-12-23-interrupted-recovery/phase3-kill-window)** ([`PRIMA-RUN.md`](https://github.com/Amalgamour/Workshop/blob/4d4acd3d7c5c2c46611d7710316c17bc35422888/jobs/2026-12-23-interrupted-recovery/phase3-kill-window/PRIMA-RUN.md)).

**Tested / read:** Phase 1 scripted probes; Phase 2 helper reruns (1g/2g fair git); **Phase 3** SIGKILL sweeps during `returns submit` (Prima, Dec 23 CST).

**Findings:**

- **Helper reruns:** **1g** — both found the pack and returned **Blocked** because the probe pack had only “implement tiny change” and no acceptance finish line; they declined to invent work. **Not** lost assignment; **not** recovery success. Control still **Did** with an empty stub. **2g** — both finished the half-written file, committed, **Did** (one return each).
- **Two different log failures:**
  - **On purpose:** Phase 1 cut the log after a good write ([`p5c`](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase1/DIGEST.md)) or killed mid-write of a **huge** padded return ([`p5a`](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase1/DIGEST.md)) → torn last line.
  - **Real kill (Prima phase3):** submit writes a **whole** `return.submit` line, then updates view JSON files, then **`meta.json` last** ([`append`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs) → [`write_views`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs)). If the process dies in that gap, the last log line is valid JSON but **`meta.next_event` is one short**. Open, verify, rebuild, and retry all refuse exit **1** (“meta deflated”). No built-in repair. On **250** random kills during a **~643 byte** submit: **31** locked, **122** killed before the log grew (fine), **34** killed after (retry exit **6**), **63** finished first, **0** torn lines. Kill **exactly when the log grew**: **250/250** locked. Exposed gap scales with project size in that run (~1 ms → ~25 ms log-to-meta with 0→400 extra packs) — see [`PRIMA-RUN.md`](https://github.com/Amalgamour/Workshop/blob/4d4acd3d7c5c2c46611d7710316c17bc35422888/jobs/2026-12-23-interrupted-recovery/phase3-kill-window/PRIMA-RUN.md).
- **Phase 1 `p5b`:** SIGKILL **during** submit (`landed_in_write_window=1`), not after a finished submit. Verify/rebuild **0** and retry **6** ([`DIGEST`](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase1/DIGEST.md)) — the command **completed** log+meta before the probe, so **`p5b` did not catch meta-lag lock-up** (inference checked against raw `p5b_*` files).
- **Still strong when the log and meta agree:** return idempotency, check flow, research guard (WS03 return).
- **Other:** duplicate `pack.pull`; thin packs can ship without acceptance text.

**Recommended improvement:** One code change, authorized by Matthew: on **open**, when `meta.next_event` is **exactly one less** than “last event `n` + 1”, the **last line parses as JSON**, and sequence checks pass — **treat the log as truth**, finish views + `meta`, append a **`gate.meta_recovered`** (or similar) audit event. **Every other mismatch still refuses** (truncated log, deflated meta by more than one, bad sequence) — those are deliberate tamper protection ([`assert_log_complete_vs_meta`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs) F-01/F-03/G-03). **Tradeoff:** an attacker who can rewrite `meta.json` to lag by **one** would no longer be refused; that already requires disk access. **Not in the same step:** a **partial last line** still fails in [`read_events`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs) before meta checks — quarantine for **unclaimed** torn tips is a **later** step (rare in phase3; common in deliberate `p5a`). **Dropped approach:** “temp file + rename” on every append **copies the whole log each time** and does not fix meta-lag without the open recovery above.

**Limitations:** Phase 3 only when kill lands during submit; real-world rate unknown; power loss and Windows not tested.

**Tests not run:** Patched `ws` build; Windows; production packs.

---

## 2. Checker completion visibility

**Artifact:** [STUDY](https://github.com/Amalgamour/Workshop/blob/e0443c6a7c58dfee88c21e5d98310367f00ac39d/jobs/2026-12-23-checker-visibility/STUDY.md).

**Tested / read:** Gate states `Returned` / `Checking` / `Checked`; `packs ready-for-check`; Director read-only TUI.

**Findings:** Awaiting review, in progress, and verdict on the log are derivable. “Evidence prepared” and “joint comparison pending” are not official today. **Prima’s idea that checkers recorded start late is suspicion only — not confirmed.**

**Recommended improvement:** Read-only sub-labels from event times; optional future `check.evidence_prepared` if Worldcraft needs it.

**Limitations:** No Worldcraft disk replay.

**Tests not run:** UI or new event kinds.

---

## 3. Paired experiment support

**Artifact:** [STUDY](https://github.com/Amalgamour/Workshop/blob/cbd31a5ccb446cabe4e33995e6ff5ad11938515f/jobs/2026-12-23-paired-experiments/STUDY.md).

**Tested / read:** Per-pack lifecycle, research close, worker isolation at return; no paired-set object in gate @ pin.

**Findings:** Independent verdicts work; prose-only pairing does not enforce same inputs or block accept without comparison.

**Recommended improvement:** Prime manifest + L2 hash checks at issue; L1 comparison after each member `Checked`.

**Limitations:** No cross-pack validation in code today.

**Tests not run:** Live two-builder Worldcraft run.

---

## 4. Time and usage records

**Artifact:** [STUDY](https://github.com/Amalgamour/Workshop/blob/1a4f1fe8fc2d95811d9041542a666da7b835739e/jobs/2026-12-23-time-and-usage/STUDY.md).

**Tested / read:** Event `unix`; pause events; `provider_usage_hook` not recording.

**Findings:** Milestone gaps are measurable; **model usage is unknown (never zero).** **Matthew ruled Dec 16:** provider usage stays an **empty hook**; paid API cost is **ledger only, no limit** — do not re-ask.

**Recommended improvement:** Runbook derivations; dwell time from `check.assign` → `check.submit` if needed.

**Limitations:** Off-log time invisible.

**Tests not run:** Provider metering.

---

## 5. Invention provenance

**Artifact:** [STUDY](https://github.com/Amalgamour/Workshop/blob/abbf2088d8763fc6f5d6d3e9a27af45897bea74d/jobs/2026-12-23-invention-provenance/STUDY.md).

**Tested / read:** `knowledge.create`; pack/return hashes; L0 accountability in seated cores.

**Findings:** Gate proves bytes and actors, not idea origin. `knowledge_ids` cleared on `pack.create` body (~L1272) and filled again on `knowledge.create` / `link` replay (~L4092+).

**Recommended improvement:** Future `invention.claim` + context manifest on pull (paper study).

**Limitations:** Not legal advice; no private invention text.

**Tests not run:** New commands.

---

## Smallest useful next step (one)

**Authorize a small gate change at `fc3f249`+:** on open, recover when **meta is exactly one event behind** and the **last `events.jsonl` line is whole JSON** — rebuild views, fix `meta`, log recovery. **Acceptance (patched build only; `fc3f249` is the failing baseline):** rerun [`phase3-kill-window/sweep.py`](https://github.com/Amalgamour/Workshop/tree/4d4acd3d7c5c2c46611d7710316c17bc35422888/jobs/2026-12-23-interrupted-recovery/phase3-kill-window) (random + on-log-change) — locked count → **0** for the meta-lag case; **still refuse** simulated truncate, meta ahead of log, sequence break, and empty `meta.json` tamper (phase3 SIM / `PRIMA-RUN.md`).

---

## Surprises · failed predictions · negatives

- **Ordinary meta-lag** beats torn-line story for real SIGKILL on small returns (phase3).
- **1g Blocked** from thin pack wording, not lost work.
- **2g Did×2** mid-file continue worked.
- **`p5b` during submit but completed before lock** — missed meta-lag class.
- Deliberate **scissors / truncate** tests still matter for a **different** failure class.
- Deleting `meta.json` by hand once “fixed” open — **observation only**, not advice.
- Checker late-start: **unconfirmed suspicion**.
- Duplicate `pack.pull`; usage **unknown** not zero.

---

## Decision for Matthew now

**Authorize the one-step meta-lag open recovery** (above), or **defer** it.

**Later options (not blocking this return):** pack acceptance bar; checker visibility event; paired manifest convention; invention ledger; Windows phase3 replay; counsel on inventorship ([study §6](https://github.com/Amalgamour/Workshop/blob/abbf2088d8763fc6f5d6d3e9a27af45897bea74d/jobs/2026-12-23-invention-provenance/STUDY.md)).

---

## Done / not done (this return)

**Done:** Revised README; phase3 scripts + Prima numbers committed; eight handoff corrections in prose; links at pinned commits; aligned with seated WS/LI gate SoT.

**Not done:** Code patch; Checker’s independent full 250×2 replay; Worldcraft live trial.

---

*Model: Cursor (Core designer)*
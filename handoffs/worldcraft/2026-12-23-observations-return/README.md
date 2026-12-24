# Return to Worldcraft Prime — Dec 23 observations (five studies)

**To:** Worldcraft Prime  
**From:** Workshop (Core designer + recovery lab on `work/cursor`)  
**Date:** 2026-12-24  
**Director:** Matthew (L0) — handoff via Prima, Dec 23, 2026  

**Ask:** Findings, recommendations, limitations, and one smallest next step for five observation areas — detail stays in linked job studies.

**Shape:** [WS03 return](https://github.com/Amalgamour/Workshop/blob/94ff43d3d53433235709cd0020c45cf2250227ac/handoffs/worldcraft/WS03/README.md) (evidence links, limits up front).  

**Seated designs (Checker accepted):** [Workstation v3.2](https://github.com/Amalgamour/Workshop/blob/9a6af4c6ee2f7f9b10fa0c7e48db144047902114/docs/design/cores/workstation/Workstation%20Core%20Design.html) · [Layered Intelligence v2.1](https://github.com/Amalgamour/Workshop/blob/9a6af4c6ee2f7f9b10fa0c7e48db144047902114/docs/design/cores/layered-intelligence/Layered%20Intelligence%20Core%20Design.html) on `prima/build` @ `9a6af4c6`. This return does **not** seat anything new.

**Limits (all five studies):** Linux disposable books; Grok 4.5 helpers only; **observations, not rates**. No live Worldcraft trees, workbooks, worker folders, or binary pins touched. No `src/` or product changes. Evidence ≠ approval. **Any fix needs Matthew’s authorization** — recommendations only.

**Code pin cited across studies:** [`src/gate/store.rs`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs) @ `fc3f249568558e8c403736544aa63f9ba15bf794`.

---

## 1. Interrupted assignment recovery (main)

**Artifacts:** [REPORT](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/REPORT.md) · [PREDICTIONS](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/PREDICTIONS.md) · [phase1 DIGEST](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase1/DIGEST.md) · [phase2 runs](https://github.com/Amalgamour/Workshop/tree/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase2).

**Tested / read:** Phase 1 scripted probes (pull, mid-impl, pre-commit, pre-return, SIGKILL/truncate log, check assign, pre-closeout). Phase 2 fresh Grok helpers on points 1–7 + control; fair-git reruns **1g** (after pull) and **2g** (mid-impl) with isolated `/tmp` result files.

**Findings (Prima-corrected wording):**

- **1g (fair git, blank pull):** Both helpers found the assignment and returned **Blocked** — they cited a **thin pack** (item text only: “implement tiny change”; no acceptance / required-outputs finish line) and refused to invent work. **Not** a recovery failure; **not** recovery success either. Nothing was lost on disk. Control on the same fixture still **Did** by committing a minimal stub ([`common.sh`](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/scripts/common.sh) creates items only). Retest needs a pack with a **clear finish line**.
- **2g (fair git, half-written file):** Both helpers **continued** `src/feature.rs`, committed, **Did**, one return each — mid-implementation recovery **succeeded** in this fixture.
- **Log cut-off:** SIGKILL **during** write of a huge (~8 MB) return produced a **damaged last line** and fail-closed lock-up ([`p5a`](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase1/DIGEST.md)). SIGKILL on a **small** return after a successful submit → **exit 6 / already done** ([`p5b`](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase1/DIGEST.md)). Truncation **after** a successful acknowledged append is a **different class** (restore, not “drop garbage”).
- **Lock-up when the log tip is damaged is confirmed once the file is malformed; how often a real crash tears a line mid-write is unknown** (lab used deliberate SIGKILL and scissors).
- **Strong when log intact:** commit-before-return idempotency, check assign/submit, research guard (see WS03 return).
- **Other defects:** duplicate `pack.pull` events; old points 1–2 used `--non-git` and overstated “recovery.”

**Recommended improvement:** Crash-safe event publication: **full line durable via temp-file+rename (or equivalent) before** `meta.next_event` and view writes; on `open`, **quarantine** a parse-fail tail line only when `meta` and views never acknowledged that `n` (else **refuse** and restore from backup — never silent drop). Separate Director tools for unacknowledged torn tips vs acknowledged damaged tails ([REPORT §Point 5](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/REPORT.md)). **Correction vs REPORT:** “write line, sync, then meta” still allows a **partial** last line if the process dies **inside** the write; durable publication needs atomic line commit (or quarantine on open), not reorder alone ([`append`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs) L245–268; [`read_events`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs); [`assert_log_complete_vs_meta`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs)).

**Limitations:** No Windows matrix; 1g does not prove completion parity with control; point 3 used an already-complete-looking one-liner.

**Tests not run:** Product patch; Windows `ws.exe` kill matrix; 1g/2g with production-shaped packs; power-loss (only SIGKILL).

---

## 2. Checker completion visibility

**Artifact:** [STUDY](https://github.com/Amalgamour/Workshop/blob/e0443c6a7c58dfee88c21e5d98310367f00ac39d/jobs/2026-12-23-checker-visibility/STUDY.md).

**Tested / read:** Gate state machine `Returned` → `Checking` → `Checked`; `packs ready-for-check`; Director TUI read-only paths; Phase 4 tests — no Worldcraft log scrape.

**Findings:** Official states cover **awaiting review**, **in progress**, and **verdict submitted** (pass or fail). **Evidence prepared** and **joint comparison pending** are **not** first-class log facts today — only filesystem guesswork unless a new append-only event is added. **Prime suspicion that checkers “recorded start late” is unconfirmed** (timing hypothesis only; not attributed to workers in evidence).

**Recommended improvement:** Smallest: extend **read-only** Director/`ready-for-check` copy with explicit sub-states derived from existing events (assign `unix` vs return `unix`). If Worldcraft needs “evidence prepared,” add optional **`check.evidence_prepared`** (checker actor) before `check.submit`.

**Limitations:** Labs-30 narrative not replayed from Worldcraft disks; Claude not on roster — checker examples use generic worker ids.

**Tests not run:** UI change; Worldcraft workbook import.

---

## 3. Paired experiment support

**Artifact:** [STUDY](https://github.com/Amalgamour/Workshop/blob/cbd31a5ccb446cabe4e33995e6ff5ad11938515f/jobs/2026-12-23-paired-experiments/STUDY.md).

**Tested / read:** Per-pack lifecycle, `research` / `close-evidence`, `fixtures` + `starting_revision` + `protected_baseline` at pull, worker isolation fence at return, WS03 coupled-group **recommendation** (not enforced).

**Findings:** Gate enforces **independent** pack verdicts and research baseline isolation; **no** paired-set object, no cross-pack equality check, nothing blocks accept without a comparison artifact. Convention-only linkage (manifest + shared hash in pack prose) works **without code** but does not stop typo drift between two creates.

**Recommended improvement:** Prime-authored **paired-set manifest** (member pack ids, input contract hash) referenced from each pack’s existing fields; **L2** verifies equal `starting_revision` / declaration hash at issue; **L1** comparison narrative after each member is `Checked`; **never** a joint verdict replacing per-pack checks.

**Limitations:** Malicious peer tree peeking not cryptographically prevented; joint-comparison state still absent in gate.

**Tests not run:** Live two-builder Worldcraft run; gate schema change.

---

## 4. Time and usage records

**Artifact:** [STUDY](https://github.com/Amalgamour/Workshop/blob/1a4f1fe8fc2d95811d9041542a666da7b835739e/jobs/2026-12-23-time-and-usage/STUDY.md).

**Tested / read:** Event `unix` stamps; `project.pause` / `pack.pause`; `provider_usage_hook` (`recording: false`); optional `cost.record` and return `performance` self-report.

**Findings:** **Wall time between gate milestones** is measurable; **active model usage / token allowance is unknown** in the log (not zero). **Director ruling Dec 16 (already seated):** provider model-usage remains an **empty hook**; paid API cost is **append-only ledger only, no limit** — do not re-ask Matthew on allowance measurement. Recovery counters (`resume_count`, idempotent return) are partial proxies only.

**Recommended improvement:** Document honest derivations in operator runbooks; if Worldcraft needs “checking dwell time,” derive from `check.assign` → `check.submit` `unix` delta per pack (read-only report). Wire provider metering only after a **new** Director ruling.

**Limitations:** Sign-in log outside gate SoT; sleep/clock skew; off-log human time invisible.

**Tests not run:** Provider API metering; billing enforcement.

---

## 5. Invention provenance

**Artifact:** [STUDY](https://github.com/Amalgamour/Workshop/blob/abbf2088d8763fc6f5d6d3e9a27af45897bea74d/jobs/2026-12-23-invention-provenance/STUDY.md).

**Tested / read:** `knowledge.create` Q/H/experiment/finding; pack/return hashes; `events.jsonl` append-only; combined WS/LI accountability language — synthetic examples only in study.

**Findings:** Git + gate prove **bytes and actors**, not **whose idea** preceded a model commit. `knowledge.create` fits experiment/result; missing **L0 origin claim vs L1 refinement** split. **`knowledge_ids`:** stripped from `pack.create` body ([`store.rs` ~L1272](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs)), then **repopulated** when `knowledge.create` / `knowledge.link` replay (~L4092–L4119). Nothing revokes provider leakage after prompt send.

**Recommended improvement:** Append-only **`invention.claim`** (L0) + **`invention.refinement`** (L1) + optional **`context.manifest`** on `pack.pull`; `origin_status` includes **`unknown`**.

**Limitations:** Not legal advice; public repo — no real invention text in study.

**Tests not run:** New gate commands; Clerk minimization manifests.

---

## Smallest useful next development step (one)

**Spec + implement crash-safe `events.jsonl` append** (temp-file + rename + fsync, advance `meta`/`views` only after a parseable line is durable) **and** open-path quarantine for an **unacknowledged** torn tail — with a **separate** Director restore path for **acknowledged** damaged events. **Test:** repeat Phase 1 [`p5a`](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase1/DIGEST.md) / [`p5c`](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase1/DIGEST.md) on Linux `ws` @ `fc3f249` — expect open succeeds after `p5a`-class tear without losing acknowledged returns after `p5c`-class damage.

*(Parallel product hygiene, not a substitute: refuse or enrich **engineering** packs with empty acceptance / required_outputs before issue — addresses 1g thin-pack false signal.)*

---

## Surprises · failed predictions · negatives

- **1g Blocked** under neutral prompt despite fair git — helpers rejected **under-specified** work, not “lost assignment.”
- **2g Did×2** — mid-file continuation worked when the finish line was visible in the tree.
- **Two Point-5 failure classes** — unacknowledged torn write vs post-ack truncate ([PREDICTIONS](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/PREDICTIONS.md) risk realized).
- **Checker “late start”** — remains **suspicion only** (visibility study).
- **`knowledge_ids`** — create strips, replay fills — easy to misread as “missing forever.”
- **Negative:** duplicate `pack.pull`; non-git fixtures misread as completion; model usage **unknown** not zero.

---

## Decisions for Matthew (L0)

1. **Authorize or defer** gate append / repair work (smallest step above).  
2. **Pack quality bar:** require acceptance / required_outputs on engineering packs at issue?  
3. **Checker visibility:** read-only labels only vs new `check.evidence_prepared` event.  
4. **Paired experiments:** convention manifest now vs future gate `paired_set_id`.  
5. **Invention ledger:** pursue `invention.claim` + `tracks_invention` packs vs defer.  
6. **Provider usage / limits:** **already ruled Dec 16** — change only via new explicit ruling.  
7. **Legal / inventorship** questions listed in [invention STUDY §6](https://github.com/Amalgamour/Workshop/blob/abbf2088d8763fc6f5d6d3e9a27af45897bea74d/jobs/2026-12-23-invention-provenance/STUDY.md) — for counsel, not Workshop design alone.  
8. **Windows recovery re-run** priority vs Linux-first fixes.

---

## Prima corrections applied

| # | Verdict | Reason |
| --- | --- | --- |
| **a** | **Held** | [`point1g_run1.json`](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase2/runs/point1g_run1.json) notes thin item / no invented Did; [`common.sh`](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/scripts/common.sh) items-only create. |
| **b** | **Held** | [`point2g_run*.json`](https://github.com/Amalgamour/Workshop/tree/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase2/runs) — continued file + Did. |
| **c** | **Held** | Matches DIGEST `p5a` / `p5b` / deliberate truncate cases in REPORT. |
| **d** | **Held** (REPORT wording **corrected**) | [`append`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs) has no fsync; partial `writeln` possible; `assert_log_complete_vs_meta` ties meta to parsed lines — quarantine vs restore per acknowledgment. |
| **e** | **Held** (study imprecise) | Strip at create L1272; fill on `knowledge.create`/`link` replay L4092+. |
| **f** | **Held** | Dec 16 ruling stated in §4; no new allowance question. |
| **g** | **Held** | Labeled **unconfirmed suspicion** in §2. |

---

## Done / not done (this return)

**Done:** One combined README; five studies with tested/read, findings, recommendation, limitations, tests-not-run; single next step; surprises; Matthew decisions; Prima correction table; links at full commits; pushed on `work/cursor`.  

**Not done:** Implementing fixes; Worldcraft-local verification; retest 1g with a complete pack; lawyer answers; claiming invention or Worldcraft specifics in prose.

---

*Model: Cursor (Core designer)*
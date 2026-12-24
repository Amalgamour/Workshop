# Return to Worldcraft Prime — Dec 23 observations (five studies)

**Summary for Matthew:** A real process kill during gate work can leave a **whole** new line in `events.jsonl` while `meta.json` is still one step behind or **empty**. The book then refuses every command until someone fixes files by hand. Prima and the Checker both measured this on Linux @ `fc3f249`; counts differ by machine but the lock is the same. Most earlier “torn log” damage was **made on purpose** in phase 1; phase 3 used **forced SIGKILL** at random times — **we still do not know how often that happens in real work**. Windows, power loss, and `check submit` kills were not tested. **Your decision:** authorize one small gate change (two halves, below) or defer. Nothing ships without you.

**To:** Worldcraft Prime  
**From:** Workshop (Core designer + recovery lab on `work/cursor`)  
**Date:** 2026-12-23  
**Director:** Matthew (L0), via Prima  

**Ask:** Findings, recommendations, limitations, and **one** smallest next step. Details stay in linked job studies.

**Shape:** [WS03 return](https://github.com/Amalgamour/Workshop/blob/94ff43d3d53433235709cd0020c45cf2250227ac/handoffs/worldcraft/WS03/README.md).

**Seated cores (Checker accepted):** [Workstation v3.2](https://github.com/Amalgamour/Workshop/blob/9a6af4c6ee2f7f9b10fa0c7e48db144047902114/docs/design/cores/workstation/Workstation%20Core%20Design.html) · [Layered Intelligence v2.1](https://github.com/Amalgamour/Workshop/blob/9a6af4c6ee2f7f9b10fa0c7e48db144047902114/docs/design/cores/layered-intelligence/Layered%20Intelligence%20Core%20Design.html) · [`docs/design/cores/INDEX.md`](https://github.com/Amalgamour/Workshop/blob/9a6af4c6ee2f7f9b10fa0c7e48db144047902114/docs/design/cores/INDEX.md) on `prima/build` @ `9a6af4c6`. This return does not seat new law.

**Limits:** Linux throwaway packs; Grok 4.5 helpers where noted; **counts are observations, not rates**. Phase 3 **forced kills on purpose** at random moments during commands — they do **not** say how often interruption happens in real work. No live Worldcraft install, workbooks, worker folders, or pins touched. No `src/` changes in this job. Evidence ≠ approval. **Recommendations only** until Matthew authorizes a build.

**Code pin:** [`src/gate/store.rs`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs) @ `fc3f249568558e8c403736544aa63f9ba15bf794`.

---

## 1. Interrupted assignment recovery (main)

**Artifacts:** [REPORT](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/REPORT.md) · [phase1 DIGEST](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase1/DIGEST.md) · [phase2](https://github.com/Amalgamour/Workshop/tree/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase2) · **[phase3 kill window](https://github.com/Amalgamour/Workshop/tree/9d832bf1edc3f12277abcceb410f64bd9fcaa164/jobs/2026-12-23-interrupted-recovery/phase3-kill-window)** ([`PRIMA-RUN.md`](https://github.com/Amalgamour/Workshop/blob/9d832bf1edc3f12277abcceb410f64bd9fcaa164/jobs/2026-12-23-interrupted-recovery/phase3-kill-window/PRIMA-RUN.md) · [`CURSOR-RUN.md`](https://github.com/Amalgamour/Workshop/blob/9d832bf1edc3f12277abcceb410f64bd9fcaa164/jobs/2026-12-23-interrupted-recovery/phase3-kill-window/CURSOR-RUN.md) · [`refusals.py`](https://github.com/Amalgamour/Workshop/blob/9d832bf1edc3f12277abcceb410f64bd9fcaa164/jobs/2026-12-23-interrupted-recovery/phase3-kill-window/refusals.py)).

**Tested / read:** Phase 1 scripted probes; Phase 2 helper reruns (1g/2g fair git); Phase 3 SIGKILL sweeps (Prima Dec 23 CST; Checker independent replay Dec 24 UTC).

**Findings:**

- **Helper reruns:** **1g** — both **Blocked** on a thin pack (no acceptance finish line); not lost work. **2g** — both **Did** after continuing a half-written file.
- **Two different log failures:**
  - **On purpose (phase 1):** scissors after a good write ([`p5c`](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase1/DIGEST.md)) or kill mid-write of a **huge** return ([`p5a`](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase1/DIGEST.md)) → torn last line.
  - **Real kill (phase 3):** [`append`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs) appends a **whole** line to `events.jsonl`, then [`write_views`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs) rewrites pack/worker/knowledge views and writes **`meta.json` last**. Kill in that gap → last line valid, but `meta` lags or is **wiped** (`write_json` overwrites in place). Open, verify, rebuild, retry refuse exit **1**; no built-in repair.
- **Prima `returns submit` random (250):** **31** locked (meta one behind), **122** before log grew (fine), **34** after (retry **6**), **63** finished, **0** torn — [`PRIMA-RUN.md`](https://github.com/Amalgamour/Workshop/blob/9d832bf1edc3f12277abcceb410f64bd9fcaa164/jobs/2026-12-23-interrupted-recovery/phase3-kill-window/PRIMA-RUN.md).
- **Checker `returns submit` random (250), same pin:** **35** locked one behind, **5** locked **empty `meta.json`**, **108** before write, **42** after (retry **6**), **60** finished, **0** torn. Kill when log grew: **250/250** locked. **`packs pull`**, 50 random kills: **3** locked — not submit-only, but submit has the larger window — [`CURSOR-RUN.md`](https://github.com/Amalgamour/Workshop/blob/9d832bf1edc3f12277abcceb410f64bd9fcaa164/jobs/2026-12-23-interrupted-recovery/phase3-kill-window/CURSOR-RUN.md).
- **Phase 1 `p5b`:** kill **during** submit; run still finished before probe → did not catch meta-lag (inference from `p5b_*` files).

**Recommended improvement (one change, two halves — either half alone still locks):**

1. **(a) Open recovery:** When `meta.next_event` is **exactly one** less than `last_event_n + 1`, the **last line is whole valid JSON**, and sequence checks pass — treat the log as truth, refresh views, fix `meta`, then append **one** audit event (e.g. `gate.recovered`) **only if** that lag was found.
2. **(b) Atomic `meta.json` only:** Write `meta.json` via temp file + rename (not the whole `events.jsonl` — that would copy the full record every append).

**Tradeoff:** Today, someone who **appends one well-formed line by hand** without updating `meta` is **refused**; after (a), that shape **recovers** like a kill window. The same person can already **edit `meta.json` to match** the log, so the check mainly catches **accidents and careless edits**, not a determined editor. **Empty `meta.json` still refuses** after (a) alone; (b) addresses mid-write wipe. **Later:** quarantine for **unclaimed torn** last lines ([`read_events`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs) fails first; rare in phase 3, common in `p5a`).

**Recommended behavior (not built):** On recovery, align `meta.json` first, then record the audit event. If that append is killed, the next open should **repeat safely** (idempotent lag detection). **`open` already calls `write_views` today** even for read-only commands that open the store ([`Store::open`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs) ~94–117).

**Limitations:** Forced SIGKILL during tests only; real-world rate unknown; power loss and Windows not tested.

**Tests not run:** Patched `ws`; Windows; production packs; **`check submit` kill sweep** (only sample `packs pull`).

---

## 2. Checker completion visibility

**Artifact:** [STUDY](https://github.com/Amalgamour/Workshop/blob/e0443c6a7c58dfee88c21e5d98310367f00ac39d/jobs/2026-12-23-checker-visibility/STUDY.md).

**Findings:** Milestone states derivable; “evidence prepared” not official; late-start **unconfirmed**.

**Recommended improvement:** Read-only sub-labels; optional future `check.evidence_prepared`.

**Limitations:** No Worldcraft disk replay. **Tests not run:** UI or new events.

---

## 3. Paired experiment support

**Artifact:** [STUDY](https://github.com/Amalgamour/Workshop/blob/cbd31a5ccb446cabe4e33995e6ff5ad11938515f/jobs/2026-12-23-paired-experiments/STUDY.md).

**Findings:** Per-pack verdicts work; no paired-set in gate.

**Recommended improvement:** Prime manifest + L2 checks; L1 comparison after `Checked`.

**Limitations:** No cross-pack code. **Tests not run:** Live two-builder run.

---

## 4. Time and usage records

**Artifact:** [STUDY](https://github.com/Amalgamour/Workshop/blob/1a4f1fe8fc2d95811d9041542a666da7b835739e/jobs/2026-12-23-time-and-usage/STUDY.md).

**Findings:** Milestone gaps measurable; usage **unknown**. **Matthew ruled Dec 16:** empty provider hook; ledger-only cost.

**Recommended improvement:** Runbook derivations.

**Limitations:** Off-log time invisible. **Tests not run:** Provider metering.

---

## 5. Invention provenance

**Artifact:** [STUDY](https://github.com/Amalgamour/Workshop/blob/abbf2088d8763fc6f5d6d3e9a27af45897bea74d/jobs/2026-12-23-invention-provenance/STUDY.md).

**Findings:** Gate proves bytes/actors, not ideas; `knowledge_ids` strip/replay quirk.

**Recommended improvement:** Future `invention.claim` (paper).

**Limitations:** Not legal advice. **Tests not run:** New commands.

---

## Smallest useful next step (one change, two halves)

Matthew authorizes at **`fc3f249`+:**

- **(a)** Open-path meta-lag recovery (exactly one behind, whole last line).
- **(b)** Temp file + rename for **`meta.json` only**.

**Acceptance (patched build; `fc3f249` baseline):**

- **Must recover:** `sweep.py` **SIM** (submit OK, then rewind `meta` one step) and replay sweeps — meta-lag locked count → **0**; empty-meta kills → **0**.
- **Must still refuse** (automated [`refusals.py`](https://github.com/Amalgamour/Workshop/tree/9d832bf1edc3f12277abcceb410f64bd9fcaa164/jobs/2026-12-23-interrupted-recovery/phase3-kill-window)): record cut short; `meta.json` ahead of log; `meta.json` two or more behind; event numbering break; malformed last line; empty `meta.json`. On baseline today all seven refuse ([`REFUSALS-OUTPUT.txt`](https://github.com/Amalgamour/Workshop/blob/9d832bf1edc3f12277abcceb410f64bd9fcaa164/jobs/2026-12-23-interrupted-recovery/phase3-kill-window/REFUSALS-OUTPUT.txt)). After patch, **`hand_added_whole_line`** should recover; the other six must stay refused.

---

## Surprises · failed predictions · negatives

- Meta-lag lock **reproduced independently** (Checker); **empty meta on real kill** (5/250) — Prima did not bucket that in the random table.
- Hand-appended whole line **same refusal as meta-lag** today (`refusals.py`).
- **1g** thin pack; **2g** worked; **`p5b`** missed meta-lag class.
- Deliberate **truncate / huge write** still a **separate** class from meta-lag.
- Delete `meta.json` by hand once unblocked — observation only, not advice.
- Checker late-start unconfirmed; duplicate `pack.pull`; usage unknown not zero.

---

## Decision for Matthew now

**Authorize the two-halves gate fix** (open meta-lag recovery + atomic `meta.json` write), or **defer**.

**Later options:** torn-tip quarantine; pack acceptance bar; checker visibility event; paired manifest; invention ledger; Windows / power-loss replay; counsel on inventorship.

---

## Done / not done (this return)

**Done:** Five-study return; Prima phase3 numbers; Checker independent 250×2 + pull sample; `refusals.py` + baseline output; corrections through Checker review; seated WS/LI alignment; plain Matthew summary.

**Not done:** Authorized **code** patch (by design); Windows / power loss / **`check submit`** kill matrix; Worldcraft live trial; torn-line quarantine product step.

---

*Model: Cursor (Core designer)*
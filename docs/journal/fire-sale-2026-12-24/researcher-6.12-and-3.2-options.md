# Design options — matrix rows **6.12** and **3.2** (F-017)

**Author:** Cursor (Researcher)  
**Date:** 2026-12-24  
**Branch:** `practice/fire-sale-2026-12-24-research` (from `origin/work/cursor` @ `79d889e`)  
**Audience:** Prima, Matthew (options only — **no Director rulings** in this memo)

**Matrix status (fire-sale working copy):**

| Row | Codex ask (short) | Matrix today |
|-----|-------------------|--------------|
| **3.2** | Model **and actual** provider on each worker | **partly** — `practice_matrix_rows` proves register/status **echo** `--model` / `--provider`; not live verification |
| **6.12** | State **provider/app limits**; queued messages OK where wake-up unavailable | **not built** — no limitation catalog or proof tests |

**Grounding sources (named):**

1. **Workstation Core Design v3.2** — `docs/design/cores/workstation/Workstation Core Design.html` on `origin/prima/build` @ `1c45d00d`  
2. **Layered Intelligence Core Design v2.1** — `docs/design/cores/layered-intelligence/Layered Intelligence Core Design.html` on `origin/prima/build` @ `1c45d00d`  
3. **`jobs/2026-12-23-time-and-usage/STUDY.md`** on `origin/work/cursor` (gate events, `provider_usage_hook`, provenance labels)

**Related Codex prose:** `jobs/2026-12-16-worldcraft-mvp/CODEX-REQUIREMENTS.md` §3 (worker fields, states including **Usage limited**, active vs waiting) and §6 (async Prime; **persistent queued messages** where automatic wake-up unavailable).

**Program facts today (evidence, not options):**

- `workers register` writes **model**, **provider**, **executable**, **version**, **capabilities** to gate views; `workers status` / `workers capabilities` read them back (`tests/practice_matrix_rows.rs` `row_3_2_model_and_provider_on_status`).
- `provider_usage_hook` is **wired** on status but **`recording: false`**, status text **not wired (Director ruling Dec 16)** — matches time-and-usage study; no token meter, no automated limit enforcement (`PAID_LIMIT_DEFERRED`).
- Worker state enum includes **Usage limited** in code, but nothing in the study pins a provider signal that sets it.
- **Partial async path:** `pack.question` / `pack.answer` and `workers message` exist (**6.9–6.11** partly built); **6.12** is the explicit “limitations + fallback” catalog, not the same row.

**Design alignment (read-only):**

- **LI-P0:** capability ≠ permission; **L2** (gate) should verify what it can deterministically; **L1** interpretation stays distinct from Clerk facts.
- **WS:** dual-use guided TUI / same log (**t939u**); no punch clock (**WS-D8**); session stop/resume without inferring allowance from sign-in alone (time-and-usage §2).
- Neither seated core defines a **provider limitation catalog** or **live provider attestation** — both rows extend the gate **observability** layer under Codex §3, not a new product surface.

---

## Row **3.2** — “Model and actual provider”

### What Codex is asking

Per-worker visibility of **who the worker claims to be** (model + provider) and **what actually ran** — not only registration strings copied into status JSON.

### What is already honest (keep labeling)

**Partly built** is the correct matrix status: the gate **measures registration fields**, not provider reality. The existing test should keep a note: *echo only*.

### Options (bounded)

| ID | Option | What Workshop would do | Proof / matrix | Tradeoffs |
|----|--------|------------------------|----------------|-----------|
| **3.2-A** | **Registration + provenance label (minimal)** | Status always shows `registered_model` / `registered_provider` and a fixed `actual_provider_provenance: "registration_only"` (or `unknown`). | Extend **3.2** test to assert provenance field; row stays **partly** but honest. | Does not satisfy Codex “actual” in a strong sense; **no false precision**. |
| **3.2-B** | **Launch-time self-report (worker wrapper)** | On `worker.launch` / periodic `worker.heartbeat`, append optional event: `actual_model`, `actual_provider`, `method: worker_report`, `provenance: estimated`. Gate displays latest with label. | New test: launch with env-injected report; status shows both registered and reported. | Trusts wrapper; matches time-and-usage **estimated** tier; good for Cursor/cloud CLIs Workshop does not own. |
| **3.2-C** | **Executable attestation (L2 check)** | At `workers register`, store hash of `--executable` path + `--version`; on launch, re-hash running binary (PID) when OS allows; refuse or flag mismatch. | **3.2** moves toward **built** for “actual CLI”; model/provider still registration unless **B** added. | Strong for local binaries; **weak** for cloud agents with no stable PID/binary on host. |
| **3.2-D** | **Provider API capture (HTTP client wrapper)** | Worker process that calls OpenAI/Anthropic/etc. logs response `model` + `usage` into gate via new `provider.usage` event (opt-in). | Dedicated tests with fixture HTTP; new matrix row or extend **3.13** usage hook. | Real tokens only where Matthew’s stack is the HTTP client; needs credentials boundary (out of scope for empty hook). |
| **3.2-E** | **Do not claim “actual” in gate** | Codex row **3.2** reworded to “registered model/provider” + **3.13** for usage; Director waives “actual” until **B** or **D**. | Matrix **built** for registration; **3.2** closed by ruling + doc. | Requires Matthew/Codex text change — parked below. |

**Researcher lean (not a ruling):** **3.2-A** now + **3.2-B** as smallest path toward “actual” without pretending the hook measures tokens; **3.2-C** if Worldcraft workers are always local executables.

---

## Row **6.12** — Provider/app limits and queued-message fallback

### What Codex is asking

When a **host app or provider** cannot auto-wake (Prime idle, rate limit, allowance exhausted), Workshop should **say so clearly** and allow **persistent queued messages** as an acceptable substitute — not silent failure or fake “Running.”

### What exists nearby (not 6.12)

- `workers message` → event + inbox on status (**2.13** built).
- Q&A wake: `pack.question` / `pack.answer` (**6.9** built; **6.11** partly — Prime-idle not isolated).
- States: **Waiting for input**, **Blocked**, **Usage limited** (name in code); **no catalog** of which CLIs hit which limits.
- **3.15 / 3.16** (needs-human / waiting) partly overlap **behavior** but not **limitation documentation**.

### Options (bounded)

| ID | Option | What Workshop would do | Proof / matrix | Tradeoffs |
|----|--------|------------------------|----------------|-----------|
| **6.12-A** | **Static limitation catalog (docs + status pointer)** | Versioned `docs/design/provider-limits.yaml` (or gate config): per `provider`/`executable` keys, human text: rate limits, no auto-wake, queue OK. `workers status` adds `limitations_ref` + `queued_messages_ok: true`. | Test: register grok-01 → status includes catalog entry id; **6.12** → **built** (read-only). | Does not detect live limit; **honest** identification only. |
| **6.12-B** | **Runtime limit state + queue depth** | Worker or wrapper calls `workers limit-reached --reason ...` → state **Usage limited**; messages append to durable queue on worker status; Prime reads via `workers status` / events. | Tests: limit event, message while limited, state visible; async wake **not** required. | Requires wrapper discipline; may lie if not called. |
| **6.12-C** | **Gate-only: infer “maybe waiting” (no catalog)** | Extend status with `observed: unknown` for limits; expose **message queue length** + last `pack.question` only. Row stays **partly**; document that limits are **unknown** unless **A** or **B**. | Small test on queue fields only. | Satisfies “queued messages fallback” weakly; **does not** satisfy “identify limitations clearly.” |
| **6.12-D** | **Director TUI / handoff page slice** | Reuse **10.x**-style views: one read-only panel “Known limits (catalog)” + “Pending messages” — Matthew/Prime never use raw shell (**t816u**). Implements **A** or **B** in UI layer. | UI test or snapshot; matrix **6.12** tied to visible panel. | UI work; still needs catalog or events underneath. |
| **6.12-E** | **Defer 6.12; strengthen 6.11 only** | Document that **pack.question** + `workers message` **are** the fallback; leave **6.12 not built** until provider catalog is worth it. | No new tests; matrix unchanged. | Honest deferral; Codex sentence remains unproved. |

**Researcher lean (not a ruling):** **6.12-A** + queue visibility (**6.12-D** optional) matches Codex without auto-wake fantasy; add **6.12-B** only for workers with a cooperating wrapper.

---

## Paired delivery options (if Prima wants one brief)

| Bundle | Rows addressed | Size |
|--------|----------------|------|
| **Honesty first** | **3.2-A** + **6.12-C** | Smallest code; matrix truth labels; **6.12** stays partly |
| **Worldcraft daily** | **3.2-A** + **3.2-B** + **6.12-A** + message queue in status | Medium; no live limit detection |
| **Strong local workers** | **3.2-C** + **6.12-B** | Larger; assumes wrapper/local binaries |

---

## Parked Director questions (4-part format)

### Q1 — What counts as “actual provider” for row **3.2**?

1. **Decision:** Should gate **ever** display an “actual” provider/model without a `provenance` label, or is registration-only enough until worker-report or API capture exists?  
2. **Why it matters:** Wrong display drives wrong allowance, checker pairing, and L1/L3 routing expectations (**LI-P0**, **LI §1**).  
3. **Options:** **3.2-A** only · **3.2-A+B** · **3.2-C** for binaries · **3.2-E** (Codex wording waive).  
4. **If deferred:** Team proceeds with **3.2-A** provenance fields only; matrix stays **partly** with explicit echo note (no upgrade to **built** without your pick).

### Q2 — Provider/app limitation catalog vs runtime signals (**6.12**)

1. **Decision:** Is a **static, human-maintained catalog** (which apps cannot auto-wake Prime) acceptable as “identify clearly,” or must the gate observe live limit events?  
2. **Why it matters:** Codex §6 promises clear limits and allows **queued messages** instead of wake — over-promising auto-wake wastes build; under-documenting limits wastes Prime time.  
3. **Options:** **6.12-A** catalog · **6.12-B** runtime · **6.12-A+B** · **6.12-E** defer.  
4. **If deferred:** No **6.12** tests; rely on **2.13** / **6.9** with status text `limitations: unknown` ( **6.12-C** ).

### Q3 — Token / allowance hook (**3.13** adjacent; touches **3.2**)

1. **Decision:** Keep **Dec 16** empty hook + **no paid limit enforcement**, or authorize **read-only** ingestion (worker-report or API) with **measured / estimated / unknown** labels per time-and-usage §5?  
2. **Why it matters:** Feeds **Usage limited** state and weekly planning without Goodhart speed bias (study §6).  
3. **Options:** Unchanged hook · read-only events · `cost.record` only · full meter (large).  
4. **If deferred:** `provider_usage_hook` stays empty; **Usage limited** remains name-only.

### Q4 — Weekly allowance inputs (from time-and-usage study §7)

1. **Decision:** May Prima use **gate milestone spans** (issue→return) as **measured** allowance planning data, or must allowance ignore gate time entirely until Q3 is settled?  
2. **Why it matters:** WS-D8 rejects punch clock; conflating sign-in or wall gaps with “usage” harms workers (**study §6**).  
3. **Options:** Milestones only · milestones + labeled self-report · no gate-derived time.  
4. **If deferred:** No Director timeline view; events retain `unix` only for ad hoc queries.

---

## What this memo does **not** do

- No matrix row status changes (Checker / Builder B).  
- No code or test commits beyond this document.  
- No change to seated Workstation or LI HTML.  
- No ruling on Cursor/cloud agent internals (study: **unknown to Workshop**).

---

## References

| Artifact | Pin / path |
|----------|------------|
| Workstation v3.2 | `prima/build` @ `1c45d00d` — `docs/design/cores/workstation/Workstation Core Design.html` |
| LI v2.1 | `prima/build` @ `1c45d00d` — `docs/design/cores/layered-intelligence/Layered Intelligence Core Design.html` |
| Time & usage study | `origin/work/cursor` — `jobs/2026-12-23-time-and-usage/STUDY.md` |
| Codex §3 / §6 | `jobs/2026-12-16-worldcraft-mvp/CODEX-REQUIREMENTS.md` |
| Gate hook | `src/gate/store.rs` `provider_usage_hook` (pin per study: `fc3f249`) |
| Test **3.2** | `tests/practice_matrix_rows.rs` `row_3_2_model_and_provider_on_status` |

---

*End of memo*
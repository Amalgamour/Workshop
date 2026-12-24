# Time and model-usage recording — design study (paper only)

**Repo:** `Amalgamour/Workshop`  
**Branch:** `work/cursor` (research only; no product code changed)  
**Code pin (gate / usage):** `fc3f249568558e8c403736544aa63f9ba15bf794`  
**Design pin (Workstation combined v3.2, draft):** `16f7bca43931debfb988179839654943e3b90bbb` (`jobs/2026-12-23-ws-combine/Workstation Core Design - combined v3.2.html`)  
**Related jobs:** `jobs/2026-12-16-worldcraft-mvp/CODEX-REQUIREMENTS.md`, `GATE-RECORD.md`, `BUILD-PLAN.md`; `jobs/2026-12-23-interrupted-recovery/` (Phase 1 digest on branch)  
**Author:** Cursor (Builder A)  
**Standing ruling (Matthew, Dec 16):** Provider model-usage is an empty hook; paid API cost is append-only ledger only, no limit. Findings that would change that are questions for Matthew, not assumptions.

**Official time-bearing records today**

| Record | Role |
|--------|------|
| `.ws/gate/events.jsonl` | SoT; every event has `unix` (`GATE-RECORD.md` L20–L27; `store.rs` `append` L225–L242 @ pin) |
| `.ws/sign-in.log` | Local workshop sign-in lines (ISO timestamp); **not** in the gate log (`session/mod.rs` L633–L645 @ pin; design WS-D8: no punch clock) |
| `pages/.../log.jsonl` | Workshop pass log (separate; not replayed with gate) |
| Worker session files | `updated_unix` on write (`store.rs` ~L5672 @ pin) |

---

## 1. Five numbers — can events derive them honestly?

Below, **measurement** means a number fixed by an append-only event (or a deterministic function of event fields) at write time. **Estimate** means a post-hoc derivation from sparse signals. **Unknown** means no honest number without new instrumentation or an external provider.

### 1.1 Elapsed time (calendar / wall span)

| Question | Answer |
|----------|--------|
| From events today? | **Partially.** Any pair of gate events yields \(\Delta t = \text{body/event}_\text{later}[\texttt{unix}] - \text{event}_\text{earlier}[\texttt{unix}]\). Project span: first vs last event `unix`, or `meta.created_unix` after replay (`store.rs` replay L131–L135, meta L153–L160 @ pin). |
| Events / fields | All kinds; top-level `unix` on each line (`GATE-RECORD.md` L25; `append` L237–L239 @ pin). |
| Measurement or estimate? | **Measurement** of *time between recorded milestones* (issue → pull → return → check, etc.). It is **not** measurement of “time on task” unless those milestones bound the work. |
| What makes it wrong? | **Clock change** (`now_unix()` uses host `SystemTime` at append — L6284+ @ pin). **Sleep / hibernate:** no events while asleep; the next gap looks like one long span. **Open session:** idle time before `worker.stop` / `return.submit` is inside the gap. **Missing events:** truncated log breaks verify/rebuild (`store.rs` rebuild L168–L174 @ pin); spans across truncation are undefined. |

### 1.2 Active work (worker making progress)

| Question | Answer |
|----------|--------|
| From events today? | **Only as a coarse proxy**, not as Codex “active vs waiting” (CODEX-REQUIREMENTS.md L143–L145). |
| Proxies | `worker.launch` / `worker.resume` → state `Running` + `pid` (`store.rs` L1029–L1046, L1151–L1167 @ pin). `worker.stop` / `worker.pause` / `worker.exit` end running (`L707–L711`, `L1079–L1088`, `worker.exit` apply ~L3358+ @ pin). `pack.pull` marks builder took assignment (`L1478–L1485 @ pin). `return.submit` marks builder claims done (`L2414–L2429 @ pin). |
| Measurement or estimate? | **Estimate** if defined as “process was alive” (`process_alive(pid)` on status — e.g. L380–L381, L1052 @ pin): CLI/tools may be blocked on stdin, rate limits, or human approval without any gate event. **Unknown** for “model tokens flowing” — no gate field. |
| What makes it wrong? | Process up but idle; **worker left session open**; **Director-paused project** while process still running until stopped; reconciliation `worker.exit` only when gate is queried (`reconcile_worker_exits` ~L762+ @ pin) — death may be recorded late. |

### 1.3 Waiting time (blocked on others / limits / input)

| Question | Answer |
|----------|--------|
| From events today? | **Partially** — only where the log records a deliberate wait state. |
| Reliable slices (measurement) | **Director pause:** `project.pause` / `project.resume` (`L498–L527 @ pin). **Pack pause:** `pack.pause` / `pack.resume` (`L1677–L1686 @ pin). **Prime Q&A:** `pack.question` until `pack.answer` (kinds in `GATE-RECORD.md` L26). **Checker queue:** pack `state=Checking` and `ready_for_check` bucket `waiting` (`packs_ready_for_check` L1938–L1942 @ pin) — **wall time since `check.assign`** is measurable if that event’s `unix` is paired with `check.submit`. **Usage limited:** state name exists in Codex (L140) but **no provider meter** fills it (`provider_usage_hook` L31–L39 @ pin). |
| Same as “active” from outside? | **Yes** for `Running` + alive process: gate cannot see “waiting for permission, auth, input, usage reset” (CODEX L145) without **worker-reported** or **provider** data. |
| Measurement or estimate? | Paused/project-blocked intervals: **measurement** between paired events (if both appended). “Running but waiting”: **unknown**. |
| What makes it wrong? | Forgotten `resume`; pause without resume; **sleep** stretches uncovered time; questions answered out-of-band without `pack.answer`. |

### 1.4 Recovery cost (after interruption)

| Question | Answer |
|----------|--------|
| From events today? | **Counters yes; labor cost mostly no.** |
| Observable counters | `worker.resume` body `resume_count` (`L1167 @ pin). `worker.launch` body `auto_retry_count` after failed state (`L1045 @ pin). `return.submit` idempotency — retry same content → exit 6, no duplicate event (`L2401–L2411 @ pin). Sub-prime Phase 1: `return.submit_count=1`, retries `6` on duplicate submit (`jobs/2026-12-23-interrupted-recovery/phase1/DIGEST.md` rows p4, p5b, p7b). |
| Time-based recovery | Wall \(\Delta t\) from `worker.exit` / `worker.stop` / `project.pause` to next `worker.resume` / `pack.pull` (retry) / `return.submit` is **estimate** of calendar recovery delay, not redo work. |
| Interrupted-recovery lab | **Partial implementation on disk is invisible to gate** (PREDICTIONS.md Point 2–3). **Truncated log** → verify/rebuild fail exit 1 (`DIGEST.md` p5a, p5c, p7c) — recovery cost shifts to human rebuild, not a counted field. |
| Measurement or estimate? | Event counts: **measurement**. Tokens/context re-read, re-implementation, Matthew’s time: **unknown** unless returned in `performance` / narrative (self-report). |
| What makes it wrong? | Off-log work; fresh worker duplicating effort without new gate events; **sigkill mid-append** (digest p5a). |

### 1.5 Model usage (tokens, turns, allowance)

| Question | Answer |
|----------|--------|
| From events today? | **No provider measurement.** |
| What exists | `provider_usage_hook` — wired, `recording: false`, `entries: []`, status `not wired (Director ruling Dec 16)` (`store.rs` L25–L39, surfaced on status L368–L369, L738–L739 @ pin; BUILD-PLAN.md Q-USAGE L168). Optional **`cost.record`** / return body `cost` → ledger in **currency units**, source `manual` or `worker_report` (`L421–L467, L2431–L2452 @ pin) — **not** token usage. Return template **`performance.measurements`** (required object on Did — L2313–L2316; form L4283–L4287 @ pin) — **self-report**, not validated by Workshop. |
| Measurement or estimate? | Hook: **unknown**. Cost ledger: **measurement of declared amount** (still depends on honest reporting). Performance array: **estimate / narrative** unless tied to provider receipts. |
| What makes it wrong? | Empty hook; fabricated `cost`; empty `performance.measurements` satisfies schema but records nothing. |

---

## 2. Active work vs waiting — what can be told apart?

**Can distinguish (gate log + views)**

- **Director or pack paused** vs active mutations allowed (`project.pause`, `pack.pause` vs successful `append` of work events).
- **Waiting on checker** vs **ready for checker** vs **blocked on failed check** (`packs_ready_for_check` `waiting` / `ready` / `blocked` — L1924–L1936 @ pin; states `Returned` / `Checking`).
- **Waiting on Prime for Q&A** (`pack.question` without matching `pack.answer` in replay order).
- **Process not running** (`Paused`, stopped, or `worker.exit`) vs **Running** with live `pid`.

**Cannot distinguish (should show as unknown / not claimed)**

- Builder **Running**, process alive, but blocked on **CLI login**, **usage reset**, **stdin prompt**, or **network** (CODEX L143–L145).
- **Active thinking** inside a cloud agent session with no local process in gate (not in Stage 0.5 worker.launch model).
- **Partial off-log implementation** (interrupted-recovery Point 2–3).

**Design alignment:** Combined v3.2 explicitly removed punch clock; sign-in is a **log line**, not allowance metering (`Workstation Core Design - combined v3.2.html` WS-D8, WS-O2). Elapsed time for allowance planning should not be inferred from sign-in alone without labeling.

---

## 3. Recovery cost — how to count after interruption?

**Recommended accounting tiers (honesty labels)**

1. **Gate-measured (append-only)**  
   - Count of `worker.resume`, `auto_retry_count` on launch, `return.submit` attempts (including exit-6 duplicates as *attempts*, not as duplicate log rows).  
   - Wall time between explicit boundary events: last `worker.stop`/`worker.exit` → next `worker.resume` or successful `return.submit`.

2. **Lab-measured (interrupted-recovery Phase 1)**  
   - Idempotent return after commit: retry exit **6**, single `return.submit` in log (`DIGEST.md` p4, p7b).  
   - Truncated / sigkill-during-append: **verify/rebuild exit 1**, `return.submit=0` (p5a, p5c) — recovery = **repair log + human re-submit**, not auto-counted.

3. **Should remain unknown until worker reports**  
   - Context re-load, lines of code re-written, duplicate experiments on disk without new commits.  
   - Optional future: structured `recovery` block on return (estimated) with fields for `interruption_kind`, `redo_scope` — **not** implemented today.

**Do not** sum “recovery cost” into allowance as a single number without splitting measured gate counters from estimated labor.

---

## 4. Model providers — usage visible to a local program?

**Confirmed without new credentials (public documentation only; not exercised in this study)**

| Provider / tool | Local programmatic usage? | Notes |
|-----------------|---------------------------|--------|
| **OpenAI HTTP API** | Yes, in **response JSON** | Documented `usage` object (prompt/completion tokens) on chat completions — e.g. [API reference — Chat create](https://platform.openai.com/docs/api-reference/chat/create). Requires the **calling process** to capture responses. |
| **Anthropic Messages API** | Yes, in **response** | `usage` with input/output tokens — [Messages API](https://docs.anthropic.com/en/api/messages). Caller must record. |
| **Google Gemini API** | Yes | `usageMetadata` on generateContent responses — [Google AI Gemini API](https://ai.google.dev/gemini-api/docs). |
| **Ollama (local)** | Limited | Local inference; no subscription ledger in the standard REST API (model pulls are separate from per-request token accounting in many setups). |
| **Workshop gate / `ws`** | **No** | `provider_usage_hook` does not call providers (`store.rs` L31–L39 @ pin). |
| **Cursor / cloud agents** | **Unknown to Workshop** | Allowance and model usage are account/product scoped; not exposed into this repo’s gate log per Dec 16 ruling. No new provider access was added for this study. |
| **Codex CLI, Claude Code, vendor TUIs** | **Unknown** | May log locally or only on vendor side; Workshop does not ingest unless a **worker_report** or future hook is implemented. |

**Practical implication:** Token usage is only **measurable** where (a) Matthew’s worker wrapper is the HTTP client, or (b) a provider publishes a **billing/usage API** the wrapper is authorized to poll — both out of scope for the empty hook.

---

## 5. Smallest record shape — always label measured / estimated / unknown

Proposed **one scalar or vector entry** in gate-adjacent JSON (views, status, or future `timing.summary` event). Every value carries provenance; never display bare numbers in the TUI.

```json
{
  "metric": "wall_seconds_pack_issue_to_return",
  "value": 3842,
  "unit": "s",
  "provenance": "measured",
  "method": "gate_event_unix_delta",
  "from_event": { "kind": "pack.issue", "n": 41 },
  "to_event": { "kind": "return.submit", "n": 88 },
  "computed_unix": 1734999999,
  "caveats": ["host_clock", "includes_idle_and_sleep_gaps"]
}
```

```json
{
  "metric": "active_work_seconds",
  "value": null,
  "provenance": "unknown",
  "method": "not_instrumented",
  "note": "Running+pid does not prove model progress"
}
```

```json
{
  "metric": "provider_tokens_input",
  "value": 128450,
  "provenance": "estimated",
  "method": "builder_self_report",
  "source": "return.body.performance.measurements[0]",
  "note": "MADE-UP EXAMPLE — not from provider"
}
```

`provenance` enum: `measured` | `estimated` | `unknown`. **`value: null` required when `unknown`.** Estimated rows must include `source` and must not use the same UI styling as measured gate deltas.

---

## 6. How these numbers could do harm

- **Speed bias:** Shorter `pack.issue`→`return.submit` wall time rewards skipping tests, shallow returns, or rushing past design — conflicts with Matthew’s rule that slower, design-faithful work beats fast flawed work.
- **False precision:** Showing hook `recording: false` as “0 tokens” or omitting provenance reads as **measurement**; misleads weekly allowance planning.
- **Penalizing recovery:** Counting `worker.resume` or long post-interruption gaps as “waste” punishes honest recovery from limits, crashes, or Director pauses — without crediting quality of rebuilt context.
- **Comparing workers:** Wall-clock proxies favor fast CLIs and always-on machines; punish careful checkers and workers who **pause** with `pack.pause` / questions.
- **Cost ledger ≠ usage:** `cost.record` totals can be gamed with low declared amounts; conversely honest high reports look “expensive” without outcome context.
- **Goodhart on returns:** Mandatory `performance.measurements` can become filler unless provenance rules apply.

**Mitigation (design):** Read-only derivatives first; provenance on every figure; no automated refuse/limit on time or tokens (consistent with Q-PAID 10.16 deferred); Prime/Director sees **ranges and event spans**, not leaderboards.

---

## 7. Build vs not build — and smallest first step

| Case **for** building (typed, honest derivatives) | Case **against** (or defer) |
|-----------------------------------------------------|-----------------------------|
| Matthew plans around a **weekly allowance**; need **separate** measured milestones from guesses (handoff WHY). | **Active work** and **token usage** need provider/worker instrumentation the Dec 16 hook deliberately deferred. |
| Gate already has **`unix`** on every event — cheap, faithful **milestone timelines**. | Punch clock rejected (WS-D8); sign-in log is not gate SoT — dual records confuse if merged without labels. |
| **Recovery** and **waiting** partially observable via pause/Q&A/checker states. | Deriving allowance metrics invites **speed bias** unless UI and policy treat them as diagnostic only. |
| **`cost.record`** pattern exists for money; provenance pattern can mirror for time. | Interrupted recovery shows **large unknown labor** (disk-only partial work) — a dashboard may imply coverage that does not exist. |

**Which is stronger?** **For** read-only, provenance-labeled **milestone timing** from existing events. **Against** treating any derived dashboard as operational truth for allowance or worker comparison until provider hook or worker-reported usage is designed with Matthew.

**Smallest useful first step (no new provider access):**  
A **read-only** command or Director view section, e.g. `gate timeline` / extend `project_status`, that lists **only** `provenance: measured` intervals from explicit event pairs (issue→pull→return→check.assign→check.submit; project.pause spans; question→answer), plus explicit **`unknown`** rows for active work and token usage — reusing `provider_usage_hook` text, never inventing zeros.

**Question for Matthew (not assumed):** Should weekly allowance use **gate milestone spans** only, or also **self-reported `performance` / cost`**, given both can be empty or speculative?

---

## References (file:line @ `fc3f2495` unless noted)

- `src/gate/store.rs` — `provider_usage_hook` L31–L39; `append`/`unix` L225–L242; `cost.record` L421–L467; `worker.launch`/`resume` L1029–L1167; `packs_ready_for_check` L1892–L1964; `return.submit` + performance gate L2313–L2429; empty return `performance` L4283–L4287  
- `jobs/2026-12-16-worldcraft-mvp/GATE-RECORD.md` L16–L27  
- `jobs/2026-12-16-worldcraft-mvp/CODEX-REQUIREMENTS.md` L130–L145, L336–L394  
- `jobs/2026-12-16-worldcraft-mvp/BUILD-PLAN.md` L168–L170  
- `jobs/2026-12-23-ws-combine/Workstation Core Design - combined v3.2.html` — WS-D8, WS-O2, WS-P4 (session stop/resume; design @ `16f7bca4`)  
- `jobs/2026-12-23-interrupted-recovery/phase1/DIGEST.md`, `PREDICTIONS.md`  
- `src/session/mod.rs` L633–L645 — `.ws/sign-in.log` (workstation path, not gate)
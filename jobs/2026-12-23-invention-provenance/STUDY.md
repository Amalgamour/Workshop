# Invention provenance & restricted context — design study

**Date:** 2026-12-23  
**Requested by:** Matthew (L0 Director), via Worldcraft Prime  
**Author:** Core designer (paper only)  
**Status:** Study — not seated law, not legal advice  
**Inputs (read-only):**

| Artifact | Commit | Use |
| --- | --- | --- |
| `src/gate/` (packs, grants, events, hashes) | `fc3f249568558e8c403736544aa63f9ba15bf794` | What the gate already records |
| Workstation core v3.2 (Checker) | `16f7bca43931debfb988179839654943e3b90bbb` | Pull/pack/return/check chain; L2 Clerk vs L1 checker |
| Layered Intelligence v2.1 combine draft | `6dff1a11a7e48f80fb43192928c10969d038141e` | L0–L4, grants, cheapest-level routing |

**Outside references (3):**

1. [W3C PROV-DM: The PROV Data Model](https://www.w3.org/TR/prov-dm/) — entities, activities, agents, attribution (`wasAttributedTo`).  
2. [USPTO MPEP § 2001 — Duty of Disclosure](https://www.uspto.gov/web/offices/pac/mpep/s2001.html) — what must be disclosed in patent prosecution (not answered here).  
3. [37 CFR § 1.56 — Duty to disclose information material to patentability](https://www.ecfr.gov/current/title-37/chapter-I/subchapter-A/part-1/subpart-B/subject-group-ECFRd0f79bc8d99d445/section-1.56) — regulatory text counsel may apply.

All examples below are **SYNTHETIC** (fictional “WidgetCo” / “Director Ada” / “builder-grok”). No Matthew or Worldcraft invention text is reproduced.

---

## Executive recommendation

**Build a thin, append-only “origin ledger” beside the existing gate log**, reusing `knowledge.*` for experiments and tightening **pack issue** so every worker handoff carries a **context manifest** (hashes of what was shown, not just what was assigned). Provider-agnostic by design: agents are Workshop **worker ids** and **roles**, not vendor SKUs. **Case for building is stronger than case against** for Matthew’s stated goal (separating his original ideas from model polish *at capture time*), but the design must be honest that **no in-repo record recovers secrecy after text leaves the machine**.

**Smallest useful first step:** one new gate event kind, `invention.claim`, written only by L0 (or delegated clerk acting on signed Director instruction), immutable via append-only log; required **before** `pack.issue` when a pack tag includes `tracks_invention: true`. Link to `knowledge.create` for experiment rows. Defer automated Clerk minimization to step two (`pack.issue` body lists `context_manifest_sha256`).

---

## 1. What Git, event logs, and hashes already prove — and what they do not

### What Workshop already has (gate @ `fc3f249`)

| Mechanism | What it proves well | What it does not prove |
| --- | --- | --- |
| **Git commits** (referenced in returns / integrate) | A snapshot of files existed at a commit; author string on commit; diff vs parent | **Idea origin** (committer may be a model; message may paraphrase Director); backdated `GIT_AUTHOR_DATE`; merge history obscures single-author intent |
| **`.ws/gate/events.jsonl`** (sole official gate record) | Ordered, append-only **who** (`actor`) did **what** (`kind`) with structured `body`; replay rebuilds views | Semantic intent (“whose idea”); truth of prose inside bodies; off-log channels (chat, voice, scratch files) |
| **`pack_hash` / `content_hash`** | Pack and return **byte identity** at issue/submit; tamper-evident mismatch on re-pull | Provenance of *ideas inside* the bytes; model paraphrase vs Director wording |
| **`protected_paths` + assign-time content hashes** | Listed paths were hashed when pack assigned; refusal events if changed (`return.protected_*`) | That only necessary paths were **shown** to the model; other context in prompt still unbounded |
| **`knowledge.create`** | Structured Q/H/experiment/finding chain per id; links to packs/designs | Separate **origin claim** vs **model refinement**; who may edit after create (views rebuild from log — no edit API, but no “sealed” flag) |
| **`provider_usage_hook`** | Placeholder exists; explicitly **not recording** provider traffic (Director Dec 16) | Any provider-side retention, training, or breach |

### Synthetic illustration

- Director Ada writes in a scratch file: “Sort widgets by hue, not weight.”  
- Builder worker `builder-grok-7` commits `feat: hue sort` with Ada’s approval.  
- Git proves **builder-grok-7** committed code at `2026-12-23T12:00:00Z` (if dates are honest). It does **not** prove Ada conceived hue-sort before the model suggested wording in chat.  
- A gate `pack.pull` proves Ada’s pack hash `abc…` was handed to `builder-grok-7`. It does **not** prove the pack excluded unrelated trade secrets unless a manifest is recorded.

**Gap:** Today there is no first-class **attribution edge** from artifact → (human origin | model refinement | shared | unknown). PROV would call this `wasAttributedTo`; gate has `actor` on events but not a durable, queryable graph on ideas.

---

## 2. Smallest record separating origin, refinement, experiment, result

Proposed **minimum bundle** (four rows, four writers, four immutability rules):

| Slice | Content (synthetic) | Writer | May change later? |
| --- | --- | --- | --- |
| **A. Origin claim** | Ada’s words only: “I want hue sort because labels glue by color family.” Optional pointer to voice memo hash. | **L0 Director** (or human delegate with `decision` / `approvals` event) | **Never in place** — wrong claims get a new `invention.supersede` pointing to prior `n`, not an edit |
| **B. Model refinement** | “Builder proposed radix on hue channel; Ada rejected saturation key.” | **L1 worker** that produced the refinement (`actor` = worker id) | Append-only **refinement** events; no silent overwrite of A |
| **C. Experiment** | “Run bench `hue-sort-01` on fixture FAKE-12; metric = mislabel rate.” | Whoever runs bench — typically **L1** worker; validation metadata from **L2** | `knowledge.create` fields `experiment` + `hypothesis`; immutable after create (today: no update — good) |
| **D. Result** | “Mislabel 2.1% → 0.4%; logs at `evidence/…`.” | Same as C; **L2** attaches check outcome | `finding` in knowledge + `check.submit` outcome; integrate/accept separate |

**Mapping to existing gate:** C+D map cleanly to `knowledge.create` + `check.submit` + optional `pack.close_evidence`. **A+B are missing** as distinct kinds (only generic `decisions` / pack prose).

**Immutability enforcement (design):**

- Append-only log already prevents silent delete.  
- Add policy: `invention.claim` bodies lack `revision`; supersede only.  
- **L2 Clerk** refuses `pack.issue` if `tracks_invention` and no valid claim event id.  
- **L1** cannot append `invention.claim` (refused at gate — same pattern as research integrate refusal).

---

## 3. Unclear or shared origin — do not guess

Require an explicit **`origin_status`** on the claim slice:

| Value | Meaning |
| --- | --- |
| `claimed_l0` | Director asserts sole human conception (synthetic: Ada only) |
| `claimed_shared` | Named humans + roles (`shared_with: [{id, role}]`) |
| `unknown` | Deliberate “we don’t know yet” — blocks `accept` until resolved or downgraded to research-only pack |
| `disputed` | Two incompatible claims linked by `invention.dispute` events — escalates to L0 (`pack.escalate` pattern) |

**UI/copy rule:** Displays show the status verbatim. Checkers (L1) treat `unknown` like any other open blocker; Clerk (L2) does not auto-fill origin from model text.

---

## 4. Restricted context — today’s overshare and Clerk-shaped minimum pack

### What workers often see today (v3.2 + gate practice)

- Entire **pack** text (goals, tangents, sibling items).  
- **Queue** listing other assigned packs (metadata leak across jobs).  
- **Folder view** / scan roots beyond `may-touch` minimum.  
- **Standing prompts**, AGENTS-style side files, link lists (WS “show links”).  
- **Workbook-class** narrative in Prime view — workers should not get PRIVATE workbook strips without grant.  
- **Session resume** blobs that may rehydrate prior job context (WS-O12).  
- No wire-up yet: **`provider_usage`** does not log what left the host.

### Clerk (L2) minimum-pack algorithm (design)

1. **Inputs:** `wNN` items in scope, `may-touch` paths, `protected_paths`, linked `knowledge_ids`, `origin_claim_id`, grant role.  
2. **Include:** Prompt slices for listed items only; empty return scaffold; explicit grant boundaries; hashes of included files.  
3. **Exclude by default:** Other queue entries’ bodies; unrelated packs; full repo scan; historical returns except cited evidence hashes.  
4. **Ask for more:** Worker uses existing **`pack.question`** → **`pack.answer`** (audited in log). Clerk auto-answers only from allowlisted corpora (L3 search read-only).  
5. **Proof of display:** On `pack.pull`, append **`context.manifest`** event: `[{path, sha256, reason}]`, `pack_hash`, `worker_id`, `manifest_hash`. Checker compares re-run manifest builder vs log.

**Cost tradeoff:** Too little context → workers guess (`need` / `blocked` noise). Mitigation: mandatory **grant summary** line + one-hop `pack.question` SLA; LI-P3 “cheapest level” for search before widening pack revision.

**Provider roster note:** Plan for **non-Claude** workers only; manifests name `worker_id` strings Workshop owns, not vendor endpoints.

---

## 5. What Workshop cannot protect after provider exposure

Whatever the gate records:

- **Prompt/response text** sent to any external inference API may be logged, retained, or used per **that provider’s terms** — Workshop does not control deletion.  
- **Subprocessors, support staff, safety classifiers** may see prompts even if the user trusts the model.  
- **Local compromise** of worker host exfiltrates everything in the folder view.  
- **Screenshots, copy/paste, email** bypass gate entirely.  
- **Model memory** (if enabled anywhere) is outside `events.jsonl`.  
- **Reconstruction:** A model that saw secrets can paraphrase them in outputs; hashes on returns don’t stop leakage, only detect return tampering.

**Design implication:** Classify tiers: `never_send_to_l1` (stay L4/L2 only), `redacted_pack`, `full_pack`. Origin claims for tier-0 ideas should live in **L0-only stores** until a deliberate, logged redaction step.

---

## 6. Questions for a lawyer (listed, not answered)

1. Whether append-only electronic records (gate + Git) meet **contemporaneous invention documentation** standards for Ada’s jurisdiction.  
2. How **inventorship** is determined when L0 prose is polished by an L1 model (joint inventorship?, tool as mere facilitator?).  
3. Whether `origin_status: unknown` creates **duty-of-disclosure** issues if a patent application is later filed (37 CFR 1.56 materiality).  
4. **Trade secret** status after partial disclosure to any cloud model provider.  
5. **Witness / corroboration** requirements — can `check.submit` + third-party Clerk play the “non-inventor witness” role?  
6. **Export control** or contractual NDAs on what may be embedded in worker packs.  
7. **Right of attribution / moral rights** in jurisdictions beyond U.S. patent law.  
8. **Retention and e-discovery** obligations for `events.jsonl` and provider logs Matthew doesn’t possess.  
9. Whether **research pack** `Retained` close (no code baseline) affects evidentiary weight for “reduction to practice.”  
10. Liability if Workshop **mis-records** origin (wrong L0 claim) and a third party relies on it.

---

## 7. Build vs defer — and smallest first step

| Case **for** | Case **against** |
| --- | --- |
| Without capture-time origin, later proof devolves into chat archaeology | Engineering cost; process friction on every pack |
| Gate log + hashes already central — incremental, provider-agnostic | Still won’t undo provider leaks (§5) |
| Aligns with LI L0 accountability + WS split check/Clerk | Wrong metadata creates **legal exposure** (overclaim) |
| Enables Clerk minimization with auditable manifests | Minimization may slow workers if Q&A path is weak |

**Stronger:** **For build** (thin origin ledger + manifest), because Matthew’s harm case (“mixed today, hard to show later”) is real and the gate already enforces append-only discipline. **Against** is mainly scope creep and false confidence — mitigated by `unknown` status and tiered redaction.

**Smallest useful first step (authorized build later):**

1. Spec + gate command sketch: `invention claim create --id … --status claimed_l0 --text-file …` → `invention.claim` event.  
2. Pack flag `tracks_invention: true` → Clerk refuses issue without claim id.  
3. Document manifest fields on `pack.pull` (can start as optional logging).  
4. No provider APIs; no new roster entries required.

---

## Surprises, limitations

**Surprised:** `knowledge.create` already enforces a four-field scientific record (question → finding) suitable for experiment/result — the main hole is **human origin vs model refinement**, not experiment logging. **`knowledge_ids` on packs** appears stripped at create in the pin reviewed — linking may need reviving for context sets.

**Limitations:** Study based on code/design snapshots at listed SHAs; not a full gate Codex audit. No runtime tests. No Worldcraft folders opened. Claude omitted from future worker plans as directed.

---

## Relation to seated designs (no changes proposed)

- **Workstation v3.2** transport chain (`issue → pull → return → check → accept → integrate`) is the right spine to hang manifests and evidence.  
- **Layered Intelligence v2.1** separates **grant** (permission) from **level** (operation type) — minimization is a **grant + Clerk** duty, not “smaller model wins.”  
- **Checker pass on v3.2** precedes any implementation; this study does not alter that draft.

---

*Model: Cursor (Core designer) · paper study only*
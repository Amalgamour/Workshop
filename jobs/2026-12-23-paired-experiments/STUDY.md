# Design study: paired experiments in Workstation

**Repo:** `Amalgamour/Workshop` · branch `work/cursor`  
**Code read at pin:** `fc3f249568558e8c403736544aa63f9ba15bf794` (WS03 qualification; gate + Phase 4 tests)  
**Design context:** `jobs/2026-12-23-ws-combine/Workstation Core Design - combined v3.2.html` @ `16f7bca43931debfb988179839654943e3b90bbb`; `jobs/2026-12-23-li-combine/Layered Intelligence Core Design v2.1.html` (stage closeout §8)  
**Handoff:** `handoffs/worldcraft/WS03/README.md`  
**Request:** Worldcraft Prime via Director, Dec 23, 2026 — two independent builders, one checker comparison; link today is prose-only.  
**Scope:** Research on paper only. No code or Worldcraft changes.

**Fixed requirements (honored in this study):** builders work independently; each pack keeps its own verdict; comparison never replaces individual verdicts; research packs never move the code baseline.

**Related work (do not duplicate):** Builder B’s checker-progress study lives in `jobs/2026-12-23-checker-visibility/STUDY.md`. This study meets it at **“joint comparison pending”** (below).

---

## Recommendation (short)

Adopt a **Prime-written paired-set declaration** (one file per set, referenced from every member pack’s existing `fixtures` / `governing_rules` fields) plus a **checker-owned comparison record** that cites each pack’s **independent** `check.submit` and `packs accept` or `close-evidence` outcomes. Use **L2** to verify shared `starting_revision`, `protected_baseline` at pull, and declaration hash equality across members; use **L1** for the actual comparison narrative and **L0** to declare the set complete.

**Reason:** the gate already enforces per-pack lifecycle, research baseline isolation, and worker-tree separation at return; it has **no** paired-set object. The smallest step that closes “missed comparison / mismatched inputs” is a **declared contract + L2 equality checks**, not a new verdict type.

**Stronger case:** **build this incrementally** — Worldcraft already runs the workflow; WS03 and the combined Workstation design already seat research + closeout semantics; the gap is **declared linkage and proof of common inputs**, which prose loses at scale.

---

## External references (≤3)

1. [Registered reports in software engineering](https://link.springer.com/article/10.1007/s10664-022-10277-5) — pre-register protocol (questions, methods, analysis) **before** results; separates study design review from outcome review (analog: declare paired set before builder returns).  
2. [ACM SIGSOFT Empirical Standards — Replication](https://github.com/acmsigsoft/EmpiricalStandards/blob/master/docs/standards/Replication.md) — deliberate replication, original vs replication artifacts, internal vs external participants, explicit comparison section.  
3. [The role and value of replication in empirical software engineering](https://doi.org/10.1016/j.infsof.2018.01.006) — independent replications differ from internal ones; argues for clear reporting and meta-analysis over ad-hoc “we ran it twice.”

---

## What the gate does today (relevant slice)

| Mechanism | Role for paired work | Pin reference |
| --- | --- | --- |
| Per-pack lifecycle | Each builder pack: Draft → … → `Returned` → `Checking` → `Checked` → `Accepted` / `Retained` | `packs_accept` requires `Checked` (`store.rs` L1862–L1865 @ `fc3f249`) |
| `research` / `kind` | Marks evidence-only packs; accept skips code baseline | `packs_create` sets `research`, `kind` (L1216–1237); accept sets `skip_code_baseline` (L1867–1877) |
| `close-evidence` / integrate refuse | Research cannot integrate; baseline preserved | `packs_integrate` refuse (L2021–2025); tests `catch1_research_*` (`phase4_ready_research_closeout.rs` L278–413) |
| `fixtures`, `starting_revision`, `protected_baseline` | Pack fields for inputs; baseline snapshotted on **pull** | create (L1226–1261); pull records `protected_baseline` (L1379–1388) |
| `predecessor` | Linear pack chains, not peer sets | create (L1238); supersede wiring (L3471–3474) |
| `packs ready-for-check` | Per-pack checker readiness | `packs_ready_for_check` (L1890–1938); test L446–518 |
| Worker layout + isolation fence | Per-builder trees; return-time peer write refusal | pull dirs (L1423–1448); `verify_isolation_fence` on submit (L2357–2363) |
| Event SoT | No second “comparison verdict” channel | header (L1–7) |

There is **no** `paired_set_id`, `comparison_group`, or joint-completion event in the log at this pin.

---

## 1. What can be done today with no code change?

**Convention (Prime / Worldcraft workbook, outside gate enforcement):**

- **Paired-set manifest** (YAML/JSON in the book, not in `src/`): `set_id`, member `pack_id`s, `input_contract` (fixture paths, git `starting_revision`, optional `protected_paths` list), required **comparison deliverables** (file names, schema), and **completion rule** (“compare after all members reach `Checked` or `Retained`”).  
- **Copy-forward into each pack** using existing create fields: same `starting_revision`, same `fixtures` string (or URL to manifest + SHA-256), same `acceptance` / `required_outputs` for the shared contract; distinct `id` and `builder`; `--research` when appropriate (`mod.rs` L428–435).  
- **Shared input fingerprint in pack prose:** each pack’s `objective` or `governing_rules` lists `input_contract_sha256: …` and `paired_set: …`.  
- **Checker checklist** (paper): verify manifests match before comparing; file comparison under `workers/<checker>/evidence/<pack>/…` after each `check.assign` (visibility study §1.3).  
- **Stage closeout (LI):** L2 Clerk checks hashes/counts; L1 writes curated comparison summary into closeout manifest without rewriting pack histories (`LI v2.1` §8, `WS v3.2` WS-G3).

**What that fails to catch**

- **Drift after issue:** builders can still diverge on `starting_revision` if Prime mistypes one create; gate does not cross-validate two packs.  
- **Silent skew at pull:** `protected_baseline` is per-pack (`snapshot_protected_baseline`, L5121–5133); gate does not assert two packs’ baselines are equal to each other.  
- **Missing comparison:** nothing blocks Prime from accepting both packs without a comparison artifact (WS03 §4 “coupled-group holds” is recommendation only, L87).  
- **Pre-return peeking:** directory layout does not encrypt or hide peer trees from a malicious builder (see §5).  
- **“Joint comparison pending”** remains **unrepresentable** in gate state (`checker-visibility/STUDY.md` §1.5).

---

## 2. Smallest declaration needed — who, when, L2 vs L1

**Smallest useful declaration (suggested schema):**

```yaml
paired_set_id: ps-2026-12-23-example
members: [R-A, R-B]          # distinct pack ids, distinct builders
input_contract:
  starting_revision: <git sha>
  fixtures_manifest_sha256: <hash of canonical fixture tree or file list>
  protected_paths: [...]      # optional; mirrors project.protected_paths
comparison:
  required_artifacts: [comparison.md, matrix.json]
  must_not_mutate_verdicts: true
completion:
  when: all_members_in [Checked, Retained]
  declared_by: codex-prime   # L0/Prime
```

| | Who writes | When | L2 (deterministic) | L1 (judgment) |
| --- | --- | --- | --- | --- |
| Declaration | **Prime** (or Director) | **Before** `packs issue` to builders | Parse YAML; verify SHA; at each member **pull**, compare `starting_revision`, `fixtures` field, and `protected_baseline` keys to declaration; optional CLI `ws packs validate --paired-set` later | N/A |
| Builder work | Each **builder** | Independent pulls/returns | Existing: git check on Did, grants, isolation fence, research integrate refuse | Builder explains approach in return (`why_approach`, L2328–2333) |
| Per-pack verdict | **Checker** per pack | `checks assign` → `check.submit` | State machine: refuse submit unless `Checking` (test L469–500) | Claims assessment, pass/fail |
| Cross-pack comparison | **Checker** (or Prime) | After per-pack `Checked` / `Retained` | L2: all members’ `return_seq`, `pack_hash`, `input_contract_sha256` match declaration; comparison files exist and hash | L1: whether implementations meet intent; no override of `checks[].outcome` |
| Set complete | **Prime / L0** | After comparison recorded | L2: checklist all members terminal + comparison artifact hash logged in **knowledge** or handoff manifest (WS03 §3 rec.) | L0: promote comparison into stage closeout manifest |

**Level split aligns with LI / WS combine:** L2 validation + L1 curation at closeout; comparison is **not** a substitute for two `check.submit` rows.

---

## 3. How to prove both builders used the same inputs?

**Provable today (per pack, L2):**

- **`starting_revision`** on pack + git ancestry checks on Did returns (`verify_return_git`, invoked L2299–2307).  
- **`protected_baseline`** snapshot on `pack.pull` (L1379–1388) and `diff_protected_baseline` on submit (L2365–2367) — proves protected fixture files unchanged relative to **that** pack’s pull, not versus a sibling pack.  
- **`pack_hash` / `revision` / `return_seq`** bind checker claims to a specific return (`phase4` claims test L471–476).

**Not provable without cross-pack declaration + tooling:**

- That pack **R-A** and **R-B** used the **same** fixture tree unless Prime duplicated identical `fixtures` text and revisions and a human/script **compares** them.  
- That builders did not mutate shared repo paths outside grants (only partially: protected paths + grants per pack).

**Practical proof pattern (no new gate types):**

1. Store fixture manifest bytes in book; hash in declaration.  
2. On each pull, builder (or Prime) records manifest hash in `workers/<builder>/evidence/<pack>/input-attestation.json` (convention).  
3. L2 script compares: pack fields + attestation + declaration + `protected_baseline` equality across members.  
4. Checker comparison cites those hashes in `comparison.md`.

---

## 4. Failure, withdrawal, lateness, replacement — when is the set complete?

| Situation | Per-pack gate behavior | Paired-set implication (convention) |
| --- | --- | --- |
| One pack **fails** check | Pack → `Returned`; checker fail on log (`check.submit`); other pack unaffected | Comparison can still run on **available** evidence; declaration should say whether fail excludes member from matrix or requires re-run |
| **Withdrawn / rejected** | `pack.reject` after return/check states (L1840–1846) | Set may complete with `n-1` members only if Prime **amends** declaration (new `set_id` revision) |
| **Superseded / replaced** | `packs supersede` (L1279+) | New pack id joins set only with updated declaration; old member marked `superseded` in manifest history |
| **Late** member | No automatic hold on sibling packs | Prime prose or future “coupled hold” (WS03 §4) — **not in gate today** |
| **Research Retained** | `close-evidence` without baseline move (L1997–2015; tests L314–362) | Counts as terminal for evidence-only paired members |

**Set complete:** gate has **no** aggregate state. **Prime (L0)** declares complete when:

- every declared member is in `{Checked, Retained, Rejected-with-record, Superseded-with-successor}` per declaration rules, **and**  
- comparison artifacts exist and are cited in closeout / knowledge manifest (WS03 §3 completeness recommendation; LI §8 manifest).

Individual **`Accepted`** / **`Integrated`** verdicts remain **per engineering pack**; research members end at **`Retained`**.

---

## 5. Builder isolation — what layout guarantees

**What `workers/<id>/` gives (Codex §4, `store.rs` L5–8, L1423–1448):**

- Separate `assignment/<pack>/<scope>/`, `return/`, `evidence/` per builder.  
- **Pull-time** `isolation_fence` over peer trees; **submit-time** `verify_isolation_fence` + `refuse_cross_worker_paths` (L2337, L2357) — catches **cross-worker writes** attributed at return (see `pass20b` tests on branch; not re-run here).

**What it does *not* guarantee:**

- **Blindness before return:** same book, same `WORKSTATION_ROOT`, shared git checkout — a builder can **read** repo paths and potentially peer directories outside claims unless OS/process policy prevents it (not Workstation’s default; WS03 scope).  
- **No leakage via Prime/chat:** organizational, not cryptographic.  
- **Concurrent active packs:** pass-20b allows peer `evidence/` prefixes while mid-work — unrelated to pairing but relevant if builders share timing.

**Honest wording:** layout + fence **discourage and detect** cross-builder contamination at **return**; they do **not** implement a double-blind study.

---

## 6. Build or defer? Smallest first step

| | Case **for** building declaration + L2 checks | Case **against** |
| --- | --- | --- |
| | Worldcraft already runs paired builders; WS03 notes comparison/progress pain (README L87, §3–4) | No first-class `paired_set` in gate; risk of half-implemented schema |
| | Research guard + closeout semantics are seated (WS-G2/G3; `store.rs` L1850–1851; tests L278+) | Over-tooling before manifest format stabilizes |
| | Fits L2/L1 split already in LI + WS combine | True blinding needs process/policy beyond `ws` |

**Stronger:** **for**, staged.

**Smallest useful first step (no `src/` change):**

1. Publish **`paired-set.manifest.yaml` template** in Worldcraft handoff (one per experiment).  
2. Require identical `fixtures` + `starting_revision` + manifest SHA in each member’s `packs create --from-file`.  
3. Checker runbook: per-pack `check.submit` first; then comparison doc stored under checker evidence; Prime **closeout manifest** lists `paired_set_id` + comparison SHA.  
4. Optional **read-only** verifier script in `jobs/` (not gate) that reads rebuilt pack JSON + declaration — precursor to L2 `packs validate`.

---

## Meet point: checker visibility study

| Topic | Paired experiments (this study) | Checker visibility (`jobs/2026-12-23-checker-visibility/STUDY.md`) |
| --- | --- | --- |
| Per-pack checker flow | Independent `check.submit` per member | Labels through **Verdict submitted** / **Review completed** |
| Gap | **Joint comparison pending** | §1.5: **not in gate**; proposes label for Worldcraft labs |
| Shared fix direction | Comparison artifact + Prime closeout manifest | Optional events for evidence-prepared; `ready-for-check` already helps per-pack |

Implementing paired sets should **reuse** per-pack visibility states and add **workbook-level** comparison tracking — not a merged checker verdict.

---

## Surprises

1. **`fixtures` is already a first-class pack field** (L1245) but unused for machine pairing — prose-only linkage is optional, not required by schema.  
2. **`protected_baseline` on pull** is the closest built-in “input fingerprint,” but it is **per pack**, not shared-asserted across siblings.  
3. **Checker visibility study explicitly deferred paired experiments** — this study is the right place for joint comparison semantics.

## Limitations

- Read at **`fc3f249`**; newer `work/cursor` commits (F-02 message ordering, pass20b) may shift line numbers slightly.  
- No live Worldcraft workbook access; conventions are inferred from gate tests and WS03 handoff.  
- Did not re-run full `cargo test` (paper-only task).  
- True registered-report style **Stage-1 acceptance** of methodology is organizational, not encoded in `ws`.

---

## Unprompted notes

- WS03 Priority 3 recommends an **L2 link/dependency manifest on handoff closeout** (README L84) — natural home for `paired_set_id` + comparison hashes alongside per-pack receipts.  
- `knowledge` records can attach a single `pack_id` (`store.rs` ~L2702 per visibility study) — comparison might start as **knowledge** entries until a `paired.compare` event is justified.  
- Keep **comparison outcomes advisory** to Prime accept: gate already separates **Checked** from **Accepted** (L1862–1865).

---

Model: Cursor (Researcher)
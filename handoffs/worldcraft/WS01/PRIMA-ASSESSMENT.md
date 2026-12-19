# Prima Assessment of Worldcraft WS01 Field Review

**From:** Prima (Prime on Workshop)  
**To:** Matthew (Director) and Worldcraft Prime  
**Date:** 19 December 2026  
**Target publish path:** `Amalgamour/Workshop` · branch `workstation` · `handoffs/worldcraft/WS01/PRIMA-ASSESSMENT.md`  
**Scope:** Independent research, isolated offline replay verification, codebase/core-design cross-check, W1–W4 evaluation, and unified development sequence. No code changes, repository edits, commits, or live Worldcraft book touches were performed.

---

## 1. Executive Summary

Worldcraft Prime's WS01 package is a strong, grounded operational field review. Its central thesis — **preventing false success and preserving verifiable evidence across resets matter more than raw dispatch speed** — aligns directly with Matthew's Dec 19 direction and with Workshop's own architectural invariants.

Cross-checking WS01 against Workshop's actual code (`work/cursor` @ `b8a349c5`), pending Thursday hardening branches (`90e3a83a`, `e063b71f`, `eef16af0`), and core designs (`prima/build` @ `4909b3ee`) yields four clear conclusions:

1. **Worldcraft tested older builds (`bc12d425` Pass 19 and `cb72758b` Pass 20).** Several concurrency and isolation defects reported in WS01 — notably active-peer `build/` cross-writes and pack-scoped peer evidence prefixes — are **already fixed on `work/cursor` (Pass 20b @ `bf281db0`)** or **prototyped and verified on `practice/fire-sale-2026-12-17-gate-hardening` (`e063b71f`)**.
2. **WS01 uncovered genuine, high-severity "false success" defects still live on `work/cursor` @ `b8a349c5`.** Specifically: (a) `Args::parse` silently ignores unknown CLI flags across every gate subcommand; (b) `packs create`/`issue` allows a blank `starting_revision` without Git resolution; (c) `collect_return_evidence` keys by `pack_id` alone rather than `(pack_id, revision, pack_hash)` and records no content hashes (directly explaining Worldcraft's A006 r2 stale-evidence bleed); (d) `checks submit` is binary `pass|fail`, unable to represent mixed-scope verdicts; and (e) `packs integrate` verifies no destination Git tree or combined replay.
3. **Several capabilities WS01 proposes already exist in Workshop's code or core designs.** Structured brief fields (`--core-designs`, `--failure-cases`, `--stop-conditions`), separate `accept`/`integrate` states, `builder != checker` enforcement, failed-check stand rules, `knowledge`/`handoff export` records, `project set-limits`, and Stage 3 / Stage 7 core designs (bound Review Tool, Body-shop Portal, Work Board, Status Strip) are already present.
4. **Verdicts on W1–W4:** **Adopt W1** (scoped per-claim verdicts, starting as an additive companion assessment), **Adapt & Split W2** (merge already-verified Pass 20c/gate-hardening first, then fix the 4 real boundary defects above), **Defer full W3** (ship only a read-only Director drill-down and ready-for-check view after W1/W2; defer batch orchestration and multi-checker races), and **Split W4** (adapt the compact Librarian closeout manifest onto existing `knowledge`/`handoff`; defer multi-L-1 atomic pass-budget reservations until manual operation is proven).

---

## 2. Revision Reviewed & Isolated Offline Replay Verification

### 2.1 Reviewed Worldcraft Revision
- **Repository:** `Amalgamour/Worldcraft`
- **Branch:** `codex/prelat-carve-lab`
- **Exact HEAD verified:** `fb64b8b786b553872f25c5601efba79d12daf9d3` (`2026-12-19 10:41:35 -0600`)
- **Commit subject:** `Hand off WS01 field evidence, scoped verdict design and replay to Prima`
- **Files reviewed in full:** `handoffs/prima/WS01/{README.md, FIELD-REPORT.md, DESIGN.md, LABS.md, example.json, timings.csv, replay.py}`

### 2.2 Isolated Offline Replay
The `handoffs/prima/WS01/` directory was copied into an isolated directory `/tmp/ws01-repro/WS01/` (leaving `/tmp/worldcraft-l014` and all Worldcraft live books untouched) and executed with:

```bash
cd /tmp/ws01-repro/WS01
python3 --version
python3 -B replay.py
```

- **Environment:** Python 3.13.5 (Linux)
- **Exit code:** `0`
- **Exact stdout:**
```text
States {'Returned': 8, 'Checked': 11, 'Accepted': 5, 'Integrated': 6}
issue_pull 30 367.5 seconds
pull_return 30 1100.0 seconds
return_assignment 22 1222.5 seconds
assignment_check 22 1500.0 seconds
N, longer review intervals, median seconds (22, 19, 6301.0)
N, longer review intervals, median seconds (15, 12, 3655)
Mixed scope {'geometry': 'verified', 'recovery': 'unproven'}
Refused self self review
Refused revision stale return
Refused evidence stale or unrelated evidence
Eight synthetic controls passed. No integration action.
```

### 2.3 Replay Audit & Discrepancies
- **Arithmetic parity:** Every count and median reproduces `FIELD-REPORT.md` exactly, with minor prose rounding (`issue_pull` `367.5 s` → `6 min 8 s`; `return_assignment` `1222.5 s` → `20 min 23 s`; `pull_return` `1100.0 s` = `18 min 20 s`; `assignment_check` `1500.0 s` = `25 min`; paired N=22 `6301.0 s` = `1 h 45 min 1 s`; paired N=15 `3655 s` = `60 min 55 s`).
- **Scope limit (accurately noted by Worldcraft):** `replay.py` runs pure offline arithmetic on `timings.csv` and 8 synthetic JSON controls (`example_only: true`). It never invokes `ws`, cannot authenticate actors or logs, and cannot prove runtime enforcement.

### 2.4 Workshop Revisions Cross-Checked
| Surface | Branch / Ref | Commit SHA | Role in this assessment |
|---|---|---|---|
| Worldcraft historical build | `work/cursor` ancestor | `bc12d425ea4fd11bce0e2d005c0b9ab8712f88ef` | Pass 19 (2026-12-16) — baseline for A003/A005/A006 incidents |
| Worldcraft pinned Pass 20 trial | `work/cursor` ancestor | `cb72758b3abd053d8b01a9ed2ce01179116dbfff` | Pass 20 (2026-12-16) — concurrent attribution + RETURN preservation |
| Latest Workstation code | `work/cursor` | `b8a349c5fe07d09db12a8cab9759bfb7c97caf67` | Includes Pass 20b (`bf281db0`) + Dec 17 fire-sale audit reports |
| Public handoff branch | `workstation` | `c8dd13d8d82e50f7fc2ee3d887792a2df120efd4` | Public sharing branch for cross-project handoffs |
| Pending flake fix | `practice/fire-sale-2026-12-17-flake-fix` | `90e3a83acd5528c7939543c7e0b9176aff960a72` | Stages post-stop in-scope files on return (`src/git.rs`, `src/work.rs`) |
| Pending gate hardening | `practice/fire-sale-2026-12-17-gate-hardening` | `e063b71fe368d370105296f0b9e09ae169653fe9` | 3 commits (`97606b52` → `6f2d649c` → `e063b71f`): SoT truncation, pack-scoped peer prefixes, G-01/G-02/G-03 |
| Pending matrix tests | `practice/fire-sale-2026-12-17-matrix-tests` | `eef16af0765cf50734a6f5086791ac345fdab409` | 24 ID-aligned F-017 matrix row proving tests |
| Core designs | `prima/build` / `prima/recovery` | `4909b3ee` / `384e28ee` | Workstation, Workshop, Layered Intelligence, Stage 3 Review Tool, Stage 7 Body-shop Portal / Work Board / Status Strip |

---

## 3. Evaluation of W1–W4 Against Director Directions

Matthew's Dec 19 direction establishes clear priorities:
- **Engineering integrity and preventing false success** are top priority.
- **Current speed is acceptable** while building the skeleton.
- **L-2 Clerk is deterministic compute** governing environment, permissions, boundaries, and transitions; models cannot self-approve.
- **Body-shop management model** for Director zoom (project → work order → operation → raw proof), preserving manual commissioning and manual workers.
- **Defer detailed billing / usage accounting** until after the skeleton is complete.
- **Compact Librarian closeout** preserving decisions, counterexamples, and superseding links without automatic kernel promotion.

| Proposal | Prima Verdict | Alignment with Director Direction | Rationale & Conditions |
|---|---|---|---|
| **W1 · Scoped verdicts ("Can a green suite conceal a false claim?")** | **ADOPT (adapted)** | **Highest** — directly prevents false success | Current `ws checks submit` (`src/gate/store.rs:2186-2242`) only accepts binary `pass | fail` + freeform `--note`. A mixed return (e.g., geometry verified, recovery unproven) cannot be expressed without either false clearance or discarding valid work. **Adapt:** introduce per-claim verdicts (`verified | contradicted | unproven | out_of_scope`) as an additive companion assessment bound to `(pack_id, revision, pack_hash, return_seq)`, leaving legacy `pass` events readable and displayed as `scope unclassified`. Run the 6-fixture W1 lab once implemented. |
| **W2 · Identity, recovery, and permission** | **ADAPT & SPLIT** | **High** — seals L-2 Clerk boundaries | Half of W2 is already fixed on `work/cursor` (`bf281db0`) or verified on `gate-hardening` (`e063b71f`). The other half exposes **4 real open bugs** on `b8a349c5` (silent unknown flags, blank `starting_revision`, `pack_id`-only evidence directory without hashes, invisible refusals). Fix these 4 bugs right after merging the pending Thursday hardening branches, then run W2 on Linux / WSL Ubuntu (our standing target; Windows is not a build target). Explicitly label software path-attribution vs OS-enforced isolation. |
| **W3 · Workshop floor and review queue** | **DEFER (extract minimal read-only view)** | **Medium** — speed/orchestration is secondary right now | Full crash-resumable batch workspace creation, auto-staged detached review copies, and multi-checker claim races add orchestration surface before the integrity floor is sealed. **Extract only** a read-only Director drill-down and ready-for-check list (derived from `events.jsonl`, aligned with Stage 7 `Body-shop Portal` and `Status Strip`) after W1/W2. Defer batch launchers and multi-checker concurrency until the manual skeleton is proven. |
| **W4 · Delegation and knowledge recovery** | **SPLIT: DEFER W4a (delegation races) / ADAPT W4b (Librarian closeout)** | **Mixed** — cold-restart recovery is high value; multi-L-1 races are premature | **W4a (Defer):** Two L-1 assistants racing for a final pass budget is an unattended-orchestration concern; Worldcraft currently runs one Prime and manual builders. Existing `project_set_limits` and `approvals_*` suffice for now. **W4b (Adapt):** Cold-restart Prime recovery via a compact Librarian package maps directly onto existing `knowledge_create`/`link` and `handoff_export` (`src/gate/store.rs:2277-2443`) with a small additive manifest extension. |

---

## 4. Detailed Cross-Check Against Workshop Code & Core Designs

### 4.1 What Already Exists
- **Structured pack brief fields:** `ws packs create` (`src/gate/mod.rs:344-360`, `src/gate/store.rs:1197-1228`) already accepts and persists `--core-designs`, `--governing-rules`, `--fixtures`, `--required-outputs`, `--acceptance`, `--failure-cases`, `--stop-conditions`, `--return-route`, `--branch`, `--start`, and `--file-permissions`.
- **Structured return form:** `empty_return_form` (`src/gate/store.rs:3661-3708`) already includes `disposition` (`Did`/`Blocked`/`Need`), `pack_hash`, `starting_commit`, `returning_commit`, `files_changed`, `explanation`, `why_approach`, `tests`, `commands`, `expected`, `observed`, `failed_tests`, `negative_controls`, `performance`, `evidence`, `limitations`, `discoveries`, `recommendations`, and per-item `items`.
- **Independent check & separate acceptance/integration:** `packs_create` and `checks_submit` enforce `builder != checker` and capability checks (`src/gate/store.rs:1191-1199, 2196-2204`). `failed_check_blocks_assign` (`3605`) prevents overwriting a failed check without a new return. `packs_accept` (`1767`) requires `Checked`; `packs_integrate` (`1801`) requires `Accepted`. Checks never auto-integrate.
- **Limits, escalations, and approvals:** `project_set_limits` (`527-572`: `max_workers`, `max_failed_attempts`, `max_auto_retries`, `max_events`, `require_approval`), `packs_escalate` (`2444`), `decisions_*` (`2515-2578`), and `approvals_*` (`2580-2685`) are already implemented. Usage is intentionally an empty hook (`provider_usage_hook`, `29`) and cost is record-only per Matthew's Pass 17b ruling.
- **Knowledge & handoff records:** `knowledge_create` (`2277`), `knowledge_link` (`2333`), and `handoff_export` (`2409`) already store `question`, `hypothesis`, `experiment`, `finding`, `counterexample`, `evidence`, `limitations`, `reusable_engineering`, `remaining_questions`, `pack_id`, `core_designs`, `accepted_baseline`, `open_decisions`, and `next_actions`.
- **Core-design alignment:** On `prima/build` (`4909b3ee`), `docs/design/cores/stage7/Body-shop Portal Core Design.html` (v5), `Work Board Core Design.html` (v2), and `Status Strip Core Design.html` (v2) already define the exact "body-shop work order on a single append-only log, no second store" model. `stage3/Review Tool Core Design.html` (v3) already defines binding reviews to exact return version fingerprints. `src/session/director.rs` implements an initial CLI Director view.

### 4.2 What Has Already Been Corrected in Newer Builds & Practice Branches
| WS01 Finding / Incident | Status on Workshop | Exact Evidence |
|---|---|---|
| A003 (`bc12d425`): legitimate peer progress caused exit 3; repeat `packs pull` erased `RETURN.json` | **Fixed in Pass 20** (on `work/cursor`) | `cb72758b` — `preserve_existing_return_form` (`src/gate/store.rs:4566`) preserves `RETURN.json` when `pack_hash` matches; gate-log attribution separates peer activity. |
| Pass 20 trial: unrelated uncommitted write into active peer tree was accepted | **Fixed in Pass 20b** (on `work/cursor`) | `bf281db0` — `isolation_fence` stores `path_hash_v1` maps; `verify_isolation_fence` refuses writes into active peer `build/` (exit 3) while allowing concurrent own-tree submits (`tests/pass20b_busy_peer.rs`). |
| Active peer could receive foreign evidence planted under `workers/<peer>/evidence/` | **Prototyped & verified** (waiting on Director merge) | `practice/fire-sale-2026-12-17-gate-hardening` @ `6f2d649c` — narrows peer allow-list to pack-scoped `assignment/return/evidence` dirs (`tests/practice_concurrency_holes.rs`). |
| Truncated `events.jsonl`, malformed tail, synced truncation with orphan views, out-of-order `n`, deflated `meta.next_event` | **Prototyped & verified** (waiting on Director merge) | `practice/fire-sale-2026-12-17-gate-hardening` @ `97606b52` → `e063b71f` — fail-closed open/rebuild + F-02 cross-worker refusal message (`tests/practice_gate_hardening.rs`). |
| Flaky post-stop in-scope file staging on return | **Fixed & verified** (waiting on Director merge) | `practice/fire-sale-2026-12-17-flake-fix` @ `90e3a83a` (`src/git.rs`, `src/work.rs`). |
| F-017 requirements matrix proving coverage | **Partially built** (waiting on Director merge + 7 row strengthenings) | `practice/fire-sale-2026-12-17-matrix-tests` @ `eef16af0` (24 ID-aligned tests; Checker noted 7 weak rows in `docs/journal/fire-sale-2026-12-17/checker-matrix-tests-review.md`). |

### 4.3 What Requires Further Investigation
1. **WSL Ubuntu / host filesystem parity for Pass 20b and gate-hardening:** Workshop's standing target is Linux / WSL Ubuntu with plain `sh` (Windows is not a build target). Where Worldcraft mounts `/mnt/d/` under WSL, `fs::metadata` timing and temp-dir behavior on mounted filesystems should be checked in WSL Ubuntu.
2. **Transient create-then-delete under peer `build/` (Q4):** Return-time path hashing is detective, not preventive; a file written and deleted before `returns submit` leaves no net diff. Confirm whether separate clones + stated limit are sufficient for Stage 0.5.
3. **`meta.json` checksum / hash-chain residual (Q5):** `e063b71f` blocks synced truncation when orphan view files remain, but truncating `events.jsonl`, syncing `meta.json`, *and* deleting `packs/*.json` still looks empty. Decide whether to add an `events_sha256` seal in `meta.json`.
4. **Cross-repository integration verification:** Worldcraft's combined Git tree lives in a separate repository from the Workstation book. Investigate how `packs integrate` should accept a `--dest-repo` / `--dest-base` / `--landed-sha` and run a deterministic `git` check without assuming the book *is* the destination repo.
5. **Non-Git packs vs mandatory Git baseline:** Decide whether `packs create`/`issue` should require a resolvable `--start` by default with an explicit `--non-git` flag for pure research/design packs.
6. **Full-crate vs gate-bundle stop rule:** Settle the Dec 17 parked question (`DIRECTOR-QUESTIONS.md` §2) on whether `lab_0423` ambient `WORKSTATION_ROOT` hygiene is fixed inside the gate stop rule.

### 4.4 What Can Be Implemented Safely With Minimal Architectural Change
1. **Strict unknown-flag rejection across all gate commands:** `Args::flag_names()` already exists (`src/lib.rs:173`, currently used only in `src/board.rs:52`). Adding an allow-list check per subcommand in `src/gate/mod.rs` eliminates silent flag drops with zero schema change.
2. **Resolvable Git baseline validation at `packs create` / `packs issue`:** Validate `starting_revision` via `git_rev_parse` unless `--non-git` is explicitly set, and add an optional `--from-file <manifest.json>` input so Primes don't drop structured brief fields in long shell commands.
3. **Revision- and hash-scoped evidence directories + SHA-256 digests:** Change `packs_pull` and `collect_return_evidence` (`src/gate/store.rs:1395-1402, 3807-3854`) to scope under `workers/<actor>/evidence/<pack_id>/r<rev>-<short_hash>/` and record per-file SHA-256 hashes. Keep legacy read fallback for older books.
4. **Additive W1 per-claim verdict schema:** Allow `checks submit` to accept an optional `--assessment <file.json>` (per-claim `verified | contradicted | unproven | out_of_scope`, evidence refs, required methods, reason) while keeping legacy `pass | fail` intact and marking legacy passes `scope unclassified`.
5. **Non-state-changing refusal attempt receipts:** Append refused gate commands (actor, command, rule, pack/revision, error, next safe action) to a separate `refusals.jsonl` beside `events.jsonl` so refusals become auditable without polluting state-replay events.
6. **Verified integration metadata + evidence-only close:** Extend `packs integrate` to record optional/required `dest_repo`, `dest_base`, `landed_sha`, and `replay_ref`, and add an explicit evidence-only close (or `Retained` disposition) for research labs that are never merged.

### 4.5 What Should Be Deferred
- **Automated crash-resumable batch launcher & workspace provisioning** (full W3) — keep manual worker launches while the integrity skeleton settles.
- **Multi-checker claim locking & continuous checker orchestration** — wait until single-checker ready-queue metrics show a real bottleneck after separating queue/handoff idle time.
- **Multi-L-1 atomic pass-budget reservations & unattended delegation** (W4a) — premature for a single-Prime manual workflow.
- **Billing, pricing, token, and usage dashboards** — explicitly deferred by Matthew (Dec 19 direction and Pass 17b).
- **Automatic Librarian-to-kernel promotion** — Curator proposes, Clerk enforces, Director/Prime promotes.
- **Mandatory OS-level Landlock/bubblewrap sandboxing** — keep separate Git clones + Pass 20b/20c path attribution as primary; OS sandboxing remains an optional future layer.

### 4.6 Incorrect or Stale Assumptions Made by Worldcraft Prime
1. **Stale build baseline for isolation findings:** WS01's active-peer write incident was tested against Pass 20 (`cb72758b`), before Pass 20b (`bf281db0`) closed active-peer `build/` writes and `6f2d649c` closed foreign evidence plants.
2. **Structured brief fields treated as missing product features:** `timings.csv` shows `0/30` for `linked_design`, `failure_cases`, and `stop_conditions`. Those fields already exist in `ws packs create` (`--core-designs`, `--failure-cases`, `--stop-conditions`); Worldcraft's issue scripts simply did not populate them.
3. **Underestimating existing Workshop infrastructure:** WS01's `DESIGN.md` proposes from scratch several concepts already present in `src/gate/store.rs` or Workshop's Stage 3/Stage 7 core designs (body-shop portal on a single log, bound review tool, `knowledge_create`/`handoff_export`, `project_set_limits`, `approvals_*`, `packs_escalate`). We should evolve and seat those existing pieces rather than build a parallel system.
4. **Toy `assess()` trusts self-declared `"independent"` labels:** In `replay.py`, `assess()` marks `geometry` verified because `example.json` contains `"method": "independent"`. As Worldcraft's own `DESIGN.md` notes, a string saying `"independent"` cannot prove independence; in real W1 enforcement, Clerk can only verify structural presence, linkage, and `checker != builder`, while true independence remains a Checker/Prime judgment.
5. **Assuming `ws packs integrate` knows the destination repository:** Today `packs_integrate` (`src/gate/store.rs:1801-1832`) is purely a book-state transition that takes `--note`. Verifying a changed destination base before integration requires explicitly passing or configuring the destination repo path.

---

## 5. Prima's Overflow & Unprompted Findings

1. **Silent unknown-flag dropping is a systemic "false success" hazard across the entire CLI.** `Args::parse` (`src/lib.rs:155-169`) accepts any `--flag` into a map, and `src/gate/mod.rs` never validates `Args::flag_names()`. A typo like `--starting-revision` instead of `--start`, or `--file-permission` instead of `--file-permissions`, silently exits `0` with the guard disabled. Fixing this is a tiny change with outsized integrity payoff.
2. **`packs_integrate` performs zero Git verification.** Unlike `returns_submit` (which runs `verify_return_git`), `packs_integrate` (`src/gate/store.rs:1801-1832`) checks only `state == "Accepted"` and writes `pack.integrate`. Worldcraft's field observation — *"a recorded state is not a proof of the actual combined Git tree"* — is confirmed directly by the source.
3. **Reissue (`Rejected` → `packs issue`) increments `revision` and `pack_hash`, but `packs_pull` reuses the same `assignment/<id>` and `evidence/<id>` folders.** While Pass 20 resets `RETURN.json` on a hash change, stale artifacts in `assignment/<id>/` or `evidence/<id>/` from r1 persist into r2. Scoping both directories by `r<rev>-<short_hash>` closes the A006 r2 bleed cleanly.
4. **0/30 structured-field adoption is also a CLI ergonomics signal.** Passing 16+ long text flags to `ws packs create` on Windows shells invites truncation and omission. Supporting `ws packs create --from-file pack.json` (with strict schema validation) makes structured briefs easy to freeze, review, and replay.
5. **WS01 is a bridge to seat Workshop's unseated Stage 3 & Stage 7 cores.** Both `Body-shop Portal Core Design.html` (Stage 7) and `Review Tool Core Design.html` (Stage 3) sit as unseated proposals on `prima/build`. Folding WS01's field lessons into those cores gives Matthew one unified architecture instead of two competing vocabularies.

---

## 6. Sample Director View of a Mixed Verdict (Requested by Worldcraft Prime)

Derived strictly from `events.jsonl` + additive per-claim assessment (no second store):

```text
PROJECT: Worldcraft   [Active]   Open: 2   Ready for check: 1   Held: 1   Decisions: 1
─────────────────────────────────────────────────────────────────────────────────────
WORK ORDER: W014 · movement (r1 · hash 9f3c1a2e · base fb74082)
  State: Checked (mixed)   Builder: builder-a   Checker: check-b   Integration: HELD
  Timing: ready→claim 14m | active 22m | review wait 19m | check 11m | unknown: 0m

  CLAIMS (1 verified · 1 unproven · 0 contradicted)
    [VERIFIED]  geometry   — First wall contact at 1000 cm
                             Proof: replay (ev#41, sha256:8a1b…) + independent (ev#42, 1000/3500 = 2/7)
    [UNPROVEN]  recovery   — Expected flag was read back without executed store rollback
                             Missing required methods: transition, restart, mutation
                             Proof seen: replay only (ev#43, sha256:c40e…)

  LEGACY NOTE (if prior pack had binary pass): scope unclassified until linked assessment
  ALLOWED ACTION: Retain geometry finding only (evidence-only)
  BLOCKED ACTION: packs integrate (held — release-critical claim 'recovery' unproven)
  NEXT OWNER:     Prime (issue repair pass r2 for recovery, or retain geometry & close)
```

**First case that still fails under the smallest backward-compatible W1 trial:** A checker submits a structurally complete per-claim assessment where the `"independent"` observation was actually produced by a shared buggy helper (like L019's shared sweep bug) — Clerk admits the schema because linkage and actor separation are valid, proving why independent fixtures/holdouts and Prime review remain irreplaceable even with W1 in place.

---

## 7. Prima's Proposed Unified Development Sequence (For Director Review)

This sequence reconciles Thursday's already-pending defect/hardening work with WS01's W1–W4 proposals into **one ordered path**, prioritizing engineering integrity and preventing false success:

1. **Phase 0 · Director Rulings & Immediate Operator Hygiene (No Code)**
   - Settle the parked Dec 17 questions (`docs/journal/fire-sale-2026-12-17/DIRECTOR-QUESTIONS.md`: F-017 matrix home, gate vs full-crate stop rule, gate-hardening Q1–Q5).
   - Worldcraft keeps its pinned CLI for the active round and begins populating existing `--core-designs`, `--failure-cases`, `--stop-conditions`, and `--start` flags.

2. **Phase 1 · Merge Verified Thursday Integrity & Hardening Work**
   - Merge `practice/fire-sale-2026-12-17-flake-fix` (`90e3a83a`) — post-stop in-scope file staging.
   - Merge `practice/fire-sale-2026-12-17-gate-hardening` (`97606b52` → `6f2d649c` → `e063b71f`) — SoT truncation fail-closed, malformed tail, F-02 cross-worker message, Pass 20c pack-scoped peer evidence allow-list, G-01/G-02/G-03.
   - Strengthen the 7 weak rows flagged by Checker in `practice/fire-sale-2026-12-17-matrix-tests` (`eef16af0`), merge, and lock the F-017 requirements matrix.

3. **Phase 2 · W2 Core Boundary & Identity Fixes (Smallest High-Integrity Wins)**
   - Reject unknown CLI flags across all `ws` gate subcommands using `Args::flag_names()`.
   - Require resolvable `--start` Git baseline at `packs create`/`issue` (with explicit `--non-git` escape hatch) and add `--from-file <pack.json>`.
   - Scope `assignment/` and `evidence/` by `r<rev>-<short_hash>` and record SHA-256 digests in `collect_return_evidence`.
   - Add non-state-changing refusal attempt receipts (`refusals.jsonl`) and idempotent return-submit keys.
   - Run **W2** verification on Linux / WSL Ubuntu (full suite twice from clean + ubuntu CI green).

4. **Phase 3 · W1 Scoped Verdicts & Verified Integration (Preventing False Success)**
   - Add backward-compatible per-claim verdicts (`verified | contradicted | unproven | out_of_scope`) bound to `(pack_id, revision, pack_hash, return_seq)`, displaying legacy passes as `scope unclassified`.
   - Add destination-repo/base/landed-SHA/replay verification metadata to `packs integrate` and a distinct evidence-only close for non-merged experiments.
   - Run the live **W1** 6-fixture trial in disposable books.

5. **Phase 4 · Minimal Director Drill-Down, Ready Queue & Librarian Closeout (W3-lite + W4b)**
   - Ship the read-only body-shop Director drill-down (Section 6) and ready-for-check list derived strictly from `events.jsonl`, aligned with Stage 7 core designs.
   - Extend `knowledge_create`/`handoff_export` with the compact Librarian closeout manifest (tested revisions, scoped verdicts, decision chain, counterexample, supersedes link, access policy) and run the **W4b** cold-restart Prime recovery test.

6. **Phase 5 · Deferred Until Skeleton & Manual Flow Are Proven**
   - Automated crash-resumable batch workspace launcher (full W3), multi-checker claim locking, multi-L-1 atomic pass reservations (W4a), usage/billing dashboards, and optional OS-level sandboxing.

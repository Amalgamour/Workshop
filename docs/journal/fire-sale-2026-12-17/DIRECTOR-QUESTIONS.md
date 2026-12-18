# Morning digest — parked Director questions (fire sale Dec 17)

**Compiled:** 2026-12-17 (morning)  
**Author:** Cursor (researcher)  
**Sources:** Every report under `docs/journal/fire-sale-2026-12-17/` on `work/cursor`, plus practice branch `docs/practice/fire-sale-2026-12-17-gate-hardening/README.md` and practice branch `practice/fire-sale-2026-12-17-matrix-tests` (no separate practice README; intent from `tests/practice_matrix_rows.rs` header and commits).  
**Pin context:** Pass 20b on `work/cursor` @ `60c5991c…`; gate-hardening prototype tips `97606b5` → `6f2d649`; matrix practice @ `eef16af`.

---

## Dropped or settled (not carried forward)

| Former ID / topic | Why dropped |
| --- | --- |
| **Survey DQ-2** — prevent writes to *active* peer trees vs idle only | **Settled by Pass 20b** on `work/cursor`: path-hash fence + prefix allow-list refuses cross-worker `build/` (etc.) even when the peer is active; idle peers stay strict ([researcher-review-pass20b.md](./researcher-review-pass20b.md)). |
| **Survey DQ-4** — Landlock vs bubblewrap as *the* primary backend | **Settled for now:** return-time path attribution (20b) is primary; kernel/bwrap remain optional ([researcher-review-pass20b.md](./researcher-review-pass20b.md)). |
| **Checker “lab_0423 stale page” as product regression** | **Answered by [researcher-lab0423-investigation.md](./researcher-lab0423-investigation.md):** ambient `WORKSTATION_ROOT` leakage, not pin content or 20b. Fix is env hygiene and/or test pinning — still needs **stop-rule** ruling below, not a gate-code revert. |
| **Survey DQ-1** (verbatim) | **Superseded** by **NQ-1** after 20b reframed Landlock as optional layer, not spawn fail-closed default. |

---

## Remaining questions (most blocking first)

Each block uses: **question → why it matters → options → recommendation** (researcher view only; **no ruling**).

---

### 1. F-017 — Where does the 174-row requirements matrix live?

*Merged from [builderA-matrix-audit.md](./builderA-matrix-audit.md) and [DRAFT-REQUIREMENTS-MATRIX.md](./DRAFT-REQUIREMENTS-MATRIX.md) parked check-in.*

**Question:** Should the Worldcraft requirements matrix be a **versioned repo artifact** (one row per Prima/Codex ID with a proving `cargo test` command or `ruled_deferred:<id>`), or stay **outside git** with BUILD-PLAN as narrative only?

**Why it matters:** Without a canonical table, “build done” under F-017 is not machine-auditable. Builder A could only fully trace **65** BUILD-PLAN closure IDs; the draft matrix on `work/cursor` maps **174** rows but **98** are still `partly` (mostly “only inside `stage05`”).

**Options:**

- **(A)** Check in full matrix (e.g. `jobs/2026-12-16-worldcraft-mvp/REQUIREMENTS-MATRIX.md`) + CI that fails on orphan tests or unmapped IDs — high rigor, ongoing maintenance.
- **(B)** Renumber §3 (and gaps) to match BUILD-PLAN closures, **then** promote — medium reorder cost, cleaner IDs.
- **(C)** Journal-only draft ([DRAFT-REQUIREMENTS-MATRIX.md](./DRAFT-REQUIREMENTS-MATRIX.md)) — fast, audits stay manual.
- **(D)** External spreadsheet canonical — low repo noise, poor builder/CI discoverability.
- **(E)** Pass-suite-only closure (no per-ID table) — fastest, loses traceability Prima asked for.

**Recommendation:** **(B) then (A)** — align IDs, promote, add orphan check. Matches Builder A + draft matrix authors.

---

### 2. Worldcraft **stop rule** — gate bundle vs full crate (483)

*From [researcher-lab0423-investigation.md](./researcher-lab0423-investigation.md).*

**Question:** Does “green” for Worldcraft MVP mean **gate integration bundle only** (~78 tests including `stage05` twice + `pass11`–`pass20b`), or **strict full-crate `cargo test`** (~483 passed lines) including legacy `lab_0423` / `page_0423` wf page trials?

**Why it matters:** Sub-prime and CI typically run **clean** environments (483×2). Checker full runs after hostile probes can fail **only** `lab_0423` with misleading “stale page” errors. Teams will talk past each other on the same SHA.

**Options:**

- **(A)** Document **dual bars**: MVP = gate bundle; product = 483 + legacy page tests; require `unset WORKSTATION_ROOT` before full runs.
- **(B)** **Fix** legacy tests to pin `WORKSTATION_ROOT` like `tests/common/mod.rs` (`wf_at`) — durable, small code change (future pass).
- **(C)** **Split CI jobs** — gate job vs legacy page job with env scrub — ops complexity.

**Recommendation:** **(B) + (A)** for near term; **(C)** only if hostile `ws` scripts must share a runner with full `cargo test`.

---

### 3. Mid-work peer **evidence** — whole tree vs pack-scoped prefixes

*Merged: [checker-verify-pass20b.md](./checker-verify-pass20b.md), [researcher-review-pass20b.md](./researcher-review-pass20b.md) NQ-2, gate-hardening README **Q3**.*

**Question:** While peer B has an open pack, may worker A write under the **entire** `workers/<B>/evidence` (and assignment/return) roots, or only under **pack-scoped** directories recorded in `events.jsonl` / open packs?

**Why it matters:** Pass 20b on `work/cursor` allows broad evidence roots — A can **plant forged evidence** under B without touching `build/`. Checker verify F-01 and the gate-hardening job-3 prototype **refuse** foreign evidence paths; adopting the prototype changes 10.17 trust semantics.

**Options:**

- **(A)** Pack-scoped prefixes only (stricter; prototype `6f2d649` implements this on the practice branch).
- **(B)** Keep 20b broad roots on `work/cursor` — easy concurrent logging, accepts cross-worker evidence pollution.
- **(C)** Pack-scoped **plus** mandatory `evidence.record` (or similar) events per file — actor provenance in the log.

**Recommendation:** **(A)** or **(C)** if §10.17 is read as “peer A must not write peer B’s tree”; **(B)** only if the limit is interpreted as **repo/build** paths only.

---

### 4. Gate SoT — **meta.json** vs **events.jsonl** under tamper or restore mistakes

*From [checker-hostile-gate-hardening.md](./checker-hostile-gate-hardening.md) G-01 parked question; relates to hostile [checker-hostile-pass20.md](./checker-hostile-pass20.md) F-01/F-03.*

**Question:** Beyond “`next_event` ahead of log” (prototype partial fix), should completeness require a **checksum or counted tail** so an attacker (or bad restore) cannot **truncate the log and sync meta** and still get `packs list` **ok: true** with zero packs while inspect fails?

**Why it matters:** G-01 on prototype `97606b5` shows list/inspect split **returns** under synced tamper — automation that trusts **list alone** sees a healthy empty project.

**Options:**

- **(a)** Cryptographic / counted checksum on append-only sidecar.
- **(b)** Refuse when replayed pack count ≠ on-disk pack view files even if meta matches.
- **(c)** **Short term:** refuse list if replay yields 0 packs but `packs/*.json` view files still exist (Checker recommendation).

**Recommendation:** **(c)** now; **(a)** for Stage 0.5 hardening. *Note:* Sub-prime fire-sale **job 4** (G-01/G-02/G-03) was started after these reports; no merged answer on `work/cursor` yet — Director should reconcile with whatever lands on the practice branch.

---

### 5. **F-02** — Cross-worker refusal **message** vs git-diff check order

*Merged: [checker-hostile-pass20.md](./checker-hostile-pass20.md), gate-hardening README **Q1**; prototype implements **(b)**.*

**Question:** When `files_changed` names `workers/<other>/…`, should clients always see **cross-worker** refusal text, even if git-diff verification would also fail?

**Why it matters:** Exit **3** either way, but §4.10 / **10.17** triage and Codex automation key on **stable error text**; “git mismatch” obscures isolation issues (pre-existing on `work/cursor`).

**Options:**

- **(a)** Reorder pipeline: `refuse_cross_worker_paths` before `verify_return_git`.
- **(b)** Keep order; if claimed paths include a peer worker path, **emit cross-worker text** (gate-hardening prototype).
- **(c)** Document git-first; clients parse `claimed=`.

**Recommendation:** **(b)** — prototype choice; **(a)** only if isolation must short-circuit all git checks.

---

### 6. **Forced rebuild** after acknowledged truncation

*Gate-hardening README **Q2**.*

**Question:** After an operator **confirms** the event log is intentionally short, should `ws gate rebuild --force` (or equivalent) rebuild views from the short log?

**Why it matters:** Today recovery is “restore backup”; disaster drills may want an explicit, logged force path.

**Options:** **(a)** Restore-only (fail-closed). **(b)** `--force` with warning event in log. **(c)** Separate Director-only `gate accept-truncated` command.

**Recommendation:** **(a)** for Stage 0.5; force path is a later ruling.

---

### 7. **Create-then-delete** under peer trees (no net path-hash diff)

*Gate-hardening README **Q4**; [checker-verify-pass20b.md](./checker-verify-pass20b.md) F-02.*

**Question:** Must return-time policy **detect** ephemeral create+delete under a peer’s disallowed paths when the path-hash fence sees **no net diff**?

**Why it matters:** Ephemeral writes can disturb a live peer or operators; 20b hashing cannot see deleted files. Prototype documents **accept** as stated limit.

**Options:** **(a)** Accept gap; document; optional Landlock for live prevention. **(b)** New per-write gate events (WS-D6 design risk). **(c)** Periodic peer digests in log (still has gaps).

**Recommendation:** **(a)** unless Director mandates live prevention (**NQ-4**).

---

### 8. **`work_session` tests** — serialize in CI?

*From [builderB-flake-hunt.md](./builderB-flake-hunt.md).*

**Question:** Should `tests/work_session.rs` run with **`--test-threads=1`** (or `serial_test`) in CI while the rest of the suite stays parallel?

**Why it matters:** ~**2.5%** flake on `stop_resume_clean_start_puts_session_file_in_commit` at 32 threads — noisy CI without proving production wf bugs (per-test `WF_ROOT` temps).

**Options:** **(A)** Serialize only `work_session` in CI. **(B)** Fix product snapshot/staging (Builder B suggests refresh before return paths). **(C)** Both. **(D)** Accept rare flakes.

**Recommendation:** **(C)** until **(B)** has a focused parallel regression test.

---

### 9. **Live prevention** vs **refuse-on-return** (security bar)

*From [researcher-review-pass20b.md](./researcher-review-pass20b.md) **NQ-4**.*

**Question:** Is **refuse-on-return** (Pass 16 + 20b) sufficient for Director security goals, or must **`ws`-spawned workers** be **kernel-sandboxed** so forbidden peer writes never hit disk?

**Why it matters:** 20b explicitly allows live cross-writes until submit; Landlock/bwrap only change the story for sandboxed children.

**Options:** **(A)** Return-only sufficient (matches shipped 20b). **(B)** Live prevention mandatory for workers. **(C)** Live prevention for production books only.

**Recommendation:** **(A)** for MVP unless hostile worker models are in scope — then **(B)** or **(C)**.

---

### 10. Optional **Landlock** layer (if live prevention is considered)

*From **NQ-1** ([researcher-review-pass20b.md](./researcher-review-pass20b.md)); relates to survey DQ-1.*

**Question:** Should a later pass add **Landlock in the worker child** with **logged degrade** when unsupported, or **never** add kernel sandboxing?

**Why it matters:** 20b catches writers at return; Landlock only changes time-to-detection and disk side-effects for `ws`-spawned processes.

**Options:** **(A)** Add later with CI probe / `worker.sandbox_*` events. **(B)** Stay return-only permanently. **(C)** Landlock only on dedicated hosts; CI stays 20b-only.

**Recommendation:** **(C)** for CI stability; **(A)** behind opt-in `WS_REQUIRE_SANDBOX=1` once policy shares `file-permissions`.

---

### 11. **Landlock policy scope** (only if NQ-1 is not “never”)

*From **NQ-3** / survey DQ-3 ([researcher-write-isolation-survey.md](./researcher-write-isolation-survey.md)).*

**Question:** If Landlock is added, should rules compile from **`file-permissions` + worker root** only, or **whole book minus peer workers**?

**Why it matters:** Miscompiled policy breaks builds or re-opens peer writes.

**Options:** **(A)** Grant-derived (survey + reviewer agree). **(B)** Book-wide RW except peer trees — simpler, broader blast radius. **(C)** Worker tree only — breaks normal builder flows.

**Recommendation:** **(A)**, shared with return-time checks.

---

### 12. **`gate rebuild` vs sequence integrity** (G-02)

*Surfaced in [checker-hostile-gate-hardening.md](./checker-hostile-gate-hardening.md); job 4 may overlap.*

**Question:** Should **`gate rebuild` refuse** when event **`n` sequence** is broken (today **`gate verify`** catches this only if invoked)?

**Why it matters:** Out-of-order `n` can yield **ok rebuild** and materialized views while verify would fail — operator footgun.

**Options:** **(a)** Fold sequence check into rebuild (fail-closed). **(b)** Require `gate verify` after every rebuild (documentation). **(c)** Status quo.

**Recommendation:** **(a)** if WS-D6 “replayable log” is strict; else **(b)** minimum.

---

## Practice branches — contents and what adoption would mean

*Neutral summary; **no merge decision** here.*

### `practice/fire-sale-2026-12-17-gate-hardening`

**README:** `docs/practice/fire-sale-2026-12-17-gate-hardening/README.md`  
**Tips (fire log):** `97606b5` (F-01–F-04 core), then **`6f2d649`** (+ concurrency holes).

**Contains (vs `work/cursor` @ pin):**

- **`src/gate/store.rs`** — log completeness vs `meta.json`; F-01/F-03/F-04 behaviors; F-02 **(b)** cross-worker messaging; later job **pack-scoped evidence** allow-list and stated create-delete limit.
- **`tests/practice_gate_hardening.rs`** — four tests mirroring Checker F-01–F-04 journal reproducers.
- **`tests/practice_concurrency_holes.rs`** — evidence plant refused outside peer pack dir; pack-scoped evidence still submits; create-delete **stated limit** test.

**What adopting would mean:**

- Merge gate SoT integrity checks and F-02 message behavior into `work/cursor` / a future pass — Prime/list automation gets stricter fail-closed behavior; **G-01 synced-meta gap** may still need question **4** unless job 4 closes it.
- Merge pack-scoped evidence rules — **changes 10.17 semantics** vs current 20b tip; aligns with question **3** option **(A)**.
- Does **not** by itself add Landlock, formal Codex rows, or CI workflow changes on practice-only pushes.

### `practice/fire-sale-2026-12-17-matrix-tests`

**README:** *No* `docs/practice/…/README.md` on this branch. Branch intent is documented in **`tests/practice_matrix_rows.rs`** (module comment: ID-aligned tests for draft matrix rows that were `partly` only due to `stage05` aggregation). Tip **`eef16af`**.

**Contains:**

- **`tests/practice_matrix_rows.rs`** — **24** integration tests named `row_<section>_<n>_…` (e.g. `row_2_1_workers_list_json`, `row_2_30_events_list_since_checkpoint`), each driving `ws` with pinned `WORKSTATION_ROOT`.
- **Draft matrix tweaks** on that branch’s copy of `DRAFT-REQUIREMENTS-MATRIX.md` (counts differ from `work/cursor` journal draft after partial promotion of `partly` rows).

**What adopting would mean:**

- Add **`cargo test --test practice_matrix_rows`** to the proving story for **24** formerly aggregate-only matrix rows; Builder A fire log cites **88 built** after this branch (vs **63** before) — adopting would **tighten F-017** without covering all **98** remaining `partly` rows.
- Maintenance: each new Codex row needs a matching `row_*` test or an explicit `ruled_*` matrix cell.
- Does not replace promoting the full **174-row** table (question **1**).

---

## One-line index (for Prima / Director skim)

1. F-017 matrix SoT in-repo vs external  
2. MVP stop rule: gate bundle vs 483 full crate  
3. Evidence allow-list: pack-scoped vs whole tree  
4. Meta/log tamper: checksum vs view/replay refuse rules  
5. F-02: cross-worker message vs git-first ordering  
6. Forced `gate rebuild` after intentional truncation  
7. Create-delete peer writes without net path-hash diff  
8. Serialize `work_session` CI vs fix snapshot staging  
9. Return-only security vs mandatory live sandbox  
10. Landlock optional layer (never / later / opt-in hosts)  
11. Landlock policy compiled from grants (if ever added)  
12. Sequence check on `gate rebuild` vs verify-only  

---

## Five reflections (researcher)

1. **Most blockers are governance, not code** — matrix SoT and stop-rule definitions decide whether tonight’s greens are comparable across roles.  
2. **Practice branches preview rulings** — gate-hardening encodes recommended **(b)** and **(A)** evidence scope; merging without Director picks on **3** and **5** would silently move 10.17.  
3. **Dropped questions were real savings** — 20b settled active-peer write policy enough to retire survey DQ-2/DQ-4 from the morning list.  
4. **G-01 remains the highest honest gap** on the prototype until job 4 lands or question **4** is ruled.  
5. **Matrix-tests branch is a wedge, not the matrix** — 24 row tests help F-017 but do not answer where the 174-row file lives (**question 1**).

---

Model: Cursor (researcher)
# Hostile audit: requirements matrix + F-017 checker vs seated cores (v3.2 / v2.1)

**Date:** 2026-12-24  
**Branch audited:** `practice/fire-sale-2026-12-24-checker-audit` @ `9d2179ce` (matches `origin/work/cursor` tip; user pin `79d889e` superseded on remote)  
**Matrix:** `docs/design/requirements/WORKSTATION-REQUIREMENTS-MATRIX.md` (185 rows: **97 built**, **75 partly**, **12 not built**, **1 ruled deferred**)  
**Checker:** `scripts/requirements_matrix_check.py` (F-017) — **PASS** on current matrix (185 rows), file existence only  
**Core pin (read-only):** `origin/prima/build` @ `1c45d00` — `docs/design/cores/INDEX.md`, `docs/design/cores/workstation/Workstation Core Design.html` (**v3.2**), `docs/design/cores/layered-intelligence/Layered Intelligence Core Design.html` (**v2.1**)

## Executive summary

The matrix is a strong **Codex + BUILD-PLAN + Phase 4 gate** ledger with honest gap notes on many `partly` rows, but it is **not** a complete traceability map to seated **Workstation v3.2** (interactive guided TUI, M03–M07, grammar/queue UX) or **Layered Intelligence v2.1** (L0–L4, routing, guardian/search). F-017 validates **syntax** (counts, IDs, test crate + `fn` names for `built` rows) and **does not** detect wrong-test mappings, shared proofs, or tautological `stage05` coverage. Among **97 `built`** rows, this audit flags **2 critical** proof/requirement mismatches, **11 high** weak or missing-core items, **18 medium** shared-proof / narrow-smoke / partial v3.2 coverage issues, and **9 low** checker hygiene / documentation gaps.

---

## Severity rubric

| Severity | Meaning |
| --- | --- |
| **Critical** | `built` row claims a requirement but the cited test clearly proves something else (false confidence). |
| **High** | Official core obligation absent from matrix, or `built` proof too weak to support promotion without a dedicated test or `partly`. |
| **Medium** | Shared proof across unrelated rows, narrow smoke test, or partial coverage of a seated core token. |
| **Low** | Checker loophole, doc drift, or advisory-only core content correctly out of scope but worth recording. |

**Counts:** Critical **2** · High **11** · Medium **18** · Low **9** (total findings **40**; some rows appear in more than one theme).

---

## 1. Weak or tautological `built` rows

### Critical

| Row | Matrix lines | Proving test | Issue | Fix |
| --- | ---: | --- | --- | --- |
| **9.3** | `WORKSTATION-REQUIREMENTS-MATRIX.md` **189** | `pass17_oversight::project_objective_on_status_and_handoff` | Requirement: **“Accepted baseline?”** Test only asserts `projects set-objective` / `objective` on status + handoff — **no `accepted_baseline` field** (`tests/pass17_oversight.rs` **117–142**). | Point **9.3** at `pass15_accept::replacement_prime_sees_accepted_baseline_via_status_and_handoff` (or split a dedicated `row_9_3_…` test). Demote to **`partly`** until fixed. |
| **10.3** | **202** | `pass18_director_tui::show_assignment_inspects_pack` | Requirement: **“Read worker questions and returns.”** Test inspects assignment pack **A001** (`pass18_director_tui.rs` **223–234**). **`show_questions_and_returns`** (**237–250**) exists but is **not** cited. | Change proof to `show_questions_and_returns` or add matrix row gap note and demote to **`partly`**. |

### High (built proof weaker than requirement text)

| Row | Lines | Notes |
| --- | ---: | --- |
| **9.2** | **188** | “What project am I managing?” uses `replacement_prime_sees_accepted_baseline_…` (**pass15_accept.rs** **446+**), which centers **accepted baseline**, not project identity alone. Overlaps **9.3** intent; easy to misread as double baseline proof. |
| **9.4** | **190** | Same test as **9.3**; correct for **objective**, but duplicate mapping hides **9.3**’s baseline hole. |
| **4.1** / **4.2** | **105–106** | Both **`built`** on identical `busy_peer_uncommitted_write_a_into_b_refused`. Refusal in peer tree does not distinguish “overwrite” vs “world rules” semantics. |
| **10.18** / **10.19** | **217–218** | Same `worker_launch_does_not_inherit_parent_secrets`; subscription vs auth are not isolated. |
| **P4.1** / **P4.2** | **225–226** | Identical `catch1_research_accept_retained_preserves_code_baseline`. **P4.2** explicitly names **`gate rebuild` + `handoff export`**; both are in one test (**phase4_ready_research_closeout.rs** **280–363**) — acceptable if matrix notes “joint proof”, but **P4.2** has **empty Gap** column while sharing proof (audit: treat as under-documented, not false). |

### Medium (shared proof — one test, many `built` rows)

| Rows | Lines | Shared proof | Risk |
| --- | --- | --- | --- |
| **7.3, 7.4, 7.5, 9.9** | **154–156**, **187** | `pass14_returns::did_git_checks_commits_and_files_changed` | One Did-return git test; rows claim distinct fields (start commit, end commit, files, merge lineage). Test **does** exercise mismatch paths (**pass14_returns.rs** **237+**) but matrix overstates per-field isolation. |
| **7.6, 7.7** | **157–158** | `did_requires_explanation_and_why_approach` | Same. |
| **2.24, 2.29** | **78**, **83** | `returns_submit_retry_is_already_done_6_no_duplicate` | JSON structure vs idempotent retry — different Codex atoms, one test. |
| **3.10, 6.9** | **97**, **148** | `question_and_answer_drive_waiting_and_wake` | Outstanding questions vs “receives answer and continues”. |
| **3.15, 3.17** | **101**, **103** | `needs_human_set_on_waiting_and_shown` | Intervention vs active/waiting distinction. |
| **4.1, 4.2, 10.17** | **105–106**, **216** | `busy_peer_uncommitted_write_a_into_b_refused` | Three different isolation stories. |

### Medium (narrow `practice_matrix_rows` smokes — `built` but minimal)

Matrix header **24–26** acknowledges promotion from `partly`; tests were strengthened for **2.17, 2.19, 2.20, 5.2**. Remaining narrow **`built`** practice proofs (happy-path or field echo only):

| Row | Lines | Test (`tests/practice_matrix_rows.rs`) | Concern |
| --- | ---: | --- | --- |
| **2.5** | **59** | `row_2_5_projects_open_returns_status` (~5 asserts) | “open” = status echo only. |
| **2.7** | **61** | `row_2_7_packs_create_json` | create OK, no validate/issue chain. |
| **3.1** | **88** | `row_3_1_worker_identity_on_status` | ID echo + `not_found`; matrix Gap empty though header **26** calls **3.1** narrow. |
| **5.2** | **116** | `row_5_2_assignment_id_on_pack` | Uniqueness on inspect, not end-to-end assignment lifecycle. |

**Not tautological but honest:** **75 `partly`** rows cite only `stage05_gate_acceptance_twice_clean` with Gap “no dedicated test read” — correctly **not** `built`; hostile note: **36+** rows would be **`not built`** if stage05 were disallowed as proof for promotion.

---

## 2. v3.2 / v2.1 requirements missing or under-mapped in the matrix

Matrix scope is **`CODEX-REQUIREMENTS.md` + BUILD-PLAN + Phase 4** (header **5–9**). Seated cores add product and intelligence obligations **with no Codex row ID** — below grouped by core token.

### High — Layered Intelligence v2.1 (`1c45d00` LI HTML)

| Core token | Source (LI HTML, prima/build) | Matrix coverage |
| --- | --- | --- |
| **LI-P1** L0–L4 level model | §1, `LI-P1` block (~**284**) | **None** — no matrix rows reference L0–L4 or “Clerk validation”. |
| **LI-P0** grants / capability ≠ permission | ~**290** | **None** (Codex **4.9** partly addresses enforcement, not LI framing). |
| **LI-P3** climb / cheapest-level routing | ~**291** | **None** |
| **LI-P6** level ≠ role | ~**292–298** | **None** |
| **§2 Search + guardian twins** | ~**303–322** | **None** (no guardian shape, search packet, or L3 read-only). |
| **LI-O5** promotion outside interactive ws | ~**356** | Partially adjacent to **7.22** (no auto-integrate) but not LI-O5 wording. |
| **Clay → packet / R-R-R** | ~**322** | **None** |

**Fix (matrix policy):** Either extend matrix with a **“Core design (non-Codex)”** section (LI-P*, WS-M*, WS-G*) or publish a separate **core-traceability** table; until then, treat LI v2.1 as **intentionally out of matrix scope** — but **do not** treat F-017 PASS as LI compliance.

### High — Workstation v3.2 product shape (`1c45d00` WS HTML)

| Core token | WS HTML (~lines) | Matrix |
| --- | --- | --- |
| **M03–M05** queue, pack-at-once, empty return hand | **216**, **342**, **352** | **No rows**; gate CLI JSON tests do not prove queue TUI or “one chunk” hand. |
| **M06** guided TUI (model-driven stdin/stdout) | **372** | **2.26** `partly` (non-interactive) — **opposite** product direction unless scoped to “gate subcommands only”. |
| **M07** `grammar_pack` / tg-0.1 verify filled return | **216**, **336** | **3.11** `built` (return path on pull) — **not** grammar verification. |
| **§4b** six-step transport (issue·pull·return·check·accept·integrate) | **250** | **Distributed** across §2/§7/P4 rows; no single traceability ID; **7.22** `built` covers “return ≠ integrate”. |
| **WS-G2** research baseline | **533** | **P4.1–P4.11** — **good** Phase 4 extension. |
| **WS-G3** stage closeout **L2 Clerk → L1 curation** | **534** | **P4.9** `built` exercises `handoff closeout` manifest (**phase4_ready_research_closeout.rs** **579–681**) but **does not** assert an **L1 curation** step or redraft-safe workbook policy — only manifest fields + git cleanliness. |
| **WS-P7** hand screen (queue then pack + empty return) | **533** (WS-P7) | **None** |
| **WS-D10** help explains queue + pack | **372** | **None** |
| **2.33** anti-scraping | Codex | **`not built`** (**87**) — aligned with gate-first scope; v3.2 still seats M06 TUI. |

### Medium — mapped but easy to confuse with Codex §4

| Item | Note |
| --- | --- |
| **P4.9** vs Codex **4.9** | **P4.9** = W4b closeout manifest; **4.9** = software-enforced permissions — **different IDs**; checker does not warn. |
| **6.12** queued messages | **`not built`** (**151**) — matches WS/LI provider-limit story; v3.2 M03 queue is a **product** queue, not this row. |

### Matthew — 4-part questions (core scope)

1. **Should the matrix remain Codex-only**, with a sibling **CORE-TRACEABILITY.md** for WS v3.2 / LI v2.1 tokens (LI-P*, M03–M07, WS-G2/G3)?  
2. **For WS-G3**, is **`handoff closeout` manifest without L1 curation** sufficient for **`built`**, or should **P4.9** stay `partly` until L1 is automated or explicitly ruled human-only?  
3. **For M03–M07**, is Stage 0.5 scope **gate JSON only** (matrix as-is) or must the next phase add rows before claiming “seated v3.2 implemented”?  
4. **For LI v2.1**, are L3 guardian / search twins **out of Worldcraft MVP** entirely, or do we need placeholder `not built` rows now to prevent drift?

---

## 3. Loopholes in `requirements_matrix_check.py`

| ID | Severity | Location | Loophole | Hardening idea |
| --- | --- | --- | --- | --- |
| L-1 | **High** | **229–232** | Only **`built`** rows require proofs; **`partly`** may cite nonexistent tests or only stage05 — checker silent. | Require `partly`/`not built` to either omit `cargo test` or validate refs when present; flag `stage05` as non-dedicated. |
| L-2 | **High** | **144–163** | Proves **file + optional `fn` exist**; **never runs** `cargo test`; no assertion semantics. | CI job: run cited tests; optional lint mapping row ID → test name prefix. |
| L-3 | **High** | (absent) | **No link** to `docs/design/cores/*` or v3.2/v2.1 tokens. | Optional `--core-pin` manifest of required IDs. |
| L-4 | **Medium** | **139–141** | `TEST_RE` allows `cargo test --test crate` **without** `fn` — entire crate satisfies proof. | Require named `fn` for `built` rows. |
| L-5 | **Medium** | **127–129**, **P4.6** proof cell | Multiple tests joined with **`+`**; regex finds both — OK today, but **no** check that **all** requirements in cell are proven if one `fn` deleted. | Parse `+` separators explicitly; require match count. |
| L-6 | **Medium** | **173–181** | Validates summary counts vs rows but **not** Gap column vs Status (e.g. `built` + Gap “only stage05”). | Fail `built` if Gap matches stage05-only template. |
| L-7 | **Medium** | **16–27**, **48–62** | **`CODEX_SECTIONS` / `P4_COUNT` hardcoded** — core/Codex drift invisible. | Generate expected IDs from CODEX file or fail if Codex row count changes. |
| L-8 | **Low** | **108–110** | `## Phase 4` sets `in_table = False` — relies on second `\| ID \|` header; fragile if table format changes. | Explicit second-table parser or single matrix. |
| L-9 | **Low** | **215** | **`ruled deferred`** may cite tests (**10.16** line **215**) — checker ignores. | Warn if deferred row cites proof (stale text). |

**Self-test (`--self-test`):** Strong on row deletion / blank proof / bad status / duplicate ID; **does not** exercise proof-strength or core-alignment rules above.

---

## 4. Checker run evidence

```text
python3 scripts/requirements_matrix_check.py
→ PASS docs/design/requirements/WORKSTATION-REQUIREMENTS-MATRIX.md (185 rows)
```

This confirms **internal consistency**, not semantic proof quality.

---

## 5. Recommended next actions (audit-only; no code changes in this branch)

1. **Fix Critical mappings:** **9.3**, **10.3** (test pointers or demote to `partly`).  
2. **Document or add core traceability** for LI v2.1 + WS M03–M07 / WS-G3 L1.  
3. **Tighten F-017:** `partly` proof rules, mandatory `fn` for `built`, optional duplicate-proof report (same test → list of row IDs).  
4. **Split or annotate** high fan-in proofs (**7.3–7.5**, **4.1/4.2**, **10.18/10.19**).

---

## Overflow / Unprompted

- **`origin/work/cursor`** tip is **`9d2179ce`**, not user pin **`79d889e`** — audit used current branch HEAD; rebase doc if Matthew needs exact pin reproduction.  
- **`INDEX.md` @ `1c45d00`** still lists **home `prima/recovery`** while WS/LI **official** copies live on **`prima/build`** — catalog vs seat branch mismatch (not matrix defect).  
- **`show_questions_and_returns`** is **uncited** in the matrix despite covering Director **10.3**-shaped behavior — latent proof asset.  
- **Phase 4** **`catch1_*`** tests are **substantive** (rebuild + handoff + integrate refusal) — Phase 4 is the strongest alignment with **WS-G2** in the whole matrix.  
- **97 `built`** includes **23** `practice_matrix_rows` promotions — good for Codex CLI coverage, but **F-017** treats them equal to **`pass20b`** / **`phase4_*`** proofs.  
- Prior journal **`docs/journal/fire-sale-2026-12-17/checker-matrix-tests-review.md`** is still accurate in spirit; matrix now has **3.2 → partly** and strengthened **2.17/2.19/2.20/5.2**.

---

*Audit only — matrix, checker, and seated core HTML unchanged.*
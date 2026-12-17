# Checker review — Builder A practice matrix rows (fire sale job 4)

**Subject pin:** `practice/fire-sale-2026-12-17-matrix-tests` @ `eef16af0765cf50734a6f5086791ac345fdab409`  
**Artifact reviewed:** `tests/practice_matrix_rows.rs` (24 `#[test]` fns) + draft matrix rows in `docs/journal/fire-sale-2026-12-17/DRAFT-REQUIREMENTS-MATRIX.md` on that commit  
**Codex text:** `jobs/2026-12-16-worldcraft-mvp/CODEX-REQUIREMENTS.md` (§2 programmatic control, §3 worker lifecycle, §5 pack fields, §7 return dispositions)  
**Checker:** read-only on `src/` and `tests/`; local **reverted** mutations in disposable worktree only.

## Execution

```bash
unset WORKSTATION_ROOT
export CARGO_TARGET_DIR=/tmp/matrix-practice-target
cd /tmp/matrix-tests-wt   # worktree @ eef16af
cargo test --test practice_matrix_rows -- --test-threads=1   # ×2
```

**Result:** 24 passed; 0 failed; ~0.53s per full run (both runs green).

**Mutation spot-checks (reverted):**

| Test | Perturbation | Outcome |
| --- | --- | --- |
| `row_2_27_register_duplicate_is_already_done_6` | Skip duplicate-worker `AlreadyDone` in `workers_register` | **Failed** (expected status 6) |
| `row_3_7_current_pack_after_pull` | Force `assigned_pack` null after pull | **Failed** |

Weak rows **2.17**, **3.1**, **5.2** were **not** expected to fail under cheap breakage (assertions too shallow or tautological).

## Verdict summary

| Verdict | Count |
| --- | ---: |
| **proves** | 17 |
| **weak** | 7 |
| **does not prove** | 0 |
| **total** | **24** |

## Row review table

| Row | Codex / matrix intent | Test | Verdict | Why |
| --- | --- | --- | --- | --- |
| 2.1 | `workers list` — programmatic roster | `row_2_1_workers_list_json` | **proves** | `ok`, JSON array, contains both workers registered in `book()`; fails if list omits registrations. |
| 2.2 | `workers status` — machine-readable state | `row_2_2_workers_status_fields` | **proves** | Asserts `id`, `state`, `model`, `provider` on grok-01; not merely exit 0. |
| 2.3 | `workers register` | `row_2_3_workers_register_then_listed` | **proves** | Registers grok-02 and requires presence in `workers list`. |
| 2.5 | `projects open` | `row_2_5_projects_open_returns_status` | **proves** | `projects open --json` returns expected `project_name`. |
| 2.6 | `projects status` | `row_2_6_projects_status_has_name` | **weak** | Same single-field check as 2.5 via `projects status`; does not distinguish open vs status semantics. |
| 2.7 | `packs create` | `row_2_7_packs_create_json` | **proves** | Create then `inspect` shows `Draft` and correct `id` (persisted pack, not just CLI accepted argv). |
| 2.9 | `packs issue` | `row_2_9_packs_issue_sets_issued` | **proves** | Issue response `pack.state == Issued`. |
| 2.10 | `packs inspect` (happy path) | `row_2_10_packs_inspect_happy_path` | **proves** | Reads `objective`, `reason`, `builder` — fixes prior missing-pack-only gap. |
| 2.13 | `workers message` + records | `row_2_13_workers_message_in_events_and_status` | **proves** | Event index, `events list` contains `worker.message`, status `messages` holds text. |
| 2.17 | `returns list` | `row_2_17_returns_list_json` | **weak** | Only `returns` is an array on empty book; no row after submit; passes trivially without returned work. |
| 2.18 | `returns inspect` | `row_2_18_returns_inspect_after_submit` | **proves** | Full Did submit + inspect `disposition == Did`. |
| 2.19 | `checks assign` | `row_2_19_checks_assign_after_return` | **weak** | After assign, only `checker`.is_string(); no checker id, pack state, or Checking transition. |
| 2.20 | `checks inspect` | `row_2_20_checks_inspect_after_assign` | **weak** | Asserts `pack_id` only; no checker findings, state, or acceptance fields from Codex §7 verification phase. |
| 2.22 | `events list` | `row_2_22_events_list_json` | **proves** | Non-trivial log length and explicit `pack.create` kind after create. |
| 2.23 | `handoff export` | `row_2_23_handoff_export_snapshot` | **proves** | Snapshot includes project name, workers ≥2, created pack id — addresses prior aggregate-only export gap. |
| 2.27 | Stable worker / assignment identities (incl. safe retry) | `row_2_27_register_duplicate_is_already_done_6` | **proves** | Duplicate register → exit **6** + `already_done`; mutation-sensitive (verified). Narrow slice of full §2.27 (no assignment-id collision). |
| 2.30 | Events since checkpoint | `row_2_30_events_list_since_checkpoint` | **proves** | `since` echo + every returned event `n > checkpoint` after issue event. |
| 3.1 | Worker identity on status | `row_3_1_worker_identity_on_status` | **weak** | Strict subset of 2.2 (id only); adds little beyond aggregate gate. |
| 3.2 | Model and provider | `row_3_2_model_and_provider_on_status` | **weak** | Duplicate slice of 2.2; does not prove “actual provider” beyond registration echo. |
| 3.7 | Currently assigned pack | `row_3_7_current_pack_after_pull` | **proves** | `assigned_pack` matches pulled pack; fails when field cleared (mutation verified). |
| 3.11 | Return location | `row_3_11_return_location_on_pull` | **proves** | Pull JSON exposes `empty_return` (RETURN.json) and `assignment_dir` containing pack id. |
| 5.1 | Pack field: Project | `row_5_1_project_field_on_pack` | **proves** | `inspect` `project == practice-matrix`. |
| 5.2 | Pack field: Assignment ID | `row_5_2_assignment_id_on_pack` | **weak** | Asserts `id == F502` — same identifier used at create; does not catch wrong assignment-id mapping if id were wrong-but-consistent. |
| 7.1 | Return leads with Did / Blocked / Need | `row_7_1_return_leads_did_blocked_need` | **proves** | Template `disposition_choices` exact triple; Blocked submit succeeds. (Did path covered by 2.18; Need submit not in this test.) |

### Weak rows (one line each)

- **2.6** — `projects status` only mirrors open’s `project_name` check.  
- **2.17** — Empty `returns list` array suffices; no proof that returns appear after submit.  
- **2.19** — Assign success reduced to “some string in `checker`”.  
- **2.20** — Inspect reduced to `pack_id` echo.  
- **3.1** — Redundant minimal identity assert already implied by 2.2.  
- **3.2** — Redundant model/provider slice; no live-provider fidelity.  
- **5.2** — Assignment ID equals pack id created in same step — low falsifiability.

## Parked question (four parts)

**Should draft matrix `built` for §2 rows require JSON shape / exit-code contracts beyond field spot-checks?**

1. **Question:** Adopt a checklist per CLI row (e.g. always assert `ok`, relevant `code` on errors, and one negative path)?  
2. **Why it matters:** Seven weak rows still pass if major behaviour regresses but exit 0 and a JSON shell remain.  
3. **Options:** (a) status quo — dedicated happy-path field tests; (b) require paired negative test per row in `practice_matrix_rows`; (c) keep practice rows thin but leave matrix `partly` until pass11/pass12 row exists.  
4. **Recommendation:** **(b)** for rows promoted from aggregate `stage05` — at least one refusal or `ok: false` path per command family.

## Reflections (5)

1. **Helped:** 1:1 `row_<sec>_<n>_…` naming against draft matrix IDs; shared `book()` / `issue_pull()` flow made it fast to see what each test actually exercises vs gate aggregate.  
2. **Didn’t help:** Draft matrix pin on practice branch still references older `work/cursor` SHA — checker had to read matrix from `eef16af` itself, not current `work/cursor`.  
3. **Change:** For **2.17** / **2.19** / **2.20**, extend assertions (return row present; checker `claude-01`; inspect state `Checking`) before marking `built` on main matrix merge.  
4. **Overflow:** No Windows temp-dir collisions; no concurrent `practice_matrix_rows` in parallel threads (ran `--test-threads=1`); practice branch not in CI — local double-run only.  
5. **Unprompted:** Reusing **2.2** assertions split into **3.1** / **3.2** inflates `built` count without new signal — consider collapsing lifecycle field rows into one stronger status test or cite 2.2 as dual proof in matrix notes.

---

Model: Cursor (checker)
# Checker visibility study (Director read-only view)

**Repo:** `Amalgamour/Workshop`  
**Code read at:** `work/cursor` (gate store and tests; baseline includes `fc3f2495` Windows work)  
**Request:** Worldcraft labs-30 — evidence and joint comparison files existed early, but six packs showed **Returned** until formal `check.submit`; Prime could not see checking progress.  
**Scope:** Research only. No code, events, or Worldcraft changes. Any implementation needs Matthew’s authorization.

**Official record (design aligned):** `.ws/gate/events.jsonl` is source of truth; pack `state` is a rebuildable view (`store.rs` header ~L1–L6; `project_status` assumption ~L2793). Director TUI is read-only over gate views (`director.rs` ~L1–L4).

**Proposed six labels (handoff card):**

| Label | Working meaning |
|-------|-----------------|
| Awaiting review | Builder returned; checker has not taken the pack |
| Review in progress | Checker assigned; verdict not yet on the log |
| Evidence prepared | Checker-side artifacts exist but are not yet a formal verdict |
| Verdict submitted | `check.submit` on the log (pass or fail) |
| Joint comparison pending | Cross-pack comparison not finished (Worldcraft labs context) |
| Review completed | Independent check **passed** (`Checked`) |

Gate vocabulary today is coarser: `Returned` → `Checking` → `Checked` (or back to `Returned` on fail), then Prime `accept` / `integrate` (`next_actions` ~L4148–L4162).

---

## 1. Can each state be derived from events and files alone?

### 1.1 Awaiting review

**Yes (official view).** After `return.submit`, rebuild sets `pack["state"] = "Returned"` (`store.rs` ~L3798). The event kind is `return.submit` (~L2415); body includes `collected_evidence` from the builder tree at submit time (`collect_return_evidence` ~L4988–L5039, attached ~L2396–L2428).

**Director today:** `project_status` / TUI `Assignments` show `state=Returned` only (`store.rs` `pack_summaries` ~L360–L366; `director.rs` `format_pack_line` ~L326–L334).  
**Richer read-only hint:** `ws packs ready-for-check` puts the pack in `ready` with `readiness: "ready"` and `next_role: "checker"` (`packs_ready_for_check` ~L1925–L1929). Covered by `tests/phase4_ready_research_closeout.rs` `ready_for_check_and_checking_before_review` (~L446–L467).

### 1.2 Review in progress

**Yes (official view).** `checks assign` appends `check.assign`; rebuild sets `pack["state"] = "Checking"` and binds checker worker (`store.rs` ~L2521–L2525, apply ~L3810–L3820). `checks_submit` refuses unless state is `Checking` (~L2557–L2560).

**Director today:** TUI still shows `state=Checking` on the assignment line; no separate “progress” field.  
**CLI:** `ready-for-check` lists the pack under `waiting` (~L1938–L1942); test asserts `next` contains “should submit” (~L509–L518 in `phase4_ready_research_closeout.rs`).

### 1.3 Evidence prepared

**Partially — not as a distinct official state.**

| Source | What it proves |
|--------|----------------|
| `return.submit` → `collected_evidence` | Files under `workers/<builder>/evidence/<pack>/…` **at return time** (snapshot on the event). |
| Files on disk **after** return, **before** `check.submit` | Checker (or builder) may have added files; **no event** records “checker evidence draft ready.” |
| Claims JSON on disk before `checks submit --claims-file` | External to the log until submit; optional at submit (`checks_submit` ~L2570–L2587). |

**Smallest missing fact (if this label must be official):** an append-only event such as `check.evidence_prepared` (checker, pack_id, revision, return_seq, optional file list or hash), recorded by the checker or Prime. **Who records:** assigned checker (or Prime on their behalf), same actor rules as `check.submit` (~L2542–L2547).

Without that, the view can only **infer** from filesystem mtime/hash vs last `return_seq` — not from the log alone.

### 1.4 Verdict submitted

**Yes (official view).** `check.submit` (~L2589, apply ~L3823–L3862) appends to `pack["checks"]` with `outcome`, `note`, optional `assessment`, `scope_status` (~L3847–L3854). State becomes `Checked` if `outcome == "pass"`, else `Returned` (~L3862).

**Note:** “Submitted” includes **fail** verdicts (pack returns to `Returned`). If the UI label “verdict submitted” means only “checker finished,” use latest `checks[]` entry regardless of outcome; if it means “ready for Prime accept,” that is **`Checked`** only.

### 1.5 Joint comparison pending

**No — not in gate logic.** There is no pack-pair, experiment batch, or “joint comparison” field on packs or checks. `knowledge link` can attach **one** optional `pack_id` per knowledge record (`store.rs` ~L2702–L2725); that is not a symmetric multi-pack comparison graph.

**Do not design paired experiments here** (per handoff). Treat as **future work** (likely Worldcraft workbook convention + optional future gate event), not something to infer today.

### 1.6 Review completed

**Yes (official view),** for “independent check passed”: `pack["state"] == "Checked"` after `check.submit` with `outcome: "pass"` (~L3862). Prime’s next step is explicit in `next_actions` (~L4156). Further lifecycle (`Accepted`, `Integrated`, `Retained`) is **acceptance / integration**, not the checker pass itself (`packs_accept` ~L1862–L1865).

---

## 2. Guess vs record — honest wording

| State | Record-backed? | Caveats |
|-------|----------------|---------|
| Awaiting review | **Yes** | `Returned` + no later `check.assign` for current return cycle (re-check after fail needs new return — `failed_check_blocks_assign` ~L4188–L4205). |
| Review in progress | **Yes** | `Checking` means assign happened; it does **not** prove the checker is actively working (worker may be idle). |
| Evidence prepared | **Mostly guess** without new events | Files present ≠ complete, valid, or linked to current revision/`pack_hash`. Wording: *“Unlogged artifacts may exist under `workers/…/evidence/` (not verified as check evidence).”* |
| Verdict submitted | **Yes** | Use event `check.submit` / `checks[]` tail; distinguish fail vs pass. |
| Joint comparison pending | **Not representable** | Omit or: *“Not tracked by Workstation gate.”* |
| Review completed | **Yes** for checker pass | `Checked` only; do not imply Prime accepted. |

**Filesystem scans** (evidence file counts, joint comparison filenames) should be labeled **observation**, not state promotion — same tier as `collect_return_evidence` digests on `return.submit`, not a substitute for `check.submit`.

---

## 3. Evidence must never count as approval

**Invariant in code today**

- `packs_accept` requires `state == "Checked"` (`store.rs` ~L1862–L1865). Comment: *“never auto on return”* (~L1849).
- `checks_submit` from `Returned` is refused (~L2557–L2560); test `submit from Returned must refuse` (`phase4_ready_research_closeout.rs` ~L469–L496).
- Research packs: integrate refused; acceptance still goes through `Checked` then `accept` / `close-evidence` (`ws03_research_guard_acceptance.rs` flow ~L250–L283, ~L415+).

**What a Director view must never do**

- Change `pack["state"]`, `accepted_baseline`, or Prime-action eligibility based on evidence files alone.
- Imply approval: avoid “approved,” “accepted,” “passed review,” “ready to merge,” “verified” (in the Prime/baseline sense) when only files exist or only builder return evidence was collected.

**Safe language**

- “Returned (awaiting check assign)”
- “Checking (assign recorded; verdict not on log)”
- “Artifacts on disk (unsubmitted; not a check verdict)”
- “Checked (check.submit pass on log)” — still not “Accepted” until `pack.accept`

**Test that must keep failing if evidence alone could advance state**

- `accept_requires_checked_integrate_requires_accepted` in `tests/pass15_accept.rs` (~L324–L343): `packs accept` from `Returned` → exit **3** without `check.assign` / `check.submit` pass.

Any UI that only **displays** extra hints must not call `packs_accept` or mutate views as if `Checked`.

---

## 4. Joint comparisons

**The gate does not know that packs are related for joint comparison.** No API lists “comparison pairs”; `handoff_closeout` lists per-pack `scoped_verdicts` (`store.rs` ~L2827–L2834) but does not relate pack A to pack B.

Record as **future work** (external workbook protocol or new event kinds). This study does not specify paired experiments.

---

## 5. Build or not?

| Option | For | Against |
|--------|-----|---------|
| **Full six-state Director panel** | Reduces Prime duplicate work when checkers pre-write evidence; aligns UI with `ready-for-check` already in CLI (~L1890–L1964). | “Evidence prepared” and “joint pending” need new events or honest guess labels; TUI duplication vs JSON CLI; Matthew must authorize build. |
| **One line on existing display** | Low cost: e.g. append `ready_for_check.count_ready` / `count_waiting` or `next` from `next_actions` to `render_pack_summaries` (~L309–L323). Surfaces “assign” vs “submit” without new events. | Still hides unsubmitted evidence; Director overview may get long; does not solve joint comparisons. |
| **Build nothing** | Zero risk to gate semantics; Prime can run `ws packs ready-for-check --json` and `ws packs inspect --id` today. | labs-30 confusion repeats for TUI-only readers; evidence-on-disk gap remains. |

**Stronger case:** **minimal surfacing** (one line or a single “checking queue” snippet wired to existing `packs_ready_for_check` / `next_actions`), **not** a full six-state machine until `check.evidence_prepared` (or similar) exists for label 3 and joint work is scoped elsewhere.

**Weaker case for full build:** two of six states are not log-derivable; guessing risks looking like hidden approval.

---

## 6. Example Director view (made-up data)

```
[FICTITIOUS EXAMPLE — not a live book]

[matthew/Director] Checking queue (read-only; gate states unchanged)

Awaiting review (Returned, ready):     LAB-03, LAB-05   next: assign check or reject
Review in progress (Checking):       LAB-01           checker=claude-01  next: submit verdict
Evidence on disk only (not on log):  LAB-02, LAB-04   note: files under workers/.../evidence/ — not a verdict
Verdict on log, fail:                (none)
Verdict on log, pass (Checked):      LAB-06           next: Prime may accept
Joint comparison:                    not tracked by Workstation

Assignments (official state field):
  LAB-01  state=Checking  builder=grok-01  checker=claude-01  priority=high
  LAB-02  state=Returned  builder=grok-01  checker=claude-01  priority=high
  ...
```

---

## Recommendation (Prima)

**Recommend:** **Do not** add new gate events in this pass. **Do** expose existing rebuildable facts to Director/Prime: surface `packs ready-for-check` buckets and/or per-pack `next_actions` next to the TUI assignment list (`director.rs` ~L309–L334), with explicit non-approval disclaimers for any optional filesystem hint.

**Reason:** labs-30 pain is largely **Returned vs Checking vs Checked** visibility; that is already on the log and in CLI, but not in the Director overview. Substates “evidence prepared” and “joint comparison pending” are not honest without new facts or out-of-scope pairing design.

**Surprises**

- `projects status` JSON does **not** include `ready_for_check`; only `ws packs ready-for-check` and `handoff export`/`closeout` bundle richer check hints (`store.rs` ~L2788–L2789 vs `project_status` ~L339–L370).
- `packs_inspect` enriches `scope_status` from submitted assessments (`enrich_pack_check_scope` ~L4750–L4784) — useful for Prime CLI, unused in Director TUI assignment detail (~L63–L128 shows no checks block).

**Limitations**

- Study is code + tests on `work/cursor`; Worldcraft workbook layout for “joint comparison” files not inspected.
- Filesystem-based “evidence prepared” would be platform- and hygiene-sensitive; not endorsed as state without an event.

**Smallest useful next step (authorized build)**

- Wire **read-only** `ready_for_check` summary (counts + pack ids) into `render_overview` / assignment list, reusing `Store::packs_ready_for_check()` (~L1892). No new events, no state changes, document labels per §2.

---

*Model: Cursor (Builder B)*
# Practice: gate hardening (fire sale Dec 17)

**Branch:** `practice/fire-sale-2026-12-17-gate-hardening`  
**Base:** `work/cursor` @ `60c5991…` (+ journal kickoff)  
**Nature:** PROTOTYPE for Director review — not a Stage 0.5 pass. Feature pause still holds on `work/cursor`.

Fixes the Checker’s hostile findings from `docs/journal/fire-sale-2026-12-17/checker-hostile-pass20.md` (commit `affe728`).

## What this prototype does

| ID | Finding | Prototype behavior |
| --- | --- | --- |
| **F-01** | `packs list` vs `inspect` disagree after `events.jsonl` truncation | `Store::open` refuses when `meta.json` `next_event` is ahead of the log (truncated SoT). List and inspect both fail closed with the same class of error — no ghost success on list. |
| **F-03** | `gate rebuild` succeeds on truncated log and drops packs | Same completeness check runs before views are wiped; rebuild refuses; pack view files remain. |
| **F-04** | Malformed tail breaks rebuild until hand repair | **Decision: refuse loudly** (non-zero exit, clear “malformed / repair events.jsonl” message). Why: the log is the only SoT (WS-D6); skipping a bad tail would silently diverge. Exit stays in the existing error path (open/rebuild → exit 1). |
| **F-02** | Cross-worker `files_changed` surfaces as git mismatch | Prototype shows **recommended option (b)** below; full reorder (a) parked for Director. |

## Parked Director questions

### Q1 — F-02 check ordering / refusal text

1. **Question:** When `files_changed` names `workers/<other>/…`, should isolation refusal win over (or replace) a git-diff mismatch message?
2. **Why it matters:** Codex §4.10 / 10.17 automation and triage key on stable refusal text; a pure git mismatch obscures isolation mistakes.
3. **Options:**
   - **(a)** Reorder: run `refuse_cross_worker_paths` before `verify_return_git` (changes which message appears when both would fire).
   - **(b)** Keep git-check order; if git fails *and* claimed paths include a peer `workers/<other>/` path, emit the existing cross-worker refusal text instead.
   - **(c)** Document git-first as intentional; clients parse `claimed=`.
4. **Recommendation:** **(b)** — this prototype implements (b). Minimal semantic change, restores 10.17-visible wording without reordering the whole Did pipeline. Adopt (a) only if the Director wants isolation to short-circuit git entirely.

### Q2 — Forced rebuild after acknowledged truncation

1. **Question:** After an operator confirms the log is intentionally short, should `gate rebuild --force` be allowed to rebuild views from the short log?
2. **Why it matters:** Recovery today is “restore the log”; some disaster drills may want an explicit force path.
3. **Options:** (a) no force — restore-only; (b) `--force` with a logged warning event; (c) separate `gate accept-truncated` Director command.
4. **Recommendation:** **(a)** for Stage 0.5 — keep fail-closed; force is a later ruling.

## Tests

`tests/practice_gate_hardening.rs`:

- `f01_truncated_log_list_and_inspect_agree_fail_closed`
- `f03_rebuild_refuses_truncated_log`
- `f04_malformed_tail_refuses_rebuild_loudly`
- `f02_cross_worker_files_changed_message_not_only_git_mismatch`

## Not in scope

Landlock, new Codex rows, merging into `work/cursor` / `prima/build`, PR creation.

Model: Cursor (sub-prime)

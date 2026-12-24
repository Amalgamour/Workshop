# Predictions — Interrupted Assignment Recovery (WS03 follow-on)

**Author:** Cursor (Sub-prime)  
**Date:** 2026-12-23  
**Pinned binary source:** `Amalgamour/Workshop` `work/cursor` @ `fc3f249568558e8c403736544aa63f9ba15bf794`  
**Design citation (draft):** combined Workstation Core Design v3.2 @ `16f7bca43931debfb988179839654943e3b90bbb` (`jobs/2026-12-23-ws-combine/`) — draft; official cores remain on `prima/build`.  
**Rule:** This file is frozen after first push. Wrong predictions stay as results.

Basis for these predictions: Stage 0.5 gate treats `.ws/gate/events.jsonl` as sole official record (WS-D6); pack/worker JSON views rebuild from the log; several mutating commands already return exit 6 (`AlreadyDone`) on identical retry; return submit has an idempotency key; open/rebuild refuse truncated or sequence-broken logs (gate-hardening). Process death mid-write and unsynced power loss are different failure modes.

---

## Point 1 — After the assignment is pulled

**Expect:** Pack state `Issued` → worker has pulled → builder `Running`/`Assigned` with PACK/RETURN under `workers/<builder>/assignment/<id>/`. Disk holds assignment tree + evidence dirs scoped by revision/hash. No return event yet.

**Fresh worker / retry:** A newly arriving builder for the same pack who pulls again should get the same pack content (Pass 20 tip preserve / pull identity). Gate verify should pass if views match the log. Re-running `packs pull` as the same builder is likely AlreadyDone or a clean re-materialize of the assignment folder — not a new pack.issue event.

**Why:** Pull records a gate event and materializes working copies; working copies are not a second SoT. Duplicate pull should not invent a second issue.

**Risk:** Orphan assignment files if views were wiped without rebuild; new worker might see empty views until `gate rebuild`.

---

## Point 2 — During implementation

**Expect:** Dirty files under the worker tree and/or book repo working tree; pack still not Returned; no return.submit event. Git may show unstaged or staged-but-uncommitted changes depending on how far the builder got.

**Fresh worker / retry:** Gate still tells the builder the pack is assigned / pullable. Uncommitted work is invisible to the gate. A fresh model with only the worker folder may see partial files and either continue or rewrite them. Gate verify/rebuild unaffected by dirty trees.

**Why:** The gate records process/assignment state, not file contents until return collects evidence and (for Did) git-checks commits.

**Risk:** Highest human-visible confusion: partial code with no gate signal that work started. Evidence of “how far” lives only on disk.

---

## Point 3 — After files are written but before commit

**Expect:** Same as (2) plus complete-looking source files; no `returning_commit` on any return; `git status` dirty. No return.submit.

**Fresh worker / retry:** Same as (2). Re-running gate commands does not create duplicates. A fresh worker may re-implement overlapping files (duplicate *work*, not duplicate gate events).

**Why:** Without a commit, Did return cannot pass git-check; disposition Blocked/Need might submit without commits, but a typical Did path will refuse until commits exist.

**Risk:** Lost labor if temp disk is wiped; no gate receipt that implementation finished.

---

## Point 4 — After commit but before the return is submitted

**Expect:** Commit(s) exist in the book/repo git history; RETURN.json tip may still be the blank form from pull; no return.submit in events.jsonl; pack state still post-pull (not Returned).

**Fresh worker / retry:** Gate still shows pack not returned. Fresh worker can discover the commit via git log / files_changed against starting_revision. Submitting the return once should succeed; a second identical submit should be AlreadyDone (exit 6) via return idempotency key — measured in Phase 1.

**Why:** Commits are durable in git; the missing piece is the gate return event binding disposition + hashes.

**Risk:** Orphan commits not linked to any return if the worker never submits; another worker might submit a different narrative over the same tree.

---

## Point 5 — During return submission

**Expect (SIGKILL mid-write):** Three subcases:

1. **Kill before events.jsonl append completes:** No return.submit line (or a truncated last line). Views may be stale vs log. Open/rebuild should refuse truncated/malformed tails (fail-closed). Pack stays pre-Returned.

2. **Kill after append succeeds but before views flush:** Log has return.submit; views may lag. `gate rebuild` should restore Returned + checks empty. Retry submit → AlreadyDone / no duplicate event.

3. **Kill during evidence copy / side files:** Partial evidence under scoped evidence dirs; event may or may not exist depending on order of operations. If event exists, evidence digests on the event may not match disk; if event missing, leftover evidence is orphaned but assignment remains.

**Separate cases (not SIGKILL):** Cut-off last line in events.jsonl; leftover `.tmp` / lock files — expect rebuild/open refuse or ignore locks, respectively.

**Why:** Append-only log + fail-closed open is designed for this class; SIGKILL cannot prove fsync power loss.

**Limitation:** Landing SIGKILL inside the exact write syscall window may fail on a fast machine; if so, record as not run / approximate.

---

## Point 6 — During checker review

**Expect:** Pack in `Checking` after checks.assign; checker has assignment; no check.submit yet (or incomplete). Builder already Returned.

**Fresh worker / retry:** Ready-for-check / handoff next_actions should still say the named checker should submit. Re-assign may be AlreadyDone or no-op. Fresh checker with only worker folder sees Checking state via inspect if they can run ws against the book. Submitting once succeeds; second submit AlreadyDone once Checked.

**Why:** Check assign and submit are logged events; review *judgment* mid-flight has no durable partial check object beyond local notes.

**Risk:** Local checker notes / claims-file drafts lost; not gate SoT.

---

## Point 7 — After the check is submitted but before closeout

**Expect:** Pack `Checked` (or Returned if fail); check.submit in log with scope_status if claims-file used; project may not yet have accept/close-evidence/integrate. Closeout (`handoff closeout`) is read-only — interruption during closeout should not mutate SoT.

**If “closeout” means accept / close-evidence / integrate mid-flight:** Same append atomicity story as (5). Research packs refuse integrate; evidence-only close must not move code baseline.

**Fresh worker / retry:** Handoff next_actions should tell Prime to accept (or close-evidence for research). Re-submit check → AlreadyDone. Accept once; retry AlreadyDone. Rebuild preserves Checked + check body.

**Why:** Check submit is already committed to the log; closeout packaging is derived.

---

## Cross-cutting predictions

| Topic | Prediction |
| --- | --- |
| Duplicate returns | Blocked by return idempotency (exit 6) when body/key matches |
| Duplicate checks | Blocked by AlreadyDone once Checked / failed-check stands rules |
| Truncated events.jsonl | open/rebuild refuse; views not silently trusted |
| Leftover temp/lock | Should not count as SoT; rebuild ignores |
| Power-loss vs SIGKILL | SIGKILL ≠ unsynced disk cut; separate truncation test required |
| Fresh model (Phase 2) | Without being told it is recovery, success depends on PACK/RETURN/git clues in the worker folder; expect more rework at points 2–3 than 4–7 |
| OS | This experiment runs on Linux; Worldcraft production context is Windows — path and process-kill semantics differ |

---

## What would falsify these predictions

- A second `return.submit` event with the same content after a clean retry.
- Rebuild succeeding on a truncated last JSONL line.
- Integrate succeeding on a research pack after interrupt/retry.
- Fresh worker inventing a second pack id or wiping prior evidence digests recorded on an earlier successful return.

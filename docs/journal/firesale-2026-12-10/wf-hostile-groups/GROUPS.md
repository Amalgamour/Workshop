# wf hostile findings — overnight grouping

Date: 10 Dec 2026. Checker branch: `firesale/wf-hostile-groups-2026-12-10`.

Sources read (report only; no `wf` or `src` edits):

| Branch | Ref / path | Role |
|---|---|---|
| `firesale/wf-hostile-2026-12-10` | `60a3c942` — `docs/journal/firesale-2026-12-10/wf-hostile/REPORT.md` | Primary findings |
| `firesale/wf-map-check-2026-12-10` | `CHECK.md` | Static map check; overlap with hostile |
| `firesale/newcomer-walkthrough-2026-12-10` | `WALKTHROUGH.md` | HOWTO happy path and newcomer stuck points |
| `cursor/wf-work-session-2026-12-09` | `180d292a` | Not opened; hostile report was sufficient |

Director framing (Matthew, 2026-12-09): finish **one complete working Stage 1 loop** first; do not overwork enforcement or hardening tonight. This document groups only. It does **not** recommend `wf` changes, does not promote known-later work (Prime-only close proof, guards, refusal tests), and does not treat hardening items as tonight's queue.

Stage 1 loop baseline from hostile: Linux HOWTO path (build → work → check → signoff → close) completed twice with exit 0 on page `10.10.10.9091`.

---

## 1. Loop blockers (Stage 1 loop cannot honestly finish)

These break the framing loop, strand a pass, or let a “passing” check lie about the returned commit.

| Short name | Later confirmed? | What happens |
|---|---|---|
| **Job file `../` or absolute path** | No (hostile-only; map-check lists as hostile-only) | `wf work` writes outside `game/` and files the return; `wf check` then fails on the commit, with bytes already escaped the kit. |
| **`file-exists` reads outside the tree** | No (hostile-only) | A check like `file-exists:…/etc/passwd` records ok in work and `wf check` prints pass while proving nothing about the returned commit. |
| **`may touch: docs/../../` in grant** | Map-check: static overlap with build grant checks; hostile runtime not re-run there | Pack is issued; file list walks out of repo and can aim jobs at paths outside the intended grant. |
| **Absolute repo folder at build** | Map-check: same static overlap | Pack `repo:` points at another git tree; later work runs there instead of the kit `game` folder. |
| **Corrupt session JSON strands claim** | No (hostile-only) | After corrupting the saved session, `yes`/`no` on resume leave the claim open and `wf work` cannot finish the pass. |
| **Bad repo `..` leaves stuck draft** | No (hostile-only) | Invalid repo answer still seals draft `05.01`; next `wf build` refuses because pass stays `draft` (HOWTO has no recovery step). |

**Count: 6**

---

## 2. Annoying (loop can still finish on the practice path)

The written HOWTO loop succeeded; these are wrong, misleading, or painful but do not stop a careful run with normal packs and identities.

| Short name | Later confirmed? | What happens |
|---|---|---|
| **Builder check not ASCII case-folded** | Walkthrough: same-case `Matthew` refused; lowercase `matthew` not tried | Claimant checks as `matthew` after claiming as `Matthew` and gets `check: pass`. |
| **Blank worker name accepted** | Map-check: extends map note that typed name is what the log stores | Empty or space-only name files a return with an empty log actor. |
| **`wf show --full` prints raw ESC** | No (hostile-only) | Control bytes in typed words can alter a terminal when viewing the full job body. |
| **`wf check` exit 0 on fail verdict** | No (hostile-only) | Scripts see exit 0 even when output says `check …: fail` (fail is still logged). |
| **Git identity / empty `GIT_AUTHOR_*`** | Walkthrough: happy path used normal identity; push path not exercised | Unset identity can still file returns; empty env vars block commits; merge on push fails and reads as “does not merge cleanly”. |
| **Symlink at doc path followed** | No (hostile-only) | Words write through a symlink outside the repo; commit keeps the symlink node while `file-exists` can still pass. |
| **`kill -9` leaves page lock** | Walkthrough: killing the window leaves `.wf-lock` and the same manual-remove message | Dead process leaves lock file; next `wf work` waits then refuses until the lock file is deleted by hand. |

**Count: 7**

---

## 3. Later hardening (not tonight; do not queue fixes here)

Matthew asked to defer enforcement and hardening. Hostile report explicitly parked these; do not fold Prime-only close proof, guards, or refusal tests into this group.

| Short name | Later confirmed? | What happens |
|---|---|---|
| **Pack check runs arbitrary shell** | No (hostile repro only; question 4 default: keep shell for now) | Non–`file-exists` checks run via `sh -c` and can touch files outside the repo during `wf work`. |
| **No cap on interview answer size** | Map-check: related dead field `WorkItem.size` unused; hostile notes 200k chars accepted | Huge answers swell the page log without crashing; a cap can wait. |

**Count: 2**

---

## Director questions (parked)

Not grouped as findings. Resolve before building locks; suggested defaults are from the hostile report only.

### Question 1 — Builder check case

**Question.** Should `Matthew` and `matthew` count as the same person on the builder check?

**Why it matters.** Exact string compare lets one case variant pass as a different checker while blocking the exact claimant string.

**Options.** Fold ASCII case; keep exact text; fold case only on the builder check.

**Suggested default.** Fold ASCII case on the builder check only; do not build until Director says so.

### Question 2 — Prime signoff after self-claim

**Question.** May Prime sign off a pass Prime also claimed, after a different person has checked it?

**Why it matters.** Loop succeeded with worker `pri` and checker `chk`; signoff/close as `pri` worked while axiom 9 is satisfied by the other checker.

**Options.** Allow as now; refuse signoff when signer is claimant; refuse only passed signoff in that case.

**Suggested default.** Leave it; say if signer must be a third person.

### Question 3 — D04 vs typed doc words

**Question.** Does ruling D04 (printable ASCII plus newline) apply to words a worker types into a doc?

**Why it matters.** Tool accepts `café` and `文档`; page log is not the book file D04 targeted.

**Options.** Refuse non-ASCII in typed words; allow in docs with escaping on views; leave current table.

**Suggested default.** Leave current table for this build; confirm before any refusal.

### Question 4 — Shell pack checks

**Question.** Should a pack check be allowed to run any shell command?

**Why it matters.** Today checks use `sh -c`; a bad pack can run `touch` outside the repo during work.

**Options.** Keep shell; allow only `file-exists` plus a named list; jail command to returned tree.

**Suggested default.** Keep shell for now; record risk; no lock in this pass.

---

## Explicitly not tonight

- Prime-only close proof  
- Guards and enforcement locks  
- Refusal / hostile test suite as merge gate (`tests/firesale_hostile.rs` remains ignored on purpose)  
- Any edit to `wf` source or the hostile `REPORT.md`

---

## Summary counts

| Group | Count |
|---|---|
| 1 — Loop blockers | **6** |
| 2 — Annoying | **7** |
| 3 — Later hardening | **2** |
| Director questions (parked) | **4** |

Model: Cursor (checker)
# Stage 4 crash-test stand-in results

Fire sale checker pass, 2026-12-10. Prima / Cursor checker for Matthew.

- **Research base:** `firesale/storage-research-2026-12-10` @ `ba2e84af`
- **This branch:** `firesale/storage-crash-tests-2026-12-10`
- **Plan:** `../storage-research/04-crash-test-plan.md` (S0–S20, written not built)
- **Harness:** `standin_harness.py` (copies under `work/` only; never touches seated `books/`)

## Environment recorded

| Field | Value |
|-------|--------|
| OS | Linux 6.18.67+ (agent VM) |
| File system | ext4 |
| VM disk cache | Not used |
| Flush call | None — no Stage 4 five-step writer in repo |
| Example desk/page | `90.50.10` / `90.50.10.3012` |
| Delivery id | `d-7f2a` (NEW write in plan) |

Stand-in method (from the plan’s “cheaper stand-in”): truncate, mid-line cut, hand edit, and copy-tree on **disposable** small-file layouts. This is not a host VM power cut and does not clear claim `9`.

Classifier: proposed **boot table** from `../storage-research/05-commit-record.md` (research default A for torn tails). Not seated compute.

## Summary counts

| | Count |
|---|------|
| Scenarios **ran** | 16 |
| **Skipped** (no tool / not buildable here) | 5 |
| **Matched** research pass rules (stand-in) | 16 |
| **Mismatched** | 0 |

Skipped: S13, S14, S15 (partial disk only), S17, S18 (partial).

## Research holes (evidence touch)

1. **Torn / missing piece past the book line** — Boot table row 3: unfinished, set aside, no halt. Recovery core drawing still lacks a third sentence (REPORT Q1). S4, S5 exercised; classifier treats tail as unbooked (OLD live).

2. **In-place face-04 / face-00 replace** — S6 and S19 on copies: committed head can **halt** (damage) or lose rebuild bytes when the only live file is overwritten (REPORT Q2). Aligns with LMDB warning in research; contradicts ambiguous “update current-view” wording.

## Seated-repo analog (today’s `.book` compute, not Stage 4 small files)

| Check | Result | Relevance |
|-------|--------|-----------|
| `cargo test -p trial-compute held_cut_at_every_byte_of_the_last_proposal` | pass | Cut mid-line on **jsonl book**; whole proposal or nothing — rehearsal only; not fsync order |
| `cargo test -p seqaddr-core format_3_1_crash_safe_append_repairs_partial_line` | pass | `repair_tail` drops torn **last line** on seated log format |
| `SEQ-PROTO-RESULTS.md` (external throwaway) | cited in research | kill -9 ≠ power cut; band-before-book false alarm noted |

No Stage 4 boot, journal (K1), K4/K5 gate, or VM harness exists in this repo.

## Per-scenario log

### S0 — Clean commit, no cut

- **Ran:** yes
- **Action:** Full five-step through book line on copy; no cut.
- **Observed:** `face-04` = NEW; no halt.
- **Research:** Committed write visible; retry must not double-book (retry not executed — no writer).
- **Match:** yes

### S1 — Cut during step 0

- **Ran:** yes
- **Action:** Lock only; no new bytes.
- **Observed:** `face-04` = OLD.
- **Match:** yes

### S2 — Cut during step 1, before flush

- **Ran:** yes
- **Action:** Truncated new piece file to 2 bytes.
- **Observed:** OLD live; orphan piece on disk, not booked.
- **Match:** yes

### S3 — Cut after step 1 flush, before step 2

- **Ran:** yes
- **Action:** New piece present; 09 line for NEW removed (stand-in for piece without log).
- **Observed:** OLD live.
- **Match:** yes

### S4 — Cut after step 2, before book line (Lab A)

- **Ran:** yes
- **Action:** 09 line for `d-7f2a` present; no new book line.
- **Observed:** OLD live; tail noted for set-aside; no halt.
- **Match:** yes — K9 roll-back shape

### S5 — Torn 09 line

- **Ran:** yes
- **Action:** Cut `face-09.log` mid-last-line.
- **Observed:** OLD live; torn tail flagged; no halt.
- **Match:** yes

### S6 — Cut during step 3 (face-04 view)

- **Ran:** yes
- **Action:** In-place torn `face-04`; removed old piece file.
- **Observed:** Halt — damage under committed head; documents in-place hole.
- **Match:** yes — proves Q2 risk when only copy overwritten

### S7 — Cut during step 4a (signpost)

- **Ran:** yes
- **Action:** Page signpost after last book line; no book line.
- **Observed:** OLD live; signpost tail dropped.
- **Match:** yes

### S8 — Cut after book line, before reply

- **Ran:** yes
- **Action:** Book line durable on copy; no “booked” reply simulated.
- **Observed:** NEW live from book head.
- **Match:** yes — K4 idempotency needs seated compute (not run)

### S9 — Cut after reply / ordering

- **Ran:** yes
- **Action:** S9a: view NEW before book line. S9b: book line before reply.
- **Observed:** S9a OLD live with NEW on disk; S9b NEW live.
- **Match:** yes — failing case if caller told “booked” before book fsync

### S10 — Damage inside head

- **Ran:** yes
- **Action:** Flipped one byte in committed piece under book head.
- **Observed:** Halt; no silent rebuild.
- **Match:** yes

### S11 — Copied page folder

- **Ran:** yes
- **Action:** Copied `3012/` → `3098/` on copy.
- **Observed:** Original 3012 still OLD; chain-seed enforcement is proposal (fix 4 in SEQ-PROTO).
- **Match:** yes for “3012 unchanged”; copy acceptance is a **known gap** named in research

### S12 — All signposts missing

- **Ran:** yes
- **Action:** Deleted `signposts.log`; 09 logs remain.
- **Observed:** Halt and ask.
- **Match:** yes

### S13 — Second cut during recovery

- **Skipped:** No recovery mover or boot loop in repo.

### S14 — Read and write during check

- **Skipped:** K5 / concurrent check not built; `crates/compute` loads whole `.book` at boot.

### S15 — Outside writer

- **Skipped (partial):** Appended outside line to `face-09.log` on copy only. No running Stage 4 compute to refuse or boot to observe.

### S16 — Hand edit of face-04

- **Ran:** yes
- **Action:** `face-04` → HAND while down.
- **Observed:** Live read OLD; HAND treated as draft (SEQ-FILE-PLAN).
- **Match:** yes

### S17 — Directory entry missing

- **Skipped:** Needs VM/cache control; ext4 may flush dentry with file data.

### S18 — Journal lie

- **Skipped (partial):** Planted `journal.log` “booked” without book line. No K1 journal boot — classifier ignores journal; cannot test raise.

### S19 — Face 00 open-field crash

- **Ran:** yes
- **Action:** In-place replace `face-00.seq` mid-change.
- **Observed:** Halt on copy (committed identity damaged).
- **Match:** yes — same class as in-place replace hole

### S20 — Random loop

- **Ran:** yes (20 cuts, not 100 VM cuts)
- **Action:** Random truncation of signposts / 09 / face-04 after full commit on 20 copies.
- **Observed:** No spurious halt on torn tails alone in these runs.
- **Match:** yes for stand-in subset; **not** claim `9` proof

## How to reproduce

```bash
python3 docs/journal/firesale-2026-12-10/storage-crash-tests/standin_harness.py
# writes results.json and ephemeral work/ copies
```

## What this pass did not do

- No VM host kill, no fsync/rename fence, no change to `wf`, seated pages, or core HTML.
- No storage engine, lock, or enforcement seated.
- Does not merge to `main`.
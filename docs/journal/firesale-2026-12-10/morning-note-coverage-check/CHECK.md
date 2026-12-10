# Checker — morning note coverage (`NOTE.md`)

**For:** Prima (not Matthew).  
**Checker:** Cursor (checker).  
**Branch:** `firesale/morning-note-coverage-check-2026-12-10`.  
**Checked artifact:** `docs/journal/firesale-2026-12-10/morning-note-coverage/NOTE.md` on `firesale/morning-note-coverage-2026-12-10` @ `190860a37ff59e370b3377f90663d68dd746683b`.  
**Compared draft:** `docs/journal/firesale-2026-12-10/morning-report-combined-research/DRAFT.md` on `firesale/morning-report-combined-research-2026-12-10` @ `fdf1179203c777eaacd202f5c819a29c6c8bddc4`.  
**Trial work only.** No edit to NOTE or DRAFT; no merge, seat, or pull request.

---

## Recommendation table (independent read)

| Branch | Agree with NOTE morning-report action? |
|--------|----------------------------------------|
| `firesale/index-2026-12-10` | **Yes** — do not add branch name; draft already names `firesale/index-refresh-2026-12-10` and `firesale/index-refresh-2-2026-12-10` under **Index passes**. |
| `firesale/morning-reading-2026-12-10` | **Yes** — do not mention; do not use as Matthew’s reading path. |
| `firesale/parked-questions-2026-12-10` | **Yes** — do not mention in delivered morning report. |
| `firesale/stale-lock-wording-2026-12-10` | **Yes** — cite `firesale/stale-stage2-wording-2026-12-10` with **39** hits only; draft line matches (`DRAFT.md` Stage 2 section). |
| `firesale/stale-lock-proposals-2026-12-10` | **Yes** — do not mention; proposals stay staff follow-on. |

Cross-checks in NOTE (index refreshes named, stale **39** not **38**, parked/morning-reading out of report) match draft and branch files at the pins NOTE cites.

---

## Suspected slip 1 — index refresh head counts

**NOTE claim (quote):**

> Refresh indexes **46** then later **135** heads and explicitly deltas against this tip.

(`NOTE.md` recommendations table row for `firesale/index-2026-12-10`.)

**`index-refresh/INDEX.md` on `firesale/index-refresh-2026-12-10` (origin tip):**

> **Remote `firesale/*` heads indexed:** **46** (`git ls-remote origin 'refs/heads/firesale/*'`, fetched 2026-12-10 UTC).

**`index-refresh-2/INDEX.md` on `firesale/index-refresh-2-2026-12-10` (origin tip):**

> **Remote `firesale/*` heads on origin:** **64** (`git ls-remote origin 'refs/heads/firesale/*'`, fetched 2026-12-10 UTC).

Also on the same file:

> - **Earlier refresh inventory:** 46 branches; **on origin now:** 64.

**135** is the **morning-coverage** remote branch total (`COVERAGE.md` on parent `firesale/morning-coverage-2026-12-10`: “Remote `firesale/*` branch count: **135**”), not the head count in `index-refresh-2/INDEX.md`.

**Assessment:** First refresh **46** matches INDEX; “later **135**” does **not** match index-refresh-2 (**64**). NOTE conflates the coverage census with the second refresh index.

**Changes morning-report recommendation?** **No.** Matthew still should not get `firesale/index-2026-12-10`; index refresh branches stay named in draft. Count slip is NOTE orientation only.

---

## Suspected slip 2 — Stage 2 plan Q1–Q11 in draft

**NOTE claim (quote):**

> The draft already surfaces **Stage 2 plan Q1–Q11** via the plan and check sections.

(`NOTE.md` recommendations table row for `firesale/parked-questions-2026-12-10`.)

**`DRAFT.md` @ `fdf117920` (plan-related excerpt):**

> Trial plan material holds defaulted four-part questions; **defaults are not rulings.** Plan checker `firesale/stage2-plan-check-2026-12-10` @ `ea21577a54028fa050ddd20668e20344ac709905` validated structure locally.

**Search:** No lines matching `Q1`–`Q11` as plan question labels anywhere in `DRAFT.md` at that commit. The draft summarizes the queued plan and checker; it does **not** list Q1–Q11. Those ids appear in `parked-questions/PARKED.md` on `firesale/parked-questions-2026-12-10` @ `2b235892…` (e.g. **Q1**, **Q10**, **Q11** rows sourced from `stage2-plan/PLAN.md`).

**Assessment:** NOTE overstates draft coverage: rationale text is wrong; action column (“do not mention” parked-questions) still fits.

**Changes morning-report recommendation?** **No.** Full parked collector (82 records) remains unsuitable for morning narrative whether or not Q1–Q11 are spelled out in draft.

---

## Verdict

**Fail** — NOTE contains two factual slips in supporting prose (46/**135** vs 46/**64**; “surfaces Q1–Q11” vs no such list in draft).

**Morning-report edits:** **Pass** — all five branch actions in NOTE still hold; neither slip changes what Prima should do for finished copy.

## Gaps

1. NOTE index row: replace mental model “46 then 135” with “46 then **64**” from `index-refresh-2/INDEX.md`; keep **135** only as COVERAGE census, not refresh-2.
2. NOTE parked row: do not claim Q1–Q11 appear in draft; claim is “plan/check sections give Matthew enough without the parked collector” (draft has plan summary + checker pass, not enumerated Q1–Q11).

---

*Model: Cursor (checker)*
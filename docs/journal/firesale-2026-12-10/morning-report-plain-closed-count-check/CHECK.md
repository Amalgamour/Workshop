# Morning report plain closed-pass-count draft input — checker pass

**Checker:** Cursor (checker)  
**Draft under review:** `docs/journal/firesale-2026-12-10/morning-report-plain-closed-count/DRAFT.md`  
**Draft branch:** `firesale/morning-report-plain-closed-count-2026-12-10`  
**Checker branch:** `firesale/morning-report-plain-closed-count-check-2026-12-10`  
**Draft branch tip at review:** `d58ebb259694cc6557180a68faa8b22173e8e4c7` (matches expected tip)  
**Checker created from:** same commit as draft tip  
**Parent draft compared:** `docs/journal/firesale-2026-12-10/morning-report-plain-latest-pass-holder/DRAFT.md` on `firesale/morning-report-plain-latest-pass-holder-2026-12-10` @ `28b2ec09cfd26cb6d47db74c6652a560a6a16a6c`

## Verdict: **PASS**

No blocking gaps. Content comparison (not branch diff stats) shows only the allowed deltas.

---

## 1. Allowed deltas vs parent latest-pass-holder draft

Compared closed-count `DRAFT.md` to latest-pass-holder `DRAFT.md` @ `28b2ec09` with `git diff` on file contents.

| Delta | Result | Location |
|-------|--------|----------|
| Header **Branch** line | OK | draft lines 5–6 |
| Header **Source input** line (latest-pass-holder draft @ `28b2ec09`) | OK | draft lines 5–6 |
| One new section **`## Later results — live board pages by closed pass count (trial)`** | OK | draft lines 706–736 |
| Insertion immediately after latest-pass-holder section closing **`Trial only.`** | OK | latest-pass-holder **Trial only** retained draft lines 704–705; new section follows at 706 |
| All other body text identical to parent | OK | unified diff: no hunks besides header and single insertion before `---` |

---

## 2. Section placement and latest-pass-holder **Trial only**

| Check | Result | Lines |
|-------|--------|-------|
| New section title matches required wording | OK | 706 |
| Sits immediately after **Pages by latest pass holder** section **Trial only.** block | OK | 704–706 |
| Latest-pass-holder section still ends with **Trial only.** Not seated. Not merged. | OK | 704–705 |

---

## 3. Trial citations (closed-pass-count section)

| Role | Required | Found |
|------|----------|-------|
| Trial | `firesale/live-board-closed-count-2026-12-10` @ `15d09588bc95b0fc8d0a0f83ef3340f1f90108ff` | OK lines 708, 732 |
| Parent | `firesale/live-board-latest-pass-holder-2026-12-10` @ `a845bea019362324723b17f30c753c7dd619dc2e` | OK line 708 |
| Checker | `firesale/live-board-closed-count-check-2026-12-10` @ `bbc7345a572e4e26335b3dcf4a0b254d2de7d258` | OK line 730 |

---

## 4. Fixture groups (16-page, unreadable 0)

Cross-checked draft bullets (lines 716–720) against trial `NOTE.md` @ `15d09588` and live-board checker `CHECK.md` @ `bbc7345a`.

| Closed passes | Expected pages | Draft |
|---------------|----------------|-------|
| 0 | 0001, 0403, 0426 (3) | OK |
| 1 | 0407, 0408, 0415, 0416, 0424, 0704 (6) | OK |
| 2 | 0404, 0419, 0423, 0703, 0705 (5) | OK |
| 3 | 0702 (1) | OK |
| 4 | 0701 (1) | OK |
| Unreadable | 0 | OK line 714 |
| Total readable pages | 16 | OK (3+6+5+1+1) |

---

## 5. Closed pass count ≠ step or total pass count; withdrawn ≠ closed

| Check | Result | Lines |
|-------|--------|-------|
| **Closed pass count** **not** the **step** and **not** total **pass count** | OK | 712 |
| **Withdrawn** passes **not** closed passes | OK | 712 |
| **0424:** 3 passes, 1 closed (withdrawn + return) | OK | 722 |
| **0001** and **0403:** 1 pass each, 0 closed | OK | 724 |

---

## 6. Forbidden wording (full draft)

| Check | Result |
|-------|--------|
| Does **not** add a parked-question **list** | OK — no parked-question list |
| NIGHT-INDEX **unpark summary row** index metadata only (pre-existing) | OK — line 36, inherited from parent; not a new failure |
| Does **not** say later work waits for Matthew to unpark | OK — no match |
| Does **not** say Matthew **owes** Stage 1 verification | OK — standing text uses “you still need” / “when you choose”, not owes |

---

## 7. Stage framing (new section and draft)

| Check | Result | Lines |
|-------|--------|-------|
| Stage 2 = **Workshop Manager** and **four approved goals** | OK | 734 |
| **Lock the door** = **later unnamed stage**; not Stage 2 | OK | 734 |
| **Secured sign-in** = **later work**, not Stage 2 | OK | 734 |

---

*Model: Cursor (checker)*
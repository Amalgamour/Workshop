# Morning catches — firesale 2026-12-10

**Checker:** Cursor (checker), report for Prima only.  
**Branch:** `firesale/morning-catches-2026-12-10` (from `firesale/index-refresh-2026-12-10` @ `9732a7d5aa8074a04587597dd2dbd16d9a01c2dd`).  
**Purpose:** Mistakes and stale claims found in overnight trial reports. Not a question list for Matthew.

## Settled framing (use in the morning report)

- **Stage 2** is the **Workshop Manager** with **four goals** (Matthew, 2026-12-09).
- **Lock the door** is a **later unnamed stage**, not Stage 2.
- **Matthew is never a gear.** His touchpoints are **new rulings** and **Stage 1 go / hold / redo**; he still **verifies Stage 1 himself**.

## Pass cycle (settled vocabulary)

Display chain: **draft → packed → ready → open → return → review → closed**. Stored tail stays **`pack`** after issue until claim; **ready** means issued and unclaimed.

---

## Catches

### 1. Doc audit edited Gemini-pack v17 copy (not canonical design)

| | |
|---|---|
| **Branch** | `firesale/doc-audit-2026-12-10` |
| **File** | `docs/review/gemini-pack-2026-12-01/02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` |
| **Wrong** | Two **lineage** links on line 9 were repointed to `docs/design/` v4 paths. |
| **True** | Canonical `docs/design/` v17 was **not** changed. **Do not merge** `doc-audit`; **do not carry** this v17-pack edit forward. |

Also noted in `firesale/index-2026-12-10`, `firesale/index-refresh-2026-12-10`, `firesale/night-summary-2026-12-10`.

### 2. Stage 1 checklist reverses job 1 prompt order

| | |
|---|---|
| **Branch** | `firesale/stage1-checklist-2026-12-10` |
| **File** | `docs/journal/firesale-2026-12-10/stage1-checklist/CHECKLIST.md` §5 |
| **Wrong** | Prose/table order implies **type words first**, then **Why does this job exist?** |
| **True** | Live `wf work` asks **why first**, then **Type your words…** (see `firesale/stage1-snags-2026-12-10` `stage1-snags/COMPARE.md` and newcomer transcripts). |

### 3. Morning reading called Stage 2 overview “seated”

| | |
|---|---|
| **Branch** | `firesale/morning-reading-2026-12-10` |
| **File** | `docs/journal/firesale-2026-12-10/morning-reading/READING.md` §1 |
| **Wrong** | One sentence calls the overview HTML the **“seated design frame”** for Stage 2. |
| **True** | The same section labels the **core list and HTML pages as proposal, not seated**. Treat the seated line as a **wording slip**; Stage 2 overview material on the cores branch is **not seated law**. |

### 4. WM board spike report names the wrong branch tip

| | |
|---|---|
| **Branch** | `firesale/wm-board-spike-2026-12-10` |
| **File** | `docs/journal/firesale-2026-12-10/wm-board-spike/REPORT.md` |
| **Wrong** | Table lists branch tip **`ddbcd91c`**. |
| **True** | Spike branch tip is **`f1a70ad969c9a7c1f9a684422a7401d1dc723a28`** (`firesale/wm-board-review-2026-12-10` `wm-board-review/REVIEW.md`). Board+fixture commit **`66c86d43`** in the report is still right. |

### 5. Hostile grouping called six edge cases “loop blockers”

| | |
|---|---|
| **Branch** | `firesale/wf-hostile-groups-2026-12-10` |
| **File** | `docs/journal/firesale-2026-12-10/wf-hostile-groups/GROUPS.md` §1 |
| **Wrong** | **Six** hostile-only items (bad paths, bad pack grants, corrupt session, bad repo `..`, etc.) sit under **“Loop blockers (Stage 1 loop cannot honestly finish)”**. |
| **True** | The **written HOWTO loop** (build → work → check → signoff → close) **completed twice** on the practice page (`firesale/wf-hostile-2026-12-10`). Those six belong with **hostile edge cases / later hardening**, not as blockers on the normal practice path. |

### 6. Book vs page-kinds compare left pass cycle “still open”

| | |
|---|---|
| **Branch** | `firesale/book-page-kinds-compare-2026-12-10` |
| **File** | `docs/journal/firesale-2026-12-10/book-page-kinds-compare/COMPARE.md` (§D1 / D5) |
| **Wrong** | Treats **pass cycle display** as a **Director decision still open** between walk-through and catalog. |
| **True** | Pass cycle is **settled** for reports: **draft → packed → ready → open → return → review → closed** (`firesale/wf-board-fields-check-2026-12-10`, checker brief). Compare still useful for **wording drift** between proposals, not for reopening the chain. |

### 7. Parked-questions file is not Matthew’s queue

| | |
|---|---|
| **Branch** | `firesale/parked-questions-2026-12-10` |
| **File** | `docs/journal/firesale-2026-12-10/parked-questions/PARKED.md` |
| **Wrong** | Summary counts **64** questions **“still parked for Matthew”** (70 unique minus settled/deferred). |
| **True** | File is a **collector index** for orientation; many duplicate **already-settled** topics. **Do not hand this list to Matthew** as tonight’s questions. Use standing rulings and open plan items Prima selects. |

### 8. Stage 2 walk step table omits **draft**

| | |
|---|---|
| **Branch** | `firesale/stage2-walk-2026-12-10` |
| **File** | `docs/journal/firesale-2026-12-10/stage2-walk/WALK.md` (“Step words you should see”) |
| **Wrong** | Step column vocabulary lists **packed, ready, open, return, …** but not **draft**. |
| **True** | Settled pass cycle **starts at draft**; wf and spike can show **draft** on a row (`firesale/stage2-walk-check-2026-12-10`). Omission is a **walk doc gap**, not missing spike behavior. |

### 9. Board fields map vs spike on “open” sign-in table

| | |
|---|---|
| **Branch** | `firesale/wf-board-fields-2026-12-10` |
| **File** | `docs/journal/firesale-2026-12-10/wf-board-fields/MAP.md` (sign-in / secondary table) |
| **Wrong** | Says secondary table is every pass with stored **`open`** and **`claim`**. Q3 default says viewer identity stays local **“until lock-the-door”**. |
| **True** | Spike lists **any live pass with a claim** (includes **return** and **review**, not only tail `open`) — `firesale/wf-board-fields-check-2026-12-10`. Lock the door is a **later unnamed stage**; do not treat it as the gate for sign-in copy. |

### 10. First firesale index under-counted branches and “not pushed”

| | |
|---|---|
| **Branch** | `firesale/index-2026-12-10` |
| **File** | `docs/journal/firesale-2026-12-10/index/INDEX.md` (header) |
| **Wrong** | Listed **20** `firesale/*` branches; said **`wm-board-spike`** and **`storage-crash-tests`** were **not on origin yet**. |
| **True** | Both branches **were pushed** (tips `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` and `307c75fd60f25a8d207b885b1616dc33a36b7edf`). Later refreshes count **46+** heads (`firesale/index-refresh-2026-12-10`). |

### 11. Stage 3 framing journal still says lock-the-door first

| | |
|---|---|
| **Branch** | `firesale/stage3-framing-2026-12-10` |
| **File** | `docs/journal/firesale-2026-12-10/stage3-framing/FRAMING.md` (proof story bullet 3) |
| **Wrong** | Says Stage 2 **“lock the door” first**. |
| **True** | Stage 2 is **Workshop Manager / four goals**; **lock the door moved later** with **no stage name** (`firesale/stage3-framing-check-2026-12-10`). |

### 12. Night-summary header tip and branch count aged quickly

| | |
|---|---|
| **Branch** | `firesale/night-summary-2026-12-10` |
| **File** | `docs/journal/firesale-2026-12-10/night-summary/SUMMARY.md` (header) |
| **Wrong** | Header cites this branch @ **`bc348c87…`** and **37** `firesale/*` heads; §2 later says **35** in the short table. |
| **True** | Remote tip is **`006cb6f989dc2d5082d703fdfe2805aa5b5edcd9`**; index refresh counts **46** heads (`firesale/index-refresh-2026-12-10`). Body catches on index/morning-reading/spike tip remain useful; counts are stale. |

### 13. Parked-questions collector branch count stale

| | |
|---|---|
| **Branch** | `firesale/parked-questions-2026-12-10` |
| **File** | `docs/journal/firesale-2026-12-10/parked-questions/PARKED.md` (header) |
| **Wrong** | Says **31** `firesale/*` heads indexed. |
| **True** | Origin had more heads when `index-refresh` ran (**46**). Does not change the “do not hand the 64-row list to Matthew” catch. |

---

## Catch count

**13** confirmed catches above (numbered).

## Could not fully confirm from journal alone

- **Doc-audit** internal tally: decision-index table totals vs summary line (flagged in `night-summary`; not re-audited line-by-line here).
- **wf-source-map** stale prose pins across the repo (map-check lists many items; not re-enumerated in this file).
- **Exact** current `git ls-remote` head count after later pushes (use `firesale/index-refresh-2026-12-10` or a fresh ls-remote when Prima writes the report).

---

*Model: Cursor (checker)*
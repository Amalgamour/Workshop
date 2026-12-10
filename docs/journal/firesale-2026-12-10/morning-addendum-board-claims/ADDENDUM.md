# Morning addendum — board spike claims labels (finished after board wording chain)

**For:** Prima, shaping Matthew’s morning report.  
**Writer:** Cursor (sub-lead/planner/checker).  
**Branch:** `firesale/morning-addendum-board-claims-2026-12-10`.  
**Sits on:** `firesale/board-spike-claims-label-fix-check-2026-12-10` @ `7fde0639bf557441475e3c049c13814badc4c9ce` (tip observed at write).

**Sources summarized below:** board-spike claims wording list and check; label-fix proposal note and check; prior morning addendum on open-pass claims in Stage 2 plan docs.

**Proposed copy only. Spike unchanged. Nothing merged or seated.**

---

## Standing picture (keep)

**Stage 2** is the **Workshop Manager**, with the board, sign-in, and wf starting to connect. The **four approved goals** still stand.

**Lock the door** moved to a **later stage**. That later stage is **unnamed**. Do not assign it a stage number in morning copy.

**Secured sign-in** is **later work**, not Stage 2.

The **claims table** lists every **live** pass that still has a **claim** in the log, including **return** and **review**. It is not limited to passes whose stored tail is `open`.

**Claimed by** and **lock held by** are **separate** fields in data. The settled board shows them as separate columns.

**Stage 1 verification** is Matthew’s own and is **not done**. **Criterion 11** is **open**.

---

## What the board spike wording audit found

On `firesale/board-spike-claims-wording-2026-12-10`, the list audited the **wm board spike** (`firesale/wm-board-spike-2026-12-10` @ `f1a70ad969c9a7c1f9a684422a7401d1dc723a28`). Spike HTML on the live-board branch matches that tree.

The **who-is-working table** (`#claims-table`) is labeled and narrated as **open passes** or **open claims**, but the **data path** already uses **live** passes with a **claim** (`live(x) && x.claim`). Return and review passes with a claim already appear in generated fixture data. The mismatch is **mostly labels, class names, and report sentences**, not filtering logic.

Eleven limiting lines sit in spike UI and spike report (section class `open-claims`, h2 **Open passes in wf**, empty-state copy, serialized field name `openClaims`, and similar). One extra line lives only on the live-board branch in **WM-DEMO** design doc line 117 (**open pass** wording).

The book board merges claim and lock in one column titled **Held / lock** while data keeps **claimed by** and **lock held by** separate. The claims table shows **Claimed by** only and has no lock column.

---

## What the wording check confirmed

On `firesale/board-spike-claims-wording-check-2026-12-10`, the independent check **passed**.

Every listed file, line, and quote matched the spike at `f1a70ad`. The live+claim filter and return examples in `board-data.js` were confirmed. No extra **visible** claims-table copy limiting scope to open-pass-only was found beyond the list.

---

## What the label-fix note proposed (not applied)

On `firesale/board-spike-claims-label-fix-2026-12-10`, the designer wrote **proposed replacement copy only**. Six user-facing or report changes retarget the claims section from **open passes / open claims** to **live passes with a claim** (spike `index.html` title and helper, empty state, spike `REPORT.md` two lines, WM-DEMO design line 117 on the live-board branch).

A seventh proposal changes only the **book** table header from **Held / lock** to **Claimed by / lock held by**. That is **still one column title** with a slash between two phrases. It does **not** split the book table into two columns. Cells would still render one combined field unless a later layout change adds columns.

Renaming internal identifiers (`open-claims`, `openClaims`) was noted as **optional** and not required for demo copy.

Nothing on that branch edits spike source, spike report, or the design doc.

---

## What the label-fix check confirmed

On `firesale/board-spike-claims-label-fix-check-2026-12-10`, the check **passed**.

All six “current” quotes matched pinned tips (`f1a70ad` spike, `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3` for design doc line 117). Proposed replacements stay within settled **live + claim** scope. The book-header proposal is **label-only** and **does not** implement separate columns.

---

## How this relates to the earlier claims addendum (plan docs)

On `firesale/morning-addendum-claims-2026-12-10` @ `37242ebb6abfbea834bc44b8b3e6f11062000f9b`, the addendum covered **Stage 2 plan corpus** and **sign-in framing** lines that still said open-pass-only (sixteen lines, fix proposals on another branch). That work is **documentation and plan wording**, not the board spike UI.

This addendum is the **parallel chain for the wm board spike** labels and book header copy. Same settled claims-table definition; different files.

When you write morning copy, use the **settled claims table** definition everywhere. A fuller draft line that calls the spike fixture an **open-claims table** describes **spike UI labels**, not the product rule. Proposed spike label copy exists on the label-fix branch and is **not applied** in the repo.

---

## Plain summary for Matthew’s report

1. Stage 2 Workshop Manager wiring is the frame; lock the door and secured sign-in are explicitly **not** Stage 2.
2. The claims table rule is **live passes with a claim**; claimed-by and lock-held-by stay separate.
3. The board spike **already lists** return/review claims in data but **still says** “open passes” in the UI and report.
4. A checked proposal pack rewrites those strings and suggests a clearer book header title; **spike code is untouched**; header change is **one column**, not two.
5. Stage 1 verification and criterion 11 remain open on Matthew’s side.

---

## Origin scale

When this addendum was written, **`origin` had 101 `firesale/*` branch heads** (count after `git fetch`).

### Tips verified for this addendum

| Branch | Tip (full) |
|--------|------------|
| `firesale/board-spike-claims-wording-2026-12-10` | `cb6f5c87939ea4c7388288aa02146c7b18d18180` |
| `firesale/board-spike-claims-wording-check-2026-12-10` | `e6f013628ed69753acf24b95c9159e845ca5d91f` |
| `firesale/board-spike-claims-label-fix-2026-12-10` | `7c286af546805e45b3ab54362e4aad75ef732474` |
| `firesale/board-spike-claims-label-fix-check-2026-12-10` | `7fde0639bf557441475e3c049c13814badc4c9ce` |
| `firesale/morning-addendum-claims-2026-12-10` | `37242ebb6abfbea834bc44b8b3e6f11062000f9b` |
| `firesale/wm-board-spike-2026-12-10` (spike scan) | `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` |
| `firesale/wm-live-board-2026-12-10` (design doc ref) | `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3` |

### All `firesale/*` branch names on origin (101)

`firesale/board-spike-claims-label-fix-2026-12-10`, `firesale/board-spike-claims-label-fix-check-2026-12-10`, `firesale/board-spike-claims-wording-2026-12-10`, `firesale/board-spike-claims-wording-check-2026-12-10`, `firesale/book-page-kinds-compare-2026-12-10`, `firesale/book-setup-2026-12-10`, `firesale/book-setup-check-2026-12-10`, `firesale/doc-audit-2026-12-10`, `firesale/doc-audit-v17-2026-12-10`, `firesale/four-goals-framing-2026-12-10`, `firesale/four-goals-framing-check-2026-12-10`, `firesale/four-goals-framing-fix-2026-12-10`, `firesale/four-goals-framing-fix-check-2026-12-10`, `firesale/goal1-framing-2026-12-10`, `firesale/goal1-framing-check-2026-12-10`, `firesale/goal2-framing-2026-12-10`, `firesale/goal2-framing-check-2026-12-10`, `firesale/goal2-framing-fix-2-2026-12-10`, `firesale/goal2-framing-fix-2-check-2026-12-10`, `firesale/goal2-framing-fix-2026-12-10`, `firesale/goal2-framing-fix-check-2026-12-10`, `firesale/goal4-framing-2026-12-10`, `firesale/goal4-framing-check-2026-12-10`, `firesale/index-2026-12-10`, `firesale/index-refresh-2-2026-12-10`, `firesale/index-refresh-2026-12-10`, `firesale/morning-addendum-claims-2026-12-10`, `firesale/morning-addendum-claims-check-2026-12-10`, `firesale/morning-catches-2026-12-10`, `firesale/morning-firesale-section-2026-12-10`, `firesale/morning-reading-2026-12-10`, `firesale/morning-report-firesale-2026-12-10`, `firesale/morning-report-firesale-full-2026-12-10`, `firesale/morning-section-after-fixes-2026-12-10`, `firesale/morning-section-count-2026-12-10`, `firesale/morning-section-late-2026-12-10`, `firesale/morning-section-stage3-2026-12-10`, `firesale/morning-section-update-2026-12-10`, `firesale/newcomer-howto-check-2026-12-10`, `firesale/newcomer-walkthrough-2026-12-10`, `firesale/night-summary-2026-12-10`, `firesale/open-pass-claims-wording-2026-12-10`, `firesale/open-pass-claims-wording-check-2026-12-10`, `firesale/open-pass-claims-wording-fix-2026-12-10`, `firesale/open-pass-claims-wording-fix-check-2026-12-10`, `firesale/page-kinds-2026-12-10`, `firesale/page-kinds-check-2026-12-10`, `firesale/parked-questions-2026-12-10`, `firesale/pong-review-2026-12-10`, `firesale/pong-spike-2026-12-10`, `firesale/research-four-goals-2026-12-10`, `firesale/research-four-goals-check-2026-12-10`, `firesale/research-wording-2026-12-10`, `firesale/signin-framing-2026-12-10`, `firesale/signin-framing-check-2026-12-10`, `firesale/stage1-aid-2026-12-10`, `firesale/stage1-aid-check-2026-12-10`, `firesale/stage1-aid-path-2026-12-10`, `firesale/stage1-aid-path-check-2026-12-10`, `firesale/stage1-checklist-2026-12-10`, `firesale/stage1-checklist-path-2-2026-12-10`, `firesale/stage1-checklist-path-2-check-2026-12-10`, `firesale/stage1-checklist-path-2026-12-10`, `firesale/stage1-checklist-path-check-2026-12-10`, `firesale/stage1-snags-2026-12-10`, `firesale/stage2-plan-2026-12-10`, `firesale/stage2-plan-check-2026-12-10`, `firesale/stage2-plan-signin-wording-2026-12-10`, `firesale/stage2-walk-2026-12-10`, `firesale/stage2-walk-check-2026-12-10`, `firesale/stage2-work-orders-check-2026-12-10`, `firesale/stage3-framing-2026-12-10`, `firesale/stage3-framing-check-2026-12-10`, `firesale/stage3-framing-fix-2026-12-10`, `firesale/stage3-framing-fix-check-2026-12-10`, `firesale/stage4-5-framing-2026-12-10`, `firesale/stage4-5-framing-check-2026-12-10`, `firesale/stage6-7-framing-2026-12-10`, `firesale/stage6-9-framing-check-2026-12-10`, `firesale/stage8-9-framing-2026-12-10`, `firesale/stale-lock-proposals-2026-12-10`, `firesale/stale-lock-wording-2026-12-10`, `firesale/stale-stage2-wording-2026-12-10`, `firesale/stale-stage2-wording-check-2026-12-10`, `firesale/storage-crash-tests-2026-12-10`, `firesale/storage-research-2026-12-10`, `firesale/template-compute-2026-12-10`, `firesale/template-compute-check-2026-12-10`, `firesale/wf-board-fields-2026-12-10`, `firesale/wf-board-fields-check-2026-12-10`, `firesale/wf-hostile-2026-12-10`, `firesale/wf-hostile-groups-2026-12-10`, `firesale/wf-map-check-2026-12-10`, `firesale/wf-source-map-2026-12-10`, `firesale/why-collector-2026-12-10`, `firesale/why-collector-review-2026-12-10`, `firesale/wm-board-review-2026-12-10`, `firesale/wm-board-spike-2026-12-10`, `firesale/wm-live-board-2026-12-10`, `firesale/wm-live-board-check-2026-12-10`, `firesale/wm-research-review-2026-12-10`.

The count keeps rising while the fire sale continues.

---

*Model: Cursor (sub-lead/planner/checker)*
# Morning note — two-column book header (gap after board-claims addendum)

**For:** Prima, input to Matthew’s morning report (not finished copy).  
**Writer:** Cursor (sub-lead/planner/checker).  
**Branch:** `firesale/morning-note-two-column-header-2026-12-10`.  
**Sits on:** `firesale/board-spike-two-column-header-check-2026-12-10` @ `2058ec2c9e572f277add4ad52c35a4d0e51eab4b` (tip observed at write).

**Proposed only. Spike unchanged. Nothing merged or seated.**

---

## Gap this note fills

`firesale/morning-addendum-board-claims-2026-12-10` finishes the board spike **claims labels** chain and rightly says the label-fix pack’s **book** change is a **single** header titled **Claimed by / lock held by** — still **one column**, not two. It does **not** mention the **later** trial note that proposes a **two-column** book header instead.

Morning copy should treat those as two layers:

1. **Label-fix (seventh item):** one `<th>` with a slash between two phrases; body stays one stacked cell unless layout changes.
2. **Two-column header note (later branch):** replace **Held / lock** with **two** headers — **Claimed by** and **Lock held by** — fed from existing row fields **`claimedBy`** and **`lockHeldBy`**. That supersedes the merged slash header **for book layout** if implementers adopt two columns. The six claims-table label replacements stay as written on the label-fix note; they are not reopened.

---

## Standing framing (unchanged)

**Stage 2** is the **Workshop Manager** (board, sign-in, wf wiring in frame).

**Lock the door** is a **later** stage. That stage is **unnamed** — do not number it in morning copy.

**Secured sign-in** is **later work**, not Stage 2.

The **claims table** lists every **live** pass that still has a **claim** in the log, including **return** and **review**. It is not limited to passes whose tail is `open`.

**Claimed by** and **lock held by** remain **separate** fields in data; the settled board shows them as separate columns.

---

## What the two-column proposal adds

On `firesale/board-spike-two-column-header-2026-12-10`, the writer described **proposed** book table headers only: split the single **Held / lock** column into **Claimed by** (column 3) and **Lock held by** (column 4), mapping the same `claimedBy` / `lockHeldBy` values the spike already reads. **Next** and **Log** shift right; unreadable-row `colspan` would need +1 in a future implementation pass — described in the note, not done in spike.

On `firesale/board-spike-two-column-header-check-2026-12-10`, the independent checker **passed**: spike quotes, field names, two-header wording (not a slash title), six claims-label replacements left untouched, spike tree unchanged on the proposal branch, no blocking wording on Matthew.

Spike HTML/JS at `firesale/wm-board-spike-2026-12-10` @ `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` is still **unchanged** by these trial branches.

---

## Plain line for the report

After the board-claims addendum’s “one column slash header” point, add that a **checked follow-on** proposes **two book columns** (**Claimed by**, **Lock held by**) aligned with data and the settled board — **proposal only**, spike still untouched, nothing merged or seated.

---

## Origin scale

After `git fetch` at write time, **`origin` had 104 `firesale/*` branch heads** (this push adds one more).

### Tips verified for this note

| Branch | Tip (full) |
|--------|------------|
| `firesale/morning-addendum-board-claims-2026-12-10` | `3c2bbc8c8299794afbcc464800001d182a2f792d` |
| `firesale/board-spike-two-column-header-2026-12-10` | `f279008b84e2bc3867195c6e0d12fc48b44d91a6` |
| `firesale/board-spike-two-column-header-check-2026-12-10` | `2058ec2c9e572f277add4ad52c35a4d0e51eab4b` |
| `firesale/wm-board-spike-2026-12-10` (spike scan) | `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` |

---

*Model: Cursor (sub-lead/planner/checker)*
# Morning report combined draft input — checker pass

**Checker:** Cursor (checker)  
**Draft under review:** `docs/journal/firesale-2026-12-10/morning-report-combined/DRAFT.md`  
**Draft branch:** `firesale/morning-report-combined-2026-12-10`  
**Checker branch:** `firesale/morning-report-combined-check-2026-12-10`  
**Draft branch tip at review:** `708b69138f1becdeeb15e0102f95bbb6832905c4` (matches expected tip)  
**Checker created from:** same commit as draft tip

## Verdict: **pass**

No blocking gaps. Expected combined-only deltas are recorded below.

---

## Draft role (not delivered report)

| Check | Result | Lines |
|-------|--------|-------|
| Marked as **draft input**, not the delivered morning report | OK | 1, 9 |
| Later trial draft (`35bff890…`) says “trial draft”; combined correctly distinguishes “draft input for Prima” | OK | Header vs `morning-report-firesale-later/DRAFT.md` line 7 |
| **Nothing from the fire sale is merged or seated** | OK | 10 |

---

## Body vs later draft (`firesale/morning-report-firesale-later-2026-12-10` @ `35bff890393ce9af17ce9108d2c4887cba1e5d8c`)

Compared section-by-section after `git show` of `morning-report-firesale-later/DRAFT.md` at that tip.

| Section | Match to later draft? |
|---------|----------------------|
| `## Standing picture` | Identical |
| `## Stage 1` (short) through `## Scale on origin` | Identical |
| `## Later results — claims wording` | Identical |
| `## Later results — board spike claims labels` | Identical |
| `## Later results — book header columns (proposed only)` | Identical |
| `## Stage 1 — hands-on` through `## Checks and inventories` | Identical |
| `## What is still proposal` | Identical |
| `## Your move (unchanged)` | Identical |

**Expected combined-only additions (not a body mismatch):**

1. `## Open for you, by stage` (lines 55–70) — inserted after standing picture.
2. `## Later note — live board book header (proposed only)` (lines 161–166) — inserted after spike book-header section.
3. Header provenance block and “Morning-report inputs” table rows for later draft, open section, live-board two-column note, and this combined branch (lines 273–289).

No other substantive body drift from the later draft at `35bff890…`.

---

## Open section (`firesale/morning-open-section-2026-12-10` @ `484bd65a0ff0902c3cd3875f7b41bcbad18e72b6`)

Source `morning-open-section/SECTION.md` uses **owes** (line 14: “Matthew still owes”). Combined open section does **not** contain **owes** (uses “You still need your own **Stage 1 verification**”, line 59).

| Check | Result | Lines |
|-------|--------|-------|
| Stage 1 verification is Matthew’s / yours to run; **not done** | OK | 59 |
| **Criterion 11** still **open** in open section | OK | 59 |
| Touch after verification: **go, hold, or redo**; new rulings as other touchpoints | OK | 61 |
| Stage 2 = Workshop Manager; **four approved goals**; settled framing | OK | 63–65 |
| **Lock the door** → **later** stage, **unnamed** | OK | 67–68 |
| **Secured sign-in** is **later work**, not Stage 2 | OK | 69 |
| Does not copy source paragraph that lists / disclaims **parked** stage questions (source lines 18–19) | OK | No **parked** token in full `DRAFT.md` |

Shaped per NOTE on `firesale/morning-note-open-section-2026-12-10` (second-person “you” / “your” vs source “Matthew” / “His”).

---

## Parked questions / NIGHT-INDEX unpark row

| Check | Result |
|-------|--------|
| No parked-question **list** handed to Matthew | OK — no “parked” wording in draft |
| NIGHT-INDEX **line 213** unpark summary row cited as **index metadata only** (not a queue) | OK — line 38 with line 37 roadmap line |

---

## Questions to Matthew

| Check | Result |
|-------|--------|
| No new question for Matthew | OK — no `?` in `DRAFT.md` |
| “not an open question in this section” (Stage 2 settled) | OK — line 65; negates an open question, does not pose one |

---

## Stage framing (standing picture + open section)

| Check | Result | Lines |
|-------|--------|-------|
| Stage 2 is **Workshop Manager**; **four goals** approved 2026-12-09 | OK | 18–28, 63–65 |
| **Lock the door** → later **unnamed** stage; **not** Stage 2 | OK | 34, 67–68 |
| **Secured sign-in** = **later work**; **not** Stage 2 | OK | 32–33, 69 |
| **Criterion 11** is **open** (standing picture) | OK | 50 |

---

## Live board note (proposed only)

Section `## Later note — live board book header (proposed only)` (lines 161–166).

| Claim in draft | Spot-check |
|----------------|------------|
| Live board book header still **Held / lock** (one column) | OK — `origin/firesale/wm-live-board-2026-12-10` @ `d588d3ac…`, `scratch/wm-live-board/index.html` line 32 |
| Two-column layout on `firesale/live-board-two-column-header-2026-12-10` @ `670f1578…` is **proposed only**; **live board unchanged** | OK — draft wording lines 163–164 |
| Live **claims** labels include **Passes with a claim (from log)** | OK — same file line 42 |

---

## Counts

Checker did **not** invent or alter counts. Figures in `DRAFT.md` (e.g. **108** `firesale/*` heads, **16** / **39** inventory lines, test counts) are carried from the later draft body; combined adds no new numeric claims beyond that lineage and the cited branches.

---

## Gaps recorded (non-blocking)

| Item | Note |
|------|------|
| Open-section **source** still contains **owes** and a parked-question disclaimer | Combined correctly omits **owes** and does not hand a parked list; omission of source disclaimer is intentional for this combined copy. |
| `Morning-report inputs` table extended vs later draft | Expected for combined provenance rows only. |

---

*Model: Cursor (checker)*
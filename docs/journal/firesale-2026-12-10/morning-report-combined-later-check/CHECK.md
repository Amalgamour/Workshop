# Morning report combined-later draft input — checker pass

**Checker:** Cursor (checker)  
**Draft under review:** `docs/journal/firesale-2026-12-10/morning-report-combined-later/DRAFT.md`  
**Draft branch:** `firesale/morning-report-combined-later-2026-12-10`  
**Checker branch:** `firesale/morning-report-combined-later-check-2026-12-10`  
**Draft branch tip at review:** `982b89378f76655362f1dbd17eb0465bbafe3090` (matches expected tip)  
**Checker created from:** same commit as draft tip  
**Baseline compared:** `docs/journal/firesale-2026-12-10/morning-report-combined/DRAFT.md` on `firesale/morning-report-combined-2026-12-10` @ `708b69138f1becdeeb15e0102f95bbb6832905c4`

## Verdict: **pass**

No blocking gaps. Allowed combined-later-only deltas are recorded below.

---

## Draft role (not delivered report)

| Check | Result | Lines |
|-------|--------|-------|
| Marked as **draft input for Prima**, not the delivered morning report | OK | 12 |
| **Nothing from the fire sale is merged or seated** | OK | 13 |

---

## Body vs combined draft (`708b691…`)

Compared `morning-report-combined-later/DRAFT.md` to combined `DRAFT.md` at `708b69138f1becdeeb15e0102f95bbb6832905c4`. From `## Standing picture` through `## Your move`, bodies match after excluding:

1. **Provenance header** (branch, parent, copied-from, colspan fold, carried-forward intro line 15).
2. **Branch-count wording** in `## Scale on origin` (combined: “When this draft was written…”; later: “As of `firesale/morning-report-combined-2026-12-10` @ `708b691`…”).
3. **`## Morning-report inputs (this set)`** table (extra rows for combined-later source, colspan morning note, and this branch).
4. **Colspan follow-on** folded into `## Later note — live board book header` (lines 170–174).

No other substantive body drift from the combined draft at `708b691…`.

---

## Colspan follow-on (live board)

| Check | Result | Lines |
|-------|--------|-------|
| Two-column header **checker failed** on gap: named unreadable-row `colspan` but **not** book **empty-state** `colspan` | OK | 170 |
| Later **colspan note** and its **checker pass** cited | OK | 172 |
| Proposed values: book empty **5 → 6**; unreadable row **4 → 5**; claims empty stays **4** | OK | 174 |
| **Nothing is applied**; **live board is unchanged** | OK | 174 |

---

## Scale — 108 branch count

| Check | Result | Lines |
|-------|--------|-------|
| **108** `firesale/*` heads framed **as of the combined draft** @ `708b691`, not as a live current count | OK | 92 |

---

## Open for you, by stage

| Check | Result | Lines |
|-------|--------|-------|
| Stage 1 verification is **yours** to run; **not done** | OK | 59–62 |
| No **owes** wording in full draft | OK | — |
| **Criterion 11** still **open** (standing picture and open section) | OK | 53, 62 |
| Stage 2 = **Workshop Manager**; settled framing | OK | 66–68 |
| **Lock the door** → **later** stage, **unnamed**; not Stage 2 | OK | 37, 70 |
| **Secured sign-in** is **later work**, not Stage 2 | OK | 35–36, 72 |

---

## Parked questions / unpark queue

| Check | Result |
|-------|--------|
| No parked-question **list** | OK — no **parked** token |
| No unpark **queue** handed to Matthew | OK |
| NIGHT-INDEX **line 213** unpark summary row = **index metadata only** (with line 37) | OK | 41 |

---

## Questions to Matthew

| Check | Result |
|-------|--------|
| No **new question for Matthew** added in this draft | OK |

---

## Merge / seat

| Check | Result |
|-------|--------|
| Draft does not claim fire-sale work is merged or seated (explicit disclaimer and trial/proposal language throughout) | OK |

---

*Model: Cursor (checker)*
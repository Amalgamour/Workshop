# Morning report combined-research draft input — checker pass

**Checker:** Cursor (checker)  
**Draft under review:** `docs/journal/firesale-2026-12-10/morning-report-combined-research/DRAFT.md`  
**Draft branch:** `firesale/morning-report-combined-research-2026-12-10`  
**Checker branch:** `firesale/morning-report-combined-research-check-2026-12-10`  
**Draft branch tip at review:** `fdf1179203c777eaacd202f5c819a29c6c8bddc4` (matches expected tip)  
**Checker created from:** same commit as draft tip  
**Baseline compared:** `docs/journal/firesale-2026-12-10/morning-report-combined-later/DRAFT.md` on `firesale/morning-report-combined-later-2026-12-10` @ `982b89378f76655362f1dbd17eb0465bbafe3090`

## Verdict: **pass**

No blocking gaps. Allowed combined-research-only deltas are recorded below.

---

## Draft role (not delivered report)

| Check | Result | Lines |
|-------|--------|-------|
| Marked as **draft input for Prima**, not the delivered morning report | OK | 13 |
| Title includes **combined draft input** | OK | 1 |
| **Nothing from the fire sale is merged or seated** | OK | 14 |

---

## Body vs combined-later draft (`982b893…`)

Compared `morning-report-combined-research/DRAFT.md` to `morning-report-combined-later/DRAFT.md` at `982b89378f76655362f1dbd17eb0465bbafe3090`. From `## Standing picture` through `## Your move`, bodies match after excluding:

1. **Provenance header** (branch, parent, copied-from, research follow-on pins, carried-forward intro — lines 5–16).
2. **Research pass-cycle follow-on** under `## Research` (lines 238–242).
3. **`## Morning-report inputs (this set)`** table (combined-later source row plus **This combined-research draft input** — lines 308–309).
4. **`## What is still proposal`** — adds **research pass-cycle** **proposed** copy (line 315).

No other substantive body drift from the combined-later draft at `982b893…`.

---

## Research pass-cycle morning note (`e7f4665…`)

| Check | Result | Lines |
|-------|--------|-------|
| Follow-on cites note branch and sharpens **template pass-cycle wording** gap | OK | 238 |
| **RESEARCH.html** **line 153** = **full** cycle | OK | 238 |
| **RESEARCH-TEMPLATES.html** **lines 36 and 164** = **two** cycle lists omitting **packed** and **open** | OK | 238 |
| **Do not use 16** as pass-cycle mismatch count (sixteen = broader **Omit** rows) | OK | 238 |
| **Line 40** — return **drops claim and lock in the same wf step** (not one merged display field) | OK | 242 |
| **Line 42** — **claimed by** and **lock held by** **separate** | OK | 242 |

Verified against `docs/journal/firesale-2026-12-10/morning-note-research-pass-cycle/NOTE.md` on `firesale/morning-note-research-pass-cycle-2026-12-10` @ `e7f4665df2a3f8eee09d9991436ac92f8c71bb5a`.

---

## Research pass-cycle proposed copy (`b6fa5f4…`)

| Check | Result | Lines |
|-------|--------|-------|
| Cites `firesale/research-pass-cycle-copy-2026-12-10` @ `b6fa5f496d24554a814adbb89d391bf4551fe5e1` | OK | 240 |
| Would add **packed** and **open** to **two** template lines only | OK | 240 |
| **Proposed only**; research HTML **unchanged** on fire-sale branches | OK | 240 |

Verified against `docs/journal/firesale-2026-12-10/research-pass-cycle-copy/NOTE.md` on that tip.

---

## Pinned WM research (`cursor/wm-research-2026-12-09` @ `8827b915…`)

Read-only check of `docs/design/wm-research/RESEARCH.html` and `RESEARCH-TEMPLATES.html` at `8827b915befd1e2031049654bb3082734df2d974`:

| Source | Line | Observation |
|--------|------|---------------|
| `RESEARCH.html` | 153 | Full cycle lists **draft → packed → ready → open → return → review → closed** (quoted in draft line 238). |
| `RESEARCH-TEMPLATES.html` | 36 | Take-for-us work order: **draft, ready, return, review, or closed** — omits **packed** and **open**. |
| `RESEARCH-TEMPLATES.html` | 164 | K3 **Pass cycle:** **draft, ready, return, review, closed** — omits **packed** and **open**. |
| `RESEARCH-TEMPLATES.html` | 40 | “filing a return drops the claim and lock in the same step.” |
| `RESEARCH-TEMPLATES.html` | 42 | “claimed by” and “lock held by” (D152) as separate fields. |

Draft does **not** mis-state **16** as the pass-cycle mismatch count (line 238).

---

## Open for you, by stage

| Check | Result | Lines |
|-------|--------|-------|
| Stage 1: **You still need your own Stage 1 verification** by **running wf** | OK | 63 |
| No wording that **Matthew owes** verification | OK | — (no **owes** token in draft) |
| Stage 2 = **Workshop Manager** with **four approved goals** | OK | 22–32, 67–69 |
| **Lock the door** → **later** stage, **unnamed**; not Stage 2 | OK | 38, 71 |
| **Secured sign-in** is **later work**, not Stage 2 | OK | 36–37, 73 |

---

## Parked questions / unpark queue

| Check | Result |
|-------|--------|
| No parked-question **list** | OK — no **parked** token |
| No line that later work **waits for Matthew to unpark** | OK |
| NIGHT-INDEX **line 213** unpark summary row = **index metadata only** (with line 37) | OK | 42 |

---

## Merge / seat language

| Check | Result |
|-------|--------|
| Draft does not claim fire-sale work is merged or seated; uses explicit disclaimers and trial / proposal / not seated / not changed wording | OK | 14, 40, 101, 127, 143, 161, 167, 175, 233, 240, 266, 270, 315, 319 |

Uses of **merged** (e.g. merged slash header, merged display field, **unmerged** branch) are layout or negation, not seated claims.

---

*Model: Cursor (checker)*
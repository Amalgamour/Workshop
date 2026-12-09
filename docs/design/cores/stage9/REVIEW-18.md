# REVIEW-18 — Thin-page depth pass (`d5bd90b8`)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `d5bd90b8902f5999aa7d1a8407dfab08e7be68a1` (13 files, post-REVIEW-17).  
Prior: `REVIEW-17.md` @ `56cf0b53`.  
Date: 2026-12-09.

---

## Summary

**Depth pass:** All **13** targeted artifacts gained framing scaffolding (why, plain steps, screen, and/or connect); **meaning unchanged** — passes parked, bands not opened on design branch, desk **90.50.10** where examples apply, Stage 9 **face 04** empty / **game-fixture-01** unchanged.

**Night index:** Footer names **REVIEW-17** @ `56cf0b53`; **“Still thin”** subsection still calls out **Stage 5/6 Band Open** (long flow SVG) — **accurate**. Main tables still mark **Stage 5/6 NN00** and **Stage 7 NN00 / NN01 / Band Open** as **Thin** despite deepen — **consistent** if **Thin** means below seat depth (framing scaffolding now present).

**Hygiene:** Titles, proposal status, aria, dark template, **0** role-rect polyline hits — **pass**. **No** `REVIEW-*.md` on design branch. **SVG 11px** `.t-edge` / `.t-zone` — **carryover** (not raised).

**One card-shape nit:** **Stage 8 NN01 v4** labels **S8-A4** in prose only (no **Answered** card). Optional polish.

**Stage 3 Labs S3-D6:** Verbatim **GUARDIAN-LAYER.md** excerpt with **pa** “draft prose” — **not** a Matthew ruling; **Decided** placement discussed below.

---

## Part A — Per-file depth (13 paths)

| Path | Ver. | Words (main) | Why | Steps | Screen | Decided / Answered / assumption | Bands / parked / desk / face 04 |
|------|------|--------------|-----|-------|--------|----------------------------------|----------------------------------|
| `NIGHT-INDEX-2026-12-09.md` | — | — | N/A | N/A | N/A | Legend Prima vs Matthew | Passes / bands framing unchanged |
| `stage3/Stage 3 Labs Core Design.html` | v4 | ~319 | ✓ | ✓ | ✓ | **Decided** S3-D6 + **pa** draft | bands not opened; parked; **90.50.10** |
| `stage4/Stage 4 Labs Core Design.html` | v2 | ~290 | ✓ | ✓ | ✓ | **Decided** S4-A8 Prima | do not open bands; parked; **90.50.10** |
| `stage5/NN00 Register Core Design.html` | v3 | ~297 | ✓ | ✓ | ✓ | **Decided** + **Answered** S5-A1 | band not opened screen; parked |
| `stage6/NN00 Register Core Design.html` | v3 | ~250 | ✓ | ✓ | ✓ | **Decided** + **Answered** S6-A1 | same pattern |
| `stage7/NN00 Register Core Design.html` | v3 | ~254 | ✓ | ✓ | ✓ | **Decided** + **Answered** S7-A1 | framing; parked |
| `stage7/NN01 Master Core Design.html` | v3 | ~274 | ✓ | ✓ | ✓ | **Decided** S7-D4 | **Link list** §3; **compact** diagram **1180×200**; bands not opened |
| `stage7/Band Open Core Design.html` | v3 | ~226 | ✓ | ✓ | ✓ | **Answered** S7-A1/A2 | band not opened screen; **90.50.10** |
| `stage8/NN01 Master Core Design.html` | v4 | ~263 | ✓ | ✓ | ✓ | **S8-A4** inline in Why only | bands not opened; **90.50.10** |
| `stage8/Desks Shelves and Books Core Design.html` | v3 | ~216 | ✓ | ✓ | ✓ | **Decided** U7 roadmap | bands not opened; **90.50.10** screen |
| `stage8/Stage 8 Labs Core Design.html` | v2 | ~267 | ✓ | ✓ | ✓ | **Answered** S8-A5 | parked; fixture example |
| `stage9/Band Open Core Design.html` | v4 | ~227 | ✓ | ✓ | ✓ | **Decided** S9-A5 Prima | **game-fixture-01** @ **90.50.10**; **face 04 empty** |
| `stage9/STAGE9-CORE-LIST.md` | — | — | — | — | — | S9-A5/A6 unchanged | Band Open **v4** in table |

**Framing depth verdict:** **Pass** on all HTML deepen targets; index/list markdown updated consistently (Stage 9 Band Open **v4**).

---

## Part B — Stage 7 NN01 (REVIEW-17 ask)

| Check | Result |
|-------|--------|
| Compact diagram | **Unchanged** footprint — three master boxes only (`viewBox="0 0 1180 200"`) |
| Stage 7 link list | **§3 N0 index (6001)** — Overview, Status Strip, Inbox, Board, Portal, Local workshop, Labs |
| Meaning | Still navigation index; **passes parked (S7-A2)**; **bands not opened** on screen |

---

## Part C — Quotes and labels

### C1 · Stage 3 Labs **S3-D6** (GUARDIAN-LAYER.md)

- **Page:** `"Later, building and testing the guard (code, tests) belongs in Stage 3 N4 (2400-2499), with trials in N7 (2700-2799)."`
- **Source** (`docs/spec/drafts/GUARDIAN-LAYER.md` §3 Option A bullet): same sentence **verbatim** (page omits following clause “Those bands are not opened by this draft.” — acceptable excerpt).
- **pa:** `GUARDIAN-LAYER.md §3 Option A (draft prose).` — **not** presented as Matthew ruling.

**Does S3-D6 belong under Decided?**

- If **Decided** = only Matthew / seated rulings → **no** — move to **Answered** or **Cited (draft)**.
- If **Decided** = recorded framing cites with **`done`** + explicit **pa** → **yes, acceptable** — checker treats current placement as **pass** given draft label; Prima may still prefer **Answered** for consistency with S3-Q* assumptions.

### C2 · Stage 7 NN01 **S7-D4** card

- Card body `the page holds it` — **verbatim substring** of ROADMAP §3 Stage 7 unlock: *Matthew no longer holds everything in mind; **the page holds it.***
- **pa** points to roadmap — **not misleading**.

### C3 · Other sampled cards

- **Desks U7** — lowercase fragment matches ROADMAP §U7 theme; **pa** cites ROADMAP.
- No deepened page rewrites parked passes as seated or opens bands on the design branch.

---

## Part D — Night index (`NIGHT-INDEX-2026-12-09.md`)

| Check | Result |
|-------|--------|
| Footer / hygiene | **REVIEW-17** @ `56cf0b53` named; REVIEW-16/15 chain listed |
| Deepened pages promoted | Stage 3 Labs **Fits (v4)**; Stage 4 Labs **Fits (v2)**; Stage 8 NN01, Desks, Labs **Fits**; Stage 9 Band Open **Fits (v4)** |
| **Still thin** footer | **Stage 5/6 Band Open** (long flow) + Stage 6 Menus spot-check — **accurate** per Prima |
| Main table **Thin** rows retained | Stage **5/6 NN00**; Stage **7** NN00 / NN01 / Band Open — **accurate** as seat-depth label even though NN/Band pages now have full framing scaffolding (optional future bump to **Fits**) |

---

## Part E — Compliance (@ `d5bd90b8`)

| Check | Result |
|-------|--------|
| `<title>` vs stem | **0** mismatches (81 cores) |
| **Status: proposal, not seated** | **0** missing |
| `REVIEW-*.md` on design branch | **0** |
| Flow `aria-label` | **0** missing (automated) |
| Role-rect polyline interior hits | **0** (all flow figures) |
| Dark UI | Template unchanged |
| SVG **11px** `.t-edge` / `.t-zone` | **Known carryover** — left as-is per instruction |

---

## Part F — Meaning guard (spot)

- No deepened file claims **bands opened** on `cursor/stage2-cores-2026-12-09`.
- Stage 9 **Band Open v4** screen still **bands not opened** · **face 04 empty**.
- Stage **5** NN00 why still “Design HTML only until bands open **for seating**” (future seated world) — not current branch action — **unchanged intent**.

---

## Questions for Prima

| # | Topic |
|---|--------|
| 1 | Move **S3-D6** to **Answered** for strict Decided = Matthew-only? |
| 2 | Bump **Stage 7** NN00/NN01/Band Open index verdicts to **Fits** after this pass? |
| 3 | Add **Answered** card for **S8-A4** on Stage 8 NN01? |

---

Model: Cursor (checker)
# REVIEW-17 — Stage 9 v4 depth, cross-stage NN/Band, night index (`f9080175`)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `f9080175ec9ead98e5ded8b836b92ad1e9bdc3dd` (diagram parent `23e1b11b402fb7f6635f79433623e90cc1599cda` — Journal v3, Small Files v3).  
Prior: `REVIEW-16.md` @ `2b568088`.  
Date: 2026-12-09.

---

## Summary

| Focus | Verdict |
|-------|---------|
| **Stage 4 Journal v3 / Small Files v3** | **Fix confirmed** — REVIEW-16 line-in-box defects gone; gap routing and export-above-folder match changelogs; **“points”** is edge label at **y=142**, not a stray defect |
| **Several Models v5** | **Fix confirmed** — `viewBox="0 0 1220 420"`; east bus **x=1180** inside drawable width; role-rect polyline sampling **0** hits |
| **Game Book v4 / Every Bot v4** | **Depth up** (~356 / ~341 main-body words); **game-fixture-01** @ **90.50.10**, face **04** empty, bands not opened |
| **Every Bot t288u card** | **Verbatim** substring `They all get input.` from roadmap; **not misleading** given **pa** “theme on Overview” |
| **Cross-stage NN00 / NN01 / Band Open (5–9)** | Spot-check: deepen adds steps/screens; **meaning unchanged**; **band not opened** language retained |
| **NIGHT-INDEX-2026-12-09.md** | **Pass** — Prima vs Matthew legend; **t829u/t830u** not cited as seating rulings; footer **stale** (still says REVIEW-16 in progress) |
| **Morning report (stages 2–9)** | **Complete enough** for framing summary + open-topic table; thin labs/NN rows called out in index |

---

## Part A — Stage 4 diagram fixes (`23e1b11b`)

### A1 · Journal v3 (`stage4/Journal Core Design.html`)

| Check | Result |
|-------|--------|
| Changelog | v3: route **points** line via gap **y=152** outside chained-files interior |
| SVG | Single polyline `370,116 → 370,152 → 428,152 → 428,95 → 430,95`; label **points** at **(400, 142)** |
| Render read | Horizontal leg at **y=152** sits in gap between chip (**y=88–144**) and min-floor box (**y=160+**); no segment midpoint inside **books** or **min-floor** role rects |
| REVIEW-16 carryover | **Closed** — no connector through unrelated destination boxes |
| Note | Vertical stub **x=370, y=116–152** samples inside **source** chip-j (exit leg) — acceptable; not the old cross-box defect |

### A2 · Small Files v3 (`stage4/Small Files Core Design.html`)

| Check | Result |
|-------|--------|
| Changelog | v3: export arrow **above** page-folder box (**y=76**) |
| SVG | `350,76 → 418,76 → 418,127 → 420,127`; label **export later** at **y=68** |
| Render read | Horizontal at **y=76** passes **above** page-folder rect (**y=82**); vertical at **x=418** misses page-folder interior |
| REVIEW-16 carryover | **Closed** |

---

## Part B — Several Models v5 (`stage8/Several Models on One Page Core Design.html`)

| Check | Result |
|-------|--------|
| viewBox | **`0 0 1220 420`** (v5 changelog: REVIEW-16 viewBox widen) |
| East bus | Stubs still terminate at **x=1180** — **40px** inside right edge (vs v4 flush at 1180 on 1180-wide viewBox) |
| Routing | Top lane **y=82**, bottom **y=368**, gap stubs **y=159/229/299/375** — unchanged from v4 |
| Role-rect polyline hits | **0** (all stage 2–9 flow figures @ `f9080175`) |
| Checker label | **x=950** `text-anchor="end"` — left of checker box (**pass**, unchanged) |

**REVIEW-16 optional bus-inset question:** **Resolved** by viewBox widen — no need to inset bus to 1170 for clip safety on this page.

---

## Part C — Stage 9 Game Book v4 & Every Bot v4

### C1 · Fixture and seating guardrails

| Requirement | Game Book v4 | Every Bot v4 |
|-------------|--------------|----------------|
| `game-fixture-01` @ `90.50.10` | Lead, diagram, screen | Lead, aria-label, screen |
| Face **04** empty | Diagram + steps + refused open-band screen | Screen “face 04 still empty” |
| Bands not opened | “8000 stay closed”; S9-A5 framing | Implied via fixture / no seated wf |
| Depth | v4 changelog: Stage 6-tier depth | v4 changelog: matched depth |

### C2 · t288u on Every Bot — Decided card

- **Quoted text:** `They all get input.` — **byte-exact** substring of `ROADMAP-2026-11-18.md` line 119 (*Let the team know when we succeed we'll build a game. **They all get input.** The more we grow…*).
- **Card title:** “Team input” — thematic label, not a second quote.
- **pa line:** “ROADMAP Stage 9 (Matthew, t288u) — theme on Overview.”
- **Misleading?** **No** — excerpt is labeled via **pa**; Overview v3 still carries fuller **t288u** celebration quotes; card does not imply the fragment is the full Matthew sentence.

### C3 · Other Stage 9 quotes (spot)

Overview v3 **t288u / t289u / t290u** — unchanged from REVIEW-15/16 spot checks; **t289u** remains **candidate** (S9-A7). No override language found on sampled Stage 9 cores.

---

## Part D — Cross-stage NN00 / NN01 / Band Open deepen (stages 5–9)

Spot-check @ `f9080175`:

| Stage | Sample | Deepen signal | Bands / meaning |
|-------|--------|---------------|-----------------|
| 5 | NN00 v2 | Why + steps + screen | “**band not opened on design branch**”; passes parked (S5-A2) — **unchanged intent** |
| 6 | NN00 v2 | “Cross-stage deepen” changelog | Still proposal / register map — no open-band wording added |
| 7 | Band Open v2 | screen | “**framing only · band not opened**” |
| 8 | NN00 / Band Open | v2 deepen entries in tree | Framing-only screens preserved (spot) |
| 9 | NN00 v2, Band Open | fixture + refused screens | “**bands not opened**” on Band Open screen |

**Verdict:** Deepen is **additive** (why, steps, screens); **no** page claims bands opened or passes seated.

---

## Part E — Night index (`docs/design/cores/NIGHT-INDEX-2026-12-09.md`)

| Check | Result |
|-------|--------|
| Prima vs Matthew | Legend table distinguishes **Prima assumption** vs **Matthew** |
| t829u / t830u | Stage 2 **Passes** bullet: parked status is framing — **do not cite** night-plan messages as seating rulings — **pass** |
| Per-stage fits/thin + assumptions | Stages 2–9 tables present |
| Cross-stage “waits for Matthew” | Summary table — **pass** |
| Stale text | §Review hygiene still says “**REVIEW-16 in progress**” — update on next design commit (cosmetic on design branch; noted for Prima) |

---

## Part F — Compliance spot-check (@ `f9080175`)

| Check | Result |
|-------|--------|
| `<title>` vs `*Core Design.html` stem | **0** mismatches (81 cores; template **NAME Design** only) |
| **Status: proposal, not seated** | **0** missing on scanned HTML cores |
| **REVIEW-*.md on design branch** | **0** files — **pass** |
| Flow SVG **aria-label** | **0** missing on figures with `class="flow"` (automated) |
| Dark UI | Template `--bg` / `--fg` dark tokens — unchanged |
| SVG text ≥ **12.5px** | Template classes **`.t-sub` (11.5px)**, **`.t-chip` / `.t-zone` / `.t-edge` (11px)** — **pre-existing template**; `.t-title` / `.big` at 15px+ — **carryover**, not introduced by this fold |
| Lines through **role** boxes (all flows) | **0** hits with lane/host excluded |
| Proposals / assumptions marked | S9-A8, K1/K2 proposals, Prima **pa** lines — spot **pass** |

---

## Part G — Morning report readiness (stages 2–9)

**Ready:** Night index + per-stage lists + cross-stage Matthew-waits table give Prima enough to draft a morning report on **framing status**, **fixture discipline**, **thin pages**, and **open ruled ids** without implying seating.

### Remaining **thin** pages (from night index)

| Stage | Core |
|-------|------|
| 3 | Stage 3 Labs |
| 4 | Stage 4 Labs |
| 5 | NN00 Register |
| 6 | NN00 Register |
| 7 | NN00 Register, NN01 Master, Band Open |
| 8 | NN01 Master, Desks Shelves and Books, Stage 8 Labs |
| 9 | Band Open |

### Open **Matthew** questions (from night index cross-stage summary)

| Topic | Stage |
|-------|-------|
| Unpark builder passes | 2+ |
| Guardianship relay confirm in his words | 3 |
| **K5, K1, K2, C28** | 4 |
| Grant storage shape | 5 |
| **K10** case table | 6 |
| QD06 review order | 7 |
| **C10 / Q30** on `0000-0009`; shelf guidance record location | 8 |
| **Face 04** game concept; unpark celebration passes; confirm game (t289u candidate) | 9 |

---

## Questions for Prima

| # | Topic |
|---|--------|
| 1 | Refresh night-index footer to **REVIEW-17** / folded commit when convenient? |
| 2 | Raise SVG `.t-sub` / `.t-edge` to ≥12.5px template-wide, or accept 11px as checker waiver? |

---

Model: Cursor (checker)
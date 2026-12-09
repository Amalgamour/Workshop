# REVIEW-20 — Changelog / HTML repair (`9033079f`)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `9033079fec10a367460b1398e1e80e1b56f18c34` (repair after `ac86534e`).  
Prior checker: `REVIEW-19.md` @ `16b2604a` (Decided audit @ `ac86534e`).  
Date: 2026-12-09.

---

## Summary

| Check | Verdict |
|-------|---------|
| **Empty Changes by version rows** | **0** on **81** core HTML files — **pass** |
| **`<section>` / `<motion.div>` balance** | **0** imbalances (`<section>` and `<div>` counts match in `<main>`) — **pass** |
| **Second t212u Decided card** (Workshop) | **Restored** — **two** `t212u` cards on **Decided** |
| **`wf Core Design.html`** | **Byte-identical** to `d5bd90b8` — **pass** |
| **Decided `(file, qid)` set** | **Identical** to `ac86534e` / REVIEW-19 — **97** pairs; only allow-list off Decided |
| **Changelog notes vs `7040ad53`** | **81/81** pages match version `<p>` text — **pass** |
| **Decision cards inside Changes** | **0** — **pass** |
| **Framing meaning** | **Unchanged** vs `ac86534e` except **Decided + changelog repair** (no other body drift) |
| **Render spot-check** | Stage **5 Band Open** + Stage **7 Workshop** — dark layout OK; changelog notes + both **t212u** cards visible |
| **Morning report (stages 2–9)** | **Ready** |

---

## Part A — What `ac86534e` broke (context)

REVIEW-19 accepted **Decided** placement at `ac86534e`, but the rebuild pass **stripped `<p>` notes** from many **Changes by version** rows, left **truncated** changelog markup (unclosed `vN` rows), **unbalanced** tags on **76** files in the repair commit diff, **damaged** `wf Core Design.html` vs `d5bd90b8`, and **dropped** the second **t212u** Decided card on **Workshop on Matthew's Machine**.

**`9033079f`** (`fix: restore Changes by version notes from 7040ad53`) repairs markup and changelog prose from **`7040ad53`** while keeping **Decided** ids from **`ac86534e`**.

---

## Part B — Independent structural checks (`9033079f`)

| Scan | Result |
|------|--------|
| Core HTML files | **81** |
| Empty `vN` changelog rows (no `<p>`) | **0** |
| `<section>` open/close mismatch | **0** |
| `<div>` open/close mismatch in `<main>` | **0** |
| `docs/design/cores/**/REVIEW-*.md` | **0** |
| `<title>` vs stem | **81/81** |
| **Status: proposal, not seated** | **0** missing |
| Flow polyline × role-rect | **0** hits |

---

## Part C — Decided set (vs `d5bd90b8` / REVIEW-19)

| Metric | Value |
|--------|-------|
| Decided pairs @ `d5bd90b8` | **116** |
| Decided pairs @ `9033079f` | **97** |
| Removed (allow-list only) | **20** |
| Added | **1** (`T6` on Review Tool) |
| Disallowed removals | **0** |
| Diff vs `ac86534e` Decided keys | **none** |

Allow-list removals unchanged from REVIEW-19: **`S*-Q*`**, **`S*-A*`**, **`S3-D3` / `S3-D4` / `S3-D6`**, **`T5`**.

---

## Part D — Changelog restoration

| Check | Result |
|-------|--------|
| Pages with **Changes by version** @ `7040ad53` | **81** |
| Mismatched `(vn, note)` vs `9033079f` | **0** |
| Total version entries @ `9033079f` | **207** |
| **`wf Core Design.html`** | **Identical** to `d5bd90b8` (not `ac86534e` damage) |

**Example** (`stage7/Workshop on Matthew's Machine Core Design.html`): `v3`/`v2`/`v1` rows again carry **REVIEW-12** / batch notes (were empty stubs at `ac86534e`).

---

## Part E — Workshop **t212u** Decided cards

@ `9033079f` **Decided** includes:

1. **t212u** — Request (not ruling) — localized-space quote · `DIRECTOR-WORDS-t212u.md (Matthew, t212u)`
2. **t212u** — Workflow book + builders — workflow-system quote · request, not ruling

(Same duplicate-`qn` pattern as `d5bd90b8`.)

---

## Part F — Meaning guard

| Comparison | Result |
|------------|--------|
| `ac86534e` → `9033079f` outside **Changes by version** | **Workshop** only: second **t212u** card + changelog **`<p>`** restoration across tree |
| Decided / Answered / framing prose | **Same** as `ac86534e` for all non-changelog sections (Workshop Decided aside per above) |
| Bands / passes / fixture discipline | Unchanged from REVIEW-19 |

---

## Part G — Render verification

Playwright **1280×900**, `file://` local HTML:

| Page | Result |
|------|--------|
| `stage5/Band Open Core Design.html` | Dark theme; **Changes by version** **v4/v3/v2** rows show paragraph notes |
| `stage7/Workshop on Matthew's Machine Core Design.html` | **Decided** shows **two** **t212u** cards; changelog notes present |

Artifacts:

- `/opt/cursor/artifacts/review20-stage5-band-open-changelog.png`
- `/opt/cursor/artifacts/review20-stage7-workshop-decided-t212u.png`

---

## Part H — Morning report

**Ready:** Stages **2–9** framing, night index, Decided discipline (REVIEW-19), and **repaired** changelogs/HTML at `9033079f` support the morning report. No new Matthew seating claims introduced by the repair commit.

---

## Questions for Prima

| # | Topic |
|---|--------|
| 1 | Give second **t212u** card a distinct `qn` (e.g. `t212u-b`) to avoid duplicate-id ambiguity in tooling? |

---

Model: Cursor (checker)
# Stale “Stage 2 = lock the door” wording inventory

**Checker run:** 2026-12-10  
**Survey ref:** branch `cursor/stage2-cores-2026-12-09` (starting ref for this firesale pass)  
**Ruling under test:** Matthew, 2026-12-09 (t832u / S2-D11–S2-D12): Stage 2 works toward the **Workshop Manager** (start WM, board in WM, sign-in, wf connecting into WM). **Lock the door** moves to a **later stage** (stage id **not named**).  
**Scope:** Places that still say or imply Stage 2 is lock-the-door, or that a later stage needs a **Stage 2** lock. Excludes `WORKSHOP-CORE-DESIGN-v17*` (not surveyed for edits). Duplicate snapshot `docs/review/gemini-pack-2026-12-01/**` mirrors roadmap text and is **not** counted again below.

**Kinds:** `core` = design core HTML or core-adjacent list in `docs/design/cores/`; `roadmap` = `ROADMAP-2026-11-18.md`; `survey` = stage lists, assumptions, plan/spec/review/journal/survey notes (not seated design pages).

**Conflict:** `yes` = contradicts 2026-12-09 WM reframing or pins lock to Stage 2; `partial` = cites stale roadmap label but elsewhere notes the move, or dependency wording is ambiguous; `no` = records the 2026-12-09 move (listed only where it sits beside stale neighbors for orientation).

---

## Firesale framing branches (fetched, not merged)

| Branch | Tip commit | Journal / note |
|--------|------------|----------------|
| `firesale/stage3-framing-2026-12-10` | `c82f8be6` | `docs/journal/firesale-2026-12-10/stage3-framing/FRAMING.md` |
| `firesale/stage4-5-framing-2026-12-10` | `af646ef1` | `docs/journal/firesale-2026-12-10/stage4-5-framing/FRAMING.md` |
| `firesale/stage6-7-framing-2026-12-10` | (see remote) | `docs/journal/firesale-2026-12-10/stage6-7-framing/FRAMING.md` |
| `firesale/stage8-9-framing-2026-12-10` | `d26b07e1` | `docs/journal/firesale-2026-12-10/stage8-9-framing/FRAMING.md` |

Those journals **document** stale sources; one line on `stage3-framing` still **states** lock as Stage 2 work (hit **J-1** below). `stage4-5-framing` and `stage6-7-framing` echo roadmap / Stage 5 banner conflicts. `stage8-9-framing` reports no stale wording on Stage 8–9 core pages.

---

## Hits on starting ref (`cursor/stage2-cores-2026-12-09`)

| # | File | Line | Sentence (abbrev.) | Kind | Conflicts? |
|---|------|------|-------------------|------|------------|
| 1 | `docs/design/ROADMAP-2026-11-18.md` | 58 | `\| 2 Lock the door \| Only the compute can write the books.` | roadmap | yes |
| 2 | `docs/design/ROADMAP-2026-11-18.md` | 79 | `### Stage 2. Lock the door (K8 step 1)` | roadmap | yes |
| 3 | `docs/design/ROADMAP-2026-11-18.md` | 80–82 | Stage 2 built list: machine account, writer list, refuse, fsync; unlocks gate (B1). | roadmap | yes |
| 4 | `docs/design/ROADMAP-2026-11-18.md` | 99 | `needs the locked door (2) and safe storage (4)` (Stage 5 section) | roadmap | yes |
| 5 | `docs/design/ROADMAP-2026-11-18.md` | 163 | **D2** build order: lock the door, first proof, crash tests, small files | roadmap | partial |
| 6 | `docs/design/ROADMAP-2026-11-18.md` | 306 | `need the locked door (stage 2)` for stage 7 assign/move | roadmap | yes |
| 7 | `docs/design/ROADMAP-2026-11-18.md` | 414 | Security proposal: **Stage 2:** kernel machine account (extends D3) | roadmap | yes |
| 8 | `docs/design/ROADMAP-2026-11-18.md` | 452–453 | Note v3 open Q7: move stage 2 `"Lock the door"` and guard 2–6 items | roadmap | yes |
| 9 | `docs/design/ROADMAP-2026-11-18.md` | 472 | Stage 2, `"Lock the door"`, parked with security until build done | roadmap | yes |
| 10 | `docs/design/ROADMAP-2026-11-18.md` | 475 | Stages 3 / 5 need locked door; proofs marked door open until **stage 2** lands | roadmap | yes |
| 11 | `docs/design/ROADMAP-2026-11-18.md` | 487 | Stages 3 and 5 go ahead while **stage 2 (lock the door)** is parked | roadmap | yes |
| 12 | `docs/spec/STAGE-PAGE-SPACES.md` | 82 | `Roadmap name: Stage 2 **"Lock the door"**` | survey | partial |
| 13 | `docs/spec/STAGE-PAGE-SPACES.md` | 150 | Stage table col goal: `\| 2 \| Lock the door \|` | survey | yes |
| 14 | `docs/plan/STAGE-PAGE-SPACES-FRAME.md` | 58 | `Stage 2 "Lock the door"; Stage 3 "First proof"; …` | survey | yes |
| 15 | `docs/design/STAGE-PLAN-90.50.10.md` | 240 | Option: move work to roadmap stage 2, `"Lock the door"`. | survey | yes |
| 16 | `docs/design/STAGE-PLAN-90.50.10.md` | 585–587 | Q7: Stage 2 `"Lock the door"` stays as gate only writer; later proofs need (:79) | survey | yes |
| 17 | `docs/design/STAGE-PLAN-90.50.10.md` | 1039 | `Stage 2 "Lock the door" waits until the build is done` | survey | yes |
| 18 | `docs/design/STAGE-PLAN-90.50.10.md` | 1042 | Q13: stages that need a locked door while **stage 2** parked | survey | yes |
| 19 | `docs/design/STAGE-PLAN-90.50.10.md` | 1047 | stage 5 `"needs the locked door (2)"`; t432 parks **stage 2** | survey | yes |
| 20 | `docs/review/DIRECTOR-WORDS-t432.md` | 4 | Question: push back stage 2, `'Lock the door'`? | survey | partial |
| 21 | `docs/review/DIRECTOR-WORDS-t432.md` | 18 | Prima: stage 2 `'Lock the door'` waits until whole build done | survey | yes |
| 22 | `docs/review/DIRECTOR-WORDS-t434.md` | 9 | Q13: stage 2 (lock the door) parked — stages 3 and 5 ahead? | survey | partial |
| 23 | `docs/research/BOARD-DESIGN-ALTERNATIVES-2026-11-26.md` | 27 | after the **locked door (stage 2)** | survey | yes |
| 24 | `docs/research/BOARD-DESIGN-ALTERNATIVES-2026-11-26.md` | 250 | write path before **locked door (stage 2)** | survey | yes |
| 25 | `docs/research/BOARD-DESIGN-ALTERNATIVES-2026-11-26.md` | 309 | need **locked door (stage 2)** and message log (stage 5) | survey | yes |
| 26 | `docs/design/cores/NIGHT-INDEX-2026-12-09.md` | 37 | `Stage 2 goal and K8 step 1 — compute-only writes (ROADMAP §3)` | survey | yes |
| 27 | `docs/design/cores/stage5/Stage 5 Overview Core Design.html` | 244 | `Needs Stage 2 lock + Stage 4 safe storage` (SVG banner) | core | yes |
| 28 | `docs/design/cores/stage3/First Proof Core Design.html` | 238 | aria-label: `Needs Stage 2 locked door and guard called` | core | yes |
| 29 | `docs/design/cores/stage3/Review Tool Core Design.html` | 256 | `Needs Stage 2 locked door; guard called on return` | core | yes |
| 30 | `docs/design/cores/stage3/STAGE3-CORE-LIST.md` | 19 | `guard + Stage 2 dependency` (Stage 3 overview row) | survey | partial |
| 31 | `docs/design/cores/stage2/Lock the Door Core Design.html` | 239 | SVG zone label: `AFTER STAGE 2 LOCK` | core | yes |
| 32 | `docs/design/cores/stage2/Lock the Door Core Design.html` | 251 | `(roadmap Stage 2 bullet)` on writer list callout | core | yes |
| 33 | `docs/design/cores/stage2/Lock the Door Core Design.html` | 281 | S2-D4 attribution: `Roadmap Stage 2 built list` | core | yes |
| 34 | `docs/design/cores/stage2/Sign-in and Writer Core Design.html` | 234 | `compute only (Stage 2)` on books/ write box | core | yes |
| 35 | `docs/design/cores/stage2/NN01 Master Core Design.html` | 250 | Example line: `Lock the door on books writes` (in stage2 band context) | core | partial |
| 36 | `docs/design/cores/QUOTE-AUDIT-2026-12-09.md` | 32 | Quotes roadmap **Stage 2 built list** for Lock the Door S2-D4 | survey | partial |
| 37 | `docs/design/cores/stage2/STAGE2-CORE-LIST.md` | 36 | A1: `roadmap text still says Stage 2 work is parked` (lock-era parking; not WM goal) | survey | partial |

### Hits only on firesale branches (not on starting ref tree)

| # | File (branch) | Line | Sentence (abbrev.) | Kind | Conflicts? |
|---|---------------|------|-------------------|------|------------|
| J-1 | `docs/journal/firesale-2026-12-10/stage3-framing/FRAMING.md` (`firesale/stage3-framing-2026-12-10`) | 18 | Proof story: **Stage 2 “lock the door” first**, then guard, checker, face 09 | survey | yes |

---

## Correctly updated nearby (not counted as stale hits)

These were found in the same search passes but **align** with 2026-12-09: e.g. `Stage 2 Overview Core Design.html` lead and S2-D11/S2-D12; `STAGE2-CORE-LIST.md` WM goal and “later stage, not Stage 2” on Lock the Door row; `Lock the Door Core Design.html` lead; `Stage 3 Overview` ring diagram “Stage 2 · Workshop Manager”; `Sign-in and Writer` lead (writer list / lock later); firesale `stage8-9-framing` “no stale Stage 8/9 wording.”

---

## Summary

| Metric | Value |
|--------|------:|
| **Stale hits on starting ref** | **37** |
| **Additional hits on firesale branches only** | **1** |
| **Total hits** | **38** |

**Largest clusters:** `docs/design/ROADMAP-2026-11-18.md` (11 rows), `docs/design/STAGE-PLAN-90.50.10.md` (5), stage 3–5 core banners (3), `docs/spec/STAGE-PAGE-SPACES.md` + frame (3).

**Checker constraint:** Do not assign lock-the-door to a numbered stage in this inventory; Matthew did not name the target stage on 2026-12-09.

Model: Cursor (checker)
# Firesale index — 2026-12-10

**Checker:** Cursor (checker), report for Prima and Matthew (Director).  
**Indexed at:** `origin/cursor/stage2-cores-2026-12-09` @ `06a75717687a097686251e6c04cec28207bdae7b` (starting ref).  
**This branch:** `firesale/index-2026-12-10`.  
**Remote `firesale/*` branches found:** **20** (listed below).  
**Not on origin yet (expected names):** `firesale/wm-board-spike-2026-12-10`, `firesale/storage-crash-tests-2026-12-10` — treat as still in progress or not pushed.

## Standing catches (verified this pass)

| Catch | Verdict |
|-------|---------|
| **Doc audit edits v17 copy in the Gemini pack** | **Confirmed.** `firesale/doc-audit-2026-12-10` modifies `docs/review/gemini-pack-2026-12-01/02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` (link paths). Canonical v17 is not edited on `docs/design/`. **Leave this branch unmerged** until fixes are split or reverted. |
| **Stage 2 = Workshop Manager; lock the door later** | **Confirmed** in `firesale/stage2-plan-2026-12-10` and `firesale/stale-lock-wording-2026-12-10`. Matthew 2026-12-09 (t832u / S2-D11–S2-D12): four WM goals; **lock the door** moved to a **later unnamed stage**. |

## How to read the table

- **Journal / scratch adds** — files **added** on the branch (vs merge-base with starting ref, or vs first firesale journal commit for branches that do not share history with `stage2-cores`).
- **wf source** — `src/`, `tests/` (wf tree), or kernel **workflow** pages under `kernel/`.
- **Core page** — kernel page markdown outside workflow faces (none of these branches added or modified seated core pages).
- **v17** — any path containing `WORKSHOP-CORE-DESIGN-v17`.

Several wf-related branches (`newcomer-walkthrough`, `wf-hostile`, `wf-source-map`, `stage1-checklist`, `stage1-snags`) sit on **`cursor/wf-work-session-2026-12-09`** history (`180d292a` area). Their firesale work is journal-only; older commits on those branches contain wf code, but **this index flags only what the firesale delta touched**.

---

## Branch inventory (20)

### `firesale/book-setup-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `8b673f9af325a503ca6c347d83124ef1b42dc004` |
| **Journal adds** | `book-setup/WALKTHROUGH.md` (1) |
| **Scratch adds** | none |
| **Also on branch** | `docs/design/wm-research/` (RESEARCH, TEMPLATES, SOURCES — html + md) |
| **wf source / core page / v17** | no / no / no |
| **Report summary** | Plain walk-through of how a book is set up from WM research templates and Stage 2 cores; proposal only, not seated. |

### `firesale/doc-audit-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `277737fbf4fe1a4acd38cecb176cb2aa2651ba8a` |
| **Journal adds** | `doc-audit/REPORT.md` (1) |
| **Scratch adds** | `scratch/doc-audit/` — Rust link checker, outputs under `out/` (14 files) |
| **wf source / core page / v17** | **yes** (kernel `00.00.00.0057.workflow-loop.01.draft.md` link fix) / no / **yes (modified Gemini pack copy — do not merge)** |
| **Report summary** | Repo-wide link, pin, branch, and terminology audit; 198 broken links remain after safe fixes; cleanup list for Matthew; long artifacts in `scratch/doc-audit/`. |

### `firesale/newcomer-walkthrough-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `673e7029c95dcfafbe001810c418ac946140f7eb` |
| **Journal adds** | `newcomer/` — WALKTHROUGH, glossary, phase notes, proposed HOWTO, transcripts (41 files) |
| **Scratch adds** | none |
| **wf source / core page / v17** | no / no / no |
| **Report summary** | Newcomer played through HOWTO on wf-work session pin; compared prompts to Stage 2 designs; no wf code changed in the firesale commits. |

### `firesale/page-kinds-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `3ef645d3bd966a2ae67126ca9dee59c6a1a55a19` |
| **Journal adds** | `page-kinds/CATALOG.md` (1) |
| **Scratch adds** | none |
| **wf source / core page / v17** | no / no / no |
| **Report summary** | Catalog of page kinds a book needs and how compute templates relate; fire-sale survey, no core pages edited. |

### `firesale/page-kinds-check-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `8dc5514544e469ef7b1b02a44cebea310df82eae` |
| **Journal adds** | `page-kinds-check/CHECK.md`, `page-kinds/CATALOG.md` (2) |
| **Scratch adds** | none |
| **wf source / core page / v17** | no / no / no |
| **Report summary** | Checker report on the page-kinds catalog against WM research and Stage 2 cores. |

### `firesale/pong-spike-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `c8602abefaeebf5905e7618cbfb83edaac575893` |
| **Journal adds** | `pong-spike/PHASE-1-READING.md`, `pong-spike/REPORT.md` (2) |
| **Scratch adds** | `scratch/pong-spike/` — `pong.html`, tests (4 files) |
| **wf source / core page / v17** | no / no / no |
| **Report summary** | Practice pong spike; not a pack or ruling; documents reading phase and playable scratch game. |

### `firesale/stage1-checklist-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `b6084dcee20c2b53dfc9d6f8e9fa24bb8406ee71` |
| **Journal adds** | `stage1-checklist/CHECKLIST.md` (1) |
| **Scratch adds** | none |
| **wf source / core page / v17** | no / no / no |
| **Report summary** | Windows checklist for Matthew to verify `wf work` on practice pack 05.01. |

### `firesale/stage1-snags-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `259198184b0e4acddda891b5e9c617053615b624` |
| **Journal adds** | `stage1-snags/COMPARE.md` plus full `newcomer/` tree inherited from walkthrough branch (42 journal files) |
| **Scratch adds** | none |
| **wf source / core page / v17** | no / no / no |
| **Report summary** | Compares Stage 1 snags vs HOWTO and newcomer notes; report only, no HOWTO or wf edits on this pass. |

### `firesale/stage2-plan-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `d132c9b4ad3c2c83accf3498264e295b40f9cd5e` |
| **Journal adds** | `stage2-plan/PLAN.md`, `SAME-DAY.md`, eight `work-orders/WO-S2-*.md` (10) |
| **Scratch adds** | none |
| **wf source / core page / v17** | no / no / no |
| **Report summary** | Queued Stage 2 plan for **Workshop Manager** (four goals, bands, work orders); explicitly **no lock built**; lock the door deferred per 2026-12-09 ruling. |

### `firesale/stage2-plan-check-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `ea21577a54028fa050ddd20668e20344ac709905` |
| **Journal adds** | `stage2-plan-check/CHECK.md` plus full stage2-plan tree (11) |
| **Scratch adds** | none |
| **wf source / core page / v17** | no / no / no |
| **Report summary** | Checker pass on Stage 2 queued plan vs Stage 2 cores list and decisions. |

### `firesale/stage3-framing-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `c82f8be615812ae6ba50961ed3e0045eea256edd` |
| **Journal adds** | `stage3-framing/FRAMING.md` (1) |
| **Scratch adds** | none |
| **wf source / core page / v17** | no / no / no |
| **Report summary** | Plain-words framing for Stage 3 core pages; survey only, cores not edited. |

### `firesale/stage4-5-framing-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `af646ef189d4f4067d6e23aa9edee8e98bc08b59` |
| **Journal adds** | `stage4-5-framing/FRAMING.md` (1) |
| **Scratch adds** | none |
| **wf source / core page / v17** | no / no / no |
| **Report summary** | Framing survey for Stage 4 and 5 core designs; no locks or enforcement. |

### `firesale/stage6-7-framing-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `7bf921e9f6432be28a608eac088d3e243a657dc3` |
| **Journal adds** | `stage6-7-framing/FRAMING.md` (1) |
| **Scratch adds** | none |
| **wf source / core page / v17** | no / no / no |
| **Report summary** | Framing survey for Stage 6 and 7; cites cores at `06a75717`, passes still parked. |

### `firesale/stage8-9-framing-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `d26b07e1d46e118111f37754460608c136625a97` |
| **Journal adds** | `stage8-9-framing/FRAMING.md` (1) |
| **Scratch adds** | none |
| **wf source / core page / v17** | no / no / no |
| **Report summary** | Framing survey for Stages 8–9; plain words only. |

### `firesale/stale-lock-wording-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `3903f1b7f26f988899d6c10173098b83446bbd0a` |
| **Journal adds** | `stale-lock-wording/INVENTORY.md` (1) |
| **Scratch adds** | none |
| **wf source / core page / v17** | no / no / no |
| **Report summary** | Inventory of docs that still say Stage 2 “locks the door”; cross-checks 2026-12-09 WM vs lock-the-door move. |

### `firesale/storage-research-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `ba2e84af75cc016658a675670aff84d3ea1b02e6` |
| **Journal adds** | `storage-research/` — reading, survey, page map, **crash-test plan**, commit record, `REPORT.md` (6) |
| **Scratch adds** | none |
| **wf source / core page / v17** | no / no / no |
| **Report summary** | Stage 4 storage research; cores read not edited; includes crash-test **plan** (separate `storage-crash-tests` firesale branch not pushed). |

### `firesale/wf-hostile-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `60a3c9422065966b5b02abac617026e5cd1fd618` |
| **Journal adds** | `wf-hostile/REPORT.md`, `wf-hostile/repro/*.sh` (18) |
| **Scratch adds** | none |
| **wf source / core page / v17** | **yes** — adds ignored `tests/firesale_hostile.rs` (documents defects; does not fix `src/`) / no / no |
| **Report summary** | Hostile wf fire sale: repro scripts and report; built wf from wf-work session; no `src/` changes in firesale commits. |

### `firesale/wf-source-map-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `3d201190e368e4429230669a41dda45ef6e644a1` |
| **Journal adds** | `wf-map/WF-SOURCE-MAP.md`, `WF-SOURCE-MAP.html` (2) |
| **Scratch adds** | none |
| **wf source / core page / v17** | no (map is documentation only) / no / no |
| **Report summary** | Plain-words map of wf modules, commands, tests, dead code, and a change cookbook; base wf-work session `180d292a`. |

### `firesale/why-collector-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `e154d06d43a13cd7a410e0ffbb589777f35c1bbf` |
| **Journal adds** | `why-collector/READ-NOTES.md`, `DESIGN-ALTERNATIVES.md` (2) |
| **Scratch adds** | `scratch/why-collector-spike/` Rust spike + page fixtures (24 files) |
| **wf source / core page / v17** | no / no / no |
| **Report summary** | Reading notes and design alternatives for a “why” collector; scratch prototype, not seated. |

### `firesale/wm-research-review-2026-12-10`

| Field | Value |
|-------|-------|
| **Tip** | `dba110c7879941a481a70b2c3f9c95e65a4a3f3c` |
| **Journal adds** | `wm-research-review/REVIEW.md` (1) |
| **Scratch adds** | none |
| **Also on branch** | `docs/design/wm-research/` (same pack as book-setup source) |
| **wf source / core page / v17** | no / no / no |
| **Report summary** | Checker review of WM research branch against Stage 2 cores, rulings, and decisions index. |

---

## Quick reference — merge hygiene

| Branch | Merge note |
|--------|------------|
| `doc-audit` | **Block** until v17 Gemini-pack edits are dropped or moved off v17 paths. |
| All others | No v17 edits on canonical design path; no core page edits flagged. Review wf-hostile ignored tests and doc-audit kernel workflow link fix separately. |

---

*End of index. Model: Cursor (checker).*
# Overnight fire-sale — morning summary

**Date:** 10 Dec 2026  
**Checker:** Cursor (checker), report for Prima and Matthew (Director).  
**Read:** every `origin/firesale/*` head on origin (`git ls-remote origin 'refs/heads/firesale/*'`).  
**Branch count:** **37** on origin after this push (`git ls-remote origin 'refs/heads/firesale/*'`).  
**Starting ref for this branch:** `firesale/index-2026-12-10` @ `4dd4d3b60c193107f0c90b193f27d2de3c5ffcf3`.  
**This branch:** `firesale/night-summary-2026-12-10` @ `622bba9b0b2f03acbde87b2e01fb23df980eaaa8` (tip advances if this file is edited again).

Report only. Nothing here opens a pass, seats a page, or merges work.

---

## Headline for Matthew

Overnight work mostly **frames and queues** Stage 2 (Workshop Manager) and **surveys** later stages.  
There is a **queued Stage 2 plan**, a **static WM board spike** in scratch, and **checker passes** on research, plans, and wf docs.  
**wf** was exercised with hostile repros; **no seated fixes** landed on `src/`.  
**Doc audit** fixed many links but **touched the Gemini-pack v17 copy** — leave that branch unmerged until that is split off.  
The **earlier firesale index** listed **20** branches and said **wm-board-spike** and **storage-crash-tests** were not on origin. Both are pushed now. **`stage2-work-orders-check-2026-12-10`** landed on origin during this checker pass.

Matthew’s four goals from **9 Dec 2026** stay the north star: start WM, show the board, sign-in, connect wf read paths. **Lock the door** stays on a **later unnamed stage**.

---

## Every firesale branch (remote)

For each branch: tip commit (full SHA from origin), primary report path, short finding, proposal?

| Branch | Tip commit | Report path | Finding | Proposal? |
|--------|------------|-------------|---------|-----------|
| `firesale/book-setup-2026-12-10` | `8b673f9af325a503ca6c347d83124ef1b42dc004` | `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` | Plain walk-through of two books, templates, and how WM reads wf. Aligns with rulings; not seated. | **Yes** |
| `firesale/book-setup-check-2026-12-10` | `70aa8972a9370d19e167d6c6a7a94600016fb3b7` | `docs/journal/firesale-2026-12-10/book-setup-check/CHECK.md` | Checker: walk-through matches rulings; soft gap on desk axioms; no conflicts. | No (check) |
| `firesale/doc-audit-2026-12-10` | `277737fbf4fe1a4acd38cecb176cb2aa2651ba8a` | `docs/journal/firesale-2026-12-10/doc-audit/REPORT.md` | Link/pin/terminology audit; **198** broken links remain; safe fixes applied; edits **Gemini-pack v17 copy** and one kernel workflow link. | No (audit + fixes) |
| `firesale/index-2026-12-10` | `4dd4d3b60c193107f0c90b193f27d2de3c5ffcf3` | `docs/journal/firesale-2026-12-10/index/INDEX.md` | Inventory of **20** branches; merge hygiene; **stale now** on branch count and missing pushes. | No (index) |
| `firesale/morning-reading-2026-12-10` | `0bc0ad20a19c926e83ed4916209c9ba61c809eea` | `docs/journal/firesale-2026-12-10/morning-reading/READING.md` | Ordered reading list for Matthew across cores, research, plan, spikes. **Wording slip** on Stage 2 overview (see catches). | No (guide) |
| `firesale/newcomer-howto-check-2026-12-10` | `51419142fceb9699165b0f985b2558b0aa0f9871` | `docs/journal/firesale-2026-12-10/newcomer-howto-check/CHECK.md` | Proposed HOWTO is draft-only; more complete than shipped HOWTO but overshoots Stage 1. | No (check) |
| `firesale/newcomer-walkthrough-2026-12-10` | `673e7029c95dcfafbe001810c418ac946140f7eb` | `docs/journal/firesale-2026-12-10/newcomer/WALKTHROUGH.md` | Newcomer played HOWTO on wf-work session; stuck points (shell, WF_ROOT, job box); proposes HOWTO; wf unchanged. | **Yes** (proposed HOWTO) |
| `firesale/page-kinds-2026-12-10` | `3ef645d3bd966a2ae67126ca9dee59c6a1a55a19` | `docs/journal/firesale-2026-12-10/page-kinds/CATALOG.md` | Catalog of page kinds and compute templates; records conflicts; no core edits. | **Yes** |
| `firesale/page-kinds-check-2026-12-10` | `8dc5514544e469ef7b1b02a44cebea310df82eae` | `docs/journal/firesale-2026-12-10/page-kinds-check/CHECK.md` | Checker: catalog matches rulings; main gap is desk axioms (R6). | No (check) |
| `firesale/parked-questions-2026-12-10` | `2b235892b323e722d77302592225eb0f833896a2` | `docs/journal/firesale-2026-12-10/parked-questions/PARKED.md` | Collector of Director questions from overnight docs; **does not decide**; notes lock-the-door stage name is deferred. | No (collector) |
| `firesale/pong-review-2026-12-10` | `ab4fc4c1b327f5f86cabd7cafed98ba0e272c8ec` | `docs/journal/firesale-2026-12-10/pong-review/REVIEW.md` | Checker rerun of pong spike tests; practice only. | No (check) |
| `firesale/pong-spike-2026-12-10` | `c8602abefaeebf5905e7618cbfb83edaac575893` | `docs/journal/firesale-2026-12-10/pong-spike/REPORT.md` | Practice Paddle Rally page in scratch; not workflow work. | No (practice spike) |
| `firesale/stage1-checklist-2026-12-10` | `b6084dcee20c2b53dfc9d6f8e9fa24bb8406ee71` | `docs/journal/firesale-2026-12-10/stage1-checklist/CHECKLIST.md` | Windows PowerShell steps for Matthew to verify `wf work` on pack 05.01. | No (checklist) |
| `firesale/stage1-snags-2026-12-10` | `259198184b0e4acddda891b5e9c617053615b624` | `docs/journal/firesale-2026-12-10/stage1-snags/COMPARE.md` | Compares HOWTO, newcomer notes, and checklist; Stage 1 can finish if shell and WF_ROOT are right. | No (compare) |
| `firesale/stage2-plan-2026-12-10` | `d132c9b4ad3c2c83accf3498264e295b40f9cd5e` | `docs/journal/firesale-2026-12-10/stage2-plan/PLAN.md` | Queued WM plan: 8 sets, 29 passes, 11 Director questions, 8 work orders; **no lock built**. | **Yes** (queue) |
| `firesale/stage2-plan-check-2026-12-10` | `ea21577a54028fa050ddd20668e20344ac709905` | `docs/journal/firesale-2026-12-10/stage2-plan-check/CHECK.md` | Checker: sets 1–6 cover all four goals; sets 7–8 wait on `wf build` and a separate yes. | No (check) |
| `firesale/stage2-work-orders-check-2026-12-10` | `102b6d317772387ad3ebc7a0683a157b3939e49e` | `docs/journal/firesale-2026-12-10/stage2-work-orders-check/CHECK.md` | Checker: eight work orders match four goals; WM spike rehearses goals 2–4 on fixture; no lock passes. | No (check) |
| `firesale/stage3-framing-2026-12-10` | `c82f8be615812ae6ba50961ed3e0045eea256edd` | `docs/journal/firesale-2026-12-10/stage3-framing/FRAMING.md` | Plain-words Stage 3 core survey; passes parked; cores not edited. | **Yes** (framing) |
| `firesale/stage3-framing-check-2026-12-10` | `dbba9e1f4a5886be77c99a16b2a37a72469177cb` | `docs/journal/firesale-2026-12-10/stage3-framing-check/CHECK.md` | One stale lock-the-door line in framing; Stage 3 cores still say Stage 2 locks door in places. | No (check) |
| `firesale/stage4-5-framing-2026-12-10` | `af646ef189d4f4067d6e23aa9edee8e98bc08b59` | `docs/journal/firesale-2026-12-10/stage4-5-framing/FRAMING.md` | Stage 4 safe storage and Stage 5 compute framing; lists stale roadmap lock wording. | **Yes** (framing) |
| `firesale/stage4-5-framing-check-2026-12-10` | `89060c4d85f6b03e7b90d0329426f63f8151a405` | `docs/journal/firesale-2026-12-10/stage4-5-framing-check/CHECK.md` | Matches page thousands; gaps vs storage research (torn tail, in-place replace, SVG typo). | No (check) |
| `firesale/stage6-7-framing-2026-12-10` | `7bf921e9f6432be28a608eac088d3e243a657dc3` | `docs/journal/firesale-2026-12-10/stage6-7-framing/FRAMING.md` | Stage 6–7 survey; carries 2026-12-09 WM reframe; lists stale roadmap lines. | **Yes** (framing) |
| `firesale/stage6-9-framing-check-2026-12-10` | `fcfe8ec28ab54d599212aac4849a359258714042` | `docs/journal/firesale-2026-12-10/stage6-9-framing-check/CHECK.md` | Stage 6–9 framing matches page-space map; does not seat passes. | No (check) |
| `firesale/stage8-9-framing-2026-12-10` | `d26b07e1d46e118111f37754460608c136625a97` | `docs/journal/firesale-2026-12-10/stage8-9-framing/FRAMING.md` | Stage 8 whole Workshop and Stage 9 bench survey; no Stage 8/9 core still says Stage 2 = lock. | **Yes** (framing) |
| `firesale/stale-lock-wording-2026-12-10` | `3903f1b7f26f988899d6c10173098b83446bbd0a` | `docs/journal/firesale-2026-12-10/stale-lock-wording/INVENTORY.md` | Inventory of docs that still tie lock-the-door to Stage 2; supports WM reframe. | No (inventory) |
| `firesale/storage-research-2026-12-10` | `ba2e84af75cc016658a675670aff84d3ea1b02e6` | `docs/journal/firesale-2026-12-10/storage-research/REPORT.md` | Stage 4 storage read-only research; crash-test **plan** written, not built on this branch. | No (research) |
| `firesale/storage-crash-tests-2026-12-10` | `307c75fd60f25a8d207b885b1616dc33a36b7edf` | `docs/journal/firesale-2026-12-10/storage-crash-tests/RESULTS.md` | Stand-in harness on disposable files; supports torn-tail default; not VM power cut. | No (stand-in tests) |
| `firesale/wf-hostile-2026-12-10` | `60a3c9422065966b5b02abac617026e5cd1fd618` | `docs/journal/firesale-2026-12-10/wf-hostile/REPORT.md` | Hostile wf runs; HOWTO loop twice OK; defects documented; ignored tests in branch. | No (findings) |
| `firesale/wf-hostile-groups-2026-12-10` | `182ed55a4494b73076355fce52c91467c58efd63` | `docs/journal/firesale-2026-12-10/wf-hostile-groups/GROUPS.md` | Groups hostile findings; Stage 1 loop blockers vs later hardening; no wf edits. | No (grouping) |
| `firesale/wf-map-check-2026-12-10` | `0325e76055b7ac1b92a09a1de6376f2c5f68687a` | `docs/journal/firesale-2026-12-10/wf-map-check/CHECK.md` | Confirms WF source map claims (e.g. blank templates version 5 vs comment 4). | No (check) |
| `firesale/wf-source-map-2026-12-10` | `3d201190e368e4429230669a41dda45ef6e644a1` | `docs/journal/firesale-2026-12-10/wf-map/WF-SOURCE-MAP.md` | Module map and change cookbook for wf on wf-work session pin. | No (map) |
| `firesale/why-collector-2026-12-10` | `e154d06d43a13cd7a410e0ffbb589777f35c1bbf` | `docs/journal/firesale-2026-12-10/why-collector/READ-NOTES.md` (+ `DESIGN-ALTERNATIVES.md`) | Why-collector reading and design alternatives; Rust scratch spike. | **Yes** (design spike) |
| `firesale/why-collector-review-2026-12-10` | `db038b2e688f304b8f41a405083fcf02f1b9bd4d` | `docs/journal/firesale-2026-12-10/why-collector-review/REVIEW.md` | Checker: spike tests pass; no store choice seated. | No (check) |
| `firesale/wm-board-spike-2026-12-10` | `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` | `docs/journal/firesale-2026-12-10/wm-board-spike/REPORT.md` | Static WM board + local sign-in label; fixture logs from wf; 16/16 check-board match. | **Yes** (scratch spike) |
| `firesale/wm-board-review-2026-12-10` | `82142e7393dd7570abe439b979bccc2e179828f7` | `docs/journal/firesale-2026-12-10/wm-board-review/REVIEW.md` | Checker reran check-board OK; flags stale **ddbcd91c** tip line in builder report. | No (check) |
| `firesale/wm-research-review-2026-12-10` | `dba110c7879941a481a70b2c3f9c95e65a4a3f3c` | `docs/journal/firesale-2026-12-10/wm-research-review/REVIEW.md` | WM research vs four goals and Stage 2 cores; parked P1–P4 listed, not decided. | No (check) |
| `firesale/night-summary-2026-12-10` | `622bba9b0b2f03acbde87b2e01fb23df980eaaa8` | `docs/journal/firesale-2026-12-10/night-summary/SUMMARY.md` | This morning rollup for Prima and Matthew. | No (summary) |

---

## 1. What helps Stage 2 (Workshop Manager)

Matthew’s **four goals** from **2026-12-09** map cleanly to overnight **queue and spike** work.

**Goal 1 — start WM without commands.**  
`firesale/stage2-plan-2026-12-10` queues shell work (local browser page is the proposed default).  
`firesale/wm-board-spike-2026-12-10` proves a **file://** scratch page opens with embedded fixture data.  
`firesale/book-setup-2026-12-10` and `firesale/page-kinds-2026-12-10` explain what the board is looking at (two books, page kinds).

**Goal 2 — show the board.**  
The WM board spike renders step, **claimed by**, lock holder, and **next** from folded logs.  
`firesale/stage2-plan-check-2026-12-10` and `firesale/stage2-work-orders-check-2026-12-10` tie board pages and work orders to the four goals.  
`firesale/wf-source-map-2026-12-10` points builders at where `wf board` logic lives.

**Goal 3 — sign-in.**  
The spike uses a **local, not secured** name plus open claims from the log.  
The queued plan and WM research review describe the same split (viewer label vs wf actor).

**Goal 4 — connect wf.**  
Spike data is exported from pinned wf logs; `check-board.mjs` matches `wf board`.  
Plan sets 3–4 extend read paths; pin `f8ae3863` is enough for queued sets 1–6 per plan check.

**Background that supports WM without blocking Stage 1.**  
`wm-research-review`, `book-setup-check`, `page-kinds-check`, and `stale-lock-wording` keep language aligned with **WM first, lock later**.  
`morning-reading-2026-12-10` is the single path through these artifacts.

**Stage 1 still matters.**  
`stage1-checklist`, `stage1-snags`, and `newcomer-walkthrough` support Matthew verifying `wf work` before WM execution passes open.

---

## 2. What is stale or wrong in a report

**Doc audit and v17.**  
Confirmed: `firesale/doc-audit-2026-12-10` changes link paths in `docs/review/gemini-pack-2026-12-01/02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`.  
Canonical v17 under `docs/design/` is not the edit target. **Do not merge** doc-audit until those edits are reverted or moved off v17 paths.

**Firesale index branch count.**  
`firesale/index-2026-12-10` says **20** branches and that **wm-board-spike** and **storage-crash-tests** were not pushed.  
Origin now has **37** `firesale/*` heads. Both branches the index called missing are on origin at `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` and `307c75fd60f25a8d207b885b1616dc33a36b7edf`.

**Morning reading order.**  
`morning-reading/READING.md` calls the Stage 2 overview HTML the **“seated design frame”** in one sentence.  
The same section correctly says cores are **proposal, not seated**. Treat the seated line as a **wording slip**; follow the proposal labels.

**WM board spike report tip.**  
`wm-board-spike/REPORT.md` lists branch tip **`ddbcd91c`**.  
Remote tip is **`f1a70ad969c9a7c1f9a684422a7401d1dc723a28`**.  
`wm-board-review` documents the mismatch; trust **`f1a70ad9`** for the spike branch tip.

**Other drift called out in checker passes (not fixed here).**  
Stage 3 framing still has one line that treats lock-the-door as Stage 2 work.  
Roadmap and some Stage 3–7 cores still say Stage 2 locks the door; `stale-lock-wording` inventories them.  
`parked-questions` counted **31** heads when written; collector brief is behind the final push count.  
Doc audit: decision index table totals disagree with its summary line; many wf pin strings are stale in prose.

---

## 3. What stays for later

Matthew asked for **framing first** on **2026-12-09** (`t813u`).

**Hardening and enforcement stay out of tonight’s queue.**  
wf hostile defects, guards, refusal tests, Prime-only close proofs, and path/hostile edge cases are **documented**, not fixed.  
`wf-hostile-groups` separates **loop blockers** from **later hardening**.

**Lock the door stays off Stage 2.**  
Moved to a **later stage with no name yet**.  
Do not assign that stage in this summary.  
Queued plan and spikes **do not build** the lock.

**Stage 3–9 execution passes stay parked.**  
Framing journals survey cores only.  
Checks confirm **proposal, not seated** and **passes parked**.

**Storage engine work stays framed.**  
`storage-research` is reading; crash-tests are **stand-ins**, not seated five-step writer or VM power cut.

**Why collector and pong stay side experiments.**  
Scratch spikes only; not wired into wf or WM.

**Parked Director questions stay parked.**  
Collectors and reviews **list** P1–P4 and plan questions; **no decisions** in this fire-sale set.

**Doc-audit merge** waits on v17-pack hygiene.

---

## Main catches (short)

| Catch | Status |
|-------|--------|
| Gemini-pack **v17 copy** edited on doc-audit branch | **Confirmed** — block merge |
| Index said **20** branches; **wm-board-spike** / **storage-crash-tests** “not pushed” | **Stale** — **35** on origin now |
| Morning reading called Stage 2 overview **seated** | **Wording slip** — cores are proposal |
| Board spike **REPORT** tip **ddbcd91c** vs remote **f1a70ad9** | **Confirmed** — review documents it |
| Stage 2 = **Workshop Manager**; **lock the door** later unnamed stage | **Confirmed** across plan and spikes |

---

*Model: Cursor (checker)*
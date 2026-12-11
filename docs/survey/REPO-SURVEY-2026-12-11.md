# Workshop repo survey — 2026-12-11

Read-only survey of `Amalgamour/Workshop`. Classifications are **proposals only**. No existing branch, PR, issue, or tag was changed. PRs #8, #9, and #11–#64 stay on hold for Matthew (recommend only).

Survey branch: `cursor/repo-survey-2026-12-11` (based on `prima/build`).

## Summary

- Remote heads counted: **447** (via `git ls-remote --heads`).
- Open PRs: **62** (62); closed PRs returned by API: **2** (#10 merged, #1 closed unmerged).
- Packs/passes parsed from `packs` log: **70** pass rows across pages; **59** closed, **8** withdrawn, **1** stuck at `pack` (0418), **1** left `open` after return+elevate (0427).

### Counts by class (all remotes)

| Class | Count | Meaning |
|---|---:|---|
| KEEP | 6 | proposal |
| MINE | 127 | proposal |
| CLOSE-OUT | 17 | proposal |
| SUPERSEDED | 147 | proposal |
| JUNK | 144 | proposal |
| REVIEW | 6 | proposal |

Non-firesale (150): CLOSE-OUT=17, JUNK=4, KEEP=6, MINE=105, REVIEW=6, SUPERSEDED=12

Firesale (297): JUNK=140, MINE=22, SUPERSEDED=135

### Top 10 things of value at risk

| # | Where | What | Mine these | Land / next |
|---:|---|---|---|---|
| 1 | `cursor/wstat-core-2026-12-10` | Workstation core v3.0 + night team close + demo/ws.py | `docs/design/cores/workstation/**, demo/workstation/**` | Land on design line / prima after Matthew OK |
| 2 | `cursor/workshop-core-layered-2026-12-10 + layered-intelligence-combined` | Layered Intelligence core v1.1 (clay folded) | `docs/design/cores/layered-intelligence/**` | Land with clay research |
| 3 | `cursor/clay-experience-research-2026-12-10` | Clay Draft 02 proof plan + improved synthesis | `docs/design/layered-intelligence/CLAY-*, team/RESEARCHER-*` | Compare to research/reference Clay-02; mine deltas |
| 4 | `cursor/template-grammar-2026-12-11` | tg-0.1 pack/return why slots + labs results | `docs/design/template-grammar/**, demo/workstation/ws-grammar.py, labs/results` | Newest tip; includes lab board |
| 5 | `cursor/layered-labs-check-2026-12-10` | Checker follow-up on labs/cores/wstat | `checker commits on layered line` | Fold rulings into landed design |
| 6 | `gbtest/wf-rewrite-2026-12-08 #8 HOLD` | CURSOR-WF-REWRITE Phases A–F design/packs | `docs/plan/cursor-wf-rewrite-0445-0449/**` | Matthew hold — recommend only |
| 7 | `cursor/wf-work-session-2026-12-09 #38 HOLD` | wf work/show for Matthew worker session | `docs/plan/wf-work/**, src/work.rs, src/show.rs` | Mine into wf after hold lifts |
| 8 | `cursor/wm-research-2026-12-09 #41 HOLD` | Workshop Manager research/design | `docs/design/cores/stage2 WM goals + research notes` | Stage 2 line |
| 9 | `cursor/stage2-cores-review-2026-12-09 #40 HOLD` | REVIEW-1..23 stage core reviews | `docs/design/cores/stage*/REVIEW-*.md` | Archive with cores tip |
| 10 | `firesale clusters #42–#64 HOLD` | storage, why-collector, wf map, parked Qs, live-board trials | `per-PR docs on firesale/*` | Skim → research or delete |

### Method notes

- Dates/authors/trailers: from fetched tips for all **non-firesale** heads + 20 firesale samples; remaining firesale classified from name + open PR metadata without full fetch (lean).
- Ahead/behind vs `prima/build`: many Dec 9–11 `cursor/*` tips share **no merge-base** with current `prima/build` / `wf` (pre-rewrite lineage). For those, file lists use tip commit walks and/or two-dot tree diff; treat large `.workshop/logs` deltas as lineage noise.
- Duplicate content: workstation wave branches superseded by `cursor/wstat-core-2026-12-10`; early layered-* waves superseded by `layered-intelligence-combined` / `workshop-core-layered`.

## Open PRs

| PR | Hold? | Head | Title | Updated (UTC) |
|---:|---|---|---|---|
| #2 | active | `cloud/wf-why-first` | spec: why-first trial and decline outlet for wf packs | 2026-11-29 |
| #3 | active | `cloud/stage2-spec-kit-2026-11-29` | P4 draft: Stage 2+ spec kit (registry, templates, SeqAddr amendment, 0 | 2026-11-29 |
| #4 | active | `cloud/check-p5-2026-11-29` | P5 check: Stage 1 repack kit (PASS WITH FIXES) | 2026-11-29 |
| #5 | active | `cloud/check-p4-2026-11-29` | P4 check: Stage 2+ spec kit (PASS WITH FIXES) | 2026-11-29 |
| #6 | active | `cloud/0424-book-board-candidate-2026-11-29` | 0424 book board candidate: holder, step, next | 2026-11-29 |
| #7 | active | `gbtest/subprime-plan-2026-12-08` | GB-SUBPRIME-PLAN-01: v17 build plan (draft pages 0430–0439) | 2026-12-08 |
| #8 | HOLD | `gbtest/wf-rewrite-2026-12-08` | CURSOR-WF-REWRITE-01: design rewrite 0445–0449 (Phases A–F) | 2026-12-08 |
| #9 | HOLD | `gbtest/wf-design-test-2026-12-08` | CURSOR-WF-TEST-01 round 1: wf design is ready after fixes | 2026-12-08 |
| #11 | HOLD | `gbtest/wf-sublead-test-2026-12-09` | Sub-lead wf trial CURSOR-WF-SUBLEAD-TEST-01 (wf @ f8ae3863) | 2026-12-09 |
| #12 | HOLD | `cursor/s1-set-01-02-report-a5dd` | docs: S1-SET-01-02 sub-lead report (SET-02; 0423 deferred t813u) | 2026-12-09 |
| #13 | HOLD | `cursor/s1-framing-01-1bf8` | docs: CURSOR-S1-FRAMING-01 framing loop report (S1-SET-16/17) | 2026-12-09 |
| #14 | HOLD | `cursor/check-s1-framing-01-2026-12-09` | docs: CURSOR-CHECK-S1-FRAMING-01 checker report (0498 pass 05.01 pass) | 2026-12-09 |
| #15 | HOLD | `cursor/s1-framing-02-report-a48d` | docs: CURSOR-S1-FRAMING-02 report (0413 WORK-ORDER + 0498 MVP evidence | 2026-12-09 |
| #16 | HOLD | `cursor/check-s1-framing-02-2026-12-09` | docs: CURSOR-CHECK-S1-FRAMING-02 (0413 + 0498 pass 05.02) | 2026-12-09 |
| #17 | HOLD | `cursor/s1-framing-03-report-a48d` | CURSOR-S1-FRAMING-03: 0498.05.03 MVP §4 evidence (report) | 2026-12-09 |
| #18 | HOLD | `cursor/check-s1-framing-03-2026-12-09` | CURSOR-CHECK-S1-FRAMING-03: independent check of 0498.05.03 MVP §4 evi | 2026-12-09 |
| #19 | HOLD | `cursor/check-s1-set-02-2026-12-09` | docs: CURSOR-CHECK-S1-SET-02 independent checker report | 2026-12-09 |
| #20 | HOLD | `cursor/s1-framing-04-report-a48d` | CURSOR-S1-FRAMING-04: 0498.05.04 — complete partial MVP §4 criteria 3, | 2026-12-09 |
| #21 | HOLD | `cursor/check-s1-framing-04-2026-12-09` | CURSOR-CHECK-S1-FRAMING-04: independent check of 0498.05.04 | 2026-12-09 |
| #22 | HOLD | `cursor/s1-framing-05-report-a48d` | docs: CURSOR-S1-FRAMING-05 report — 0498 pass 05.05 | 2026-12-09 |
| #23 | HOLD | `cursor/check-s1-framing-05-2026-12-09` | CURSOR-CHECK-S1-FRAMING-05: independent check 0498.05.05 | 2026-12-09 |
| #24 | HOLD | `cursor/s1-framing-06-report-a48d` | docs: CURSOR-S1-FRAMING-05R report — 0498 redo (05.07) | 2026-12-09 |
| #25 | HOLD | `cursor/check-s1-framing-07-2026-12-09` | CURSOR-CHECK-S1-FRAMING-07 — independent check pass 05.07 (fail) | 2026-12-09 |
| #26 | HOLD | `cursor/s1-framing-08-report-a48d` | docs: CURSOR-S1-FRAMING-08 report — 0498 pass 05.08 | 2026-12-09 |
| #27 | HOLD | `cursor/check-s1-framing-08-2026-12-09` | docs: CURSOR-CHECK-S1-FRAMING-08 independent check (0498.05.08) | 2026-12-09 |
| #28 | HOLD | `cursor/s1-framing-09-report-a48d` | docs: CURSOR-S1-FRAMING-09 report + WF-CHAIN — 0498 pass 05.09 | 2026-12-09 |
| #29 | HOLD | `cursor/check-s1-framing-09-2026-12-09` | docs: CURSOR-CHECK-S1-FRAMING-09 (0498.05.09) | 2026-12-09 |
| #30 | HOLD | `cursor/s1-framing-10-report-a48d` | CURSOR-S1-FRAMING-10: 0498 pass 05.10 report (MVP crit 9) | 2026-12-09 |
| #31 | HOLD | `cursor/check-s1-framing-10-2026-12-09` | CURSOR-CHECK-S1-FRAMING-10: independent check on 0498.05.10 (crit 9 pa | 2026-12-09 |
| #32 | HOLD | `cursor/s1-framing-11-report-a48d` | CURSOR-S1-FRAMING-11: 0498 pass 05.11 report (MVP crit 9 redo) | 2026-12-09 |
| #33 | HOLD | `cursor/check-s1-framing-11-2026-12-09` | CURSOR-CHECK-S1-FRAMING-11: independent check on 0498.05.11 (crit 9 sc | 2026-12-09 |
| #34 | HOLD | `cursor/fenton-lab-plan-2026-12-09` | Plan: Fenton Lab Thoth local setup and assist path (CURSOR-FENTON-PLAN | 2026-12-09 |
| #35 | HOLD | `cursor/s1-crit10-0405-report-a48d` | CURSOR-S1-CRIT10-01: 0405 pass 05.01 report (MVP crit 10) | 2026-12-09 |
| #36 | HOLD | `cursor/check-s1-crit10-0405-2026-12-09` | CURSOR-CHECK-S1-CRIT10-0405: independent check on 0405.05.01 (crit 10  | 2026-12-09 |
| #37 | HOLD | `cursor/s1-set03-0424-report-2026-12-09` | SET-03: 0424 pass 05.04 report (MVP crit 6 board verification) | 2026-12-09 |
| #38 | HOLD | `cursor/wf-work-session-2026-12-09` | feat(wf): wf work and wf show for Matthew's worker session | 2026-12-10 |
| #39 | HOLD | `cursor/stage2-cores-2026-12-09` | Stage 2 core designs: Lock the door (framing) | 2026-12-10 |
| #40 | HOLD | `cursor/stage2-cores-review-2026-12-09` | docs(stage6): REVIEW-9 — Stage 6 batch 2 @ 1ab4fa1d | 2026-12-10 |
| #41 | HOLD | `cursor/wm-research-2026-12-09` | Workshop Manager research and design (2nd line of work) | 2026-12-10 |
| #42 | HOLD | `firesale/storage-research-2026-12-10` | Stage 4 storage research, 10 Dec 2026 | 2026-12-10 |
| #43 | HOLD | `firesale/stage2-plan-2026-12-10` | Stage 2 queued plan: Workshop Manager, ready the day Stage 1 is a go | 2026-12-10 |
| #44 | HOLD | `firesale/why-collector-2026-12-10` | Why collector: three stores, scored, and a plain-file Rust spike | 2026-12-10 |
| #45 | HOLD | `firesale/pong-spike-2026-12-10` | Practice spike: Paddle Rally rules page (10 Dec) | 2026-12-10 |
| #46 | HOLD | `firesale/doc-audit-2026-12-10` | Doc audit for Dec 10: broken links, stale pins, and a cleanup list | 2026-12-10 |
| #47 | HOLD | `firesale/wf-source-map-2026-12-10` | Plain-words map of the wf Rust source | 2026-12-10 |
| #48 | HOLD | `firesale/stage2-plan-check-2026-12-10` | Stage 2 queued plan checker report (10 Dec 2026) | 2026-12-10 |
| #49 | HOLD | `firesale/stage4-5-framing-2026-12-10` | Fire-sale framing: Stage 4 and Stage 5 core designs | 2026-12-10 |
| #50 | HOLD | `firesale/wf-hostile-2026-12-10` | wf hostile fire sale, 10 Dec 2026 | 2026-12-10 |
| #51 | HOLD | `firesale/page-kinds-2026-12-10` | Fire-sale: catalog of book page kinds and template compute runs | 2026-12-10 |
| #52 | HOLD | `firesale/stage1-checklist-2026-12-10` | Firesale: Stage 1 wf work checklist for Matthew (Windows) | 2026-12-10 |
| #53 | HOLD | `firesale/newcomer-walkthrough-2026-12-10` | Newcomer walkthrough of the wf practice HOWTO | 2026-12-10 |
| #54 | HOLD | `firesale/storage-crash-tests-2026-12-10` | firesale: Stage 4 crash-test stand-in results (S0–S20) | 2026-12-10 |
| #55 | HOLD | `firesale/why-collector-review-2026-12-10` | Why collector fire-sale: checker review (report only) | 2026-12-10 |
| #56 | HOLD | `firesale/morning-reading-2026-12-10` | docs(firesale): morning reading order for Matthew (10 Dec 2026) | 2026-12-10 |
| #57 | HOLD | `firesale/parked-questions-2026-12-10` | Firesale: aggregate parked Director questions (2026-12-10) | 2026-12-10 |
| #58 | HOLD | `firesale/research-wording-2026-12-10` | firesale: WM research pass-cycle wording proposals (checker) | 2026-12-10 |
| #59 | HOLD | `firesale/live-board-latest-pass-holder-2026-12-10` | Live board trial: pages by latest pass holder | 2026-12-10 |
| #60 | HOLD | `firesale/live-board-first-pass-holder-2026-12-10` | Trial: live board Pages by first pass holder | 2026-12-10 |
| #61 | HOLD | `firesale/live-board-elevate-count-2026-12-10` | Trial: live board pages by elevate entry count | 2026-12-10 |
| #62 | HOLD | `firesale/live-board-grant-count-2026-12-10` | Trial: live board pages by grant entry count | 2026-12-10 |
| #63 | HOLD | `firesale/live-board-person-count-2026-12-10` | Live board trial: pages by person entry count | 2026-12-10 |
| #64 | HOLD | `firesale/live-board-tool-count-2026-12-10` | Add live board trial: pages by tool entry count | 2026-12-10 |

Closed (API): #10 merged `gbtest/wf-build-2026-12-08`; #1 closed unmerged `cloud/test`.

## Packs and passes

Source: `origin/packs` page tree + packs `log.jsonl` (`data.pass`). Tail state from event chain.

| Page | Pass | Tail | Chain (abbrev) | Class (proposal) |
|---|---|---|---|---|
| `page` | pass | `tail` | chain | REVIEW |
| `90.50.00.0001` | 01 | `closed` | draft→pack→claim→return→elevate→check→signoff→close | SUPERSEDED / done |
| `90.50.00.0201` | — | no-pass-events | — | REVIEW (page exists, no pass log) |
| `90.50.00.0202` | — | no-pass-events | — | REVIEW (page exists, no pass log) |
| `90.50.10.0400` | — | no-pass-events | — | REVIEW (page exists, no pass log) |
| `90.50.10.0403` | 01 | `closed` | draft→pack→claim→return→elevate→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0404` | 01 | `closed` | draft→pack→claim→return→elevate→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0404` | 02 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0404` | 03 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0404` | 04 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0404` | 05 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0404` | 06 | `closed` | draft→pack→issue→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0405` | 01 | `closed` | draft→pack→issue→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0407` | 01 | `closed` | draft→pack→claim→return→elevate→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0408` | 01 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0408` | 02 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0408` | 03 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0408` | 04 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0408` | 05 | `closed` | pack→issue→claim→return→elevate→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0413` | 01 | `withdrawn` | draft→pack→issue→claim→unclaim→withdraw | JUNK (withdrawn) |
| `90.50.10.0413` | 02 | `closed` | draft→pack→issue→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0415` | 01 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0416` | 01 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0418` | 01 | `pack` | draft→pack | CLOSE-OUT (packed, never claimed) |
| `90.50.10.0419` | 01 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0419` | 02 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0422` | — | no-pass-events | — | REVIEW (page exists, no pass log) |
| `90.50.10.0423` | 01 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0423` | 02 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0423` | 03 | `closed` | draft→pack→claim→return→elevate→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0423` | 04 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0423` | 05 | `closed` | pack→claim→return→elevate→elevate→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0423` | 06 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0423` | 07 | `closed` | draft→pack→claim→return→elevate→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0423` | 08 | `withdrawn` | draft→pack→issue→withdraw | JUNK (withdrawn) |
| `90.50.10.0424` | 01 | `withdrawn` | draft→pack→withdraw | JUNK (withdrawn) |
| `90.50.10.0424` | 02 | `closed` | draft→pack→claim→return→elevate→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0424` | 03 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0424` | 04 | `closed` | draft→pack→issue→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0426` | 01 | `withdrawn` | draft→pack→withdraw | JUNK (withdrawn) |
| `90.50.10.0427` | 01 | `open` | draft→pack→claim→return→elevate | CLOSE-OUT (returned/elevated, not checked/closed) |
| `90.50.10.0498` | 01 | `closed` | draft→pack→issue→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0498` | 02 | `closed` | draft→pack→issue→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0498` | 03 | `closed` | draft→pack→issue→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0498` | 04 | `closed` | draft→pack→issue→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0498` | 05 | `closed` | draft→pack→issue→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0498` | 06 | `withdrawn` | draft→pack→issue→withdraw | JUNK (withdrawn) |
| `90.50.10.0498` | 07 | `closed` | draft→pack→issue→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0498` | 08 | `closed` | draft→pack→issue→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0498` | 09 | `closed` | draft→pack→issue→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0498` | 10 | `closed` | issue→claim→unclaim→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0498` | 11 | `closed` | draft→pack→issue→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0700` | — | no-pass-events | — | REVIEW (page exists, no pass log) |
| `90.50.10.0701` | 01 | `closed` | draft→pack→claim→return→elevate→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0701` | 02 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0701` | 03 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0701` | 04 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0701` | 05 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0702` | 01 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0702` | 02 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0702` | 03 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0703` | 01 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0703` | 02 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0704` | 01 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0705` | 01 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0705` | 02 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0706` | 01 | `withdrawn` | draft→pack→withdraw | JUNK (withdrawn) |
| `90.50.10.0706` | 02 | `withdrawn` | draft→pack→withdraw | JUNK (withdrawn) |
| `90.50.10.0706` | 03 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0706` | 04 | `closed` | draft→draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0707` | 01 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0707` | 02 | `withdrawn` | draft→pack→withdraw | JUNK (withdrawn) |
| `90.50.10.0707` | 03 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0707` | 04 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |
| `90.50.10.0707` | 05 | `closed` | draft→pack→claim→return→check→signoff→close | SUPERSEDED / done |

### Pack flags

- **0418 / 05.01** — issued/packed, never claimed → CLOSE-OUT (withdraw or assign).
- **0427 / 05.01** — return then elevate, still open → CLOSE-OUT (check/signoff/close or withdraw).
- Pages with `05*` dirs but **no pass events**: 0001 siblings 0201/0202, 0400, 0422, 0700 — REVIEW (scaffold only?).

## Loose work (side branch only)

Not referenced from current `prima/build` tree (and only partly on `research/reference`):

| Cluster | Tip branch | Loose artifacts |
|---|---|---|
| Workstation core + demo | `cursor/wstat-core-2026-12-10` | `docs/design/cores/workstation/**`, `demo/workstation/ws.py` |
| Layered intelligence | `cursor/workshop-core-layered-2026-12-10`, `.../combined` | `docs/design/cores/layered-intelligence/**` |
| Clay research | `cursor/clay-experience-research-2026-12-10` | `docs/design/layered-intelligence/CLAY-*`, proof plan; compare Clay-02 already on `research/reference` |
| Template grammar | `cursor/template-grammar-2026-12-11` | `docs/design/template-grammar/**`, `ws-grammar.py`, lab results under layered-intelligence/labs |
| Stage cores + reviews | `cursor/stage2-cores-*`, `#39/#40` | stage2–9 HTML cores + REVIEW-1..23 |
| WM research | `cursor/wm-research-2026-12-09` `#41` | WM goals / research on stage2 line |
| wf work session | `cursor/wf-work-session-2026-12-09` `#38` | `docs/plan/wf-work/**` + Rust `work`/`show` |
| Fenton lab | `cursor/fenton-lab-plan-2026-12-09` `#34` | `docs/plan/fenton-lab/PLAN.md` |
| S1 framing reports | `cursor/s1-framing-*` `#12–#37` | `docs/plan/s1-*/REPORT.md` CHECK.md |
| Firesale Dec 10 | `firesale/*` `#42–#64` | storage, why-collector, doc-audit, parked Qs, live-board trials |
| Collab inputs | `collab/workstation-*` | `docs/design/workstation-collab/**` (also folded into wstat tip) |

## Branch tables

### KEEP

| Branch | Tip | Date (UTC) | Note |
|---|---|---|---|
| `packs` | `4da3f2af0377` | 2026-12-09T12:45:15 | canonical/live |
| `prima/build` | `97c6309af4b7` | 2026-12-08T19:19:14 | canonical/live |
| `research/reference` | `44310f4f4e3f` | 2026-12-10T17:32:21 | canonical/live |
| `returns` | `85aa65f29f54` | 2026-11-30T15:58:20 | canonical/live |
| `wf` | `c5be1ad75d6b` | 2026-12-10T15:14:40 | canonical/live |
| `workflow` | `f8ae386366dd` | 2026-12-08T22:56:18 | canonical/live |

### High-value MINE (non-firesale, newest first)

| Branch | Tip | Date | Ahead | PR | Focus files (sample) | Note |
|---|---|---|---|---|---|---|
| `cursor/template-grammar-2026-12-11` | `e17d55c7fef8` | 2026-12-11T16:56:05 | unrel | - | demo/workstation/README.md, demo/workstation/fixtures-grammar/pong/pack.tg.json, demo/workstation/fi | 190 focus / 190 total file delta vs prima/build |
| `cursor/layered-labs-check-2026-12-10` | `395f78d36503` | 2026-12-10T23:43:54 | unrel | - | demo/workstation/README.md, demo/workstation/fixtures/packs/pages/10.10.10.9091/05.01/AGENTS.md, dem | 153 focus / 153 total file delta vs prima/build |
| `cursor/workshop-core-layered-2026-12-10` | `1534052cfce2` | 2026-12-10T23:42:28 | unrel | - | demo/workstation/README.md, demo/workstation/fixtures/packs/pages/10.10.10.9091/05.01/AGENTS.md, dem | layered workshop core design tip |
| `cursor/wstat-core-2026-12-10` | `3587315aa84b` | 2026-12-10T23:38:55 | unrel | - | demo/workstation/README.md, demo/workstation/fixtures/packs/pages/10.10.10.9091/05.01/AGENTS.md, dem | 143 focus / 143 total file delta vs prima/build |
| `cursor/clay-experience-research-2026-12-10` | `b45a79e6e0f9` | 2026-12-10T23:36:36 | unrel | - | demo/workstation/README.md, demo/workstation/fixtures/packs/pages/10.10.10.9091/05.01/AGENTS.md, dem | 151 focus / 151 total file delta vs prima/build |
| `cursor/layered-intelligence-combined-2026-12-10` | `7e165e6d6544` | 2026-12-10T23:23:58 | unrel | - | demo/workstation/README.md, demo/workstation/fixtures/packs/pages/10.10.10.9091/05.01/AGENTS.md, dem | 153 focus / 153 total file delta vs prima/build |
| `collab/workstation-inputs-2026-12-10` | `97807afe3fd0` | 2026-12-10T16:35:25 | 1 | - | docs/design/workstation-collab/WORKSTATION-COLLAB-2026-12-10.md, docs/design/workstation-collab/WORK | 4 focus / 4 total file delta vs prima/build |
| `collab/workstation-claude-2026-12-10` | `e589e38142e7` | 2026-12-10T16:30:29 | 1 | - | docs/design/workstation-collab/WORKSTATION-RETURN-CLAUDE.md | 1 focus / 1 total file delta vs prima/build |
| `cursor/wf-work-session-2026-12-09` | `180d292ad50f` | 2026-12-10T02:00:24 | unrel | #38 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 661 focus / 1164 total file delta vs prima/build |
| `cursor/stage2-cores-review-2026-12-09` | `4bd0ff66eac5` | 2026-12-10T00:12:20 | 30 | #40 | docs/design/cores/Pack Design.html, docs/design/cores/README.md, docs/design/cores/core-template.htm | 37 focus / 37 total file delta vs prima/build |
| `cursor/stage2-cores-2026-12-09` | `06a75717687a` | 2026-12-09T20:09:23 | unrel | #39 | docs/design/cores/NIGHT-INDEX-2026-12-09.md, docs/design/cores/Pack Design.html, docs/design/cores/Q | 116 focus / 116 total file delta vs prima/build |
| `cursor/wm-research-2026-12-09` | `8827b915befd` | 2026-12-09T20:05:40 | unrel | #41 | docs/design/cores/NIGHT-INDEX-2026-12-09.md, docs/design/cores/Pack Design.html, docs/design/cores/Q | 121 focus / 121 total file delta vs prima/build |
| `gbtest/stage1-planner-2026-12-09` | `562311c29c0e` | 2026-12-09T18:46:24 | 17 | - | docs/plan/stage1-finish/END-REVIEW-CRIT11.md, docs/plan/stage1-finish/LOOP-LOG.md, docs/plan/stage1- | 6 focus / 6 total file delta vs prima/build |
| `cursor/s1-set03-0424-report-2026-12-09` | `a1cf60632b8d` | 2026-12-09T18:44:32 | unrel | #37 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 656 focus / 1151 total file delta vs prima/build |
| `cursor/check-s1-crit10-0405-2026-12-09` | `1a9b873a6bfa` | 2026-12-09T18:37:32 | unrel | #36 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 654 focus / 1149 total file delta vs prima/build |
| `cursor/s1-crit10-0405-report-a48d` | `3513b80f530b` | 2026-12-09T18:36:24 | unrel | #35 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 656 focus / 1151 total file delta vs prima/build |
| `cursor/fenton-lab-plan-2026-12-09` | `65ef8d11263d` | 2026-12-09T18:32:14 | 1 | #34 | docs/plan/fenton-lab/PLAN.md | 1 focus / 1 total file delta vs prima/build |
| `cursor/check-s1-framing-11-2026-12-09` | `a0bb7b8c8e3f` | 2026-12-09T18:28:49 | unrel | #33 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 654 focus / 1149 total file delta vs prima/build |
| `cursor/s1-framing-11-report-a48d` | `ca218db03463` | 2026-12-09T18:26:42 | unrel | #32 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 655 focus / 1150 total file delta vs prima/build |
| `cursor/check-s1-framing-10-2026-12-09` | `726545e4803f` | 2026-12-09T18:23:36 | unrel | #31 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 654 focus / 1149 total file delta vs prima/build |
| `cursor/s1-framing-10-report-a48d` | `287de62bf209` | 2026-12-09T18:20:24 | unrel | #30 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 655 focus / 1150 total file delta vs prima/build |
| `cursor/check-s1-framing-09-2026-12-09` | `85c7074dea1e` | 2026-12-09T18:12:54 | unrel | #29 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 654 focus / 1149 total file delta vs prima/build |
| `cursor/s1-framing-09-report-a48d` | `e2a0f35fa811` | 2026-12-09T18:09:31 | unrel | #28 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 655 focus / 1150 total file delta vs prima/build |
| `cursor/check-s1-framing-08-2026-12-09` | `76291977c236` | 2026-12-09T18:06:52 | unrel | #27 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 654 focus / 1149 total file delta vs prima/build |
| `cursor/s1-framing-08-report-a48d` | `51117cea3048` | 2026-12-09T18:03:56 | unrel | #26 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 654 focus / 1149 total file delta vs prima/build |
| `cursor/check-s1-framing-07-2026-12-09` | `307f2f96bca9` | 2026-12-09T17:59:25 | unrel | #25 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 654 focus / 1149 total file delta vs prima/build |
| `cursor/s1-framing-06-report-a48d` | `4ab2761e1d42` | 2026-12-09T17:55:52 | unrel | #24 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 654 focus / 1149 total file delta vs prima/build |
| `cursor/check-s1-framing-05-2026-12-09` | `2441f02d0054` | 2026-12-09T17:51:15 | unrel | #23 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 656 focus / 1151 total file delta vs prima/build |
| `cursor/s1-framing-05-report-a48d` | `f3b8f7c943b8` | 2026-12-09T17:47:23 | unrel | #22 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 654 focus / 1149 total file delta vs prima/build |
| `cursor/check-s1-framing-04-2026-12-09` | `64487fafd396` | 2026-12-09T17:35:30 | unrel | #21 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 654 focus / 1149 total file delta vs prima/build |
| `cursor/s1-framing-04-report-a48d` | `b2a5bf9c6553` | 2026-12-09T17:31:30 | unrel | #20 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 654 focus / 1149 total file delta vs prima/build |
| `cursor/check-s1-set-02-2026-12-09` | `07a05722588e` | 2026-12-09T17:28:52 | unrel | #19 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 654 focus / 1149 total file delta vs prima/build |
| `cursor/check-s1-framing-03-2026-12-09` | `070996d672e3` | 2026-12-09T17:28:06 | unrel | #18 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 654 focus / 1149 total file delta vs prima/build |
| `cursor/s1-framing-03-report-a48d` | `f1870a546528` | 2026-12-09T17:24:50 | unrel | #17 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 654 focus / 1149 total file delta vs prima/build |
| `cursor/check-s1-framing-02-2026-12-09` | `d4bc1eb6bcb4` | 2026-12-09T17:19:39 | unrel | #16 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 654 focus / 1149 total file delta vs prima/build |
| `cursor/s1-framing-02-report-a48d` | `01a881d4f5bf` | 2026-12-09T17:10:26 | unrel | #15 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 655 focus / 1150 total file delta vs prima/build |
| `cursor/check-s1-framing-01-2026-12-09` | `8df701d12cba` | 2026-12-09T17:00:12 | unrel | #14 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 654 focus / 1149 total file delta vs prima/build |
| `cursor/s1-framing-01-1bf8` | `3d7f2c2c459e` | 2026-12-09T16:57:56 | unrel | #13 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 655 focus / 1150 total file delta vs prima/build |
| `cursor/s1-set-01-02-report-a5dd` | `04bc4357673f` | 2026-12-09T16:50:31 | unrel | #12 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 654 focus / 1149 total file delta vs prima/build |
| `grok3/0404-guard-2026-11-30` | `8ad5bcd27130` | 2026-12-09T16:49:35 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 624 focus files |
| `gbtest/wf-sublead-test-2026-12-09` | `042026ee485a` | 2026-12-09T16:42:31 | unrel | #11 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 655 focus / 1150 total file delta vs prima/build |
| `claude-build/cores-2026-12-09` | `e3c4aee35cc7` | 2026-12-09T14:19:34 | 4 | - | docs/design/cores/Pack Design.html, docs/design/cores/README.md, docs/design/cores/core-template.htm | older cloud work: 4 focus files |
| `gbtest/wf-build-2026-12-08` | `f8ae386366dd` | 2026-12-08T22:56:18 | unrel | #10(c) | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 653 focus / 1148 total file delta vs prima/build |
| `gbtest/wf-design-test-2026-12-08` | `ed93bd1753ed` | 2026-12-08T20:14:51 | 27 | #9 | docs/plan/cursor-wf-rewrite-0445-0449/CHANGE-PLAN.md, docs/plan/cursor-wf-rewrite-0445-0449/DESIGN.m | 35 focus / 35 total file delta vs prima/build |
| `gbtest/wf-rewrite-2026-12-08` | `2a1e01145434` | 2026-12-08T20:13:03 | 26 | #8 | docs/plan/cursor-wf-rewrite-0445-0449/CHANGE-PLAN.md, docs/plan/cursor-wf-rewrite-0445-0449/DESIGN.m | 27 focus / 27 total file delta vs prima/build |
| `gbtest/subprime-plan-2026-12-08` | `b31fc930ef07` | 2026-12-08T18:14:56 | 3 | #7 | docs/plan/gb-subprime-0430-0439/PAGE-0430.md, docs/plan/gb-subprime-0430-0439/PAGE-0431.md, docs/pla | 22 focus / 22 total file delta vs prima/build |
| `codex-2/0427-01` | `f4b0c6d47dd6` | 2026-12-08T13:59:48 | 7 | - | reports/codex-2/0427-01/DESIGN.md | 1 focus files |
| `grok3/0427-local-clock-2026-12-08` | `614ed8d25061` | 2026-12-08T13:47:57 | 2 | - | .workshop/logs/90.50.10.0427/log.jsonl, .workshop/returns/90.50.10.0427.05.01.md, docs/spec/drafts/p | 3 focus files |
| `grok5/0424-board-labels-2026-12-08` | `55aec56e6788` | 2026-12-08T11:11:36 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 624 focus files |
| `gbtest/wm-demo-01` | `2335a16b87b1` | 2026-12-08T10:46:39 | 1 | - | apps/wm-demo/data/.gitattributes, apps/wm-demo/data/snapshot-2026-12-08/SNAPSHOT.md, apps/wm-demo/da | 0 focus / 279 total file delta vs prima/build |
| `claude-build/face06-handoff-2026-12-02` | `07d0b3988ce7` | 2026-12-02T15:22:22 | 2 | - | docs/spec/drafts/face06/FACE-06-HANDOFF.md | older cloud work: 1 focus files |
| `claude-build/seqql-proposal-2026-12-02` | `bfea0cb6b878` | 2026-12-02T10:48:34 | 3 | - | docs/spec/drafts/seqql/SEQQL-PROPOSAL.md, docs/spec/drafts/seqql/TRIAL-1.md | older cloud work: 2 focus files |
| `claude-build/core-design-v16-2026-12-01` | `ad6ea3ee557d` | 2026-12-01T11:25:36 | 1 | - | docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md, docs/design/WORKSHOP-CORE-DESIGN-v16-2026-12-01.html | older cloud work: 2 focus files |
| `claude-build/signin-core-2026-11-30` | `37e2da7dbdc7` | 2026-12-01T11:21:28 | 2 | - | docs/spec/drafts/signin/DESIGN.md, docs/spec/drafts/signin/QUESTIONS.md, docs/spec/drafts/signin/RES | older cloud work: 5 focus files |
| `claude-build/core-design-v4-2026-11-30` | `285a17a9aa0d` | 2026-11-30T16:58:54 | 1 | - | docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md | older cloud work: 1 focus files |
| `grok5/0408-board-withdrawn-2026-11-30` | `ce97a8267371` | 2026-11-30T16:47:32 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 624 focus files |
| `subprime/trial-2026-11-30` | `265d78911436` | 2026-11-30T16:36:33 | 1 | - | docs/plan/subprime/trial-2026-11-30/01-READY-PACKS.md, docs/plan/subprime/trial-2026-11-30/02-PROMPT | 3 focus files |
| `grok5/0424-book-board-2026-11-30` | `bc8308b8b398` | 2026-11-30T14:46:46 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 623 focus files |
| `checker1/p3-pack-2026-11-30` | `f367bf2acfc5` | 2026-11-30T14:26:51 | 2 | - | .workshop/returns/90.50.10.0707.05.05.md, docs/checks/0707.05.05-CHECK-FOR-WORK.md, docs/checks/0707 | 8 focus files |
| `grok5/merge-lines-2026-11-30` | `3a88c649a3a8` | 2026-11-30T12:11:22 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 622 focus files |
| `checker1/merge-pack-2026-11-30` | `f5d07186e1ce` | 2026-11-30T11:36:50 | 2 | - | .workshop/returns/90.50.10.0707.05.04.md, docs/checks/0707.05.04-CHECK-FOR-WORK.md, docs/checks/0707 | 8 focus files |
| `claude-build/guardian-layer-review-2026-11-30` | `1f98f14f84c5` | 2026-11-30T10:24:31 | 1 | - | docs/checks/GUARDIAN-LAYER-REVIEW.md | older cloud work: 1 focus files |
| `cloud/0423-0504-candidate-2026-11-29` | `44ffb1639674` | 2026-11-29T19:42:32 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | older cloud work: 612 focus files |
| `checker1/check-and-draft-2026-11-29` | `6636ec724337` | 2026-11-29T19:27:44 | 2 | - | .workshop/returns/90.50.10.0707.05.03.md, docs/checks/0707.05.03-CHECK-FOR-WORK.md, docs/checks/0707 | 12 focus files |
| `grok4/pack-hook-2026-11-29` | `81647203cc2f` | 2026-11-29T19:11:03 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 614 focus files |
| `grok3/done-when-once-2026-11-29` | `9320ba1e3142` | 2026-11-29T19:10:09 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 615 focus files |
| `grok5/withdrawn-hash-note-2026-11-29` | `bed3498393f6` | 2026-11-29T19:09:49 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 615 focus files |
| `cloud/wf-withdraw-why-2026-11-29` | `b382c7c5debf` | 2026-11-29T18:54:06 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | older cloud work: 612 focus files |
| `cloud/0424-book-board-candidate-2026-11-29` | `57592276d940` | 2026-11-29T18:53:45 | unrel | #6 | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | older cloud work: 612 focus files |
| `cloud/stage2-spec-kit-2026-11-29` | `34220503f843` | 2026-11-29T18:43:38 | 22 | #3 | docs/research/00-REGISTRY-FIELDS-2026-11-29.md, docs/spec/drafts/P4-SPEC-KIT-RETURN-2026-11-29.md, d | older cloud work: 7 focus files |
| `cloud/stage1-repack-kit-2026-11-29` | `13ac53e7e9c4` | 2026-11-29T18:43:28 | 9 | - | docs/MASTER-DIRECTORY.md, docs/plan/repack-2026-11-29/0418-05.02-DRAFT.txt, docs/plan/repack-2026-11 | older cloud work: 10 focus files |
| `cloud/check-p4-2026-11-29` | `480123457552` | 2026-11-29T18:42:43 | 22 | #5 | docs/research/00-REGISTRY-FIELDS-2026-11-29.md, docs/spec/drafts/P4-CHECK-2026-11-29.md, docs/spec/d | older cloud work: 8 focus files |
| `cloud/check-p5-2026-11-29` | `3ccb3cf6b68f` | 2026-11-29T18:42:17 | 9 | #4 | docs/MASTER-DIRECTORY.md, docs/plan/repack-2026-11-29/0418-05.02-DRAFT.txt, docs/plan/repack-2026-11 | older cloud work: 11 focus files |
| `cloud/wf-why-first` | `41049da96011` | 2026-11-29T18:34:58 | 1 | #2 | docs/spec/WF-WHY-FIRST-RETURN.md, docs/spec/WF-WHY-FIRST.md | older cloud work: 2 focus files |
| `cloud/stage-page-spaces` | `a9c351a5d799` | 2026-11-29T17:46:33 | 4 | - | docs/spec/STAGE-PAGE-SPACES-RETURN.md, docs/spec/STAGE-PAGE-SPACES.md | older cloud work: 2 focus files |
| `claude-build/template-fields-cites-2026-11-29` | `5529c4f48038` | 2026-11-29T16:21:57 | 4 | - | .workshop/returns/90.50.10.0706.05.03.md, .workshop/returns/90.50.10.0706.05.04.md, docs/spec/templa | older cloud work: 16 focus files |
| `checker1/check-and-pack-2026-11-29` | `00e9c3016e19` | 2026-11-29T15:34:01 | 1 | - | .workshop/returns/90.50.10.0707.05.01.md, docs/checks/0707.05.01-SELF-REVIEW.md, docs/checks/90.50.1 | 8 focus files |
| `grok4/0423-old-tests-under-lock-2026-11-29` | `5d37e990f368` | 2026-11-29T15:25:35 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 613 focus files |
| `grok5/withdrawn-render-2026-11-29` | `4903a109da3b` | 2026-11-29T15:16:28 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 614 focus files |
| `grok3/wf-v5-strict-why-2026-11-29` | `ef3c5d5ce154` | 2026-11-29T15:13:52 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 614 focus files |
| `claude-build/template-fields-2026-11-29` | `9fee543fcc2a` | 2026-11-29T14:40:22 | 2 | - | .workshop/returns/90.50.10.0706.05.03.md, docs/spec/template-fields/DESIGN.md, docs/spec/template-fi | older cloud work: 15 focus files |
| `claude-build/project-management-design-2026-11-28` | `2603c19031b2` | 2026-11-29T14:32:08 | 3 | - | docs/spec/PROJECT-MANAGEMENT-DESIGN-RETURN.md, docs/spec/PROJECT-MANAGEMENT-DESIGN.md | older cloud work: 2 focus files |
| `grok4/wf-pack-only-role-2026-11-29` | `14f8adbda322` | 2026-11-29T13:50:51 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 613 focus files |
| `grok3/wf-why-first-impl-2026-11-29` | `2d2885325184` | 2026-11-29T13:47:26 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 613 focus files |
| `grok5/withdrawn-status-and-lab-why-2026-11-29` | `120ec19436db` | 2026-11-29T13:43:59 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 613 focus files |
| `codex/0701-lab-0408/lead` | `ff35c3bc050b` | 2026-11-29T13:14:00 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 611 focus files |
| `codex/0701-lab-0408/page` | `91370099c9ba` | 2026-11-29T13:13:13 | unrel | - | .workshop/returns/90.20.00.0001.05.01.md, .workshop/returns/90.20.00.0001.05.02.md, .workshop/return | 548 focus files |
| `codex/0701-lab-0408/grok-1` | `b7ae881f29d5` | 2026-11-29T12:54:01 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 612 focus files |
| `spec/wf-sublead-pyramid-2026-11-28-b` | `0eab19d6b5db` | 2026-11-28T17:54:40 | 1 | - | docs/plan/WF-SUBLEAD-BUILD-FRAME.md, docs/spec/WF-SUBLEAD-PYRAMID.md | 2 focus files |
| `spec/wf-sublead-pyramid-2026-11-28` | `e8db946614c8` | 2026-11-28T17:42:45 | 1 | - | docs/spec/WF-SUBLEAD-PYRAMID.md | 1 focus files |
| `plan/codex-sublead-2026-11-28` | `4a27c17916be` | 2026-11-28T17:40:26 | 1 | - | docs/plan/CODEX-SUBLEAD-FRAME-0701-LAB-0408.md, docs/plan/SUB-LEADS.md | 2 focus files |
| `plan/stage1-status-2026-11-28` | `fe85e57e2324` | 2026-11-28T17:25:44 | 2 | - | docs/plan/STAGE1-STATUS-AND-SUBLEAD-2026-11-28.md | 1 focus files |
| `cleanup/cloud-salvage-2026-11-28` | `9f79891f1ab9` | 2026-11-28T17:23:07 | unrel | - | .workshop/returns/90.20.00.0001.05.01.md, .workshop/returns/90.20.00.0001.05.02.md, .workshop/return | 597 focus files |
| `review/codex-batch1-2026-11-28` | `a4ef4fb1d03c` | 2026-11-28T17:06:53 | 1 | - | docs/review/BATCH1-CODEX-CHECK-2026-11-28.md | 1 focus files |
| `codex/0701-lab-0408/grok-2` | `6c8de695afae` | 2026-11-28T12:13:27 | unrel | - | .workshop/logs/90.50.00.0001/log.jsonl, .workshop/logs/90.50.10.0403/log.jsonl, .workshop/logs/90.50 | 611 focus files |
| `wf-functional` | `3daaa4861346` | 2026-11-19T11:42:48 | unrel | - | .workshop/returns/90.10.00.0001.05.01.md, .workshop/returns/90.10.00.0001.05.02.md, .workshop/return | 572 focus files |
| `prima/wf-agents-hash` | `c22432933398` | 2026-11-19T10:34:08 | unrel | - | .workshop/returns/90.10.00.0001.05.01.md, .workshop/returns/90.10.00.0001.05.02.md, .workshop/return | 570 focus files |
| `prima/wf-harden-dev` | `2b5a7efab70b` | 2026-11-19T09:43:16 | unrel | - | .workshop/returns/90.10.00.0001.05.01.md, .workshop/returns/90.10.00.0001.05.02.md, .workshop/return | 570 focus files |
| `prima/wf-q14-draft` | `5b14a7c4a3bc` | 2026-11-19T09:40:15 | unrel | - | .workshop/returns/90.10.00.0001.05.01.md, .workshop/returns/90.10.00.0001.05.02.md, .workshop/return | 573 focus files |
| `prima/wf-merge-rehearsal` | `52d35db09280` | 2026-11-19T09:30:26 | unrel | - | .workshop/returns/90.10.00.0001.05.01.md, .workshop/returns/90.10.00.0001.05.02.md, .workshop/return | 571 focus files |
| `prima/wf-board-dev` | `193da07cec15` | 2026-11-18T14:58:47 | unrel | - | .workshop/returns/90.10.00.0001.05.01.md, .workshop/returns/90.10.00.0001.05.02.md, .workshop/return | 570 focus files |
| `reference/lib-build` | `cce5d257679c` | 2026-11-18T14:05:10 | unrel | - | .workshop/returns/90.20.00.0001.05.01.md, .workshop/returns/90.20.00.0001.05.02.md, .workshop/return | 5278 focus files |
| `bench` | `5cc2a931e39a` | 2026-11-18T11:29:35 | unrel | - | .workshop/returns/90.10.00.0001.05.01.md, .workshop/returns/90.10.00.0001.05.02.md, .workshop/return | 568 focus files |
| `cursor/build` | `709b9734bc74` | 2026-11-16T10:11:59 | unrel | - | .workshop/returns/90.20.00.0001.05.01.md, .workshop/returns/90.20.00.0001.05.02.md, .workshop/return | 552 focus / 1006 total file delta vs prima/build |
| `claude` | `bcaaee8c3c1f` | 2026-11-11T12:45:18 | unrel | - | .workshop/returns/90.20.00.0001.05.01.md, .workshop/returns/90.20.00.0001.05.02.md, .workshop/return | 556 focus files |

### Firesale MINE (open HOLD PRs)

| Branch | PR | Subject |
|---|---|---|
| `firesale/doc-audit-2026-12-10` | #46 | Add the audit summary and the backtick-path pass |
| `firesale/live-board-elevate-count-2026-12-10` | #61 | Trial: live board pages by elevate entry count |
| `firesale/live-board-first-pass-holder-2026-12-10` | #60 | Add read-only Pages by first pass holder tally to live board trial |
| `firesale/live-board-grant-count-2026-12-10` | #62 | Trial: live board pages by grant entry count |
| `firesale/live-board-latest-pass-holder-2026-12-10` | #59 | Add read-only tally: pages by latest pass holder |
| `firesale/live-board-person-count-2026-12-10` | #63 | Add live board trial: pages by person entry count |
| `firesale/live-board-tool-count-2026-12-10` | #64 | Add live board trial: pages by tool entry count |
| `firesale/morning-reading-2026-12-10` | #56 | docs(firesale): Matthew morning reading order for Stage 2 and overnight reports |
| `firesale/newcomer-walkthrough-2026-12-10` | #53 | Record the job-box path and put a summary on the walkthrough. |
| `firesale/page-kinds-2026-12-10` | #51 | Add fire-sale catalog of book page kinds and template compute runs |
| `firesale/parked-questions-2026-12-10` | #57 | Collect overnight firesale parked Director questions in PARKED.md |
| `firesale/research-wording-2026-12-10` | #58 | firesale: WM research pass-cycle wording proposals (checker) |
| `firesale/stage1-checklist-2026-12-10` | #52 | Firesale: Stage 1 wf work checklist for Matthew (Windows) |
| `firesale/stage2-plan-2026-12-10` | #43 | Stage 2 queued plan: Workshop Manager, ready the day Stage 1 is a go |
| `firesale/stage2-plan-check-2026-12-10` | #48 | Stage 2 queued plan checker report (10 Dec 2026) |
| `firesale/stage4-5-framing-2026-12-10` | #49 | Fire-sale framing: Stage 4 and Stage 5 core designs |
| `firesale/storage-crash-tests-2026-12-10` | #54 | firesale: Stage 4 crash-test stand-in results (S0–S20) |
| `firesale/storage-research-2026-12-10` | #42 | Stage 4 storage research, 10 Dec 2026 |
| `firesale/wf-hostile-2026-12-10` | #50 | wf hostile fire sale, 10 Dec 2026 |
| `firesale/wf-source-map-2026-12-10` | #47 | Plain-words map of the wf Rust source |
| `firesale/why-collector-2026-12-10` | #44 | Why collector: three stores, scored, and a plain-file Rust spike |
| `firesale/why-collector-review-2026-12-10` | #55 | Why collector fire-sale: checker review (report only) |

### CLOSE-OUT

| Branch | PR | Note |
|---|---|---|
| `pass/90.50.10.0405.05.01` | - | pass branch — confirm packs closed then delete candidate |
| `pass/90.50.10.0413.05.01` | - | pass branch — confirm packs closed then delete candidate |
| `pass/90.50.10.0413.05.02` | - | pass branch — confirm packs closed then delete candidate |
| `pass/90.50.10.0416.05.01` | - | pass branch — confirm packs closed then delete candidate |
| `pass/90.50.10.0419.05.02` | - | pass branch — confirm packs closed then delete candidate |
| `pass/90.50.10.0423.05.03` | - | pass branch — confirm packs closed then delete candidate |
| `pass/90.50.10.0424.05.04` | - | pass branch — confirm packs closed then delete candidate |
| `pass/90.50.10.0498.05.01` | - | pass branch — confirm packs closed then delete candidate |
| `pass/90.50.10.0498.05.02` | - | pass branch — confirm packs closed then delete candidate |
| `pass/90.50.10.0498.05.03` | - | pass branch — confirm packs closed then delete candidate |
| `pass/90.50.10.0498.05.04` | - | pass branch — confirm packs closed then delete candidate |
| `pass/90.50.10.0498.05.05` | - | pass branch — confirm packs closed then delete candidate |
| `pass/90.50.10.0498.05.07` | - | pass branch — confirm packs closed then delete candidate |
| `pass/90.50.10.0498.05.08` | - | pass branch — confirm packs closed then delete candidate |
| `pass/90.50.10.0498.05.09` | - | pass branch — confirm packs closed then delete candidate |
| `pass/90.50.10.0498.05.10` | - | pass branch — confirm packs closed then delete candidate |
| `pass/90.50.10.0498.05.11` | - | pass branch — confirm packs closed then delete candidate |

### SUPERSEDED (non-firesale)

| Branch | Tip | Note |
|---|---|---|
| `cursor/layered-intelligence-design-2026-12-10` | `4cdac81c54d0` | earlier wave; tip value landed on wstat / layered-combined (proposal) |
| `cursor/layered-intelligence-inputs-2026-12-10` | `39f620cda8e4` | earlier wave; tip value landed on wstat / layered-combined (proposal) |
| `cursor/layered-intelligence-labs-2026-12-10` | `e0aa093fdc95` | earlier wave; tip value landed on wstat / layered-combined (proposal) |
| `cursor/layered-intelligence-team-2026-12-10` | `998b300bacf7` | earlier wave; tip value landed on wstat / layered-combined (proposal) |
| `cursor/workstation-build-a-2026-12-10` | `778449793379` | earlier wave; tip value landed on wstat / layered-combined (proposal) |
| `cursor/workstation-check-2026-12-10` | `ee5ac46db45f` | earlier wave; tip value landed on wstat / layered-combined (proposal) |
| `cursor/workstation-core-2026-12-10` | `6df49dcba131` | earlier wave; tip value landed on wstat / layered-combined (proposal) |
| `cursor/workstation-demo-2026-12-10` | `5621a97e45d4` | earlier wave; tip value landed on wstat / layered-combined (proposal) |
| `cursor/workstation-design-2026-12-10` | `5358bdf35859` | earlier wave; tip value landed on wstat / layered-combined (proposal) |
| `cursor/workstation-research-2026-12-10` | `3a408abb7602` | earlier wave; tip value landed on wstat / layered-combined (proposal) |
| `cursor/workstation-team-2026-12-10` | `2e18dd4fa0c7` | earlier wave; tip value landed on wstat / layered-combined (proposal) |
| `docs/master-directory-2026-11-28` | `38826ddea7ef` | equal/contained in prima/build |

### SUPERSEDED firesale: **135** (mostly `*-check` / `*-review` siblings).

### JUNK (non-firesale)

| Branch | Note |
|---|---|
| `throwaway/model-pong/base` | throwaway |
| `throwaway/model-pong/grok1` | throwaway |
| `throwaway/model-pong/grok2` | throwaway |
| `throwaway/model-pong/lead` | throwaway |

### JUNK firesale: **140** one-shot branches without open PR (proposal: delete after Matthew skim rule).

### REVIEW

| Branch | Tip | Note |
|---|---|---|
| `codex-2/0424-01` | `39018905ea22` | needs eyes |
| `codex-2/intro-01` | `94c3188192cf` | needs eyes |
| `intro` | `812b2478c8a0` | needs eyes |
| `research/composer-lang-core-2026-11-28` | `be9eafeb1d70` | needs eyes |
| `research/grok45-lang-core-2026-11-28` | `395565e02188` | needs eyes |
| `research/grok47-lang-core-2026-11-28` | `9bb8f0a3332f` | needs eyes |

### Full non-firesale inventory

| Branch | Tip | Date | Author | Model trailer | Base | Ahead | Behind | #files | PR | in PB | Class |
|---|---|---|---|---|---|---|---|---:|---|---|---|
| `bench` | `5cc2a931e39a` | 2026-11-18T11:29:35 | Prima | Model: Grok Bot (Prima) | NONE (2-dot tree) | unrel | unrel | 939 | - | N | **MINE** |
| `checker1/check-and-draft-2026-11-29` | `6636ec724337` | 2026-11-29T19:27:44 | Mathias |  | prima/build (3-dot) | 2 | 85 | 12 | - | N | **MINE** |
| `checker1/check-and-pack-2026-11-29` | `00e9c3016e19` | 2026-11-29T15:34:01 | Mathias |  | prima/build (3-dot) | 1 | 90 | 8 | - | N | **MINE** |
| `checker1/merge-pack-2026-11-30` | `f5d07186e1ce` | 2026-11-30T11:36:50 | Mathias |  | prima/build (3-dot) | 2 | 73 | 8 | - | N | **MINE** |
| `checker1/p3-pack-2026-11-30` | `f367bf2acfc5` | 2026-11-30T14:26:51 | Mathias |  | prima/build (3-dot) | 2 | 62 | 8 | - | N | **MINE** |
| `claude` | `bcaaee8c3c1f` | 2026-11-11T12:45:18 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 931 | - | N | **MINE** |
| `claude-build/core-design-v16-2026-12-01` | `ad6ea3ee557d` | 2026-12-01T11:25:36 | Mathias |  | prima/build (3-dot) | 1 | 36 | 2 | - | N | **MINE** |
| `claude-build/core-design-v4-2026-11-30` | `285a17a9aa0d` | 2026-11-30T16:58:54 | Mathias |  | prima/build (3-dot) | 1 | 41 | 1 | - | N | **MINE** |
| `claude-build/cores-2026-12-09` | `e3c4aee35cc7` | 2026-12-09T14:19:34 | Mathias |  | prima/build (3-dot) | 4 | 0 | 4 | - | N | **MINE** |
| `claude-build/face06-handoff-2026-12-02` | `07d0b3988ce7` | 2026-12-02T15:22:22 | Mathias |  | prima/build (3-dot) | 2 | 31 | 1 | - | N | **MINE** |
| `claude-build/guardian-layer-review-2026-11-30` | `1f98f14f84c5` | 2026-11-30T10:24:31 | Mathias |  | prima/build (3-dot) | 1 | 73 | 1 | - | N | **MINE** |
| `claude-build/project-management-design-2026-11-28` | `2603c19031b2` | 2026-11-29T14:32:08 | Mathias |  | prima/build (3-dot) | 3 | 106 | 2 | - | N | **MINE** |
| `claude-build/seqql-proposal-2026-12-02` | `bfea0cb6b878` | 2026-12-02T10:48:34 | Mathias |  | prima/build (3-dot) | 3 | 31 | 2 | - | N | **MINE** |
| `claude-build/signin-core-2026-11-30` | `37e2da7dbdc7` | 2026-12-01T11:21:28 | Mathias |  | prima/build (3-dot) | 2 | 63 | 5 | - | N | **MINE** |
| `claude-build/template-fields-2026-11-29` | `9fee543fcc2a` | 2026-11-29T14:40:22 | Mathias |  | prima/build (3-dot) | 2 | 94 | 15 | - | N | **MINE** |
| `claude-build/template-fields-cites-2026-11-29` | `5529c4f48038` | 2026-11-29T16:21:57 | Mathias |  | prima/build (3-dot) | 4 | 94 | 16 | - | N | **MINE** |
| `cleanup/cloud-salvage-2026-11-28` | `9f79891f1ab9` | 2026-11-28T17:23:07 | Cursor Agent | Model: Cursor-C (Grok 4.5 medium) | NONE (2-dot tree) | unrel | unrel | 1235 | - | N | **MINE** |
| `cloud/0423-0504-candidate-2026-11-29` | `44ffb1639674` | 2026-11-29T19:42:32 | Cursor Agent | Model: Cursor-C (grok-4.5) | NONE (2-dot tree) | unrel | unrel | 1086 | - | N | **MINE** |
| `cloud/0424-book-board-candidate-2026-11-29` | `57592276d940` | 2026-11-29T18:53:45 | Cursor Agent | Model: Cursor-C (grok-4.5) | NONE (2-dot tree) | unrel | unrel | 1087 | #6 | N | **MINE** |
| `cloud/check-p4-2026-11-29` | `480123457552` | 2026-11-29T18:42:43 | Cursor Agent | Model: Cursor-C (grok-4.5) | prima/build (3-dot) | 22 | 102 | 8 | #5 | N | **MINE** |
| `cloud/check-p5-2026-11-29` | `3ccb3cf6b68f` | 2026-11-29T18:42:17 | Cursor Agent | Model: Cursor-C (grok-4.5) | prima/build (3-dot) | 9 | 102 | 11 | #4 | N | **MINE** |
| `cloud/stage-page-spaces` | `a9c351a5d799` | 2026-11-29T17:46:33 | Mathias |  | prima/build (3-dot) | 4 | 107 | 2 | - | N | **MINE** |
| `cloud/stage1-repack-kit-2026-11-29` | `13ac53e7e9c4` | 2026-11-29T18:43:28 | Cursor Agent | Model: Cursor-C (grok-4.5) | prima/build (3-dot) | 9 | 102 | 10 | - | N | **MINE** |
| `cloud/stage2-spec-kit-2026-11-29` | `34220503f843` | 2026-11-29T18:43:38 | Cursor Agent | Model: Cursor-C (grok-4.5) | prima/build (3-dot) | 22 | 102 | 7 | #3 | N | **MINE** |
| `cloud/wf-why-first` | `41049da96011` | 2026-11-29T18:34:58 | Cursor Agent | Model: Cursor-C (grok-4.5) | prima/build (3-dot) | 1 | 103 | 2 | #2 | N | **MINE** |
| `cloud/wf-withdraw-why-2026-11-29` | `b382c7c5debf` | 2026-11-29T18:54:06 | Cursor Agent | Model: Cursor-C (grok-4.5) | NONE (2-dot tree) | unrel | unrel | 1086 | - | N | **MINE** |
| `codex-2/0424-01` | `39018905ea22` | 2026-12-08T13:01:36 | SubPrime | Model: Grok Build (SubPrime) | prima/build (3-dot) | 7 | 19 | 5 | - | N | **REVIEW** |
| `codex-2/0427-01` | `f4b0c6d47dd6` | 2026-12-08T13:59:48 | SubPrime | Model: Grok Build (SubPrime) | prima/build (3-dot) | 7 | 10 | 6 | - | N | **MINE** |
| `codex-2/intro-01` | `94c3188192cf` | 2026-12-07T09:16:54 | SubPrime | Model: Grok Build (SubPrime) | prima/build (3-dot) | 2 | 29 | 10 | - | N | **REVIEW** |
| `codex/0701-lab-0408/grok-1` | `b7ae881f29d5` | 2026-11-29T12:54:01 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1109 | - | N | **MINE** |
| `codex/0701-lab-0408/grok-2` | `6c8de695afae` | 2026-11-28T12:13:27 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1089 | - | N | **MINE** |
| `codex/0701-lab-0408/lead` | `ff35c3bc050b` | 2026-11-29T13:14:00 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1109 | - | N | **MINE** |
| `codex/0701-lab-0408/page` | `91370099c9ba` | 2026-11-29T13:13:13 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1191 | - | N | **MINE** |
| `collab/workstation-claude-2026-12-10` | `e589e38142e7` | 2026-12-10T16:30:29 | Mathias |  | prima/build (3-dot) | 1 | 0 | 1 | - | N | **MINE** |
| `collab/workstation-inputs-2026-12-10` | `97807afe3fd0` | 2026-12-10T16:35:25 | Prima | Model: Grok Bot (Prima) | prima/build (3-dot) | 1 | 0 | 4 | - | N | **MINE** |
| `cursor/build` | `709b9734bc74` | 2026-11-16T10:11:59 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1006 | - | N | **MINE** |
| `cursor/check-s1-crit10-0405-2026-12-09` | `1a9b873a6bfa` | 2026-12-09T18:37:32 | Cursor (checker) | Model: Cursor (checker) | NONE (2-dot tree) | unrel | unrel | 1149 | #36 | N | **MINE** |
| `cursor/check-s1-framing-01-2026-12-09` | `8df701d12cba` | 2026-12-09T17:00:12 | Cursor Checker | Model: Cursor (checker) | NONE (2-dot tree) | unrel | unrel | 1149 | #14 | N | **MINE** |
| `cursor/check-s1-framing-02-2026-12-09` | `d4bc1eb6bcb4` | 2026-12-09T17:19:39 | Cursor Agent | Model: Cursor (checker) | NONE (2-dot tree) | unrel | unrel | 1149 | #16 | N | **MINE** |
| `cursor/check-s1-framing-03-2026-12-09` | `070996d672e3` | 2026-12-09T17:28:06 | Cursor (checker) | Model: Cursor (checker) | NONE (2-dot tree) | unrel | unrel | 1149 | #18 | N | **MINE** |
| `cursor/check-s1-framing-04-2026-12-09` | `64487fafd396` | 2026-12-09T17:35:30 | Cursor (checker) | Model: Cursor (checker) | NONE (2-dot tree) | unrel | unrel | 1149 | #21 | N | **MINE** |
| `cursor/check-s1-framing-05-2026-12-09` | `2441f02d0054` | 2026-12-09T17:51:15 | Cursor (checker) | Model: Cursor (checker) | NONE (2-dot tree) | unrel | unrel | 1151 | #23 | N | **MINE** |
| `cursor/check-s1-framing-07-2026-12-09` | `307f2f96bca9` | 2026-12-09T17:59:25 | Cursor (checker) | Model: Cursor (checker) | NONE (2-dot tree) | unrel | unrel | 1149 | #25 | N | **MINE** |
| `cursor/check-s1-framing-08-2026-12-09` | `76291977c236` | 2026-12-09T18:06:52 | Cursor Agent | Model: Cursor (checker) | NONE (2-dot tree) | unrel | unrel | 1149 | #27 | N | **MINE** |
| `cursor/check-s1-framing-09-2026-12-09` | `85c7074dea1e` | 2026-12-09T18:12:54 | Cursor Agent | Model: Cursor (checker) | NONE (2-dot tree) | unrel | unrel | 1149 | #29 | N | **MINE** |
| `cursor/check-s1-framing-10-2026-12-09` | `726545e4803f` | 2026-12-09T18:23:36 | Cursor (checker) | Model: Cursor (checker) | NONE (2-dot tree) | unrel | unrel | 1149 | #31 | N | **MINE** |
| `cursor/check-s1-framing-11-2026-12-09` | `a0bb7b8c8e3f` | 2026-12-09T18:28:49 | Cursor (checker) | Model: Cursor (checker) | NONE (2-dot tree) | unrel | unrel | 1149 | #33 | N | **MINE** |
| `cursor/check-s1-set-02-2026-12-09` | `07a05722588e` | 2026-12-09T17:28:52 | Cursor Agent | Model: Cursor (checker) | NONE (2-dot tree) | unrel | unrel | 1149 | #19 | N | **MINE** |
| `cursor/clay-experience-research-2026-12-10` | `b45a79e6e0f9` | 2026-12-10T23:36:36 | Cursor Agent | Model: Cursor (researcher) | NONE (2-dot tree) | unrel | unrel | 151 | - | N | **MINE** |
| `cursor/fenton-lab-plan-2026-12-09` | `65ef8d11263d` | 2026-12-09T18:32:14 | Cursor Agent | Model: Cursor (sub-lead/planner/checker) | prima/build (3-dot) | 1 | 0 | 1 | #34 | N | **MINE** |
| `cursor/layered-intelligence-combined-2026-12-10` | `7e165e6d6544` | 2026-12-10T23:23:58 | Cursor Agent | Model: Cursor (sub-lead/planner/checker) | NONE (2-dot tree) | unrel | unrel | 153 | - | N | **MINE** |
| `cursor/layered-intelligence-design-2026-12-10` | `4cdac81c54d0` | 2026-12-10T23:20:07 | Cursor Agent | Model: Cursor (designer) | NONE (2-dot tree) | unrel | unrel | 150 | - | N | **SUPERSEDED** |
| `cursor/layered-intelligence-inputs-2026-12-10` | `39f620cda8e4` | 2026-12-10T17:18:25 | Prima | Model: Grok Bot (Prima) | NONE (2-dot tree) | unrel | unrel | 147 | - | N | **SUPERSEDED** |
| `cursor/layered-intelligence-labs-2026-12-10` | `e0aa093fdc95` | 2026-12-10T23:40:43 | Cursor Agent | Model: Cursor (researcher) | NONE (2-dot tree) | unrel | unrel | 175 | - | N | **SUPERSEDED** |
| `cursor/layered-intelligence-team-2026-12-10` | `998b300bacf7` | 2026-12-10T23:18:54 | Cursor Agent | Model: Cursor (sub-lead/planner/checker) | NONE (2-dot tree) | unrel | unrel | 150 | - | N | **SUPERSEDED** |
| `cursor/layered-labs-check-2026-12-10` | `395f78d36503` | 2026-12-10T23:43:54 | Prima | Model: Cursor (checker) | NONE (2-dot tree) | unrel | unrel | 153 | - | N | **MINE** |
| `cursor/s1-crit10-0405-report-a48d` | `3513b80f530b` | 2026-12-09T18:36:24 | Cursor (sub-lead) | Model: Cursor (sub-lead) | NONE (2-dot tree) | unrel | unrel | 1151 | #35 | N | **MINE** |
| `cursor/s1-framing-01-1bf8` | `3d7f2c2c459e` | 2026-12-09T16:57:56 | Cursor Agent | Model: Cursor (sub-lead) | NONE (2-dot tree) | unrel | unrel | 1150 | #13 | N | **MINE** |
| `cursor/s1-framing-02-report-a48d` | `01a881d4f5bf` | 2026-12-09T17:10:26 | Cursor (sub-lead) | Model: Cursor (sub-lead) | NONE (2-dot tree) | unrel | unrel | 1150 | #15 | N | **MINE** |
| `cursor/s1-framing-03-report-a48d` | `f1870a546528` | 2026-12-09T17:24:50 | Cursor (sub-lead) | Model: Cursor (sub-lead) | NONE (2-dot tree) | unrel | unrel | 1149 | #17 | N | **MINE** |
| `cursor/s1-framing-04-report-a48d` | `b2a5bf9c6553` | 2026-12-09T17:31:30 | Cursor (sub-lead) | Model: Cursor (sub-lead) | NONE (2-dot tree) | unrel | unrel | 1149 | #20 | N | **MINE** |
| `cursor/s1-framing-05-report-a48d` | `f3b8f7c943b8` | 2026-12-09T17:47:23 | Cursor (sub-lead) | Model: Cursor (sub-lead/planner/checker) | NONE (2-dot tree) | unrel | unrel | 1149 | #22 | N | **MINE** |
| `cursor/s1-framing-06-report-a48d` | `4ab2761e1d42` | 2026-12-09T17:55:52 | Cursor (sub-lead) | Model: Cursor (sub-lead/planner/checker) | NONE (2-dot tree) | unrel | unrel | 1149 | #24 | N | **MINE** |
| `cursor/s1-framing-08-report-a48d` | `51117cea3048` | 2026-12-09T18:03:56 | Cursor (sub-lead) | Model: Cursor (sub-lead/planner/checker) | NONE (2-dot tree) | unrel | unrel | 1149 | #26 | N | **MINE** |
| `cursor/s1-framing-09-report-a48d` | `e2a0f35fa811` | 2026-12-09T18:09:31 | Cursor (sub-lead) | Model: Cursor (sub-lead/planner/checker) | NONE (2-dot tree) | unrel | unrel | 1150 | #28 | N | **MINE** |
| `cursor/s1-framing-10-report-a48d` | `287de62bf209` | 2026-12-09T18:20:24 | Cursor (sub-lead) |  | NONE (2-dot tree) | unrel | unrel | 1150 | #30 | N | **MINE** |
| `cursor/s1-framing-11-report-a48d` | `ca218db03463` | 2026-12-09T18:26:42 | Cursor (sub-lead) |  | NONE (2-dot tree) | unrel | unrel | 1150 | #32 | N | **MINE** |
| `cursor/s1-set-01-02-report-a5dd` | `04bc4357673f` | 2026-12-09T16:50:31 | Cursor Agent | Model: Cursor (sub-lead) | NONE (2-dot tree) | unrel | unrel | 1149 | #12 | N | **MINE** |
| `cursor/s1-set03-0424-report-2026-12-09` | `a1cf60632b8d` | 2026-12-09T18:44:32 | Cursor (sub-lead) | Model: Cursor (sub-lead) | NONE (2-dot tree) | unrel | unrel | 1151 | #37 | N | **MINE** |
| `cursor/stage2-cores-2026-12-09` | `06a75717687a` | 2026-12-09T20:09:23 | t | Model: Grok Bot (Prima) | NONE (2-dot tree) | unrel | unrel | 116 | #39 | N | **MINE** |
| `cursor/stage2-cores-review-2026-12-09` | `4bd0ff66eac5` | 2026-12-10T00:12:20 | Cursor Agent | Model: Cursor (checker) | prima/build (3-dot) | 30 | 0 | 37 | #40 | N | **MINE** |
| `cursor/template-grammar-2026-12-11` | `e17d55c7fef8` | 2026-12-11T16:56:05 | Cursor Agent | Model: Cursor (researcher) | NONE (2-dot tree) | unrel | unrel | 190 | - | N | **MINE** |
| `cursor/wf-work-session-2026-12-09` | `180d292ad50f` | 2026-12-10T02:00:24 | Cursor Agent | Model: Cursor (builder) | NONE (2-dot tree) | unrel | unrel | 1164 | #38 | N | **MINE** |
| `cursor/wm-research-2026-12-09` | `8827b915befd` | 2026-12-09T20:05:40 | t | Model: Grok Bot (Prima) | NONE (2-dot tree) | unrel | unrel | 121 | #41 | N | **MINE** |
| `cursor/workshop-core-layered-2026-12-10` | `1534052cfce2` | 2026-12-10T23:42:28 | Cursor Agent | Model: Cursor (designer) | NONE (2-dot tree) | unrel | unrel | 156 | - | N | **MINE** |
| `cursor/workstation-build-a-2026-12-10` | `778449793379` | 2026-12-10T22:43:20 | Cursor Agent | Model: Cursor (builder) | NONE (2-dot tree) | unrel | unrel | 137 | - | N | **SUPERSEDED** |
| `cursor/workstation-check-2026-12-10` | `ee5ac46db45f` | 2026-12-10T22:45:20 | Cursor | Model: Cursor (checker) | NONE (2-dot tree) | unrel | unrel | 141 | - | N | **SUPERSEDED** |
| `cursor/workstation-core-2026-12-10` | `6df49dcba131` | 2026-12-10T22:37:05 | Cursor Agent | Model: Cursor (designer) | NONE (2-dot tree) | unrel | unrel | 122 | - | N | **SUPERSEDED** |
| `cursor/workstation-demo-2026-12-10` | `5621a97e45d4` | 2026-12-10T22:40:51 | Cursor Agent | Model: Cursor (builder) | NONE (2-dot tree) | unrel | unrel | 132 | - | N | **SUPERSEDED** |
| `cursor/workstation-design-2026-12-10` | `5358bdf35859` | 2026-12-10T22:43:00 | Cursor Agent | Model: Cursor (designer) | NONE (2-dot tree) | unrel | unrel | 137 | - | N | **SUPERSEDED** |
| `cursor/workstation-research-2026-12-10` | `3a408abb7602` | 2026-12-10T22:43:27 | Cursor Agent | Model: Cursor (researcher) | NONE (2-dot tree) | unrel | unrel | 137 | - | N | **SUPERSEDED** |
| `cursor/workstation-team-2026-12-10` | `2e18dd4fa0c7` | 2026-12-10T22:46:15 | Cursor Agent | Model: Cursor (sub-lead/planner/checker) | NONE (2-dot tree) | unrel | unrel | 142 | - | N | **SUPERSEDED** |
| `cursor/wstat-core-2026-12-10` | `3587315aa84b` | 2026-12-10T23:38:55 | Cursor Agent | Model: Cursor (sub-lead/planner/checker) | NONE (2-dot tree) | unrel | unrel | 143 | - | N | **MINE** |
| `docs/master-directory-2026-11-28` | `38826ddea7ef` | 2026-11-28T17:05:33 | Cursor Agent | Model: Cursor-C (Grok 4.5 medium) | prima/build (3-dot) | 0 | 118 | 0 | - | Y | **SUPERSEDED** |
| `gbtest/stage1-planner-2026-12-09` | `562311c29c0e` | 2026-12-09T18:46:24 | Cursor Agent | Model: Cursor (sub-lead/planner/checker) | prima/build (3-dot) | 17 | 0 | 6 | - | N | **MINE** |
| `gbtest/subprime-plan-2026-12-08` | `b31fc930ef07` | 2026-12-08T18:14:56 | Cursor Agent | Model: Grok Build cloud (sub-prime) | prima/build (3-dot) | 3 | 11 | 22 | #7 | N | **MINE** |
| `gbtest/wf-build-2026-12-08` | `f8ae386366dd` | 2026-12-08T22:56:18 | Cursor Agent |  | NONE (2-dot tree) | unrel | unrel | 1148 | #10(c) | N | **MINE** |
| `gbtest/wf-design-test-2026-12-08` | `ed93bd1753ed` | 2026-12-08T20:14:51 | Cursor Agent | Model: Cursor (tester) | prima/build (3-dot) | 27 | 8 | 35 | #9 | N | **MINE** |
| `gbtest/wf-rewrite-2026-12-08` | `2a1e01145434` | 2026-12-08T20:13:03 | Cursor Agent | Model: Cursor (sub-prime) | prima/build (3-dot) | 26 | 8 | 27 | #8 | N | **MINE** |
| `gbtest/wf-sublead-test-2026-12-09` | `042026ee485a` | 2026-12-09T16:42:31 | Cursor Agent | Model: Cursor (sub-lead) | NONE (2-dot tree) | unrel | unrel | 1150 | #11 | N | **MINE** |
| `gbtest/wm-demo-01` | `2335a16b87b1` | 2026-12-08T10:46:39 | Prima | Model: Grok Bot (Prima) | prima/build (3-dot) | 1 | 17 | 279 | - | N | **MINE** |
| `grok3/0404-guard-2026-11-30` | `8ad5bcd27130` | 2026-12-09T16:49:35 | Cursor Agent |  | NONE (2-dot tree) | unrel | unrel | 1113 | - | N | **MINE** |
| `grok3/0427-local-clock-2026-12-08` | `614ed8d25061` | 2026-12-08T13:47:57 | Mathias |  | prima/build (3-dot) | 2 | 10 | 15 | - | N | **MINE** |
| `grok3/done-when-once-2026-11-29` | `9320ba1e3142` | 2026-11-29T19:10:09 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1094 | - | N | **MINE** |
| `grok3/wf-v5-strict-why-2026-11-29` | `ef3c5d5ce154` | 2026-11-29T15:13:52 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1093 | - | N | **MINE** |
| `grok3/wf-why-first-impl-2026-11-29` | `2d2885325184` | 2026-11-29T13:47:26 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1092 | - | N | **MINE** |
| `grok4/0423-old-tests-under-lock-2026-11-29` | `5d37e990f368` | 2026-11-29T15:25:35 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1087 | - | N | **MINE** |
| `grok4/pack-hook-2026-11-29` | `81647203cc2f` | 2026-11-29T19:11:03 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1090 | - | N | **MINE** |
| `grok4/wf-pack-only-role-2026-11-29` | `14f8adbda322` | 2026-11-29T13:50:51 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1089 | - | N | **MINE** |
| `grok5/0408-board-withdrawn-2026-11-30` | `ce97a8267371` | 2026-11-30T16:47:32 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1114 | - | N | **MINE** |
| `grok5/0424-board-labels-2026-12-08` | `55aec56e6788` | 2026-12-08T11:11:36 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1113 | - | N | **MINE** |
| `grok5/0424-book-board-2026-11-30` | `bc8308b8b398` | 2026-11-30T14:46:46 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1112 | - | N | **MINE** |
| `grok5/merge-lines-2026-11-30` | `3a88c649a3a8` | 2026-11-30T12:11:22 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1108 | - | N | **MINE** |
| `grok5/withdrawn-hash-note-2026-11-29` | `bed3498393f6` | 2026-11-29T19:09:49 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1092 | - | N | **MINE** |
| `grok5/withdrawn-render-2026-11-29` | `4903a109da3b` | 2026-11-29T15:16:28 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1091 | - | N | **MINE** |
| `grok5/withdrawn-status-and-lab-why-2026-11-29` | `120ec19436db` | 2026-11-29T13:43:59 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1089 | - | N | **MINE** |
| `intro` | `812b2478c8a0` | 2026-12-07T13:51:45 | Prima | Model: Grok Bot (Prima) | prima/build (3-dot) | 2 | 29 | 9 | - | N | **REVIEW** |
| `packs` | `4da3f2af0377` | 2026-12-09T12:45:15 | Prima | Model: Grok Bot (Prima) | NONE (2-dot tree) | unrel | unrel | 1476 | - | N | **KEEP** |
| `pass/90.50.10.0405.05.01` | `8292cce2f174` | 2026-12-09T18:32:52 | Cursor (sub-lead) |  | NONE (2-dot tree) | unrel | unrel | 1151 | - | N | **CLOSE-OUT** |
| `pass/90.50.10.0413.05.01` | `acc175f583e9` | 2026-12-09T17:07:39 | Cursor (sub-lead) | Model: Cursor (sub-lead) | NONE (2-dot tree) | unrel | unrel | 1150 | - | N | **CLOSE-OUT** |
| `pass/90.50.10.0413.05.02` | `16d338eb1530` | 2026-12-09T17:09:01 | Cursor (sub-lead) | Model: Cursor (sub-lead) | NONE (2-dot tree) | unrel | unrel | 1150 | - | N | **CLOSE-OUT** |
| `pass/90.50.10.0416.05.01` | `e07cf4261a90` | 2026-11-23T13:54:35 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 957 | - | N | **CLOSE-OUT** |
| `pass/90.50.10.0419.05.02` | `b8b1d2da410a` | 2026-11-23T13:38:49 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1004 | - | N | **CLOSE-OUT** |
| `pass/90.50.10.0423.05.03` | `d8d047d7ec2d` | 2026-11-25T14:57:08 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1084 | - | N | **CLOSE-OUT** |
| `pass/90.50.10.0424.05.04` | `c574cdce971a` | 2026-12-09T18:43:58 | Cursor (sub-lead) | Model: Cursor (sub-lead) | NONE (2-dot tree) | unrel | unrel | 1114 | - | N | **CLOSE-OUT** |
| `pass/90.50.10.0498.05.01` | `a51abb94730b` | 2026-12-09T16:57:23 | Cursor-Builder-1 | Model: Cursor-Builder-1 | NONE (2-dot tree) | unrel | unrel | 1376 | - | N | **CLOSE-OUT** |
| `pass/90.50.10.0498.05.02` | `80cef802910f` | 2026-12-09T17:09:54 | Cursor (sub-lead) | Model: Cursor (sub-lead) | NONE (2-dot tree) | unrel | unrel | 1400 | - | N | **CLOSE-OUT** |
| `pass/90.50.10.0498.05.03` | `911eba82553a` | 2026-12-09T17:24:20 | Cursor (sub-lead) | Model: Cursor (sub-lead) | NONE (2-dot tree) | unrel | unrel | 1156 | - | N | **CLOSE-OUT** |
| `pass/90.50.10.0498.05.04` | `0804ab0c222c` | 2026-12-09T17:31:01 | Cursor (sub-lead) | Model: Cursor (sub-lead) | NONE (2-dot tree) | unrel | unrel | 1154 | - | N | **CLOSE-OUT** |
| `pass/90.50.10.0498.05.05` | `ee6ebdfada27` | 2026-12-09T17:45:09 | Cursor (sub-lead) | Model: Cursor (sub-lead) | NONE (2-dot tree) | unrel | unrel | 1152 | - | N | **CLOSE-OUT** |
| `pass/90.50.10.0498.05.07` | `9cceca98a547` | 2026-12-09T17:55:04 | Cursor (sub-lead) | Model: Cursor (sub-lead/planner/checker) | NONE (2-dot tree) | unrel | unrel | 1152 | - | N | **CLOSE-OUT** |
| `pass/90.50.10.0498.05.08` | `742a69ac16b4` | 2026-12-09T18:03:10 | Cursor (sub-lead) | Model: Cursor (sub-lead/planner/checker) | NONE (2-dot tree) | unrel | unrel | 1152 | - | N | **CLOSE-OUT** |
| `pass/90.50.10.0498.05.09` | `adba000ef967` | 2026-12-09T18:08:57 | Cursor (sub-lead) | Model: Cursor (sub-lead/planner/checker) | NONE (2-dot tree) | unrel | unrel | 1150 | - | N | **CLOSE-OUT** |
| `pass/90.50.10.0498.05.10` | `8cf3f6f7ef3f` | 2026-12-09T18:19:51 | Cursor (sub-lead) |  | NONE (2-dot tree) | unrel | unrel | 1152 | - | N | **CLOSE-OUT** |
| `pass/90.50.10.0498.05.11` | `0f96a80f1cbd` | 2026-12-09T18:26:10 | Cursor (sub-lead) |  | NONE (2-dot tree) | unrel | unrel | 1150 | - | N | **CLOSE-OUT** |
| `plan/codex-sublead-2026-11-28` | `4a27c17916be` | 2026-11-28T17:40:26 | Cursor Agent | Model: Cursor-C (Grok 4.5 medium) | prima/build (3-dot) | 1 | 113 | 2 | - | N | **MINE** |
| `plan/stage1-status-2026-11-28` | `fe85e57e2324` | 2026-11-28T17:25:44 | Cursor Agent | Model: Cursor-C (Grok 4.5 medium) | prima/build (3-dot) | 2 | 114 | 1 | - | N | **MINE** |
| `prima/build` | `97c6309af4b7` | 2026-12-08T19:19:14 | Prima | Model: Grok Bot (Prima) | prima/build (3-dot) | 0 | 0 | 0 | - | Y | **KEEP** |
| `prima/wf-agents-hash` | `c22432933398` | 2026-11-19T10:34:08 | Prima | Model: Grok Bot (Prima builder-b21) | NONE (2-dot tree) | unrel | unrel | 937 | - | N | **MINE** |
| `prima/wf-board-dev` | `193da07cec15` | 2026-11-18T14:58:47 | Prima | Model: Grok Bot (Prima builder-b18) | NONE (2-dot tree) | unrel | unrel | 935 | - | N | **MINE** |
| `prima/wf-harden-dev` | `2b5a7efab70b` | 2026-11-19T09:43:16 | Prima | Model: Grok Bot (Prima builder-b20) | NONE (2-dot tree) | unrel | unrel | 935 | - | N | **MINE** |
| `prima/wf-merge-rehearsal` | `52d35db09280` | 2026-11-19T09:30:26 | Prima | Model: Grok Bot (Prima builder-b19) | NONE (2-dot tree) | unrel | unrel | 936 | - | N | **MINE** |
| `prima/wf-q14-draft` | `5b14a7c4a3bc` | 2026-11-19T09:40:15 | Prima | Model: Grok Bot (Prima builder-b19) | NONE (2-dot tree) | unrel | unrel | 939 | - | N | **MINE** |
| `reference/lib-build` | `cce5d257679c` | 2026-11-18T14:05:10 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 37242 | - | N | **MINE** |
| `research/composer-lang-core-2026-11-28` | `be9eafeb1d70` | 2026-11-28T16:55:21 | Cursor Agent | Model: Cursor-C (Composer 2.5) | prima/build (3-dot) | 1 | 120 | 1 | - | N | **REVIEW** |
| `research/grok45-lang-core-2026-11-28` | `395565e02188` | 2026-11-28T16:53:20 | Cursor Agent | Model: Cursor-C (Grok 4.5 low) | prima/build (3-dot) | 1 | 120 | 1 | - | N | **REVIEW** |
| `research/grok47-lang-core-2026-11-28` | `9bb8f0a3332f` | 2026-11-28T17:04:02 | Cursor Agent | Model: Cursor-C (Grok 4.7 medium) | prima/build (3-dot) | 1 | 120 | 2 | - | N | **REVIEW** |
| `research/reference` | `44310f4f4e3f` | 2026-12-10T17:32:21 | Prima | Model: Grok Bot (Prima) | prima/build (3-dot) | 2 | 0 | 59 | - | N | **KEEP** |
| `returns` | `85aa65f29f54` | 2026-11-30T15:58:20 | Prima | Model: Grok Bot (Prima) | NONE (2-dot tree) | unrel | unrel | 1112 | - | N | **KEEP** |
| `review/codex-batch1-2026-11-28` | `a4ef4fb1d03c` | 2026-11-28T17:06:53 | Cursor Agent | Model: Cursor-C (Grok 4.5 medium) | prima/build (3-dot) | 1 | 118 | 1 | - | N | **MINE** |
| `spec/wf-sublead-pyramid-2026-11-28` | `e8db946614c8` | 2026-11-28T17:42:45 | Cursor Agent | Model: Cursor-C (Grok 4.5 medium) | prima/build (3-dot) | 1 | 112 | 1 | - | N | **MINE** |
| `spec/wf-sublead-pyramid-2026-11-28-b` | `0eab19d6b5db` | 2026-11-28T17:54:40 | Cursor Agent | Model: Cursor-C (Grok 4.5 medium) | prima/build (3-dot) | 1 | 110 | 2 | - | N | **MINE** |
| `subprime/trial-2026-11-30` | `265d78911436` | 2026-11-30T16:36:33 | SubPrime | Model: Grok Build (SubPrime) | prima/build (3-dot) | 1 | 44 | 3 | - | N | **MINE** |
| `throwaway/model-pong/base` | `3d47b85f9d3e` | 2026-11-30T10:16:06 | Prima | Model: Grok Bot (Prima) | NONE (2-dot tree) | unrel | unrel | 897 | - | N | **JUNK** |
| `throwaway/model-pong/grok1` | `120dd54e5dd4` | 2026-12-02T10:23:16 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 957 | - | N | **JUNK** |
| `throwaway/model-pong/grok2` | `8d54e4557713` | 2026-12-03T11:45:47 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 973 | - | N | **JUNK** |
| `throwaway/model-pong/lead` | `a7d5122ecc2f` | 2026-12-03T11:10:00 | Mathias |  | NONE (2-dot tree) | unrel | unrel | 1152 | - | N | **JUNK** |
| `wf` | `c5be1ad75d6b` | 2026-12-10T15:14:40 | Prima | Model: Grok Bot (Prima) | NONE (2-dot tree) | unrel | unrel | 1164 | - | N | **KEEP** |
| `wf-functional` | `3daaa4861346` | 2026-11-19T11:42:48 | Prima | Model: Grok Bot (Prima builder-b21) | NONE (2-dot tree) | unrel | unrel | 941 | - | N | **MINE** |
| `workflow` | `f8ae386366dd` | 2026-12-08T22:56:18 | Cursor Agent |  | NONE (2-dot tree) | unrel | unrel | 1148 | - | N | **KEEP** |

### Firesale inventory (compact)

| Branch | Tip | PR | Class | Note |
|---|---|---|---|---|
| `firesale/board-spike-claims-label-fix-2026-12-10` | `7c286af54680` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/board-spike-claims-label-fix-check-2026-12-10` | `7fde0639bf55` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/board-spike-claims-wording-2026-12-10` | `cb6f5c87939e` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/board-spike-claims-wording-check-2026-12-10` | `e6f013628ed6` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/board-spike-two-column-apply-2026-12-10` | `6b40eecc3990` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/board-spike-two-column-apply-check-2026-12-10` | `f3e3ce247c77` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/board-spike-two-column-claims-2026-12-10` | `25f16377f305` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/board-spike-two-column-claims-check-2026-12-10` | `ab1649aab2ed` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/board-spike-two-column-header-2026-12-10` | `f279008b84e2` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/board-spike-two-column-header-check-2026-12-10` | `2058ec2c9e57` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/book-page-kinds-compare-2026-12-10` | `3c216f3884cc` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/book-setup-2026-12-10` | `8b673f9af325` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/book-setup-check-2026-12-10` | `70aa8972a937` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/book-setup-goals-2026-12-10` | `d60c720f17df` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/book-setup-goals-check-2026-12-10` | `4896c4b6dbe9` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/book-setup-goals-fix-2-2026-12-10` | `2084d6733414` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/book-setup-goals-fix-2-check-2026-12-10` | `256402a6dffc` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/book-setup-goals-fix-2026-12-10` | `748e871296f7` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/book-setup-goals-fix-check-2026-12-10` | `283f022cdd0c` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/doc-audit-2026-12-10` | `277737fbf4fe` | #46 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/doc-audit-v17-2026-12-10` | `6e0cd4643bb0` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/four-goals-framing-2026-12-10` | `dab9fb1691be` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/four-goals-framing-check-2026-12-10` | `c35cd0cd3154` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/four-goals-framing-fix-2026-12-10` | `f9f923eee327` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/four-goals-framing-fix-check-2026-12-10` | `91d61549a46f` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/goal1-framing-2026-12-10` | `b86476fe43f4` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/goal1-framing-check-2026-12-10` | `7ded021be3f7` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/goal2-framing-2026-12-10` | `e3826d12ab4f` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/goal2-framing-check-2026-12-10` | `70e9ace693dc` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/goal2-framing-fix-2-2026-12-10` | `6c51df0ef792` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/goal2-framing-fix-2-check-2026-12-10` | `3514bf3eed79` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/goal2-framing-fix-2026-12-10` | `2bfcf62b4736` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/goal2-framing-fix-check-2026-12-10` | `8f8407030871` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/goal4-framing-2026-12-10` | `0b723b934774` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/goal4-framing-check-2026-12-10` | `1b3fc5240008` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/index-2026-12-10` | `4dd4d3b60c19` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/index-refresh-2-2026-12-10` | `edad89aae2e6` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/index-refresh-2026-12-10` | `9732a7d5aa80` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-book-header-2026-12-10` | `590df04660ed` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-book-header-check-2026-12-10` | `3e462e0d4960` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-claim-count-2026-12-10` | `4215da7d229e` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-claim-count-check-2026-12-10` | `63b601e8110c` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-claimed-by-2026-12-10` | `df0c996286fc` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-claimed-by-check-2026-12-10` | `5f1179216eaf` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-claims-next-2026-12-10` | `e6574f58be04` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-claims-next-check-2026-12-10` | `1ec763185c3c` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-closed-count-2026-12-10` | `15d09588bc95` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-closed-count-check-2026-12-10` | `bbc7345a572e` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-distinct-actors-2026-12-10` | `f97f46d70293` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-distinct-actors-check-2026-12-10` | `aa83ba3be7e6` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-distinct-dates-2026-12-10` | `c93dd0d34524` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-distinct-dates-check-2026-12-10` | `9e1e0bf6e0aa` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-distinct-kinds-2026-12-10` | `97a6ce2d6e91` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-distinct-kinds-check-2026-12-10` | `01d9e6324cef` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-distinct-roles-2026-12-10` | `b1a3aa2a3b09` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-distinct-roles-check-2026-12-10` | `ddf74b073445` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-elevate-count-2026-12-10` | `bfb88bb7fd82` | #61 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/live-board-elevate-count-check-2026-12-10` | `3a60503e6ff0` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-empty-colspan-2026-12-10` | `17ef4ffd0e53` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-empty-colspan-check-2026-12-10` | `cffb44bdd0ef` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-entry-count-2026-12-10` | `36766fe48f3f` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-entry-count-check-2026-12-10` | `71a55175f90e` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-face-count-2026-12-10` | `5e15334790e3` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-face-count-check-2026-12-10` | `3295ae4aec93` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-first-log-date-2026-12-10` | `db6b549c6287` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-first-log-date-check-2026-12-10` | `3c3d08a9ecc5` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-first-pass-holder-2026-12-10` | `65ff09df9557` | #60 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/live-board-first-pass-holder-check-2026-12-10` | `53f5b9f3b9e1` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-goals-2026-12-10` | `00adc8d216e4` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-goals-check-2026-12-10` | `36f8e773fb84` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-grant-count-2026-12-10` | `e0af6c661e22` | #62 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/live-board-grant-count-check-2026-12-10` | `1385b9714859` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-last-event-2026-12-10` | `daae26304845` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-last-event-actor-2026-12-10` | `80309fd6c003` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-last-event-actor-check-2026-12-10` | `4023fb5d2b5e` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-last-event-check-2026-12-10` | `e9b9faf8874d` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-last-event-kind-2026-12-10` | `96e067f620b8` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-last-event-kind-check-2026-12-10` | `b700067b3e14` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-last-log-date-2026-12-10` | `303aabd4584d` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-last-log-date-check-2026-12-10` | `09e4409bad93` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-latest-pass-holder-2026-12-10` | `a845bea01936` | #59 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/live-board-latest-pass-holder-check-2026-12-10` | `562b8a77f052` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-lock-held-by-2026-12-10` | `ebc75c5a6502` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-lock-held-by-check-2026-12-10` | `ccba844e8588` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-log-events-2026-12-10` | `d097e5bb8a1a` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-log-events-check-2026-12-10` | `43891328d31c` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-log-events-fix-2026-12-10` | `2ebd10979af8` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-log-events-fix-check-2026-12-10` | `44d610464c87` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-log-span-2026-12-10` | `f20f87e6dd3b` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-log-span-check-2026-12-10` | `8b55400e3181` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-next-acts-2026-12-10` | `f9f77d60ae89` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-next-acts-check-2026-12-10` | `99efebcee92f` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-pass-count-2026-12-10` | `1d2ff9a5af44` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-pass-count-check-2026-12-10` | `a1e882edda9b` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-person-count-2026-12-10` | `11f9f2f1e34d` | #63 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/live-board-person-count-check-2026-12-10` | `dbff1cfeb8e2` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-prima-count-2026-12-10` | `22d285c35017` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-prime-2026-12-10` | `a09cd626bac0` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-prime-check-2026-12-10` | `b19e767a367c` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-prime-count-2026-12-10` | `54fe105117f6` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-prime-count-check-2026-12-10` | `d15ca02c4fd6` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-signin-log-names-2026-12-10` | `48a7f8ff82dc` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-signin-log-names-check-2026-12-10` | `8d66604f2434` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-step-tally-2026-12-10` | `0ae4cb31af39` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-step-tally-check-2026-12-10` | `d43c56183d62` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-tool-count-2026-12-10` | `cab2255fa69d` | #64 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/live-board-tool-count-check-2026-12-10` | `fc69b966d440` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-two-column-apply-2026-12-10` | `58d754883881` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-two-column-apply-check-2026-12-10` | `c179b8065028` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/live-board-two-column-header-2026-12-10` | `670f157846e6` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/live-board-two-column-header-check-2026-12-10` | `51b142e64010` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-addendum-board-claims-2026-12-10` | `3c2bbc8c8299` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-addendum-board-claims-check-2026-12-10` | `8d459bea485c` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-addendum-claims-2026-12-10` | `37242ebb6abf` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-addendum-claims-check-2026-12-10` | `3054f401fa4d` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-catches-2026-12-10` | `cb6f227ad775` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-coverage-2026-12-10` | `885bf441e4d6` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-coverage-check-2026-12-10` | `513a4e33ff18` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-coverage-later-2026-12-10` | `3c97d3c3a011` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-coverage-later-check-2026-12-10` | `0bec1273b16e` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-draft-gap-list-2026-12-10` | `459b02142226` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-draft-gap-list-check-2026-12-10` | `1d37ea6b719a` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-draft-missing-branches-2026-12-10` | `8c9f832b04fe` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-draft-missing-branches-check-2026-12-10` | `4e87d9e84891` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-draft-stale-lines-2026-12-10` | `615b5cb4d7cf` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-draft-stale-lines-check-2026-12-10` | `8a57916ed1b4` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-firesale-section-2026-12-10` | `6dd1bdaa033d` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-note-coverage-2026-12-10` | `190860a37ff5` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-note-coverage-check-2026-12-10` | `572a3cd32461` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-note-coverage-fix-2026-12-10` | `1df103adc715` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-note-coverage-fix-check-2026-12-10` | `1f80e2d40506` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-note-live-board-colspan-2026-12-10` | `f1f2228906d3` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-note-live-board-colspan-check-2026-12-10` | `68a09e874929` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-note-open-section-2026-12-10` | `7ecf71aa3ebb` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-note-open-section-check-2026-12-10` | `c212ca43bf8e` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-note-research-pass-cycle-2026-12-10` | `e7f4665df2a3` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-note-research-pass-cycle-check-2026-12-10` | `afecbccc9643` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-note-two-column-header-2026-12-10` | `4b5b86b69390` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-note-two-column-header-check-2026-12-10` | `d5a9303a7149` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-open-section-2026-12-10` | `484bd65a0ff0` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-open-section-check-2026-12-10` | `3b46ea3a8a1b` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-reading-2026-12-10` | `0bc0ad20a19c` | #56 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/morning-report-combined-2026-12-10` | `708b69138f1b` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-combined-check-2026-12-10` | `78ceb7ff5eb2` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-combined-later-2026-12-10` | `982b89378f76` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-combined-later-check-2026-12-10` | `95760615baad` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-combined-research-2026-12-10` | `fdf1179203c7` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-combined-research-check-2026-12-10` | `bd366cef5826` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-firesale-2026-12-10` | `5ab34a37ab5a` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-firesale-full-2026-12-10` | `664b6ea3585e` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-firesale-full-check-2026-12-10` | `fd5b7759eb66` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-firesale-later-2026-12-10` | `35bff890393c` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-firesale-later-check-2026-12-10` | `2bee48db034b` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-2026-12-10` | `a0dc99c7a44f` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-book-goals-2026-12-10` | `774baf809347` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-book-goals-check-2026-12-10` | `9fb56675d1e7` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-check-2026-12-10` | `b84ad1a7d9ba` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-claim-count-2026-12-10` | `f4f8624682ed` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-claim-count-check-2026-12-10` | `06108b133f41` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-claimed-by-2026-12-10` | `be91364cc2bb` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-claimed-by-check-2026-12-10` | `11b77f572079` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-claims-next-2026-12-10` | `9183cab9c7f9` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-claims-next-check-2026-12-10` | `a48b5cfcf755` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-closed-count-2026-12-10` | `d58ebb259694` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-closed-count-check-2026-12-10` | `1417fb322ae8` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-columns-2026-12-10` | `3b5f5f355ce9` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-columns-check-2026-12-10` | `3e49edb752f9` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-distinct-actors-2026-12-10` | `e4e8955bafb3` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-distinct-actors-check-2026-12-10` | `53035044545a` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-distinct-kinds-2026-12-10` | `e98cc242c50c` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-distinct-kinds-check-2026-12-10` | `ea898e2e1eb1` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-elevate-count-2026-12-10` | `683889d4c2af` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-elevate-count-check-2026-12-10` | `d7e50e2406aa` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-entry-count-2026-12-10` | `b1a334cb6072` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-entry-count-check-2026-12-10` | `e92bc2125ea7` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-face-count-2026-12-10` | `caa628230f48` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-face-count-check-2026-12-10` | `4d59f2061560` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-first-log-date-2026-12-10` | `2aac3077771c` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-first-log-date-check-2026-12-10` | `c160c070bca1` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-first-pass-holder-2026-12-10` | `a6e8dcbad13a` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-first-pass-holder-check-2026-12-10` | `b42b939b952f` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-fix-2026-12-10` | `eb5b83143659` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-fix-check-2026-12-10` | `186498919a69` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-goals-2026-12-10` | `860d689da225` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-goals-check-2026-12-10` | `05e5ce25c462` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-grant-count-2026-12-10` | `958cdf9d935c` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-grant-count-check-2026-12-10` | `35c8efc85f32` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-last-event-2026-12-10` | `fffd48ab9f99` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-last-event-actor-2026-12-10` | `cfccfa08d93b` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-last-event-actor-check-2026-12-10` | `8bbdc664da04` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-last-event-check-2026-12-10` | `55896d9551fe` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-last-event-fix-2026-12-10` | `1c9c82867159` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-last-event-fix-check-2026-12-10` | `6b720964df07` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-last-event-kind-2026-12-10` | `6de30ed6f9db` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-last-event-kind-check-2026-12-10` | `3a1622e3fa97` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-last-log-date-2026-12-10` | `df49823594ee` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-last-log-date-check-2026-12-10` | `1c4678a25ddf` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-latest-pass-holder-2026-12-10` | `28b2ec09cfd2` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-latest-pass-holder-check-2026-12-10` | `047dba559cda` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-live-columns-2026-12-10` | `b5f68da61f33` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-live-columns-check-2026-12-10` | `f2e605b758ce` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-lock-held-by-2026-12-10` | `1d3043399acb` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-lock-held-by-check-2026-12-10` | `f1050754c7b3` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-log-events-2026-12-10` | `a8fbeec3de0d` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-log-events-check-2026-12-10` | `fae6a2c7d143` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-log-span-2026-12-10` | `b3c7ca71520e` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-log-span-check-2026-12-10` | `3be8859629b4` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-next-acts-2026-12-10` | `a94723bd1ddc` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-next-acts-check-2026-12-10` | `b8e4b3447a90` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-pass-count-2026-12-10` | `508b8f0e1f05` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-pass-count-check-2026-12-10` | `ad5069b3d33c` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-prime-2026-12-10` | `f53fe6e817bb` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-prime-check-2026-12-10` | `6281d174ea26` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-scoped-2026-12-10` | `ca13914e8006` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-scoped-check-2026-12-10` | `6715574c1785` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-signin-2026-12-10` | `a62c0f632cfc` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-signin-check-2026-12-10` | `e2007081860a` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-signin-names-2026-12-10` | `fc26046171bd` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-signin-names-check-2026-12-10` | `8609c542469e` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-report-plain-step-tally-2026-12-10` | `b0f30c734e82` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-report-plain-step-tally-check-2026-12-10` | `47645e424ff0` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/morning-section-after-fixes-2026-12-10` | `9f30336cbaee` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-section-count-2026-12-10` | `b9607fbbf5ff` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-section-late-2026-12-10` | `0156007d8ad6` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-section-stage3-2026-12-10` | `8a04de90dd1e` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/morning-section-update-2026-12-10` | `3bd157eef1cd` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/newcomer-howto-check-2026-12-10` | `51419142fceb` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/newcomer-walkthrough-2026-12-10` | `673e7029c95d` | #53 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/night-summary-2026-12-10` | `006cb6f989dc` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/open-pass-claims-wording-2026-12-10` | `aec395441f54` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/open-pass-claims-wording-check-2026-12-10` | `c53011bfbfa8` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/open-pass-claims-wording-fix-2026-12-10` | `6ebf81c66623` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/open-pass-claims-wording-fix-check-2026-12-10` | `03b0ae721b47` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/page-kinds-2026-12-10` | `3ef645d3bd96` | #51 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/page-kinds-check-2026-12-10` | `8dc5514544e4` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/parked-questions-2026-12-10` | `2b235892b323` | #57 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/pong-review-2026-12-10` | `ab4fc4c1b327` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/pong-spike-2026-12-10` | `c8602abefaee` | #45 | **JUNK** | practice/spike |
| `firesale/research-four-goals-2026-12-10` | `6e11e1a16d89` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/research-four-goals-check-2026-12-10` | `cb3c3b7b14f7` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/research-pass-cycle-copy-2026-12-10` | `b6fa5f496d24` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/research-pass-cycle-copy-check-2026-12-10` | `af1f165881e2` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/research-pass-cycle-list-2026-12-10` | `2053502994ad` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/research-pass-cycle-list-check-2026-12-10` | `fab67c6558f7` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/research-wording-2026-12-10` | `6e6649188c89` | #58 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/signin-framing-2026-12-10` | `b1911e5b2ee6` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/signin-framing-check-2026-12-10` | `3d89b0a71635` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/signin-live-board-2026-12-10` | `8fb2d296a031` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/signin-live-board-check-2026-12-10` | `d06fe35a75dc` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/signin-live-board-fix-2026-12-10` | `1a1e1c3bd364` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/signin-live-board-fix-check-2026-12-10` | `1a5455caf745` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/stage1-aid-2026-12-10` | `8a197eb083a4` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/stage1-aid-check-2026-12-10` | `6d9678217653` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/stage1-aid-path-2026-12-10` | `a5b04be3f493` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/stage1-aid-path-check-2026-12-10` | `b78d2d340f5d` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/stage1-checklist-2026-12-10` | `b6084dcee20c` | #52 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/stage1-checklist-path-2-2026-12-10` | `13430a5e4534` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/stage1-checklist-path-2-check-2026-12-10` | `4361fba9a2d9` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/stage1-checklist-path-2026-12-10` | `4312c5851904` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/stage1-checklist-path-check-2026-12-10` | `5876a4e2c45f` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/stage1-snags-2026-12-10` | `259198184b0e` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/stage2-plan-2026-12-10` | `d132c9b4ad3c` | #43 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/stage2-plan-check-2026-12-10` | `ea21577a5402` | #48 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/stage2-plan-signin-wording-2026-12-10` | `789dc2ea69d5` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/stage2-walk-2026-12-10` | `6dd9e8b2ca08` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/stage2-walk-check-2026-12-10` | `548828b00ede` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/stage2-work-orders-check-2026-12-10` | `102b6d317772` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/stage3-framing-2026-12-10` | `c82f8be61581` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/stage3-framing-check-2026-12-10` | `dbba9e1f4a58` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/stage3-framing-fix-2026-12-10` | `e32f5bb56302` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/stage3-framing-fix-check-2026-12-10` | `74982458b49e` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/stage4-5-framing-2026-12-10` | `af646ef189d4` | #49 | **MINE** | open HOLD PR — skim before delete |
| `firesale/stage4-5-framing-check-2026-12-10` | `89060c4d85f6` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/stage6-7-framing-2026-12-10` | `7bf921e9f643` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/stage6-9-framing-check-2026-12-10` | `fcfe8ec28ab5` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/stage8-9-framing-2026-12-10` | `d26b07e1d46e` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/stale-lock-proposals-2026-12-10` | `6845b97bd24e` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/stale-lock-wording-2026-12-10` | `3903f1b7f26f` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/stale-stage2-wording-2026-12-10` | `396e309564af` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/stale-stage2-wording-check-2026-12-10` | `6d15545da3d9` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/storage-crash-tests-2026-12-10` | `307c75fd60f2` | #54 | **MINE** | open HOLD PR — skim before delete |
| `firesale/storage-research-2026-12-10` | `ba2e84af75cc` | #42 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/template-compute-2026-12-10` | `e2548cf7c89a` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/template-compute-check-2026-12-10` | `b09167987f84` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/wf-board-fields-2026-12-10` | `e641b2a2f4c7` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/wf-board-fields-check-2026-12-10` | `bbdddea4d6e1` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/wf-hostile-2026-12-10` | `60a3c9422065` | #50 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/wf-hostile-groups-2026-12-10` | `182ed55a4494` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/wf-map-check-2026-12-10` | `0325e76055b7` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/wf-source-map-2026-12-10` | `3d201190e368` | #47 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/why-collector-2026-12-10` | `e154d06d43a1` | #44 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/why-collector-review-2026-12-10` | `db038b2e688f` | #55 | **MINE** | firesale deliverable with open HOLD PR — mine docs then clos |
| `firesale/wm-board-review-2026-12-10` | `82142e7393dd` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/wm-board-spike-2026-12-10` | `f1a70ad969c9` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/wm-live-board-2026-12-10` | `d588d3ac7ca5` | - | **JUNK** | firesale one-shot without open PR (proposal delete after ski |
| `firesale/wm-live-board-check-2026-12-10` | `a6b737820432` | - | **SUPERSEDED** | checker sibling; value in parent if any |
| `firesale/wm-research-review-2026-12-10` | `dba110c78799` | - | **SUPERSEDED** | checker sibling; value in parent if any |


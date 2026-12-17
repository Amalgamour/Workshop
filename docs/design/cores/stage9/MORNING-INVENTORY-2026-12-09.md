# Morning inventory — Stage 2–9 core designs (2026-12-09 night)

**Role:** Stage 2 core-design slice for Prima's morning report (~96% of the night's work).  
**Design tip:** `d49eba39ebf7e0ca021c9026433067f0325c61d3` on `cursor/stage2-cores-2026-12-09`.  
**Checker tip:** [REVIEW-23](https://github.com/Amalgamour/Workshop/blob/541f3a35b24c75e0f32b9160af4ade25728c0620/docs/design/cores/stage9/REVIEW-23.md) @ `541f3a35`.  
**Page count:** **80** core design HTML pages (stages 2–9).  
**Framing status:** checker **ready** @ `d49eba39` (REVIEW-23 accepted).

---

## 1. What tonight was

Tonight the team drew **proposal** core design pages for workflow stages **2 through 9**: thousand-band maps, NN00/NN01 patterns, band open flows, and stage-specific tools (guardianship, storage, messaging, menus, workshop apps, compute-led work, celebration/game framing). Each page is dark HTML with diagrams, optional screen mockups, Decided / Answered / Open blocks, and version changelogs. The work **frames** Matthew's roadmap and seated specs; it does **not** open bands, seat new law, or run builder passes. **Nothing was merged** to the main build line; design stays on [PR #39](https://github.com/Amalgamour/Workshop/pull/39) and checker notes on [PR #40](https://github.com/Amalgamour/Workshop/pull/40).

---

## 2. All core design pages (night-index verdicts)

Verdicts from [NIGHT-INDEX-2026-12-09.md](https://github.com/Amalgamour/Workshop/blob/d49eba39ebf7e0ca021c9026433067f0325c61d3/docs/design/cores/NIGHT-INDEX-2026-12-09.md) @ `d49eba39`. **Thin** does not appear on any row tonight; all listed pages are **Fits** (some notes add diagram or review tags).

| Stage | Page title | Path | Night-index verdict |
|------:|------------|------|---------------------|
| 2 | Stage 2 Overview | `docs/design/cores/stage2/Stage 2 Overview Core Design.html` | Fits |
| 2 | Lock the Door | `docs/design/cores/stage2/Lock the Door Core Design.html` | Fits |
| 2 | NN00 Register | `docs/design/cores/stage2/NN00 Register Core Design.html` | Fits |
| 2 | NN01 Master | `docs/design/cores/stage2/NN01 Master Core Design.html` | Fits |
| 2 | Band Open | `docs/design/cores/stage2/Band Open Core Design.html` | Fits |
| 2 | Sign-in and Writer | `docs/design/cores/stage2/Sign-in and Writer Core Design.html` | Fits |
| 2 | Stage 2 Labs | `docs/design/cores/stage2/Stage 2 Labs Core Design.html` | Fits |
| 3 | Stage 3 Overview | `docs/design/cores/stage3/Stage 3 Overview Core Design.html` | Fits |
| 3 | NN00 Register | `docs/design/cores/stage3/NN00 Register Core Design.html` | Fits |
| 3 | NN01 Master | `docs/design/cores/stage3/NN01 Master Core Design.html` | Fits |
| 3 | Band Open | `docs/design/cores/stage3/Band Open Core Design.html` | Fits |
| 3 | Guardianship Rule List | `docs/design/cores/stage3/Guardianship Rule List Core Design.html` | Fits |
| 3 | First Proof | `docs/design/cores/stage3/First Proof Core Design.html` | Fits |
| 3 | Review Tool | `docs/design/cores/stage3/Review Tool Core Design.html` | Fits |
| 3 | Stage 3 Labs | `docs/design/cores/stage3/Stage 3 Labs Core Design.html` | Fits (v4 · REVIEW-17) |
| 4 | Stage 4 Overview | `docs/design/cores/stage4/Stage 4 Overview Core Design.html` | Fits |
| 4 | Small Files | `docs/design/cores/stage4/Small Files Core Design.html` | Fits (diagram v3) |
| 4 | Five-Step Write | `docs/design/cores/stage4/Five-Step Write Core Design.html` | Fits |
| 4 | Recovery and Power-Cut Test | `docs/design/cores/stage4/Recovery and Power-Cut Test Core Design.html` | Fits |
| 4 | Page Index and Chain Hash | `docs/design/cores/stage4/Page Index and Chain Hash Core Design.html` | Fits |
| 4 | Locked Face 00 | `docs/design/cores/stage4/Locked Face 00 Core Design.html` | Fits |
| 4 | Start-up Check | `docs/design/cores/stage4/Start-up Check Core Design.html` | Fits |
| 4 | Journal | `docs/design/cores/stage4/Journal Core Design.html` | Fits (diagram v3) |
| 4 | NN00 Register | `docs/design/cores/stage4/NN00 Register Core Design.html` | Fits |
| 4 | NN01 Master | `docs/design/cores/stage4/NN01 Master Core Design.html` | Fits |
| 4 | Band Open | `docs/design/cores/stage4/Band Open Core Design.html` | Fits |
| 4 | Stage 4 Labs | `docs/design/cores/stage4/Stage 4 Labs Core Design.html` | Fits (v2 · REVIEW-17) |
| 5 | Stage 5 Overview | `docs/design/cores/stage5/Stage 5 Overview Core Design.html` | Fits |
| 5 | Message as Log Entry | `docs/design/cores/stage5/Message as Log Entry Core Design.html` | Fits |
| 5 | Pass Messages on Page Log | `docs/design/cores/stage5/Pass Messages on Page Log Core Design.html` | Fits |
| 5 | Who May Message Whom | `docs/design/cores/stage5/Who May Message Whom Core Design.html` | Fits |
| 5 | Bots Read from Compute | `docs/design/cores/stage5/Bots Read from Compute Core Design.html` | Fits |
| 5 | NN00 Register | `docs/design/cores/stage5/NN00 Register Core Design.html` | Fits |
| 5 | NN01 Master | `docs/design/cores/stage5/NN01 Master Core Design.html` | Fits |
| 5 | Band Open | `docs/design/cores/stage5/Band Open Core Design.html` | Fits (v4 · REVIEW-18) |
| 5 | Stage 5 Labs | `docs/design/cores/stage5/Stage 5 Labs Core Design.html` | Fits |
| 6 | Stage 6 Overview | `docs/design/cores/stage6/Stage 6 Overview Core Design.html` | Fits |
| 6 | Menus | `docs/design/cores/stage6/Menus Core Design.html` | Fits |
| 6 | Copy Check | `docs/design/cores/stage6/Copy Check Core Design.html` | Fits |
| 6 | Elevation Desk | `docs/design/cores/stage6/Elevation Desk Core Design.html` | Fits (K10 example only) |
| 6 | WF Inside Compute | `docs/design/cores/stage6/WF Inside Compute Core Design.html` | Fits |
| 6 | Preflight | `docs/design/cores/stage6/Preflight Core Design.html` | Fits |
| 6 | Journal and Day View | `docs/design/cores/stage6/Journal and Day View Core Design.html` | Fits |
| 6 | Retire and Promote | `docs/design/cores/stage6/Retire and Promote Core Design.html` | Fits |
| 6 | Book Export | `docs/design/cores/stage6/Book Export Core Design.html` | Fits |
| 6 | Handbacks | `docs/design/cores/stage6/Handbacks Core Design.html` | Fits |
| 6 | NN00 Register | `docs/design/cores/stage6/NN00 Register Core Design.html` | Fits |
| 6 | NN01 Master | `docs/design/cores/stage6/NN01 Master Core Design.html` | Fits |
| 6 | Band Open | `docs/design/cores/stage6/Band Open Core Design.html` | Fits (v4 · REVIEW-18) |
| 6 | Stage 6 Labs | `docs/design/cores/stage6/Stage 6 Labs Core Design.html` | Fits |
| 7 | Stage 7 Overview | `docs/design/cores/stage7/Stage 7 Overview Core Design.html` | Fits (v4) |
| 7 | NN00 Register | `docs/design/cores/stage7/NN00 Register Core Design.html` | Fits |
| 7 | NN01 Master | `docs/design/cores/stage7/NN01 Master Core Design.html` | Fits |
| 7 | Band Open | `docs/design/cores/stage7/Band Open Core Design.html` | Fits |
| 7 | Status Strip | `docs/design/cores/stage7/Status Strip Core Design.html` | Fits |
| 7 | Question Inbox | `docs/design/cores/stage7/Question Inbox Core Design.html` | Fits |
| 7 | Work Board | `docs/design/cores/stage7/Work Board Core Design.html` | Fits |
| 7 | Body-shop Portal | `docs/design/cores/stage7/Body-shop Portal Core Design.html` | Fits (v5 QD56) |
| 7 | Workshop on Matthew's Machine | `docs/design/cores/stage7/Workshop on Matthew's Machine Core Design.html` | Fits |
| 7 | Stage 7 Labs | `docs/design/cores/stage7/Stage 7 Labs Core Design.html` | Fits |
| 8 | Stage 8 Overview | `docs/design/cores/stage8/Stage 8 Overview Core Design.html` | Fits |
| 8 | NN00 Register | `docs/design/cores/stage8/NN00 Register Core Design.html` | Fits |
| 8 | NN01 Master | `docs/design/cores/stage8/NN01 Master Core Design.html` | Fits (v5 · REVIEW-18 S8-A4) |
| 8 | Band Open | `docs/design/cores/stage8/Band Open Core Design.html` | Fits |
| 8 | Compute Runs the Work | `docs/design/cores/stage8/Compute Runs the Work Core Design.html` | Fits |
| 8 | Several Models on One Page | `docs/design/cores/stage8/Several Models on One Page Core Design.html` | Fits (diagram v5) |
| 8 | Brands on Every Read | `docs/design/cores/stage8/Brands on Every Read Core Design.html` | Fits |
| 8 | Desks, Shelves and Books | `docs/design/cores/stage8/Desks Shelves and Books Core Design.html` | Fits (v3 · REVIEW-17) |
| 8 | Inheritance Down the Chain | `docs/design/cores/stage8/Inheritance Down the Chain Core Design.html` | Fits |
| 8 | Seeded Defaults and Local Changes | `docs/design/cores/stage8/Seeded Defaults and Local Changes Core Design.html` | Fits |
| 8 | Lessons Promoted to Shelf Guidance | `docs/design/cores/stage8/Lessons Promoted to Shelf Guidance Core Design.html` | Fits |
| 8 | Stage 8 Labs | `docs/design/cores/stage8/Stage 8 Labs Core Design.html` | Fits (v2 · REVIEW-17) |
| 9 | Stage 9 Overview | `docs/design/cores/stage9/Stage 9 Overview Core Design.html` | Fits (v3) |
| 9 | Game Book | `docs/design/cores/stage9/Game Book Core Design.html` | Fits (v4 · Stage 6-tier depth) |
| 9 | Every Bot Gives Input | `docs/design/cores/stage9/Every Bot Gives Input Core Design.html` | Fits (v4) |
| 9 | Matthew Picks the Game | `docs/design/cores/stage9/Matthew Picks the Game Core Design.html` | Fits (v3) |
| 9 | NN00 Register | `docs/design/cores/stage9/NN00 Register Core Design.html` | Fits (v2) |
| 9 | NN01 Master | `docs/design/cores/stage9/NN01 Master Core Design.html` | Fits |
| 9 | Band Open | `docs/design/cores/stage9/Band Open Core Design.html` | Fits (v4 · REVIEW-17) |
| 9 | Stage 9 Labs | `docs/design/cores/stage9/Stage 9 Labs Core Design.html` | Fits |

**Total: 80 pages.**

---

## 3. Pinned links

| Artifact | Link |
|----------|------|
| Night index @ `d49eba39` | https://github.com/Amalgamour/Workshop/blob/d49eba39ebf7e0ca021c9026433067f0325c61d3/docs/design/cores/NIGHT-INDEX-2026-12-09.md |
| Quote audit @ `d49eba39` | https://github.com/Amalgamour/Workshop/blob/d49eba39ebf7e0ca021c9026433067f0325c61d3/docs/design/cores/QUOTE-AUDIT-2026-12-09.md |
| Design PR | https://github.com/Amalgamour/Workshop/pull/39 |
| Checker PR | https://github.com/Amalgamour/Workshop/pull/40 |
| REVIEW-23 (review branch) | https://github.com/Amalgamour/Workshop/blob/541f3a35b24c75e0f32b9160af4ade25728c0620/docs/design/cores/stage9/REVIEW-23.md |

---

## 4. Prima assumptions (not Matthew rulings)

From `STAGE2-ASSUMPTIONS.md` … `STAGE9-ASSUMPTIONS.md` @ `d49eba39`. Labels below are **Prima assumptions** unless the row names an open spec proposal.

### Stage 2 (`docs/design/cores/stage2/STAGE2-ASSUMPTIONS.md`)

S2-A1 design may proceed; builder passes stay **parked** on design pages (Prima answer, not Matthew seating). S2-A2 example desk `90.50.10`. S2-A3 core design is pre-work before page setup. S2-A4 framing first; fsync/refuse detail later. S2-A5 wf templates C1; pack ready vs band drafted. S2-A6 D141/D156 close and sub-lead. S2-A7 S2-Dn prefix on new cards. S2-A8 P4 draft NN00/NN01 kit until wf templates seated. S2-A9 NN01 workflow master role. S2-A10 band open inside `wf build`. S2-A11 labs refuse direct write + writer list outside books. S2-A12 machine account and writer-list path at K8. S2-A13 Overview page order ≠ kernel K8 pass order. S2-A14 N4 job range TBD. S2-A15 R13 + Note 2 shown; amendment not seated in cores.

### Stage 3 (`docs/design/cores/stage3/STAGE3-ASSUMPTIONS.md`)

S3-A1 N0 copy of GUARDIAN-LAYER when 2000 opens. S3-A2 guard as separate wf piece; proposal until Q1. S3-A3 design OK; passes parked. S3-A4 desk `90.50.10`. S3-A5 AI watcher dashed later. S3-A6 N-digit map 2000/2400/2700. S3-A7 band open N0 first. S3-A8 Review Tool T5 pairing reads/feeds only. S3-A9 instruction guard separate; cross-link on Guardianship only. S3-A10 “proposal until Q1” until Matthew confirms guardianship. S3-A11 First Proof roadmap line is plan text. S3-A12 N4 job range TBD.

### Stage 4 (`docs/design/cores/stage4/STAGE4-ASSUMPTIONS.md`)

S4-A1 N0 at 3000 first. S4-A2 passes parked. S4-A3 desk `90.50.10`. S4-A4 K5 per spec proposal until Matthew rules. S4-A5 B6 recovery proposal. S4-A6 SEQ-FILE-PLAN framing when 3000 opens. S4-A7 N4 job range TBD. S4-A8 labs B5/B6 smoke themes. S4-A9 K1/K2 journal proposals. S4-A10 C28 Locked Face 00 proposal.

### Stage 5 (`docs/design/cores/stage5/STAGE5-ASSUMPTIONS.md`)

S5-A1 N0 at 4000 first. S5-A2 passes parked. S5-A3 desk `90.50.10`. S5-A4 pass-scoped messages on page log (Prima proposal S5-P1). S5-A5 labs grant/chain/deliver framing. S5-A6 page log authoritative. S5-A7 grant shape TBD. S5-A8 messages on face 09 same chain. S5-A9 `GET /inbox` enough for framing.

### Stage 6 (`docs/design/cores/stage6/STAGE6-ASSUMPTIONS.md`)

S6-A1 N0 at 5000 first. S6-A2 passes parked. S6-A3 desk `90.50.10`. S6-A4 WF in Rust inside compute. S6-A6 day view projection from page log. S6-A7 split WF inside compute vs T8 preflight. S6-A8 K10 example table on Elevation only (proposal). S6-A9 labs smoke themes. S6-A10 journal dial default TBD. S6-A11 T11 export includes face 09 messages. S6-A12 Overview pointers to Stage 7 needs. S6-A13 C19 developer role open. S6-A14 K7/B14 journal line shape proposal. S6-A15 no unpark order in design.

### Stage 7 (`docs/design/cores/stage7/STAGE7-ASSUMPTIONS.md`)

S7-A1 N0 at 6000 first. S7-A2 passes parked. S7-A3 desk `90.50.10`. S7-A6 day view / bots' log pointers to earlier stages. S7-A7 QD06 strip → inbox → board (Matthew may choose). S7-A8 R2/WF-T3 prose only on Overview. S7-A9 labs A–C themes. S7-A10 U7 cite roadmap §U7 only. S7-A11 `<LOCAL-SPACE>` placeholder. S7-A12 lab D drill. S7-A13 U7 warn on Portal only. S7-A14 QD56 HTTP not seated; portal first screen proposal. S7-A15 agents.md method open. S7-A16 Stage 8 may point to Stage 7 apps.

### Stage 8 (`docs/design/cores/stage8/STAGE8-ASSUMPTIONS.md`)

S8-A1 N0 at 7000 first. S8-A2 passes parked. S8-A3 desk `90.50.10`. S8-A4 one desk per kind of work (proposal). S8-A5 driving-game ~50 pages as example fixture. S8-A6 brands on every read — paths designed; seating order open. S8-A7 t226u:9 via DIRECTOR-WORDS. S8-A8 Overview may point to Stage 7 apps. S8-A9 C10 shape not settled — proposal only. S8-A10 lesson promotion location open (proposal).

### Stage 9 (`docs/design/cores/stage9/STAGE9-ASSUMPTIONS.md`)

S9-A1 band 8000–8999. S9-A2 passes parked. S9-A3 Matthew picks game + face 04 before seating. S9-A4 bot input via Stage 5 message log only. S9-A5 NN00/NN01/Band Open framing only — bands not opened. S9-A6 desk `90.50.10` and book `game-fixture-01`. S9-A7 t289u candidate only until face 04. S9-A8 celebration bench metrics proposal (roadmap reuse when seated).

---

## 5. Open for Matthew (by stage)

From night-index **Cross-stage** table and per-stage **Open for Matthew** lines @ `d49eba39`. Parked passes are **framing on design pages**, not explained by night-plan message ids.

| Stage | Topic |
|------:|--------|
| 2 | Unpark Stage 2 builder passes; N4 job page range when band opens |
| 3 | **Guardianship Q1** — relay confirm in his words; GUARDIAN-LAYER Q1–Q10; merge with instruction-guard only if he says so |
| 4 | K5, K1, K2, C28; journal path in wf when N0 opens |
| 5 | Grant storage shape (S5-A7 TBD) |
| 6 | **K10** case table (example on Elevation Desk only) |
| 7 | QD06 review order (optional) |
| 8 | **C10 / Q30** on `0000-0009`; **shelf guidance record location**; unpark passes |
| 9 | **Face 04 game concept** before seating; unpark celebration passes; confirm game choice (t289u remains candidate) |

**Cross-cutting:** unpark builder passes from stage 2 onward when Matthew seats seated passes.

---

## 6. Carryover (not fixed tonight)

- **SVG typography:** `.t-edge` and `.t-zone` stay **11px** from `core-template.html`, under the README **12.5px** body floor for diagrams.
- **Roadmap §3 plan lines** remain on **Decided** cards, labeled **plan text** in **pa** lines; `ROADMAP-2026-11-18.md` header states the file is a **plan**, not a ruling.
- **Stage 5 Overview · S5-D2** quotes a roadmap built bullet that ends with **Prima's proposal** about pass-scoped messages (S5-A4 / S5-P1) — intentional carryover.
- **Stage 3 Overview:** **Decided** is empty with `No Matthew quote on this page.`; **h2** `Recorded shape` removed (cosmetic). **S3-D1** and **S3-D2** sit in **Answered** @ `d49eba39`.
- **K1** stays in Journal **Proposal** section. **Ax.1** quotes `docs/spec/Axioms.md`. **t823u** on Sign-in remains an ellipsis excerpt of Matthew's approved Pack pass-cycle wording.

---

## 7. Checker rounds (REVIEW-1 … REVIEW-23)

| Review | Review commit | Design commit reviewed | Result (one line) |
|--------|---------------|------------------------|-------------------|
| REVIEW-1 | `17455f3f` | `10689b90` | First Stage 2 set matches framing ask; gaps listed (quotes, SVG, draft/ready). |
| REVIEW-2 | `e3186556` | `62614bbf` | Stage 2 v2 + Stage 3 draft; fixes tracked; Overview Q placement partly open. |
| REVIEW-3 | `40d232ff` | `16eec1c5` | Stage 2/3 v3 batch; NR fixes; guard split and parked passes OK. |
| REVIEW-4 | `8acf54c6` | `6bf26f38` | Stage 4 batch 1 safe-storage cores; roadmap/R citations checked. |
| REVIEW-5 | `7efe7287` | `11a4654c` | Stage 4 batch 2 depth; thin spots noted. |
| REVIEW-6 | `c06ee940` | `6fa2b1a7` | Stage 5 batch 1 + Stage 4 fixes; messaging framing pass. |
| REVIEW-7 | `12a60216` | `f1c4d24f` | Stage 5 batch 2; labs and page log discipline. |
| REVIEW-8 | `5474df54` | `840cd59d` | Stage 6 batch 1 + Stage 5 fixes; review-branch-only hygiene. |
| REVIEW-9 | `8b586356` | `1ab4fa1d` | Stage 6 batch 2; tools and open ids honest. |
| REVIEW-10 | `65db3423` | `c75e1138` | Stage 6 batch 3; journal/preflight/retire framing. |
| REVIEW-11 | `352d0d79` | `08b9e733` | Stage 7 batch 1 workshop apps; QD pointers. |
| REVIEW-12 | `66a49d76` | `d17e46b7` | Stage 7 batch 2; portal and workshop depth. |
| REVIEW-13 | `e3555104` | `a2f53edd` | Stage 7 b3 + Stage 8 b1; compute-run framing start. |
| REVIEW-14 | `ca24fb86` | `cb316ffe` | Stage 8 b2 + Stage 9 b1; celebration scaffold. |
| REVIEW-15 | `72db8e24` | `9ce99b18` | Stage 9 carryover + batch 2; C10 open; game fixture. |
| REVIEW-16 | `2b568088` | `3c46da11` | Several Models diagram fix; Stage 9 batch 3 depth. |
| REVIEW-17 | `56cf0b53` | `f9080175` | Diagram hygiene fold; night index Fits; Game Book depth. |
| REVIEW-18 | `8619e9bb` | `d5bd90b8` | Thin-page deepen; Decided = Matthew-only discipline. |
| REVIEW-19 | `16b2604a` | `ac86534e` | Decided rebuild audit; changelog/wf damage flagged. |
| REVIEW-20 | `591b607f` (`253ad109` wording) | `9033079f` | Changelog repair; quote audit file; t212u restored. |
| REVIEW-21 | `127976f7` | `8b008ef0` | Verbatim quote audit; two corrections + S2-Q1 cite. |
| REVIEW-22 | `6d067f09` | `89b02952` | Narrow Matthew quote fixes; S2-D8/S3 Overview cleanup path. |
| REVIEW-23 | `541f3a35` | `d49eba39` | S3-D1/D2 → Answered only; framing ready for morning report. |

---

## 8. Morning-report readiness

**Stages 2–9 framing:** **ready** @ **`d49eba39ebf7e0ca021c9026433067f0325c61d3`** — **80** pages, all **Fits** on the night index; checker REVIEW-23 **accepted**; design and checker PRs **open, unmerged**.
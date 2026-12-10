# Parked Director questions — firesale 2026-12-10

**Checker:** Cursor (checker), report for Prima and Matthew (Director).  
**Collector branch:** `firesale/parked-questions-2026-12-10`.  
**Indexed:** `origin/firesale/*` branches on origin (31 heads listed 2026-12-10).  
**Rules:** Report only; no decisions. Duplicates are grouped with cross-refs.

---

## Standing rulings (do not re-ask as open)

These already settle topics that appear in overnight questions. They stay in this file for orientation only.

| Topic | Ruling | Source |
|-------|--------|--------|
| Stage 1 labs band | Stay **`0700–0799`** | Note 5, `STAGE-PAGE-SPACES.md`, t434 |
| Axioms desk | Live **outside books** at **`00.axioms` on the desk (R6)** | R6 / `DIRECTOR-RULINGS.md` |
| Axioms spelling | **`00.axioms` vs `00.00.axioms`** is a **naming note**, not a new ruling | Collector brief 2026-12-10 |
| Stage 2 goals | The **four Workshop Manager goals** (t832u / S2-D11–S2-D13) | Stage 2 Overview; `stage2-plan` |
| Lock the door | **Moved off Stage 2** to a **later unnamed stage** (2026-12-09 / S2-D12) | Matthew 2026-12-09; `stale-lock-wording` |

**Collector note:** Surveys still carry questions that ask *which stage id* seats lock the door. Matthew already moved it later without naming the stage. **Do not treat the missing stage name as a new question for tonight** (per fire-sale collector brief). Those items are marked **deferred** below.

---

## Summary counts

| Metric | Count | Notes |
|--------|------:|-------|
| **Question records collected** | **82** | Distinct ids across all firesale journal reports |
| **Unique after duplicate merge** | **70** | See “Same question” cross-refs in sections |
| **Settled (ruling covers; not open)** | **3** | Q8 (Stage 2 plan), Q-CHK1 (axioms spelling), plus standing rows above |
| **Deferred (not for tonight)** | **3** | Lock *stage id* only: `Q-D4`, `4-5/Q1`, `Q-C4` core ask |
| **Still parked for Matthew** | **64** | Unique open minus settled minus deferred naming-only |

---

## Stage 2 execution plan (Workshop Manager queue)

**Sources:** `firesale/stage2-plan-2026-12-10`, `firesale/stage2-plan-check-2026-12-10`, `firesale/morning-reading-2026-12-10` — `stage2-plan/PLAN.md` phase 5; check repeats without deciding.

| Id | File | Question (short) | Settled? |
|----|------|------------------|----------|
| **Q1** | `stage2-plan/PLAN.md` | May **Stage 2 passes open** the same day Stage 1 gets a go, or stay parked / plan-band only? | Open |
| **Q2** | `stage2-plan/PLAN.md` | Do queued pages live on desk **`90.50.10`**, or another desk/book? | Open (S2-Q2 was Prima assumption only) |
| **Q3** | `stage2-plan/PLAN.md` | Reserve this plan’s page numbers (**1002–1006**, **1402–1408**, **1702–1705**)? | Open |
| **Q4** | `stage2-plan/PLAN.md` | On first band open, also create **NN99** pointer pages, or leave empty? | Open |
| **Q5** | `stage2-plan/PLAN.md` | Where does **Workshop Manager code** live (`apps/wm/`, demo folder, other repo)? | Open |
| **Q6** | `stage2-plan/PLAN.md` | What should **first Stage 2 labs** exercise (four goals vs old S2-Q9 lock themes)? | Open |
| **Q7** | `stage2-plan/PLAN.md` | Queue **band open** work, and on which **wf** tree vs pin? | Open |
| **Q8** | `stage2-plan/PLAN.md` | Move **Stage 1 labs off `0700`** for Stage 2? | **Yes** — Note 5 / page-space map: Stage 1 stays `0700–0799`; Stage 2+ labs use N7 (`1700–1799`). File: `stage2-plan-check/CHECK.md` cites t434 and `STAGE-PAGE-SPACES.md`. |
| **Q9** | `stage2-plan/PLAN.md` | Is the first view a **local browser page** vs terminal `wf board` / demo reuse? | Open |
| **Q10** | `stage2-plan/PLAN.md` | What counts as **“who is working”** (local name + claims vs punch clock vs `wf work` session)? | Open (plan-check: option (c) conflicts with D161 on pin) |
| **Q11** | `stage2-plan/PLAN.md` | **Seat `role: master`** in wf now, or keep as words on 1006? | Open |

---

## Workshop Manager board, templates, and book setup

**Same question clusters:**

| Primary id | Also filed as | Topic |
|------------|---------------|--------|
| **P1** | **H5** | Pass cycle on board vs log (seven words vs five states + badges) |
| **P2** | **H3**, **Q-C** | Clock column vs wf **claim** column for “who is working” |
| **P3** | **H2**, **Q-B** | Seat **board-derive** (Shape C) as template page vs code-only |
| **P4** | **H1**, **Q-A**, **Q30** | **Template page numbering** inside `00.00.02` |
| **H4** | **Q-D** | First **job page address** after N4 master `1401` |
| **H6** | **Q-E** | Template face **03**: prose vs structured act/pull cards |
| **H7** | — | **Goal 4 “connect wf”** acceptance test (path parity vs latency) |

| Id | Source branch | File | Question (short) | Settled? |
|----|---------------|------|------------------|----------|
| **P1 / H5** | `wm-research-review`, `page-kinds` | `wm-research-review/REVIEW.md` §P1; `page-kinds/CATALOG.md` §H5 | Full **seven-word** pass cycle on board columns, or **five states** with packed/open as badges? | Open |
| **P2 / H3** | `wm-research-review`, `page-kinds`, `book-setup` | `REVIEW.md` §P2; `CATALOG.md` §H3; `book-setup/WALKTHROUGH.md` Q-C | **One merged** “who is working” column or **two** (clock vs claim)? | Open |
| **P3 / H2** | `wm-research-review`, `page-kinds`, `book-setup` | `REVIEW.md` §P3; `CATALOG.md` §H2; `WALKTHROUGH.md` Q-B | **Board derive rules** seated in `00.00.02` or stay code spec? | Open |
| **P4 / H1 / Q-A** | `wm-research-review`, `page-kinds`, `book-setup` | `REVIEW.md` §P4; `CATALOG.md` §H1; `WALKTHROUGH.md` Q-A | Where **template pages** live in `00.00.02` (static band vs kernel `0100` vs user thousand)? | Open |
| **H4 / Q-D** | `page-kinds`, `book-setup` | `CATALOG.md` §H4; `WALKTHROUGH.md` Q-D | After master **`1401`**, do jobs start at **`1402`**, band-relative **NN02**, or wait? | Open |
| **H6 / Q-E** | `page-kinds`, `book-setup` | `CATALOG.md` §H6; `WALKTHROUGH.md` Q-E | Face **03** on templates: kit prose vs structured cards? | Open |
| **H7** | `page-kinds` | `CATALOG.md` §H7 | What proves Stage 2 Goal 4 **interconnected** (live log path, fallback, write-back)? | Open |

### Checker additions (book / catalog hygiene)

| Id | Source branch | File | Question (short) | Settled? |
|----|---------------|------|------------------|----------|
| **Q-F** | `book-setup-check` | `book-setup-check/CHECK.md` | State that **face 01** on templates **pulls** axiom law from desk **`00.axioms`**, not store axiom bodies? | Open (R6 placement settled; **wording/seating** not) |
| **Q-CHK1** | `page-kinds-check` | `page-kinds-check/CHECK.md` | Authoritative axioms address **`00.axioms` vs `00.00.axioms`** and alias table? | **Yes (naming note)** — R6 desk form; collector brief: spelling difference is **not** a new ruling |
| **Q-CHK2** | `page-kinds-check` | `page-kinds-check/CHECK.md` | Should fire-sale catalog **§9 always cite R6** axioms-off-book? | Open |

---

## Stage 4 storage and crash behavior

**Same question:** `storage-research/REPORT.md` questions **1–6** = `stage4-5-framing-check` **Q7–Q12** (checker imported storage pass).

| Id | Source branch | File | Question (short) | Settled? |
|----|---------------|------|------------------|----------|
| **SR-1** | `storage-research`, `stage4-5-framing-check` | `storage-research/REPORT.md` §1; `stage4-5-framing-check/CHECK.md` Q7 | **Torn tail** past last book line: set aside and open, or **halt**? | Open |
| **SR-2** |同上 | §2 / Q8 | May **face 04** and **face 00** be **replaced in place** vs new file at book line? | Open |
| **SR-3** |同上 | §3 / Q9 | After crash before book line: **set aside** (K9) or **finish** at boot? | Open |
| **SR-4** |同上 | §4 / Q10 | During **start-up check**, what may **reads** return (K5)? | Open |
| **SR-5** |同上 | §5 / Q11 | **First OS** for VM power-cut proof (Linux, Windows, or both)? | Open |
| **SR-6** |同上 | §6 / Q12 | **Multi-page write**: one book line, super-journal, or per-page commit? | Open |

**Also:** `storage-crash-tests-2026-12-10` carries the same `storage-research/REPORT.md` questions (no new ids).

---

## Stage 4–5 framing (roadmap / prerequisites)

**Source:** `firesale/stage4-5-framing-2026-12-10` — `stage4-5-framing/FRAMING.md`.

| Id | File | Question (short) | Settled? |
|----|------|------------------|----------|
| **4-5/Q1** | `stage4-5-framing/FRAMING.md` | **Which stage id** owns “lock the door” for prerequisites? | **Deferred** — S2-D12 already moved lock later **without naming stage**; collector brief: do not re-ask the missing name tonight |
| **4-5/Q2** |同上 | Stage 5 prerequisites: need lock, or Stage 3 proof + Stage 4 storage only? | Open (depends on Q1 naming) |
| **4-5/Q3** |同上 | **Seat S5-P1** (pass messages on page log)? | Open |
| **4-5/Q4** |同上 | Rule on Stage 4 proposals **K1, K2, K5, C28**? | Open |
| **4-5/Q5** |同上 | OK that **S4-D10** id on NN01 unlock vs **S4-D5** on Five-Step? | Open |
| **4-5/Q6** |同上 | Show **journal path** when N0 opens at 3000, or stay abstract until K1 seated? | Open |

---

## Stage 3 guardianship and proof story

**Sources:** `firesale/stage3-framing-2026-12-10`, `firesale/stage3-framing-check-2026-12-10`.

### GUARDIAN-LAYER Q1–Q10 (from framing index; full text in spec)

**File on branch:** `docs/spec/drafts/GUARDIAN-LAYER.md` §7 (cited in `stage3-framing/FRAMING.md`).

| Id | Question (short) | Settled? |
|----|------------------|----------|
| **GL-Q1** | Confirm relayed decision §1–2 as written? | Open |
| **GL-Q2** | Spec + rule list: **Option A (N0)** vs **Option B** (reserved range)? | Open |
| **GL-Q3** | Allow/deny log on **work page face 09** vs central log? | Open |
| **GL-Q4** | **G07** characters: **R4** all ASCII vs **R27** face-04-only human-readable blend? | Open |
| **GL-Q5** | **`close` / `publish_pack`** under **G08** role check? | Open |
| **GL-Q6** | When may guard run on **live Stage 1 wf**? | Open |
| **GL-Q7** | **G02** vs **template-fields DRAFT** enforcement depth? | Open |
| **GL-Q8** | **G05**: block vs flag scope (“no replies as Director”)? | Open |
| **GL-Q9** | **Instruction guard** vs guardianship: merge or separate? | Open |
| **GL-Q10** | **G04** protected branch set: `main` only vs full list? | Open |

### Stage 3 framing check (additional)

| Id | File | Question (short) | Settled? |
|----|------|------------------|----------|
| **S3C-Q-A** | `stage3-framing-check/CHECK.md` | Stage 3 **First proof** prerequisite: seated lock vs **WM framing** + guard-on-path? | Open |
| **S3C-Q-B** |同上 | **Guardianship rule page** face 02: template **rows** vs **rule cards**? | Open |
| **S3C-Q-C** |同上 | Include **faces 01–08** reminder in journal `FRAMING.md`? | Open |
| **S3C-Q-D** |同上 | Restate **only Prime closes** in Stage 3 proof story? | Open |

---

## Stages 6–9 framing and checks

**Sources:** `stage6-7-framing`, `stage8-9-framing`, `stage6-9-framing-check`.

| Id | Source branch | File | Question (short) | Settled? |
|----|---------------|------|------------------|----------|
| **Q-D1** | `stage6-7-framing` | `stage6-7-framing/FRAMING.md` | **K10:** which cases may a **model** settle without a person? | Open |
| **Q-D2** |同上 | What does **QD06** mean (screen review order vs desk UX)? | Open |
| **Q-D3** |同上 | Confirm **Matthew’s screen review order** (strip → inbox → board → …)? | Open |
| **Q-D4** |同上 | **Which stage** seats “lock the door”? | **Deferred** — same as S2-D12 / collector brief |
| **Q-D5** |同上 | **agents.md** delivery method (t212u)? | Open |
| **Q-C1** | `stage6-9-framing-check` | `stage6-9-framing-check/CHECK.md` | Rename **`STAGE-PAGE-SPACES.md`** Stage 2 row from “Lock the door”? | Open |
| **Q-C2** |同上 | Reconcile global **QD06 (sign-in)** vs Stage 7 **QD06 (screen review)** ids? | Open |
| **Q-C3** |同上 | Align Stage 8 **band-open** example screens to Stage 9 “framing only” labels? | Open (same theme as **S89-Q1**) |
| **Q-C4** |同上 | When rewrite **ROADMAP** Stage 2 chapter for WM reframe? | Open |
| **S89-Q1** | `stage8-9-framing` | `stage8-9-framing/FRAMING.md` | Stage 8 **wf example** screens vs Stage 9 **no band-open fiction**? | Open (= **Q-C3**) |
| **S89-Q2** |同上 | **S9-A8** celebration bench: same roadmap measures vs separate scorecard? | Open |

---

## wf tool behavior (hostile pass and source map)

| Id | Source branch | File | Question (short) | Settled? |
|----|---------------|------|------------------|----------|
| **WH-1** | `wf-hostile` | `wf-hostile/REPORT.md` | **`Matthew` vs `matthew`** same person on builder self-check? | Open |
| **WH-2** |同上 | May **Prime sign off** after **Prime claimed**, if someone else checked? | Open |
| **WH-3** |同上 | Does **D04** apply to **typed interview words** in docs? | Open |
| **WH-4** |同上 | May pack **check run arbitrary shell** (`sh -c`)? | Open |
| **WF-1** | `wf-source-map`, `wf-map-check` | `wf-map/WF-SOURCE-MAP.md` | Default **template version** when draft has no `templates:` line (**4 vs 5**)? | Open |
| **WF-2** |同上 | Should **template 4** closing note keep **“what did you learn”** in return? | Open |

---

## Why collector (scratch prototype)

**Sources:** `why-collector`, `why-collector-review`.

| Id | File | Question (short) | Settled? |
|----|------|------------------|----------|
| **WC-Q1** | `why-collector/DESIGN-ALTERNATIVES.md` | **Store:** plain text vs SQLite vs memory? | Open |
| **WC-Q2** |同上 | May **shared words** become **face 08** links? | Open |
| **WC-Q3** |同上 | **Concordance page** vs derived file only? | Open |
| **WC-Q4** |同上 | **Brand card** with no why: report hole vs R15 silence? | Open |
| **WC-Q5** |同上 | **Whose word list** (`ask` crate vs kernel page vs per-book)? | Open |
| **WC-Q6** |同上 | Where **lookup-as-you-type** runs (spike vs compute route vs Next.js)? | Open |
| **WC-Q7** |同上 | Cap **common why-word** pairs in full web drawing? | Open |
| **WC-Q8** | `why-collector-review/REVIEW.md` | Must lookup stay **hot in background process** vs per-session rebuild? | Open |

---

## Pong model spike (practice, not seated)

**Sources:** `pong-spike`, `pong-review` (review adds **7**).

| Id | File | Question (short) | Settled? |
|----|------|------------------|----------|
| **PG-1** | `pong-spike/REPORT.md` | Rules snapshot: **Nov 30 file** vs **Dec 3 trial**? | Open |
| **PG-2** |同上 | **Speed line** (compound vs additive) and **cap**? | Open |
| **PG-3** |同上 | **Split frame** must land same place after **wall bounce**? | Open |
| **PG-4** |同上 | **Space serve** when a **button** is focused? | Open |
| **PG-5** |同上 | Next real pack must use **throwaway wf loop**? | Open |
| **PG-6** |同上 | On-screen rally time **whole ms** vs raw sum? | Open |
| **PG-7** | `pong-review/REVIEW.md` | **Square vs circle** hit box for production? | Open |

---

## Stage 1 newcomer / HOWTO (report only)

**Source:** `firesale/newcomer-walkthrough-2026-12-10` (also on `stage1-snags`).

| Id | File | Question (short) | Settled? |
|----|------|------------------|----------|
| **NC-1** | `newcomer/WALKTHROUGH.md` | Which **face-name list** should HOWTO teach (D24 vs tool vs v5)? | Open |
| **NC-2** |同上 | Keep **`Kind?` → write** mapping to **build**? | Open |
| **NC-3** |同上 | Job box keep **hand claim / `wf return`** lines vs `wf work` path? | Open |

---

## Repo doc audit

**Source:** `firesale/doc-audit-2026-12-10` — `doc-audit/REPORT.md`.

| Id | File | Question (short) | Settled? |
|----|------|------------------|----------|
| **DA-Q1** | `doc-audit/REPORT.md` | Does **R5** close index **D46** and **OPEN O3** (“is a draft found”)? | Open |

---

## Branches scanned with no new Director question ids

| Branch | Notes |
|--------|--------|
| `firesale/index-2026-12-10` | Index only |
| `firesale/stage1-checklist-2026-12-10` | Windows checklist; no parked question block |
| `firesale/stale-lock-wording-2026-12-10` | Wording inventory; relies on settled S2-D12 |
| `firesale/wm-board-spike-2026-12-10` | No journal question section located |
| `firesale/stage3-framing` (designer) | No **new** ids beyond GL-Q1–Q10 |
| `firesale/stage4-5-framing-check` | Re-exports storage Q7–Q12; defers framing Q1–Q6 |

---

## Branches that contributed questions (index)

`book-setup`, `book-setup-check`, `doc-audit`, `morning-reading`, `newcomer-walkthrough`, `page-kinds`, `page-kinds-check`, `pong-spike`, `pong-review`, `stage2-plan`, `stage2-plan-check`, `stage3-framing`, `stage3-framing-check`, `stage4-5-framing`, `stage4-5-framing-check`, `stage6-7-framing`, `stage6-9-framing-check`, `stage8-9-framing`, `stage1-snags`, `storage-research`, `storage-crash-tests`, `wf-hostile`, `wf-source-map`, `wf-map-check`, `why-collector`, `why-collector-review`, `wm-research-review`.

---

Model: Cursor (checker)
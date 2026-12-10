> **Draft copy-fix** — trial branch, not seated; original framing unchanged.

# Stage 3 framing note (firesale)

**Audience:** Director, designers, and anyone reading the Stage 3 core pages without living in the repo.  
**Survey ref:** branch `cursor/stage2-cores-2026-12-09` at `06a75717687a097686251e6c04cec28207bdae7b`.  
**Written:** 2026-12-10. **Author role:** Cursor designer for Prima.  
**Scope:** Plain-words framing only. No edits to core HTML, no locks, guards, or enforcement code.

---

## What Stage 3 is trying to do

Stage 3 is roadmap stage **“First proof”** (`docs/design/ROADMAP-2026-11-18.md` §3). It lives in page space **2000–2999** on the work book, using the same **N-digit band shape** as Stage 2 (N0 plan/docs, N4 dev, N7 labs; other hundreds TBD).

At a high level, Stage 3 design is trying to show three things at once:

1. **Where** guardianship / policy-layer work and Part F proof work sit in the thousand (registers, masters, band open order).
2. **What** gets built in this stage per the roadmap: face 09 as a view, review tool (T5) bound to an exact version, base fingerprint (K11), start-up rebuild (B11), and ten Part F tests—plus the **guardianship layer** (separate compute piece, rule list G01–G12, wf call path, face 09 logging).
3. **How** that proof is supposed to read as a story: Stage 2 is the **Workshop Manager**; **lock the door** is a **later unnamed stage** (not Stage 2). Then guard called on jobs and returns, checker reviews a bound return (not the builder), replayable log on face 09, no hand-typed canonical writes.

Everything under `docs/design/cores/stage3/` is marked **`Status: proposal, not seated`**. Assumption **S3-A3 / S3-Q3**: design cores are OK; **execution passes are parked** until the Director unparks. **S3-A3** also applies to built guard / wf code (left out of this core set per `STAGE3-CORE-LIST.md`).

Supporting markdown in the same folder: `STAGE3-CORE-LIST.md`, `STAGE3-ASSUMPTIONS.md`, `PRIMA-ANSWERS-STAGE3.md`, `QUESTIONS-FOR-PRIMA.md`. Source draft for guardianship prose: `docs/spec/drafts/GUARDIAN-LAYER.md` (not seated; relayed decision—see below).

---

## Stage 3 core pages (read order) and what each is for

| # | Page | What it says it is for |
|---|------|-------------------------|
| 1 | **Stage 3 Overview Core Design** | Thousand map 2000/2400/2700; guard layer and dependency on Stage 2; links to sibling cores; batch-1 answers summarized. |
| 2 | **NN00 Register Core Design** | One diagram for three registers (2000, 2400, 2700); templated NN00; door pair NN00/NN99; N0 opens first (S3-Q1). |
| 3 | **NN01 Master Core Design** | Masters 2001/2401/2701 as authority/frame for guardianship spec, first proof build, and lab trials; Part F + guardianship §6 framing on the diagram. |
| 4 | **Band Open Core Design** | Prime opens bands via `wf build`; **N0 at 2000 first**, then N4/N7; copy guardianship draft into N0 on 2000 open; draft state, passes parked. |
| 5 | **Guardianship Rule List Core Design** | wf → separate guard → rule page → face 09 log; G01–G12 summary; instruction-guard cross-link only here (S3-Q6); relayed principles labeled until Q1. |
| 6 | **First Proof Core Design** | Roadmap five built items + proof story diagram; guardianship draft §6 axiom check bullets; links to Review Tool core. |
| 7 | **Review Tool Core Design** | T5 bind flow to exact version; face 09 as log/view; checker ≠ observer (T6); T5 face pairing as proposed text. |
| 8 | **Stage 3 Labs Core Design** | N7 `2700–2799`; trials referencing N0 spec and N4 build; first lab subjects (G10/G11/Part F) as framing-only cards. |

**Left out of the eight pages** (per `STAGE3-CORE-LIST.md`): GUARDIAN-LAYER **Q1–Q10** seating (Director questions); instruction-guard merge beyond cross-link; N4 job page range inside 2400; live guard/wf implementation.

---

## What is already decided vs proposal

### Recorded Director words (verbatim or cited from ruling files)

Use these as Matthew’s recorded words. Do not treat relayed or plan text as his confirmation unless a file below says so.

| Topic | Recorded words (short) | Where the repo records it | How Stage 3 cores use it |
|-------|------------------------|-----------------------------|---------------------------|
| Stage thousands | “setup for stage two start stage two at 1000. We'll do stage 3 at 2000 and so on…” | `docs/spec/STAGE-PAGE-SPACES.md` (frame quotes); Note 3/6 in `STAGE-PAGE-SPACES-NOTES.md` | Overview thousand; all address chips |
| NN00 / NN01 roles | “NN00 should be the reg of the work, NN01 should be the master authority, lead, frame of the work” | Same STAGE-PAGE-SPACES frame quote; §1.1–1.2 | NN00/NN01 cores; S2-D7 on NN01 Master |
| Register templated | “The register should be controlled by the compute… But it should all be templated.” | `STAGE-PAGE-SPACES-NOTES.md` Note 1 | NN00 Decided S2-D5 |
| Door = NN00 + NN99 | Reply 2 verbatim in Note 2 | `STAGE-PAGE-SPACES-NOTES.md` Note 2 | NN00 Decided S2-D6 |
| N0 / N4 / N7 map | “N4 is the dev space we start with. N0 is the location the MPV, specs, design, docs, N7 is the labs space…” | Note 6 (widget, Nov 29 2026) | §3 table; S3-D1 / S3-A6; Stage 3 at 2000-2099, 2400-2499, 2700-2799 |
| wf holds templates | “Yes that is correct.” (C1) | `wf Core Design.html` Decided C1; `Pack Design.html`; `QUOTE-AUDIT-2026-12-09.md` | Band Open Decided C1 |
| Checker vs observer | “Sorry no the checker is different from an observer”; checker is assistant to lead; observer watches lead for drift/loops | `docs/review/DIRECTOR-WORDS-t263-T6.md` | Review Tool Decided T6 |
| Instruction guard (axiom / why / authority) | t310u: why + automatic flag; t311u: “Where is the authority for this action.” | `DIRECTOR-WORDS-t310u.md`, `DIRECTOR-WORDS-t311u.md` | Guardianship Answered S3-Q6 (instruction guard stays separate) |

**Not** Matthew’s direct confirmation in Prima’s chat (repo is explicit):

- **Guardianship decision §1–§2** (“Rules block; AI flags”; “The guard is separate from the kernel”; add policy layer): recorded as **relayed by Rando Bot**, awaiting Director confirmation (`GUARDIAN-LAYER.md` header; Q1). Stage 3 cores label these **proposal until GUARDIAN-LAYER Q1** (S3-Q7 keeps labels until Matthew confirms relayed §1–2 himself).
- **Part F unlock line** (“proof one model acts on another's review, nothing typed by hand”): **roadmap plan text**, not a Matthew quote (`S3-A11`; First Proof / NN01 S3-D5 cite `ROADMAP-2026-11-18.md` §3).
- **Roadmap “built” bullets** (face 09, T5, K11, B11, Part F ×10): plan list in `ROADMAP-2026-11-18.md` §3—not seated execution on this branch.

**Seated spec vs design:** `STAGE-PAGE-SPACES.md` states it is **design with Director answers, not live**, and is **not seated as SeqAddr law** until amendment (Follow-up C). Stage 3 cores still cite §3 for the 2000/2400/2700 map.

---

## Prima assumptions (2026-12-09)

Full index: `docs/design/cores/stage3/STAGE3-ASSUMPTIONS.md`. Answers table: `PRIMA-ANSWERS-STAGE3.md`.

| Id | Assumption (one line) |
|----|------------------------|
| S3-A1 | Copy `GUARDIAN-LAYER` into N0 when 2000 opens; no invented page number (S3-Q1). |
| S3-A2 | Guard = separate piece wf calls; proposal until Q1 (S3-Q2). |
| S3-A3 | Stage 3 design OK; passes parked (S3-Q3). |
| S3-A4 | Example desk `90.50.10` (S3-Q4). |
| S3-A5 | AI watcher dashed “later” only (S3-Q5). |
| S3-A6 | N-digit map 2000 / 2400 / 2700 from Note 6 pattern (cites seated notes, labeled assumption on Overview S3-D1). |
| S3-A7 | Band open order: N0 2000 first, then N4/N7. |
| S3-A8 | T5 face pairing = mostly reads/feeds, never writes (`WORKFLOW-TOOLS.md` T5 proposed). |
| S3-A9 | Instruction guard separate; cross-link only on Guardianship (S3-Q6). |
| S3-A10 | Keep “proposal until Q1” on relayed guardianship until Matthew confirms (S3-Q7). |
| S3-A11 | Part F / roadmap unlock line is plan text, not Matthew quote. |
| S3-A12 | N4 job range inside 2400 band TBD on drawings. |

**Prima answers** (not labeled “assumption”): **S3-Q6** (keep instruction guard separate), **S3-Q7** (keep Q1 labels).

---

## Gaps that stop a reader from seeing the framing

1. **Global status** is easy to miss: every HTML core says *proposal, not seated*; passes and band opens are **design-only** (S3-Q3, S2-Q5 *drafted* not “ready”).
2. **Guardianship is two layers of certainty:** relayed draft (`GUARDIAN-LAYER.md`) vs Matthew’s own Q1 confirmation. Cores disagree slightly on **card placement**: Overview puts S3-D2 (“Rules block; AI flags”) under **Answered** with “proposal until Q1”; Guardianship puts S3-D3/D4 under **warn** with the same proposal language. Same substance; different emphasis—do not read Overview “Answered” as “Director confirmed.”
3. **No seated page number** for the rule list (by design in draft §3 and S3-Q1). A reader cannot point at “page 20xx” yet.
4. **N4 job addresses** inside 2400–2499 are **UNKNOWN** (STAGE-PAGE-SPACES §3; S3-A12; Band Open diagram note).
5. **Templates** (NN00/NN01) are **not built** (STAGE-PAGE-SPACES-NOTES Follow-up A); Band Open screens are illustrative.
6. **STAGE-PAGE-SPACES** is not seated SeqAddr law; NN01 vs job-page tension (NN02–NN98) remains open (Notes Follow-up C).
7. **Dependency chain** is drawn but pass **sequencing** is explicitly not seated (Overview figcaption; First Proof; S3-A3).
8. **G01–G12** and Option A placement prose are **draft §4 / §3**, not Director-confirmed list seating.
9. **T5 face pairing** on Review Tool is **Designer proposed** text, not a Matthew ruling.
10. **When Matthew confirms relayed §1–2:** process is documented in `QUESTIONS-FOR-PRIMA.md` (REVIEW-3 Q1)—add new Decided card with his words; **no HTML change until he confirms**; keep historical cards.

---

## Questions already open (do not re-decide here)

### Answered for Prima (Batch 1–2, S3-Q1–Q7)

All listed in `QUESTIONS-FOR-PRIMA.md` with pointers to `PRIMA-ANSWERS-STAGE3.md`. **Batch 3:** *none open* for Prima.

### GUARDIAN-LAYER Director questions (Q1–Q10)

Full text: `docs/spec/drafts/GUARDIAN-LAYER.md` §7. Cores **left out** seating these until Q1 and the rest are answered. Summary:

| Q | Short topic |
|---|-------------|
| Q1 | Confirm relayed decision §1–2 as written |
| Q2 | Option A (N0) vs Option B (reserved book range) for spec + rule list |
| Q3 | Allow/deny log on work page face 09 vs central log |
| Q4 | G07 character rule: R4 vs R27 blend |
| Q5 | `close` / `publish_pack` under G08 |
| Q6 | When guard may run on live Stage 1 wf |
| Q7 | G02 vs template-fields DRAFT |
| Q8 | G05 block vs flag scope |
| Q9 | Instruction guard vs guardianship (default: separate—aligned with S3-Q6) |
| Q10 | G04 protected branch set |

### Workflow / tools still open elsewhere (Stage 3 cores touch but do not close)

- **T5** (face pairing after t262u): proposed in `WORKFLOW-TOOLS.md`, cited on Review Tool.
- **T7 / T8** (checker handoff to lead; observer reporting): open in `WORKFLOW-TOOLS.md`; not Stage 3 core scope.

### Process question (recorded answer, not a new ruling)

**REVIEW-3 Q1 (guardianship Q1 seating):** When Matthew confirms relayed §1–2 in his own words, keep historical cards; add a new Decided card (date + ref); do not replace or delete; **no HTML change until he confirms** (`QUESTIONS-FOR-PRIMA.md`).

---

## New Director questions (parked only)

No additional Director questions are filed here beyond those already in `GUARDIAN-LAYER.md` Q1–Q10 and the open workflow items above. `QUESTIONS-FOR-PRIMA.md` states new Prima questions should appear only when a gap is not covered by rulings, Matthew words, or seated draft defaults—and Batch 3 is empty.

If the Director wants a **single confirmation pass** that unblocks design without seating pages, the repo already centers that on **GUARDIAN-LAYER Q1**; framing does not add a competing question.

---

## Source map (quick)

| Kind | Path |
|------|------|
| Core list + read order | `docs/design/cores/stage3/STAGE3-CORE-LIST.md` |
| Assumptions index | `docs/design/cores/stage3/STAGE3-ASSUMPTIONS.md` |
| Prima answers | `docs/design/cores/stage3/PRIMA-ANSWERS-STAGE3.md` |
| Page space §3 | `docs/spec/STAGE-PAGE-SPACES.md` §3 |
| Director page-space notes | `docs/spec/STAGE-PAGE-SPACES-NOTES.md` Notes 1–6 |
| Guardianship draft | `docs/spec/drafts/GUARDIAN-LAYER.md` |
| Roadmap Stage 3 | `docs/design/ROADMAP-2026-11-18.md` §3 |
| Workflow tools T5/T6 | `docs/design/WORKFLOW-TOOLS.md` |

---

## Conflicts recorded without picking a winner

| Topic | Side A | Side B |
|-------|--------|--------|
| S3-D2 / “Rules block; AI flags” card tier | Overview v5: S3-D2 under **Answered**, proposal until Q1 | Guardianship: S3-D3 **warn**, proposal until Director Q1 |
| Relayed guardianship | Draft §1–2 presented as the decision | Same file: **not** confirmed in Prima’s chat until Q1 |

No later ruling in the repo resolves the card-tier presentation conflict; substance is the same (S3-Q7 / S3-A10).
# Stage 6–9 framing overnight check

**Date:** 2026-12-10  
**Role:** Cursor checker (Prima fire-sale)  
**Director:** Matthew  

**Read (report only — no core or framing edits):**

| Artifact | Branch | Tip commit |
|----------|--------|------------|
| `docs/journal/firesale-2026-12-10/stage6-7-framing/FRAMING.md` | `firesale/stage6-7-framing-2026-12-10` | `7bf921e9f6432be28a608eac088d3e243a657dc3` |
| `docs/journal/firesale-2026-12-10/stage8-9-framing/FRAMING.md` | `firesale/stage8-9-framing-2026-12-10` (fetched) | `d26b07e1d46e118111f37754460608c136625a97` |
| Stage 6–9 source cores | Same tree as `firesale/stage6-7-framing-2026-12-10` @ `7bf921e9` | Cores unchanged vs both surveys’ cited `cursor/stage2-cores-2026-12-09` @ `06a75717` for `docs/design/cores/stage{6,7,8,9}/` |

**Recorded decisions checked:** stage/thousand map; Matthew 2026-12-09 Stage 2 reframe; four Workshop Manager goals; framing before hardening; QD06 dual gloss; art/sound not Grok-builder scope in these framing passes.

---

## Verdict in brief

Both framing surveys **match** the seated page-space map and stage names on the Stage 6–9 overview/register cores. They **correctly** carry Matthew’s 2026-12-09 Stage 2 reframe (Workshop Manager; lock the door later, stage unnamed) and **do not** seat passes or harden locks. **Stale** roadmap and older core cross-references to “Stage 2 = lock the door” remain in the repo and are **called out** in the Stage 6–7 survey but **not** in upstream pages Stage 8–9 touched. **Proposal** labels (passes parked, K10, QD56, C10, S9-A8 bench, etc.) align with assumptions files and HTML status lines.

---

## Stage / thousand map — framing vs cores

| Stage | Decided name | Thousand | N0 / N4 / N7 (registers) | Framing | Cores (`STAGE-PAGE-SPACES.md` §4 + overviews) | Agree? |
|-------|----------------|----------|---------------------------|---------|-----------------------------------------------|--------|
| **6** | The tools | **5000–5999** | 5000 / 5400 / 5700 | Stage 6–7 `FRAMING.md` § Stage 6 | `Stage 6 Overview Core Design.html`; `STAGE6-ASSUMPTIONS.md` S6-A1, S6-D3 | **Yes** |
| **7** | The apps | **6000–6999** | 6000 / 6400 / 6700 | Stage 6–7 `FRAMING.md` § Stage 7 | `Stage 7 Overview Core Design.html`; `STAGE7-ASSUMPTIONS.md` S7-A1, S7-D3 | **Yes** |
| **8** | The whole Workshop | **7000–7999** | 7000 / 7400 / 7700 | Stage 8–9 `FRAMING.md` § Stage 8 | `Stage 8 Overview Core Design.html`; `STAGE8-ASSUMPTIONS.md` S8-D3, S8-A1 | **Yes** |
| **9** | Celebration (game together) | **8000–8999** | 8000 / 8400 / 8700 | Stage 8–9 `FRAMING.md` § Stage 9 | `Stage 9 Overview Core Design.html`; `STAGE9-ASSUMPTIONS.md` S9-A1 | **Yes** |

Authoritative map: `docs/spec/STAGE-PAGE-SPACES.md` §4 rows 6–9.

**Minor list drift (not a space conflict):** Stage 8–9 survey notes `STAGE8-CORE-LIST.md` lists NN01 as v2 while HTML is v5 — cosmetic index lag only.

---

## Matthew 2026-12-09 — Stage 2 and lock the door

| Check | Finding |
|-------|---------|
| Stage 2 → Workshop Manager | **Matches** on Stage 2 Overview (`S2-D11`, `S2-D13`), `STAGE2-CORE-LIST.md`, and **both** framing surveys’ cross-cutting sections. |
| Four approved goals | **Matches** Stage 2 Overview goals cards: (1) start Workshop Manager, (2) show the board, (3) add sign-in, (4) start connecting wf — Matthew “Yes, use those four goals” (`S2-D13`, t832u). Both surveys echo this; Stage 8–9 survey points at Stage 2 cores only in cross-cutting context. |
| “Move lock the door to a later stage.” | **Matches** `S2-D12`; surveys **do not name** a later stage. Stage 6–7 survey lists **stale** places that still equate lock with Stage 2 (roadmap §3 Stage 2 title/built, Stage 5 Overview host bar, roadmap §U7, Sign-in diagram). Stage 8–9 survey: **no** Stage 8/9 page claims Stage 2 is lock the door. |
| Lock as **dependency** in 6/7 | Stage 6–7 cores treat locked door as future dependency for portal/board; consistent with lock moving later **without** assigning a stage id. |

---

## Framing first; hardening later

| Source | Statement |
|--------|-----------|
| Stage 2 Overview `S2-D10` (t813u) | Locks before framing complete — framing first. |
| Stage 6–7 `FRAMING.md` L7 | Surveys framing only; does not seat passes, **harden locks**. |
| Stage 8–9 `FRAMING.md` header | Framing first — not locks, guards, enforcement. |
| Stage 6–9 cores | Status **proposal, not seated**; **S6-A2 / S7-A2 / S8-A2 / S9-A2** passes parked. |

**Agree:** surveys and cores describe design shape; enforcement and seated passes deferred.

---

## QD06 — two meanings (do not pick one)

| Gloss | Where it appears | Status |
|-------|------------------|--------|
| **“Desk UX for apps”** | `docs/design/cores/stage6/Stage 6 Overview Core Design.html` v3 — Stage 7 pointer (`S6-A12`); `STAGE6-ASSUMPTIONS.md` S6-A12; Stage 6–7 `FRAMING.md` conflicts §1 | Pointer-only forward from Stage 6; not scoped as Stage 6 work |
| **Suggested Matthew screen review order** (status strip → question inbox → work board; Matthew chooses; portal not third in trio) | `STAGE7-ASSUMPTIONS.md` S7-A7; `Stage 7 Overview Core Design.html`; Status Strip, Question Inbox, Work Board cores; `stage7/QUESTIONS-FOR-PRIMA.md`; Stage 6–7 `FRAMING.md` | **Proposal** (S7-A7), not a ruling |

**Legacy third meaning elsewhere in repo (not in stage 6/7 HTML cores):** `docs/design/QUESTIONS-FOR-DIRECTOR.md` and `WORKING-PATH-QD04-QD15.md` still discuss **QD06 as sign-in design** — historical open question list; Stage 7 framing batch reused the id for screen review. Surveys correctly **hold both stage-6/7 glosses visible** without merging them.

---

## Art and sound; Grok builders

| Check | Finding |
|-------|---------|
| Art/sound in framing scope | Stage 6–7 and Stage 8–9 surveys **explicitly exclude** specifying art/sound (6–7 L7; 8–9 scope line). **No** Stage 6–9 core HTML assigns art or sound deliverables to Grok or any builder. |
| Grok in Stage 7 | `Workshop on Matthew's Machine Core Design.html` quotes Matthew (**t212u**, request not ruling): workflow **book** may go to Cursor or **Grok builder** — **code/workflow**, not art/sound. Consistent with “art and sound are not assigned to Grok builders” for these stages. |

---

## What matches

- Stage names, thousands, and N0/N4/N7 register pattern across **both surveys** and **overview/NN00/assumptions** for stages 6–9.
- Passes parked; proposal-not-seated status on cores the surveys index.
- Stage 7 **S7-A6**: day view and message log are pointers to Stage 6 T9 and Stage 5 — survey matches cores; roadmap Stage 7 “built” still names day view / message log while HTML avoids duplicate cores (**intentional** framing choice, documented as conflict in 6–7 survey).
- Stage 8 built themes (compute loop, several models, brands, U7 desk/shelf/book, example unlock) match `STAGE8-CORE-LIST.md` and overview content cited in 8–9 survey.
- Stage 9 celebration, `game-fixture-01`, face 04 seating gate, Stage 5 log for bot input (**S9-A3–A7**) match Stage 9 cores.
- Stage 8–9 survey’s cross-stage note: driving-game **lab example** (Stage 8) vs **`game-fixture-01`** (Stage 9) — matches Game Book and Matthew Picks cores.

---

## What is stale

| Item | Where | Surveys’ treatment |
|------|--------|-------------------|
| Roadmap §3 Stage 2 still titled/built as “Lock the door” | `ROADMAP-2026-11-18.md` | 6–7 survey table — **stale**; not edited in fire-sale |
| `STAGE-PAGE-SPACES.md` §4 row 2 name “Lock the door” for stage 2 | Spec map | **Not** mentioned in surveys; conflicts with `STAGE2-CORE-LIST.md` / Overview reframe |
| Stage 5 Overview “Stage 2 lock” | stage5 Overview | 6–7 survey — stale |
| Roadmap §U7 “locked door (stage 2)” | ROADMAP | 6–7 survey — stale |
| Sign-in core diagram “compute only (Stage 2)” on `books/` write | stage2 Sign-in | 6–7 survey — stale (lock is later stage) |
| Stage 9 `QUESTIONS-FOR-PRIMA.md` “thin Band Open” | stage9 | 8–9 survey flags question text vs Band Open **v4** HTML |
| Both surveys cite design source branch `cursor/stage2-cores-2026-12-09` @ `06a75717` | Journal headers | **Metadata** only; core content on `7bf921e9` is **identical** for stage 6–9 paths |
| `QUESTIONS-FOR-DIRECTOR.md` QD06 = sign-in | Global question list | **Stale relative to** Stage 7 S7-A7 reuse of QD06 id |

---

## What is proposal only (not Director rulings)

Representative set the surveys align with on cores:

- **All** cited Stage 6–9 HTML: proposal, not seated; unpark timing open.
- **S6-A8** K10 example table; **S6-A10/A14** journal dial and line shape; **Q8** face 09 on copy-check fires.
- **S7-A7** QD06 review order; **S7-A14** QD56 / portal first consumer; **S7-A11** `<LOCAL-SPACE>`; **S7-A15** agents.md delivery; **t212u** local Workshop as request.
- **S8-A4** one desk per kind of work; **S8-A5** driving-game ~50 pages as lab fixture; **S8-A9** C10 proposed layout; **S8-A10** shelf guidance record location.
- **S9-A8** celebration bench = standard stage measures; **t289u** ledger game **candidate** until face 04.

Roadmap §3 “built” / “unlock” bullets for stages 6–9 are **plan text** on overviews unless a core’s Decided card cites DIRECTOR-WORDS or a ruling id.

---

## Survey gaps (checker notes)

1. **Stage 6–7 survey** is strong on stale Stage 2 lock wording upstream of 6/7; **Stage 8–9 survey** does not remind readers that `STAGE-PAGE-SPACES.md` row 2 name is still “Lock the door.”
2. **QD06** global sign-in question vs Stage 7 screen-order gloss — surveys document the two **stage-framing** glosses; they do not index `QUESTIONS-FOR-DIRECTOR.md` — worth a future hygiene pass, not a merge of meanings.
3. **Stage 8 vs 9 band-open screen convention** — 8–9 survey Q1 documents difference; Stage 8 Band Open still shows operational-sounding `wf` example text per survey.

---

## Parked Director questions (checker — four-part)

Questions already in the designer surveys (`Q-D1`–`Q-D5` in 6–7; `Q1`–`Q2` in 8–9) remain valid. **Additional** parking from this check:

### Q-C1 — `STAGE-PAGE-SPACES.md` Stage 2 row label

- **Question:** Should §4 row 2’s stage **name** stay “Lock the door” while Stage 2 cores now frame Workshop Manager and moved lock later?
- **Why it matters:** The same spec file authorizes thousands for stages 6–9; readers may trust row 2 name over Stage 2 Overview reframe.
- **Options:** (a) Rename row 2 to Workshop Manager framing label; (b) Add a note column “historical roadmap name”; (c) Leave until Matthew names the stage that seats lock.
- **Suggested default:** (c) — record conflict only; no spec edit in this fire-sale.

### Q-C2 — Reconcile global QD06 (sign-in) with Stage 7 QD06 (screen review)

- **Question:** Should the Stage 7 screen-review topic keep the id **QD06**, or should sign-in retain QD06 in `QUESTIONS-FOR-DIRECTOR.md` and Stage 7 take a new id?
- **Why it matters:** Three glosses exist in the tree (sign-in, desk UX, review order); only the latter two appear in stage 6/7 cores.
- **Options:** (a) Matthew reassigns ids; (b) Umbrella QD06 with sub-parts; (c) Leave parallel until Director sweep.
- **Suggested default:** (c) — surveys already refuse to pick one gloss.

### Q-C3 — Stage 8 band-open example screens vs Stage 9 framing-only labels

- **Question:** Adopt Stage 9’s “framing only · band not opened” convention on all Stage 8+ design pages?
- **Why it matters:** Readers may infer Stage 8 N0 is operationally open while Stage 9 explicitly denies fiction (**8–9 survey Q1**).
- **Options:** (a) Align Stage 8 to Stage 9 in a future pass; (b) Document difference only; (c) One Matthew rule for stages ≥6.
- **Suggested default:** (b) — matches designer survey Q1 suggested default.

### Q-C4 — Roadmap Stage 2 chapter vs 2026-12-09 goals

- **Question:** When should `ROADMAP-2026-11-18.md` §3 Stage 2 title and built bullets be rewritten for Workshop Manager + lock deferred?
- **Why it matters:** Roadmap still drives “Needs” tables on overviews; stale Stage 2 text propagates to U7 and Stage 5 host bars.
- **Options:** (a) Roadmap edit after Matthew names lock stage; (b) Roadmap edit now for Stage 2 only; (c) Pointer note at top of §3 without full rewrite.
- **Suggested default:** (b) if Matthew wants overnight readers to trust roadmap §3; else (a).

---

## References indexed by surveys (spot-check)

- Stage 6–7 survey files list: `STAGE6/7-ASSUMPTIONS.md`, core lists, `QUESTIONS-FOR-PRIMA.md`, HTML cores — **present** on `7bf921e9`.
- Stage 8–9 survey files list: `STAGE8/9-*`, `NIGHT-INDEX-2026-12-09.md` — **present** on `7bf921e9`; journal `FRAMING.md` for 8–9 only on `d26b07e1` branch.

---

Model: Cursor (checker)
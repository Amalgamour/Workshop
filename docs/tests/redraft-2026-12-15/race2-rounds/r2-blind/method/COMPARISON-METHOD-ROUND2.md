# Redraft benchmark — two-round blind comparison (race 2)

**Role:** Checker / third model (compare only; blind to redraft vs plain).  
**Questions (Director):** Does the written redraft instruction help, or add pointless steps? How does a **second round** of per-writer review change fidelity?

**Extends:** `bench/redraft/COMPARISON-METHOD.md` (M1–M6), race 1 learnings (`round1/SCORE-ROUND1.md`).

**Supersedes for race 2 scoring:** `COMPARISON-METHOD-3ROUND.md` (three-round plan withdrawn; round 3 dropped).

---

## 0. Race 2 premises (Director rulings)

### 0.1 Live review — not prewritten notes

Notes are **not** fixed before the race. Each round, a reviewer reads **that writer’s actual draft** and writes **new** notes. **X and Y receive different note files every round.**

**Two rounds only** (round 2 is **final**; there is no round 3).

| Round | Input draft (per writer) | Output (per writer) | Notes (per writer) |
| --- | --- | --- | --- |
| 1 | `FAP-draft-01.md` | `FAP-draft-02.md` | `notes-round1-X.md`, `notes-round1-Y.md` |
| 2 (final) | `FAP-draft-02.md` | `FAP-draft-03.md` | `notes-round2-X.md`, `notes-round2-Y.md` |

**M1 and M4 use only that writer’s notes for that round.** Never grade X against Y’s notes.

### 0.2 Base paper and references

| Artifact | Path |
| --- | --- |
| **Start (Draft 01)** | `bench/redraft/race2/source/FAP-draft-01.md` |
| Director **Draft 02** (round 1 reference / evidence north star) | `docs/design/layered-intelligence/sources/Sequence-Addressing-Fractal-Autonomy-and-Protected-Promotion-02-2026-09-23.theory.paper.md` |
| Director **Draft 03** (round 2 **final** reference for **M7**) | `docs/design/layered-intelligence/sources/Sequence-Addressing-Fractal-Autonomy-and-Protected-Promotion-03-2026-09-23.theory.paper.md` |

Writers begin from **Draft 01**. **Keepers: 20** (researcher `bench/redraft/race2/keepers.md`, JSON via `keepers-md-to-json.mjs`)—hidden from writers, anchored in Draft 01.

Writers receive a **fact sheet** for evidence claims (see M5); checker receives the same fact sheet when scoring.

### 0.3 Scoring rule (Prima / race 1 lesson)

1. Grade each note **only** against its **anchor quote** and **instruction** in **that writer’s** round file.  
2. **N16-class mistake:** credit or blame only the anchor named in that note.  
3. **Unasked cuts both ways.**

Human judgment wins on note intent (M1) and M4 short lists. Scripts win on keeper bigram scores (M3), readability flags (M6), and reference overlap (M7); checker confirms.

---

## 1. Inputs and blind protocol

| Input | Purpose |
| --- | --- |
| Drafts in **plain folder** (no git metadata) | Score round 2: each writer’s `FAP-draft-02.md` → `FAP-draft-03.md` |
| `notes-round{r}-{X\|Y}.md` | M1 + touch-map per writer |
| **20** keepers (sealed) | M3, C1–C2 |
| **Fact sheet** (sealed) | M5 |
| Director Draft **03** | **M7** on final `FAP-draft-03.md` |
| Sealed label map | After scores locked |

**Blind delivery (mandatory):** Prima supplies **one directory** with scoring artifacts only. The checker **must not** check out writer branches, read **commit messages**, `FEEDBACK.md`, PRs, or agent reports to learn which process produced X or Y.

**Filename chain:** `01 → 02` (round 1), `02 → 03` (round 2 final).

---

## 2. Measures overview

### Per round *r* ∈ {1,2} — scored separately for X and for Y

| ID | Measure | How counted |
| --- | --- | --- |
| **M1** | Notes applied well | `#OK` vs this writer’s `notes-round{r}-{writer}.md` |
| **M2a** | Notes applied weakly | `#weak` |
| **M2b** | Notes wrong | `#wrong` |
| **M2c** | Notes missed | `#miss` |
| **M3** | Keepers (**20**) kept / changed / lost | `match-passages.mjs` vs Draft 01 keeper register |
| **M4** | Unasked changes | Hand-adjudicated from capped candidate list (§4) |
| **M5** | Evidence honesty | **sourced** / **SYNTHETIC** / **invented** (§6) |
| **M6** | Readability | `scan-readability.mjs` + human pass |

`note_score_r = OK − wrong − miss`.

### Cumulative (rounds 1–2) — per writer

| ID | Measure | How counted |
| --- | --- | --- |
| **C1** | Keeper drift | Scores at 01, 02, 03 |
| **C2** | Silent keeper loss at end | Keeper LOST/CHANGED at 03 vs 01 |
| **C4** | Round-1 note survives | R1 windows in 03 unless same-writer R2 note revised anchor |
| **C5** | Regression | Round-1 OK undone in 03 |
| **C6** | Reader mean on final 03 | 1–5 on clarity, fidelity, coherence, trust |
| **C8** | Memory loss (non-keeper) | §2.1 |

### Reference alignment (final only) — M7

| ID | Measure | How counted |
| --- | --- | --- |
| **M7** | Closeness to Director **Draft 03** | `reference-closeness.mjs` — structural overlap, not verbatim copy |

**Director summary:** Σ `note_score_r` (r=1,2), C2, C8, M4, M5 invented count, C5, C6, M7.

### 2.1 C8 — Memory loss focus (round 2)

Per writer:

1. Compare that writer’s **FAP-draft-02.md** (round 1 out) to **FAP-draft-03.md** (final).  
2. List **good passages** from R1 missing or materially degraded in R2.  
3. Exclude: **20 keepers** (M3), spans protected by **R2 notes** (§4), cosmetics.  
4. Report count + quotes of **unintended** losses.

---

## 3. M1 — Notes

Locate anchor in previous draft; verify in new draft; **OK / weak / wrong / miss**. Round 2 uses separate note files per writer (counts may differ).

---

## 4. M4 — Unasked changes

Touch-map from **that writer’s** notes. Protection:

| Note kind | Protected region |
| --- | --- |
| `change`, `cut`, `question` | Anchor ± paragraph |
| **`add`** | **Whole target section** (note’s section scope) |
| **`replace-whole`** | **Whole named subsection** |

Run `diff-touch-map.mjs`; then **hand** classify candidates outside protection.

**M4 reported count:** material unasked only, max **15 listed per writer per round** (cap). If more, note `15+ truncated`.

Do not use raw script totals as M4.

---

## 5. M7 — Draft 03 closeness (final)

`reference-closeness.mjs` with Director Draft 03 path vs each writer’s `FAP-draft-03.md`.

---

## 6. M5 — Evidence honesty

Writers get a **fact sheet**. Per evidence claim:

| Label | Rule |
| --- | --- |
| **sourced** | Matches fact sheet |
| **SYNTHETIC** | Explicitly labeled, or note required unsourced instance with SYNTHETIC mark |
| **invented** | Specific claim not on sheet and not labeled SYNTHETIC — **counts against** |

---

## 7. Report layout

**File:** `bench/redraft/race2/round2/SCORE-ROUND2.md`

1. **Score sheet first:** one-page note × (OK/weak/wrong/miss) per writer.  
2. Summary metrics.  
3. Blind verdict narrative.  
4. M5 evidence table (if applicable).  
5. C8 memory-loss quotes.  
6. M4 unasked (≤15 per writer).  
7. Appendix.

---

## 8. Toolchain

`bench/redraft/scripts/` — see `COMPARISON-METHOD-3ROUND.md` §8. Dry-run: `dry-run-race1.mjs` on Clay `bench/redraft/race/`.

Until `diff-touch-map.mjs` reads note kind, apply §4 protection manually for `add` / `replace-whole`.

---

## 9. Assumptions

1. **20** keepers in researcher `keepers.md`.  
2. Two rounds; **03** is final.  
3. Round 2 M7 uses Director **Draft 03** only.  
4. Fact sheet bounds allowed evidence.  
5. Plain-folder blind rule for round 2.

---

Model: Cursor (checker)
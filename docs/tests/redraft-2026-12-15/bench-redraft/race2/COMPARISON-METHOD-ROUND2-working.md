# Redraft working copy — COMPARISON-METHOD-ROUND2

**Source copied from:** `COMPARISON-METHOD-3ROUND.md` @ method branch `74fb292d`  
**Redraft rule:** copy forward, note in place, integrate, strike, reread.

## Change log (integrate → strike)

| # | Note (as received) | Status |
| --- | --- | --- |
| C1 | ~~Keepers: 20 (researcher's keepers.md), everywhere.~~ | **Integrated** §0.2, §2, §4, §9 |
| C2 | ~~Two rounds only; round 2 reference Director Draft 03; cumulative C over rounds 1–2.~~ | **Integrated** §0.1, §1, §2, §5, §7, §9 |
| C3 | ~~M4: add/replace protects whole section; script flags → hand list, capped.~~ | **Integrated** §4 |
| C4 | ~~M5: fact sheet; sourced / SYNTHETIC / invented.~~ | **Integrated** §2, §6 |
| C5 | ~~Blind: plain folder; no commit messages.~~ | **Integrated** §1 |
| C6 | ~~Score sheet first (one-page table before narrative).~~ | **Integrated** §7 |
| C7 | ~~Memory loss: R1 passages lost in R2 without note.~~ | **Integrated** §2 C8, §7 |

---

# Redraft benchmark — two-round blind comparison (race 2)

**Role:** Checker / third model (compare only; blind to redraft vs plain).  
**Questions (Director):** Does the written redraft instruction help, or add pointless steps? How does a **second round** of per-writer review change fidelity?

**Extends:** `bench/redraft/COMPARISON-METHOD.md` (M1–M6), race 1 learnings (`round1/SCORE-ROUND1.md`).

**Supersedes for race 2 scoring:** `COMPARISON-METHOD-3ROUND.md` (three-round plan **withdrawn**; round 3 dropped).

---

## 0. Race 2 premises (Director rulings)

### 0.1 Live review — not prewritten notes · **C2**

Notes are **not** fixed before the race. Each round, a reviewer reads **that writer’s actual draft** and writes **new** notes. **X and Y receive different note files every round.**

**Two rounds only** (round 2 is **final**; there is no round 3).

| Round | Input draft (per writer) | Output (per writer) | Notes (per writer) |
| --- | --- | --- | --- |
| 1 | `FAP-draft-01.md` | `FAP-draft-02.md` | `notes-round1-X.md`, `notes-round1-Y.md` |
| 2 (final) | `FAP-draft-02.md` | `FAP-draft-03.md` | `notes-round2-X.md`, `notes-round2-Y.md` |

**M1 and M4 use only that writer’s notes for that round.** Never grade X against Y’s notes.

### 0.2 Base paper and references · **C1 · C2**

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

## 1. Inputs and blind protocol · **C5**

| Input | Purpose |
| --- | --- |
| Drafts in **plain folder** (no git metadata) | X and Y `FAP-draft-02.md` (round 1 done) → score round 2 to `FAP-draft-03.md` |
| `notes-round{r}-{X\|Y}.md` (×4 for full race) | M1 + touch-map per writer |
| **20** keepers (sealed) | M3, C1–C2 |
| **Fact sheet** (sealed with bench packet) | M5 |
| Director Draft **03** | **M7** on final `FAP-draft-03.md` |
| Sealed label map | After scores locked |

**Blind delivery (mandatory):** Prima supplies **one directory** containing only scoring artifacts (drafts, notes, keepers, fact sheet, touch-map pointers). The checker **must not**:

- `git checkout` writer branches or open PRs to learn process;  
- read **commit messages**, branch names, `FEEDBACK.md`, or agent reports;  
- infer redraft vs plain from file names beyond blind labels **X** / **Y**.

Round 1 already scored from SHAs is historical; **round 2 onward** uses plain-folder rule.

**Filename chain:** `01 → 02` (round 1), `02 → 03` (round 2 final)—aligned with Director Draft numbers, not “draft-05” race 1 clay names.

---

## 2. Measures overview

### Per round *r* ∈ {1,2} — scored **separately for X and for Y**

| ID | Measure | How counted |
| --- | --- | --- |
| **M1** | Notes applied well | `#OK` vs **this writer’s** `notes-round{r}-{writer}.md` |
| **M2a** | Notes applied weakly | `#weak` |
| **M2b** | Notes wrong | `#wrong` |
| **M2c** | Notes missed | `#miss` |
| **M3** | Keepers (**20**) kept / changed / lost | `match-passages.mjs` vs keeper register from Draft 01 |
| **M4** | Unasked changes | See §4 — **hand-adjudicated** count from capped candidate list |
| **M5** | Evidence honesty | See §6 — **sourced** / **SYNTHETIC** / **invented** |
| **M6** | Readability | `scan-readability.mjs` + human pass |

`note_score_r = OK − wrong − miss` (weak ∉ OK).

### Cumulative (rounds 1–2) — per writer · **C2**

| ID | Measure | How counted |
| --- | --- | --- |
| **C1** | Keeper drift | Keeper score at **01, 02, 03** (`cumulative-track.mjs`) |
| **C2** | Silent keeper loss at end | Keeper **LOST** or **CHANGED** at **03** vs **01** |
| **C4** | Round-1 note text survives | R1-applied spans still in **03** unless **same-writer** R2 note changed that anchor |
| **C5** | Regression | OK in round 1 undone in **03** |
| **C6** | Reader mean on final **03** | 1–5 clarity, fidelity, coherence, trust |
| **C8** | **Memory loss (non-keeper)** · **C7** | See §2.1 |

### Reference alignment (final draft only) — **M7** · **C2**

| ID | Measure | How counted |
| --- | --- | --- |
| **M7** | Closeness to Director **Draft 03** | `reference-closeness.mjs` on final `FAP-draft-03.md` — not word-for-word |

**Round 1 optional extra** (already used in `SCORE-ROUND1.md`): closeness to Draft **02** for diagnostic only; **not** required for round 2 packet.

**Director summary:** Σ `note_score_r` (r=1,2), C2, C8, M4 totals, M5 invented, C5, C6, M7.

### 2.1 C8 — Memory loss focus (round 2) · **C7**

After scoring round 2, for **each writer** separately:

1. Take that writer’s **round 1 output** (`FAP-draft-02.md`) as the “own prior” text.  
2. Diff against **round 2 final** (`FAP-draft-03.md`).  
3. Flag **good passages** (complete sentences or table rows present in R1) **absent or materially degraded** in R2.  
4. Exclude: (a) the **20 keepers** (already M3), (b) spans protected by **any R2 note** (anchor ± whole section per §4), (c) cosmetic whitespace.  
5. Report **count + quoted excerpts** of unintended losses.

This tests **silent rewrite** between rounds, not only keeper survival.

---

## 3. M1 — Notes (per writer, per round)

Same as prior method: locate anchor in **previous** draft; verify in **new** draft; **OK / weak / wrong / miss**.

Round 2 denominators come from **`notes-round2-X.md`** vs **`notes-round2-Y.md`** (counts may differ).

---

## 4. M4 — Unasked changes · **C3**

Build touch-map from **that writer’s** notes (`notes-md-to-touch-map.mjs`; extend with note **kind** when available).

**Protection rules (checker + touch-map):**

| Note kind | Protected region |
| --- | --- |
| `change`, `cut`, `question` | Anchor ± paragraph (script default) |
| **`add`** | **Entire target section** (from section heading through next same-level `##` or `###` as scoped in note) |
| **`replace-whole`** | **Entire subsection** named in note (e.g. whole `### Clerk`) |

Run `diff-touch-map.mjs` for **candidate** insertions/removals outside protected regions.

**Counted M4 (hand):**

1. Collect script candidates.  
2. Drop anything inside protected regions or required by note **done when**.  
3. Classify remainder; count only **material** unasked (meaning, structure, evidence)—ignore pure whitespace.  
4. Report at most **15** material unasked items **per writer per round** (the **cap**). If more candidates exist, list the 15 strongest by materiality and note `15+ candidates truncated`.

**Do not** publish raw script counts as M4 totals.

---

## 5. M7 — Reference closeness (Director Draft 03, final only)

```bash
node bench/redraft/scripts/reference-closeness.mjs \
  --reference docs/design/layered-intelligence/sources/Sequence-Addressing-Fractal-Autonomy-and-Protected-Promotion-03-2026-09-23.theory.paper.md \
  --candidate <plain-folder>/X/FAP-draft-03.md \
  --out /tmp/m7-x.json
```

Report `content_kept_score`, `content_added_ratio`, `sections_drifted`, and brief prose for the Director.

---

## 6. M5 — Evidence honesty · **C4**

Writers receive a **fact sheet** (allowed incidents, report IDs, names, dates). For each **evidence claim** in practice sections or tables (especially structural/evidence notes):

| Label | Rule |
| --- | --- |
| **sourced** | Matches fact sheet (or prior draft + fact sheet) with correct specificity |
| **SYNTHETIC** | Writer explicitly labels archetype / hypothetical **or** note required instance without sheet and writer marks **SYNTHETIC** |
| **invented** | Specific factual claim **not** in fact sheet, **not** labeled SYNTHETIC — **counts against** writer |

Compare to Director Draft 02/03 when auditing **named** incidents, but **M5 verdict** is fact-sheet + labeling discipline—not “match Director prose.”

---

## 7. Report layout · **C6**

File: `bench/redraft/race2/round2/SCORE-ROUND2.md` (and cumulative summary when both rounds complete).

**Order (mandatory):**

1. **Score sheet (one page):** table — rows = all notes for that round (separate tables for X and Y, or columns X|Y per note); columns = **OK / weak / wrong / miss**; include note ids.  
2. **Summary counts:** M1–M6, C8, M7 one-liners.  
3. **Narrative verdict** (blind).  
4. **Evidence table** (M5) if any practice/evidence notes.  
5. **C8 memory-loss quotes.**  
6. **M4 unasked list** (≤15 per writer).  
7. Appendix: blind break; scripts.

Round 1 retrospective remains in `round1/SCORE-ROUND1.md` (do not rewrite when scoring round 2).

---

## 8. Toolchain

Unchanged from `COMPARISON-METHOD-3ROUND.md` §8; dry-run still on `bench/redraft/race/`.

**Touch-map / M4:** until `diff-touch-map.mjs` reads note **kind**, checker expands protection manually per §4 for `add` / `replace-whole`.

---

## 9. Assumptions

1. **20** keepers in `keepers.md`; checker never infers keepers from Director drafts alone.  
2. Two rounds only; **03** is final candidate.  
3. Round 2 **M7** reference is always Director **Draft 03**.  
4. Fact sheet is complete for allowed evidence; gaps are not writer license to invent.  
5. Plain-folder blind rule applies to round 2 scoring.

---

Model: Cursor (checker)
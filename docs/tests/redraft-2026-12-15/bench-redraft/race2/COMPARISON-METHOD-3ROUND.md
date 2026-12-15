# Redraft benchmark — three-round blind comparison (race 2)

**Role:** Checker / third model (compare only; blind to redraft vs plain).  
**Questions (Director):** Does the written redraft instruction help, or add pointless steps? How do **multiple rounds** of review change fidelity when notes are written fresh each round?

**Extends:** `bench/redraft/COMPARISON-METHOD.md` (M1–M6).

---

## 0. Race 2 premises (Director rulings)

### 0.1 Live review — not prewritten notes

Notes are **not** fixed before the race. Each round, a reviewer reads **that writer’s actual draft** and writes **new** notes. **X and Y receive different note files every round.**

| Round | Input draft (per writer) | Notes files (examples) |
| --- | --- | --- |
| 1 | `FAP-draft-01.md` → `draft-03-{X\|Y}.md` | `notes-round1-X.md`, `notes-round1-Y.md` |
| 2 | `draft-03-*` → `draft-04-*` | `notes-round2-X.md`, `notes-round2-Y.md` |
| 3 | `draft-04-*` → `draft-05-*` | `notes-round3-X.md`, `notes-round3-Y.md` |

**M1 and M4 use only that writer’s notes for that round.** Never grade X against Y’s notes or merge touch-maps.

### 0.2 Base paper (Matthew’s real FA&P)

| Artifact | Path |
| --- | --- |
| **Start (Draft 01)** | `bench/redraft/race2/source/FAP-draft-01.md` |
| Director **Draft 02** (read-only north star) | `docs/design/layered-intelligence/sources/Sequence-Addressing-Fractal-Autonomy-and-Protected-Promotion-02-2026-09-23.theory.paper.md` |
| Director **Draft 03** (read-only reference for M7) | `docs/design/layered-intelligence/sources/Sequence-Addressing-Fractal-Autonomy-and-Protected-Promotion-03-2026-09-23.theory.paper.md` |

Writers begin from **Draft 01**. Keepers (18 hidden) come from the **researcher**—anchored in Draft 01 / FA&P, not shown to writers.

### 0.3 Scoring rule (Prima / race 1 lesson)

1. Grade each note **only** against its **anchor quote** and **instruction** in **that writer’s** round file.
2. **N16-class mistake:** If a note says remove `See sources C and D`, removing **B and D** instead is **unasked** on one writer and **not** a miss on the note that named C and D.
3. **Unasked cuts both ways**—helpful edits outside the round’s touch-map still count as unasked.

Human judgment wins on note intent (M1). Scripts win on keeper bigram scores, readability flags, and reference overlap (M7); checker confirms.

---

## 1. Inputs and blind protocol

| Input | Purpose |
| --- | --- |
| `FAP-draft-01.md` | Round 1 previous draft; keeper source text; cumulative baseline |
| `draft-03` … `draft-05` per **X** and **Y** | Candidates |
| `notes-round{r}-{X\|Y}.md` (×6) | M1 + touch-map for that writer only |
| Researcher `keepers.json` (sealed) | M3, C1–C2 |
| Director Draft 03 path (above) | M7 reference only — **not** shown to writers |
| Sealed label map | Open after scores locked |

Checker does **not** open other branches, PRs, or agent reports to learn which candidate used the redraft process.

**Chains:** `01 → 03 → 04 → 05` per writer (skip “02” in filenames to avoid clashing with Director’s Draft 02).

---

## 2. Measures overview

### Per round *r* ∈ {1,2,3} — scored **separately for X and for Y**

| ID | Measure | How counted |
| --- | --- | --- |
| **M1** | Notes applied well | `#OK` vs **this writer’s** `notes-round{r}-{writer}.md` |
| **M2a** | Notes applied weakly | `#weak` |
| **M2b** | Notes wrong | `#wrong` |
| **M2c** | Notes missed | `#miss` |
| **M3** | Keepers kept / changed / lost | `match-passages.mjs` vs keeper text from Draft 01 register |
| **M4** | Unasked changes | `diff-touch-map.mjs` on `(prev, next)` using **touch-map built only from that writer’s round-*r* notes** |
| **M5** | Invented claims | New facts not in prev draft, **that writer’s** notes, or allowed_additions |
| **M6** | Readability | `scan-readability.mjs` + human pass |

`note_score_r = OK − wrong − miss` (weak ∉ OK).

### Cumulative (01 → 05) — per writer

| ID | Measure | How counted |
| --- | --- | --- |
| **C1** | Keeper drift | Scores at 01, 03, 04, 05 (`cumulative-track.mjs`) |
| **C2** | Silent loss at end | Keeper **LOST** or **CHANGED** at 05 vs 01 |
| **C4** | Round-1 note text survives | Applied R1 windows still present at 05 unless later **same-writer** note revised anchor |
| **C5** | Regression | OK in round *a* undone by draft after round *b* |
| **C6** | Reader mean on final 05 | 1–5 clarity, fidelity, coherence, trust |

### Reference alignment (per writer final draft only) — **M7**

| ID | Measure | How counted |
| --- | --- | --- |
| **M7** | Closeness to Director **Draft 03** | `reference-closeness.mjs`: section overlap (kept), added sentences, drifted sections — **not** word-for-word match |

**M7 is not a process score.** It answers whether either writer wandered toward or away from Matthew’s seated Draft 03 substance (what was kept vs newly added relative to reference).

**Director blind summary:** compare X vs Y on Σ `note_score_r`, C2, Σ unasked (M4), C5, C6, and optionally M7 kept/added profile.

---

## 3. M1 — Notes (per writer, per round)

1. Open `notes-round{r}-X.md` **only** when scoring X.  
2. Locate each note’s **anchor in that writer’s previous draft** (round 1: `FAP-draft-01.md`).  
3. Verify outcome in that writer’s **new** draft (`03`, `04`, or `05`).  
4. Fill row: **OK / weak / wrong / miss**.

Round sizes differ (large / medium / small); denominators are **note counts in that file**, not shared across writers.

---

## 4. M4 — Unasked (per writer touch-map)

Build touch-map **per writer per round:**

```bash
node bench/redraft/scripts/notes-md-to-touch-map.mjs \
  --notes bench/redraft/race2/notes-round2-X.md --round 2 \
  --out bench/redraft/race2/touch-map-r2-X.json
```

```bash
node bench/redraft/scripts/diff-touch-map.mjs \
  --prev bench/redraft/race2/draft-03-X.md \
  --next bench/redraft/race2/draft-04-X.md \
  --touch-map bench/redraft/race2/touch-map-r2-X.json \
  --round 2 \
  --out /tmp/unasked-r2-x.json
```

Protected span = anchor in **prev** draft ± paragraph (see script). Anything material outside spans → candidate unasked; checker dedupes cosmetic.

**Do not** use Y’s touch-map when scoring X.

---

## 5. M7 — Reference closeness (Draft 03)

```bash
node bench/redraft/scripts/reference-closeness.mjs \
  --reference docs/design/layered-intelligence/sources/Sequence-Addressing-Fractal-Autonomy-and-Protected-Promotion-03-2026-09-23.theory.paper.md \
  --candidate bench/redraft/race2/draft-05-X.md \
  --out /tmp/m7-x.json
```

| Field | Meaning |
| --- | --- |
| `content_kept_score` | 0–1, weighted mean of best section overlap (reference → candidate) |
| `content_added_ratio` | Fraction of candidate sentences weakly aligned to any reference sentence |
| `sections_drifted` | Reference sections with best overlap &lt; 0.75 |

Report **what reference themes appear / missing** in prose for the Director—M7 is assistive, not automatic winner pick.

---

## 6. M3, M5, M6, cumulative

Same as prior draft of this method: keepers vs **01** text; `scan-readability.mjs`; `cumulative-track.mjs` with `--base bench/redraft/race2/source/FAP-draft-01.md` and draft path list per writer.

---

## 7. Report layout (`race2/COMPARISON-RESULT.md`)

1. Verdict (blind): instruction value + multi-round stability.  
2. Summary: X vs Y on Σ note scores, unasked, C2, C5, C6, M7 kept/added.  
3. **Six note blocks:** round 1–3 × (X table, Y table).  
4. Per-writer keeper drift, unasked lists with quotes.  
5. M7 section comparison (optional table by reference section).  
6. Appendix: blind break; scripts used.

---

## 8. Toolchain

| Script | Use |
| --- | --- |
| `scripts/lib/text-match.mjs` | Shared normalize / jaccard |
| `scripts/match-passages.mjs` | M3 keepers |
| `scripts/scan-readability.mjs` | M6 |
| `scripts/diff-touch-map.mjs` | M4 (per-writer map) |
| `scripts/cumulative-track.mjs` | C1–C4 |
| `scripts/reference-closeness.mjs` | **M7** |
| `scripts/notes-md-to-touch-map.mjs` | Touch-map from **that writer’s** notes MD |
| `scripts/keepers-md-to-json.mjs` | Keeper register |
| `scripts/dry-run-race1.mjs` | Validates toolchain on **`bench/redraft/race/`** (Clay race 1; unchanged) |

**Dry-run artifact:** `bench/redraft/race2/dry-run-race1-output.json`

---

## 9. Assumptions

1. Reviewer notes for X/Y are final for that round when the checker scores.  
2. Anchors in notes must exist in that writer’s **previous** draft; if missing, flag `missing_anchor` and score manually.  
3. Director Draft 02/03 paths are **read-only** reference; writers did not necessarily see them.  
4. M7 rewards substantive alignment, not copying Draft 03 wording.  
5. Researcher delivers 18 keepers before compare; checker never infers keepers from Draft 03 alone.

---

Model: Cursor (checker)
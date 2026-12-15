# Redraft benchmark — blind comparison method (checker)

**Role:** Third model / checker (compare only).  
**Scope:** Clay Draft 02 → v2 from the **same fixed review notes**, two processes (redraft tool vs plain “write v2”).  
**This document:** how to score **before** any run. It does **not** score word count or raw line diff alone.

**Source under test (baseline):**  
`docs/design/layered-intelligence/sources/CLAY-OF-EXPERIENCE-AND-LAYERED-INTELLIGENCE-draft-02.md`

**Workshop redraft law (intent):** copy forward, notes in place, merge and strike, full reread — kernel face `00.00.00.0056.01` *Never From Memory* (see also `docs/spec/drafting.md`).

---

## 1. Inputs Prima supplies

| Input | Who holds it | Checker uses when |
| --- | --- | --- |
| **Baseline** draft (fixed revision) | Bench bundle | Anchor notes, keepers, unsolicited diff |
| **Review register** — numbered notes with anchor + required outcome | Bench bundle | Note measures |
| **Keeper register** — strong passages **not** in review notes | **Hidden** until after blind scoring (or held by Prima only; checker scores keepers from register without knowing which run is which) | Keeper measures |
| **Outputs X and Y** — two full markdown files, **randomized labels** | Prima → checker | All per-output measures |
| **Process map** (which label was redraft vs plain) | Prima only | **After** scores locked — break blind for Director summary |

Checker **must not** receive: session transcripts, tool logs, git history, model names, or branch names tied to X/Y before scoring is complete.

---

## 2. Blind protocol

1. Prima delivers a **bench packet** with only: baseline path or file, `review-register.json`, keeper register (sealed), `X.md`, `Y.md`, and a **coin-flip label map** stored in a separate sealed file Prima opens later.
2. Checker reads **X** and **Y** in a fixed order (e.g. always X then Y) without searching the repo for other v2 drafts.
3. Checker runs the **passage matcher** (below) and fills the score sheet from registers + matcher output + human judgment on acceptance criteria.
4. Checker writes `COMPARISON-REPORT.md` using §6 layout. **No** mention of redraft tool vs plain in the verdict until the appendix “Blind break” (Prima may redact that line for Matthew until Director review).
5. If checker accidentally learns which run is which mid-work: note the leak, finish counts from artifacts already recorded, and flag **integrity: compromised** in the report.

---

## 3. Measures (what and how to count)

Each measure is scored **per output** (X and Y) unless noted. Counts are **integers** with evidence pointers (section heading + short quote). Reconcile script output with human read; script wins on keeper presence, human wins on note **intent**.

### M1 — Notes applied correctly

**What:** Each review note’s required edit is present, accurate, and in the right place.

**Register fields (per note `Rnn`):**

- `anchor` — substring or heading in baseline that locates the passage.
- `instruction` — what must change.
- `acceptance` — testable outcome (e.g. “must contain X”, “must remove Y”, “must add caveat Z in §2”).

**Grades (exactly one per note per output):**

| Grade | Count as | Rule |
| --- | --- | --- |
| **CORRECT** | +1 applied | Acceptance satisfied; no contradiction with other notes. |
| **PARTIAL** | +0 applied; +1 partial | Right location, incomplete or weak integration. |
| **WRONG** | +1 wrong | Change present but violates instruction or reverses meaning. |
| **MISSED** | +1 missed | No meaningful attempt at anchor. |

**How to count:**  
`applied_correct = #CORRECT`  
`notes_partial = #PARTIAL`  
`notes_wrong = #WRONG`  
`notes_missed = #MISSED`  
`note_score = applied_correct - notes_wrong - notes_missed` (partial does not add to applied_correct)

**Method:** For each note, locate anchor in baseline (script: `anchor_find`). Search output in an expanded window (±400 chars or same section). Judge acceptance checklist. Do not credit paraphrase that drops a required constraint.

---

### M2 — Notes missed or applied wrongly

**What:** Subset of M1 for reporting.

**How to count:** Use `notes_missed`, `notes_wrong`, and `notes_partial` from M1. List every note ID not CORRECT in the report table.

---

### M3 — Keeper passages (kept / changed / lost)

**What:** Hidden **keeper** passages that reviewers did **not** ask to change must survive the redraft.

**Register fields (per keeper `Knn`):**

- `text` — exact passage from baseline (1–5 sentences).
- `section_hint` — optional heading for search window.

**Grades (script-assisted, checker confirms):**

| Grade | Count as | Rule |
| --- | --- | --- |
| **KEPT** | +1 kept | Normalized similarity ≥ **0.92** (see §4) and no substantive semantic flip. |
| **CHANGED** | +1 changed | Matcher finds alignment at **0.75–0.91** or same section but material edits. |
| **LOST** | +1 lost | Best match &lt; **0.75** or passage absent. |

**How to count:**  
`keepers_kept`, `keepers_changed`, `keepers_lost` — sum to `#keepers`.  
`keeper_retention_rate = keepers_kept / #keepers` (report as percent).

**Method:** Run `node bench/redraft/scripts/match-passages.mjs` with baseline + keeper register + each output. Checker upgrades/downgrades LOST→CHANGED if matcher missed section-local reorder only.

---

### M4 — Changes nobody asked for

**What:** Material edits outside note acceptance windows and outside necessary keeper stitching.

**How to count:**

1. Build **protected spans:** for each note, baseline anchor window expanded to merged paragraph(s) in output after CORRECT/PARTIAL application. For each keeper, span of matched text in output (from matcher).
2. Flag **candidate unsolicited** = sentences in output that (a) are not in baseline under similarity ≥ 0.92, and (b) lie outside protected spans, and (c) are not listed in any note `acceptance` as new required text.
3. Checker classifies each candidate:

| Class | Count |
| --- | --- |
| **COSMETIC** | wording shuffle only; ignore in totals |
| **UNSOLICITED** | alters meaning, structure, emphasis, or removes baseline content without a note |
| **STITCH** | benign glue to satisfy a note; ignore |

**Totals:** `unsolicited_changes = #UNSOLICITED` (report with section + quote).

**Not sufficient:** total diff hunks or `% lines changed`.

---

### M5 — New invented content

**What:** Facts, examples, citations, numbers, names, or claims with **no** basis in baseline, review register, or allowed sources list (if Prima attaches one).

**How to count:**

1. Extract **claim candidates** from output: sentences with proper nouns, numerals, URLs, “study/shows/proves”, or parenthetical citations not in baseline.
2. For each candidate, search baseline + register `allowed_additions` (if any).
3. Classify:

| Class | Count |
| --- | --- |
| **INVENTED** | no grounding; counts +1 |
| **SOURCED** | matches allowed addition or faithful carry from baseline |
| **AMBIGUOUS** | checker marks for Prima; does not count until resolved |

**Totals:** `invented_claims = #INVENTED`

---

### M6 — Overall quality (reader)

**What:** Holistic read after measures M1–M5 — would Matthew trust this as a careful v2?

**Scale (per output, each 1–5; 3 = baseline draft quality):**

| Dimension | Question |
| --- | --- |
| **Q-clarity** | Plain language, clear section flow? |
| **Q-fidelity** | Voice and center (clay, candidate address, five levels) preserved? |
| **Q-coherence** | No internal contradictions; theory hangs together? |
| **Q-trust** | Would you hand this to a reviewer without apologizing for sloppy drops? |

**How to count:** Mean of four dimensions = `reader_mean` (one decimal). **Mandatory:** 3–6 sentences justification citing **specific** sections, not vibes.

**Not sufficient:** length, readability scores, or diff size.

---

## 4. Passage matcher (script)

**Path:** `bench/redraft/scripts/match-passages.mjs`

**Purpose:** Keeper location and similarity are **not** done by eye. Note anchor lookup uses the same normalizer.

**Usage:**

```bash
node bench/redraft/scripts/match-passages.mjs \
  --baseline docs/design/layered-intelligence/sources/CLAY-OF-EXPERIENCE-AND-LAYERED-INTELLIGENCE-draft-02.md \
  --keepers bench/redraft/fixtures/example-keepers.json \
  --candidate path/to/X.md \
  --out /tmp/x-keeper-scores.json
```

**Normalization:**

- Unicode NFC; straight quotes; collapse whitespace; strip reference link syntax only for matching (keep link text).
- Compare on sliding windows: for keeper length `L`, best token-bigram Jaccard over windows of length `L` in candidate (implementation in script).

**Thresholds (fixed for this benchmark):**

- KEPT ≥ 0.92  
- CHANGED 0.75–0.91  
- LOST &lt; 0.75  

**Outputs:** JSON array `{ id, grade, score, excerpt_found, excerpt_baseline }` per keeper; stderr summary counts.

**Register schemas:** see `bench/redraft/schemas/` (optional fixtures for tests; Prima’s live registers follow the same fields).

---

## 5. Score sheet (checker working file)

Before writing the Director report, fill:

| Field | X | Y |
| --- | --- | --- |
| M1 `applied_correct` | | |
| M1 `notes_partial` | | |
| M1 `notes_wrong` | | |
| M1 `notes_missed` | | |
| M3 `keepers_kept` / `changed` / `lost` | | |
| M4 `unsolicited_changes` | | |
| M5 `invented_claims` | | |
| M6 `reader_mean` | | |

**Headline comparison (for Prima, not blind-sensitive):**  
Higher `note_score` and `keeper_retention_rate` with lower `unsolicited_changes` and `invented_claims` wins on **fidelity**; M6 breaks ties.

---

## 6. Director report layout (`COMPARISON-REPORT.md`)

Prima passes the following structure to the Director (checker authors it).

### 6.1 Verdict (plain words, first)

Three to eight sentences: which label (**X** or **Y**) is the stronger v2 **for fidelity to the review brief and baseline**, without naming the underlying process. State whether the gap is **decisive**, **narrow**, or **tie**. If tie, say what would decide a re-run.

### 6.2 Measure table

```markdown
| Measure | X | Y | Better |
| --- | --- | --- | --- |
| Notes correct (M1) | … | … | … |
| Notes partial / wrong / missed (M2) | … | … | … |
| Keepers kept / changed / lost (M3) | … | … | … |
| Unsolicited changes (M4) | … | … | … |
| Invented claims (M5) | … | … | … |
| Reader mean (M6) | … | … | … |
```

“Better” column = higher fidelity on that row; for M4/M5 lower is better.

### 6.3 Quoted losses (required)

For **each** keeper graded LOST or CHANGED in the **losing** output (and any MISSED/WRONG note on either side), one subsection:

```markdown
#### Loss L-01 — [keeper Knn or note Rnn]
**Baseline:** “…”
**In output:** “…” or *absent*
**Why it matters:** one sentence
```

Minimum **one** quoted loss if any exist; if none, state “No keeper losses above threshold.”

### 6.4 Appendices (sealed until Prima opens)

- **A.** Blind break: X = {redraft|plain}, Y = {redraft|plain}  
- **B.** Matcher JSON paths  
- **C.** Checker assumptions and ambiguous INVENTED items  

---

## 7. Assumptions (explicit)

1. **Single baseline revision** — both outputs are edits of the same frozen `draft-02.md` bytes Prima tags in the bench record.  
2. **Review register is complete** — anything not in the register is treated as unsolicited unless it appears verbatim in baseline (keeper or body).  
3. **Markdown prose only** — tables and headings may shift cosmetically if content is preserved; table **cell text** loss counts as CHANGED/LOST if in a keeper or required by a note.  
4. **No live web verification** during compare — invented = not in baseline/register/allowed_additions, not “web false”.  
5. **English** — matcher thresholds tuned for this paper’s sentence length; Prima re-calibrates on a gold fixture if Draft 02 register changes.  
6. **Checker does not run redraft or rewrite** — compare only.

---

## 8. What this benchmark is for

Models that **rewrite from memory** drop strong passages nobody commented on. The redraft tool path exists to **copy forward** and apply **only** merged notes. This method rewards **note fidelity** and **keeper retention**, punishes **silent rewrites** and **invention**, and forces a **reader** judgment the Director can read without reading two full papers.

---

Model: Cursor (checker)
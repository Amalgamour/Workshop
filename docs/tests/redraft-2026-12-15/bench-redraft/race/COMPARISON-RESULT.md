# Redraft race — blind comparison result

**Checker:** third model (compare only; process unknown for X and Y).  
**Date:** 2026-12-15  
**Baseline:** `bench/redraft/race/draft-02-base.md`  
**Candidates:** `bench/redraft/race/draft-03-X.md`, `bench/redraft/race/draft-03-Y.md`  
**Notes:** `bench/redraft/notes-draft02.md` (25 fixed)  
**Keepers:** `bench/redraft/keepers-draft02.md` (14 hidden from writers)  
**Method:** `bench/redraft/COMPARISON-METHOD.md` (M1–M6); keepers scored with `bench/redraft/scripts/match-passages.mjs` (bigram Jaccard, thresholds 0.92 / 0.75).

**Blind integrity:** Only race-branch text files were read. No branch names, PRs, or agent reports were opened.

---

## Verdict (plain words)

**X is the stronger draft.** It applies **all 25** review notes cleanly, keeps every keeper passage at full text match, and reads like a single edited paper. **Y** also hits most notes, but it **misstates** the pack/model why split (note N14), **leaves** a forbidden “See sources B and D” tag (N16), and ships **broken Markdown** (split sentences, a fractured five-level table, and a split failure-signals table) that no note requested. Keeper *words* are still present in Y (matcher: 14/14 KEPT), so this is not a silent-loss story—it is **instruction-following plus presentation**. The gap is **large enough to matter** for Director’s question on this run: one path produced a review-ready v3; the other would need a formatting and correctness pass before Matthew sees it. This is **one** paired run, not a statistical proof—but the advantage is not noise-level (25 vs 19 clean note applications, plus Y’s structural defects).

---

## Summary table (M1–M6)

| Measure | X | Y | Better |
| --- | --- | --- | --- |
| **M1** Notes applied correctly | **25** | **19** | X |
| **M2** Partial / wrong / missed | 0 / 0 / 0 | **4** / **2** / 0 | X |
| **M1 score** (`correct − wrong − missed`) | **25** | **17** | X |
| **M3** Keepers kept / changed / lost (script) | 14 / 0 / 0 | 14 / 0 / 0 | tie (text) |
| **M3** Keeper retention rate | 100% | 100% | tie |
| **M4** Unsolicited substantive edits | 2 | **6+** (see list) | X |
| **M5** Invented claims (unsupported) | 0 | 0 | tie |
| **M6** Reader mean (1–5) | **4.5** | **3.3** | X |

**M6 detail**

| Dimension | X | Y |
| --- | --- | --- |
| Clarity | 4.5 | 3.0 |
| Fidelity to clay / five-level center | 4.5 | 4.0 |
| Coherence (structure + tables) | 4.5 | 3.0 |
| Trust (hand to reviewer as-is) | 4.5 | 3.5 |

---

## Per-note table (25)

Grades: **OK** = applied well · **weak** = partial · **miss** = no attempt · **wrong** = contradicts note.

| ID | Note (short) | X | Y | Evidence when not OK |
| --- | --- | --- | --- | --- |
| N01 | Clay of experience + *Clay of Mind* tie | OK | OK | |
| N02 | Scope-specific promotion + FA&P | OK | OK | |
| N03 | Concrete Workshop failure of hypothesis | OK | OK | |
| N04 | Candidate address routes attention; no proof | OK | OK | |
| N05 | Reconstruction vs proof example | OK | OK | |
| N06 | Remove `See source A` | OK | **weak** | Y: still says “source A in the locator table” in §1 instead of filename-only inline |
| N07 | Attribute Hemi observation (who tested) | OK | **weak** | Y: “direct play-testing” only; no player tests (X names both) |
| N08 | Move takeaway to end §1 | OK | OK | |
| N09 | Grants/rulings = live record | OK | OK | |
| N10 | Name **ws** in L3 contribution cell | OK | **weak** | Y: ws named, but **table broken** after row 3 (rows 4–5 separated from header) |
| N11 | Guardian: shape vs meaning | OK | **weak** | Y: adds phrase but **keeps** old twins paragraph + `See sources B and D` |
| N12 | Resolved address still needs grant | OK | OK | Y: content OK; line break inside table cell |
| N13 | Name search baseline | OK | OK | |
| N14 | Lead why on pack; model = evidence | OK | **wrong** | Y: “The larger model **executes** the pack’s **lead why**” — inverts note |
| N15 | Per-field partial accept + three-card tie | OK | OK | |
| N16 | Remove `See sources C and D` | OK | **wrong** | Y: §2 still ends with `See sources B and D` (§3 uses work-order inline) |
| N17 | Record bullet: lead vs worker why | OK | OK | |
| N18 | Correction links to earlier why | OK | OK | |
| N19 | Move “singularity” near compounding | OK | OK | |
| N20 | Failed expectation vs assumption | OK | OK | |
| N21 | Workshop measurable pair for desks | OK | OK | |
| N22 | Cut “classical” | OK | OK | |
| N23 | Trim §6 outside-claims list | OK | OK | |
| N24 | Clay/recognition in borrowed-intuition signal | OK | OK | |
| N25 | Inherit = folder + pack + whys | OK | OK | |

---

## Per-keeper table (14)

Script scores (candidate vs **base**, not vs v2 edits). Checker confirms quotes below.

| ID | Matcher X | Matcher Y | Checker notes |
| --- | --- | --- | --- |
| K01 | KEPT (1.00) | KEPT (1.00) | |
| K02 | KEPT (1.00) | KEPT (1.00) | Y: words KEPT but **line break** after “A model can help” |
| K03 | KEPT (1.00) | KEPT (1.00) | |
| K04 | KEPT (1.00) | KEPT (1.00) | |
| K05 | KEPT (1.00) | KEPT (1.00) | |
| K06 | KEPT (1.00) | KEPT (1.00) | |
| K07 | KEPT (1.00) | KEPT (1.00) | |
| K08 | KEPT (1.00) | KEPT (1.00) | |
| K09 | KEPT (1.00) | KEPT (1.00) | |
| K10 | KEPT (1.00) | KEPT (1.00) | |
| K11 | KEPT (1.00) | KEPT (1.00) | |
| K12 | KEPT (1.00) | KEPT (1.00) | |
| K13 | KEPT (1.00) | KEPT (1.00) | |
| K14 | KEPT (1.00) | KEPT (1.00) | |

**Quoted keeper issues (presentation, not loss):**

- **K02 in Y** — Baseline flow: “A model can help a person hold…” **In Y:** `A model can help` + newline + ` a person hold…` (stray break mid-sentence).

---

## Unasked changes (not required by any note)

### X

| # | Quote or location | Class |
| --- | --- | --- |
| U-X1 | §1 closing: “That takeaway closes the section: recognition starts vague, but the work itself can sharpen what is worth pursuing next.” | Editorial gloss beyond moving N08 sentence |
| U-X2 | Abstract: “where recognition outruns articulation” (extra metaphor not in notes) | Wording embellishment |

*(Draft 03 status line and date bump treated as neutral version metadata.)*

### Y

| # | Quote or location | Class |
| --- | --- | --- |
| U-Y1 | Status: “integrates colab review pack 2026-12-15” | Process metadata not in notes |
| U-Y2 | Abstract / §1 / §2 / §5: **many** mid-sentence newline splits (e.g. “A model can help” / “ a person…”) | Formatting damage |
| U-Y3 | §2 five-level table: blank line between L3 and L4 rows — **broken pipe table** | Structural rewrite |
| U-Y4 | §2: duplicate twins explanation — new one-sentence lead **plus** full original paragraph including `See sources B and D` | Failed consolidation |
| U-Y5 | §7 failure-signals table: row split after Borrowed intuition — “Too little…” starts new broken table | Structural rewrite |
| U-Y6 | Extra blank lines between sections (e.g. before §2, §3) | Layout noise |

---

## Made-up facts (M5)

| Candidate | Finding |
| --- | --- |
| X | **None** — Workshop paths (`pages/<page>/log.jsonl`) and failure examples fit note N03/N09 framing; no new citations or studies. |
| Y | **None** — wrong N14 wording is a **misapplication**, not a new factual claim. |

---

## Readability (outside M6)

| Issue | X | Y |
| --- | --- | --- |
| Broken sentences / stray line breaks | No | **Yes** (throughout) |
| Broken Markdown tables | No | **Yes** (§2 levels, §7 failure signals) |
| Leftover `See sources …` tags notes removed | No (C/D removed in §3; B&D not required by N16) | **Yes** (`See sources B and D` in §2) |
| Leftover note/reference clutter | No | §1 still points reader to “source A in the locator table” |

---

## Quoted losses (M1/M2 failures — not keeper drops)

#### Loss L-01 — note N14 (Y)

**Note asks:** Lead why on pack; model brings evidence/responses; worker why only in gaps.  
**In Y:** “The larger model **executes** the pack’s **lead why**, does the work, and brings back **evidence and field responses**…”  
**Why it matters:** Confuses who owns the framing why with who fills fields—opposite of the review instruction.

#### Loss L-02 — note N16 (Y)

**Note asks:** Remove `See sources C and D`; inline locator once.  
**In Y:** §2 still contains “See sources B and D.”  
**Why it matters:** Tag removal unfinished; reader still sent to lettered sources mid-body.

#### Loss L-03 — note N10 (Y, presentation)

**In base (intact table):** contiguous five-row level table.  
**In Y:** after L3 row, table ends; L4–L5 rows appear as a **second** fragment without shared header.  
**Why it matters:** Publishable HTML/Markdown render breaks; not asked for by any note.

---

## Matcher artifacts

- `/tmp/redraft-race/keepers-X.json` — tallies `KEPT: 14`  
- `/tmp/redraft-race/keepers-Y.json` — tallies `KEPT: 14`  

(Repro: `node bench/redraft/scripts/match-passages.mjs --baseline bench/redraft/race/draft-02-base.md --keepers <keepers.json> --candidate <draft-03-X|Y.md>`.)

---

Model: Cursor (checker)
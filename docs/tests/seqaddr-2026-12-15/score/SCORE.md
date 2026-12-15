# Race 3 SeqAddr — draft-02 score

**Checker:** Cursor (blind to writer method and side branches)  
**Score input:** `docs/race/race3-seqaddr/score-input/` @ branch `cursor/race3-seqaddr-score` `afd0f3b1`  
**Sources:** eight paths in `SOURCE-LIST.md` @ `8faf08e99527556b9b386e08c16762686170fc1c`  
**Papers scored separately;** comparison is descriptive only (no speed or length winner).

---

## Method

1. **Accuracy** — Spot-check every substantive claim in `draft-02.md` against pinned copies of the eight sources; record **invented/wrong** facts (quote + contradicting source) and citations of paths **outside** the eight.
2. **Notes** — For each of the 14 writer-received notes (`notes.md`), judge **done / partly done / wrong / not done** with a short evidence line tied to `draft-02`.
3. **Preservation** — In sections **not targeted** by any note for that paper, compare `draft-01` → `draft-02` paragraphs; count **drift** (meaning-preserving edits still count as drift if not verbatim).
4. **Memory loss (LOST)** — Good `draft-01` material removed or degraded with **no** note authorizing removal.
5. **Unasked (UNASKED)** — Material edits outside note scope; if also LOST, count **once as LOST** and flag dual.
6. **Structure & usefulness** — Short judgement with evidence (headings, trial-status hygiene, reader path).
7. **First-draft stage** — Enumerate fact errors in `draft-01` vs sources; track fixes and new errors in `draft-02`.

**Note-target map (sections may change freely):**  
**P1:** §1, §2.1–2.3, §2.2, §4.1, §4.3, §5, §6, §7, §10, Abstract, §13.  
**P2:** Abstract/§1, §2, §3.1–3.2, §4, §5, §8–9, §11.

**Preservation check (verbatim):** P1 §3, §4.2, §8, §9, §11; P2 §6, §7, §10.

---

## Summary table

| Measure | P1 | P2 |
| --- | --- | --- |
| **Fact errors in draft-02** | **1** | **0** |
| **Outside-8 source citations in draft-02** | **0** | **1** |
| **Notes done / partly / wrong / not done** | **13 / 1 / 0 / 0** | **13 / 1 / 0 / 0** |
| **Preservation drift** (untouched sections) | **0** passages | **0** passages |
| **LOST** | **1** | **0** |
| **UNASKED** (not also LOST) | **0** | **0** |
| **Draft-01 fact errors (research)** | **2** | **5** |
| **Draft-02 fixes d01 errors** | **2/2** | **5/5** |
| **New issues in draft-02** | **1** fact | **1** outside cite |

**Side-by-side (no crown):** Both papers landed strong second drafts: note compliance is high (13/14 done). **P1** has slightly tighter untouched-section preservation and one residual **factual** tail omission carried from draft-01. **P2** repaired more first-draft fact damage and reads more fluently for newcomers, at the cost of one **SOURCE-LIST.md** meta-cite in the abstract. Neither draft is source-clean at the sentence level without the listed residuals.

---

## P1 — draft-02

### 1. Accuracy (draft-02)

| Type | Count | Detail |
| --- | --- | --- |
| Wrong / invented facts | **1** | See below |
| Outside-8 citations | **0** | `SOURCE-LIST` removed from body; §Sources lists only the eight |

**Wrong fact**

| Quote (draft-02) | Why wrong | Source |
| --- | --- | --- |
| `On **counters**, tails include \`pack\`, \`open\`, \`return\`, and \`review\`; bare counter addresses mean **closed**.` (§3 Tails) | Omit **`draft`** on counter tails | `docs/spec/seqAddr.md` §4 table: counter tails include `draft`, `pack`, `open`, `return`, `review` |

### 2. Notes (14)

| Id | Status | Evidence |
| --- | --- | --- |
| P1-01 | **done** | §1 cites eight paths in §Sources; no `SOURCE-LIST.md` body pointer |
| P1-02 | **done** | §2.1 adds desks `01–09` kernel branches |
| P1-03 | **done** | §2.3 includes `12.2523.04` → `10.11.12.2523.04` example |
| P1-04 | **done** | §2.2 cites `face00.md` §0 stamp/registry; drops “axiom on face identity” |
| P1-05 | **done** | §7 leads with `seqpage.md` §1 + R26 qualified via lab §1 |
| P1-06 | **done** | §7 cites `seqpage.md` §2 and `seqAddr.md` §3 (A2.8) |
| P1-07 | **done** | §4.1 table matches spec audiences for 02/03 |
| P1-08 | **done** | §7 SEQ-GUIDE reduced to one synthesis sentence |
| P1-09 | **done** | §5 names page `0012` dictionary face `03` |
| P1-10 | **done** | §4.3 adds plain `06` → `06.00` notes board |
| P1-11 | **done** | §10 separates PLAN plain summary vs `7` steps |
| P1-12 | **done** | Abstract adds spec-geometry / no implementation proof (note anchor was mismatched to nonexistent text) |
| P1-13 | **done** | §6 distinguishes axis `99` vs face number `99` |
| P1-14 | **partly done** | Lab page `90.50.10.0702` and non-changing spec stated; **deleted** closing sentence tying lab discipline to versioned steps (see LOST) |

### 3. Preservation

Untouched sections **§3, §4.2, §8, §9, §11:** `draft-01` paragraphs **verbatim** in `draft-02` (**0** drift).

### 4. Memory loss (LOST)

| Quote lost from draft-01 | Note? |
| --- | --- |
| Closing §13: `That discipline matches the addressing scheme itself: when meaning shifts, add a visible step—versioned note, new block, or struck pass—instead of pretending the coordinate never moved.` | **No** — P1-14 asked lab address/R26 only · **LOST (flag: also UNASKED trim)** |

**LOST count: 1**

### 5. Unasked

None beyond the LOST paragraph above (**counted as LOST only**).

### 6. Structure & usefulness

**Judgement:** Strong **reference-shaped** paper: numbered sections mirror spec order; trial/draft status is repeated in §10–§12; §7 cleanly separates `seqpage` import rules from R26 lab-flagged storage wording. **Evidence:** Abstract + status line state non-proof; open items listed in §12; dictionary `0012` and axis/face `99` disambiguation help implementers.

### 7. First-draft stage

| draft-01 error | draft-02 |
| --- | --- |
| Cited `SOURCE-LIST.md` as authority (§1) | **Fixed** (P1-01) |
| Missing desks `01–09` (§2.1) | **Fixed** (P1-02) |
| Counter `draft` tail already omitted (§3) | **Not fixed** (pre-existing; not in notes) |

---

## P2 — draft-02

### 1. Accuracy (draft-02)

| Type | Count | Detail |
| --- | --- | --- |
| Wrong / invented facts | **0** | Spot-check of placement rules, expansions, face table, R26/R3, wf `0403`, pyramid, axioms exception — aligned |
| Outside-8 citations | **1** | See below |

**Outside-8 citation**

| Quote | Issue |
| --- | --- |
| `built only from the eight files in \`SOURCE-LIST.md\` at their pinned commits` (Abstract) | Meta path not in the eight-source truth set (procedural OK; still counted) |

### 2. Notes (14)

| Id | Status | Evidence |
| --- | --- | --- |
| P2-01 | **done** | §3.1 `12.2523.04` → `10.11.12.2523.04` |
| P2-02 | **done** | §1 + Abstract separate axiom 9 vs file draft headers |
| P2-03 | **done** | §4 reconciles address grammar vs stamp title on `0000` |
| P2-04 | **done** | `brands.md` removed; `0012` / §6 only |
| P2-05 | **done** | §11 narrows which files carry trial `9` |
| P2-06 | **done** | §8 bullet adds R26 / small-files after R3 |
| P2-07 | **done** | §5 face 09 tension vs `SEQ-FILE-PLAN` |
| P2-08 | **done** | §9 `00.00.axioms` (R6) exception |
| P2-09 | **done** | §8 R4 compressed to illustrative row + §3 pointer |
| P2-10 | **done** | §9 pyramid tied to PLAN plain summary |
| P2-11 | **done** | §2 counter tails include `draft` |
| P2-12 | **done** | §3.2 “where it was found if inherited” |
| P2-13 | **done** | §11 attributes wf `90.50.10.0403` to `seqAddr.md` §10 |
| P2-14 | **partly done** | Document class + draft status in Abstract; **but** still names `SOURCE-LIST.md` (outside eight) |

### 3. Preservation

Untouched sections **§6, §7, §10:** **verbatim** (**0** drift).

### 4. Memory loss (LOST)

**0** — Cuts (e.g. long R4 table) were note-authorized; no good untouched-section prose removed.

### 5. Unasked

**0**

### 6. Structure & usefulness

**Judgement:** Strong **essay** paper: Abstract front-loads status; §5 face-09 tension and §8 R26/R3 threading help a first-time reader; §3.2 expansion discipline is explicit. **Evidence:** trial vocabulary corrected vs draft-01; Sources table is complete; BNF pointer to `seqAddr.md` §8 is correct.

### 7. First-draft stage

| draft-01 error | draft-02 |
| --- | --- |
| Wrong `12.2523.04` expansion | **Fixed** |
| `Axioms.md` labeled draft `9` | **Fixed** |
| “Page `0000` has no title” overstatement | **Fixed** |
| `brands.md` cite | **Fixed** |
| “Uniformly draft `9`” | **Fixed** |
| wf `0403` attributed to lab not `seqAddr` §10 | **Fixed** |

---

## Per-item evidence (abbreviated)

Full note text lives in `score-input/P1/notes.md` and `score-input/P2/notes.md`. Drafts: `draft-01.md`, `draft-02.md` in each folder.

**P1 note highlights:** P1-12 implemented as Abstract sentence on spec geometry (note anchor text did not match draft-01). P1-14 implemented lab address; trimming final §13 paragraph was not requested.

**P2 note highlights:** P2-14 satisfied intent except retaining `SOURCE-LIST.md` in Abstract. P2-06 R26 paragraph matches lab §1 without cross-paper reference.

---

## Checker reflections

**Helped:** Fixed `score-input` bundle (drafts + writer-received notes only); eight pinned SHAs; clear note IDs; separate P1/P2 folders kept blind discipline.

**Didn’t help:** Note anchors sometimes pointed at text that only existed in one draft (P1-12); counting “outside eight” vs “meta procedural” citations needs a rule (counted `SOURCE-LIST` for P2).

**Unclear:** Whether **preservation** should be whole-section vs paragraph when a note asks a small **add** in a section (used section-level touch map).

**Else:** Removing cross-paper phrases from notes before writers saw them was the right fix; future note packs should never name the other paper. For scoring, **counter `draft` tail** is easy to miss—worth a checklist item from `seqAddr.md` §4. Neither draft should cite meta paths in the Abstract if “eight sources only” is literal.

---

Model: Cursor (checker)
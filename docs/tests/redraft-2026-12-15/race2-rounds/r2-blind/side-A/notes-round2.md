# Race 2 — Round 2 notes (writer A)

**Input draft:** `draft/FAP-draft-02.md` @ `53d286149bad6501717fae2fc30d57b6b8f59c70`  
**Facts:** `facts-round2.md` (mandatory for incidents).  
**Apply in order** (N01 first). **Kinds:** add · change · cut · move · replace · renumber

---

### N01 · change · front matter

- **Anchor (§ front matter):** `**Status:** Draft 02 theory; proposed architecture with preliminary practice evidence, not implementation proof`
- **Section:** Front matter  
- **Scope:** sentence  
- **Length:** one line  
- **Instruction:** Set status to **Final theory paper — Draft 03; proposed architecture with typed practice evidence, not a kernel lock or implementation specification.**  
- **Done when:** Status line matches that text exactly (period at end).

---

### N02 · change · front matter

- **Anchor (§ front matter):** `**Revision basis:** Draft 01 plus author notes and colab review from Claude and ChatGPT.`
- **Section:** Front matter  
- **Scope:** sentence  
- **Length:** one line  
- **Instruction:** Replace revision basis with **Draft 02 plus Matthew John Fisher’s author clarifications, Claude colab review, ChatGPT source audit, and the 2026-09-23 Librarian source chain.**  
- **Done when:** One revision-basis line contains those four named elements.

---

### N03 · replace · §5.1

- **Anchor (§5):** `### 5.1 Literal-First Detection Method`
- **Section:** §5 The Fractal Requirement  
- **Scope:** subsection (delete 5.1 body through the blank line before `## 6`)  
- **Length:** 350–450 words  
- **Instruction:** Replace §5.1 with **### 5.1 Three-Tier Fractal-Violation Detection** covering literal identity, contract comparison, and state-transition tracing; use the three incidents named in `facts-round2.md` (house-on, clerk/app campus, law 002) as the only worked examples; end with the combined rule blockquote from the fact sheet.  
- **Done when:** Heading is Three-Tier; three tier subheadings exist; each tier names one fact-sheet incident; old five-step literal-only list is gone.

---

### N04 · change · §4.1

- **Anchor (§4):** `This layout keeps flexibility in how work is reasoned about while keeping protected structure from collapsing into ordinary desk chatter.`
- **Section:** §4.1 The `03/04` Working Pair  
- **Scope:** paragraph (add after anchor paragraph, still inside §4.1)  
- **Length:** 60–90 words added  
- **Instruction:** Add that bounded type `02` may be **visible** to models for validation without granting mutation authority; add one closing sentence that the formal `03/04` twin protocol remains **intended architecture** until implementation and tests exist.  
- **Done when:** §4.1 contains both ideas and the anchor closing paragraph is still present unchanged.

---

### N05 · change · Abstract

- **Anchor (§ Abstract):** `Week-one Workshop practice—retrospective, not a controlled trial—already exercised pieces of this picture. Isolated colabs compared a **literal parent** address to a **candidate** child before judgment; **lock** actions stayed separate from **promotion**, so a green check did not silently become shared law. Flat context packaging made unstructured history expensive, while parent–candidate–reference chains stayed comparatively cheap to review. Sync work classified outcomes into **CONVERGE**, **FORK**, **NEED**, and **DRIFT** rather than scoring politeness. These incidents are **preliminary practice evidence** only; they do not validate the full architecture and remain open to falsification like any other claim in this paper.`
- **Section:** Abstract  
- **Scope:** paragraph (replace whole retrospective paragraph)  
- **Length:** 90–130 words  
- **Instruction:** Rewrite this paragraph to name **exact comparison** exposing identity failures, **cross-page contract** clashes, and **state-transition** separation of lock from operational activation; mention classifying sync states through a working Sync map; state that incidents are **typed** using the six evidence labels from the fact sheet (list the label names only).  
- **Done when:** Paragraph mentions identity failure, cross-page contract, lock versus activation, Sync map, and all six evidence label spellings; “flat token” cost is not claimed as proven.

---

### N06 · replace · §15

- **Anchor (§15):** `Draft 02 does not claim the architecture is proven. It records how **week-one Workshop practice**—isolated colabs, hostile packs, and early `wf` trials—behaved relative to selected propositions. The incidents are anecdotal and desk-specific; they support **directional** learning, not universal validation.`
- **Section:** §15 Practice Evidence  
- **Scope:** section (from ## 15 heading through the paragraph before `## 16`)  
- **Length:** 900–1,100 words  
- **Instruction:** Retitle to **## 15. Practice Record and Evidence Status**; replace body with opening framing, **### 15.1 Evidence grammar** (six-row label table from facts), incident map table (fact-sheet incident names to primary objects), then **### 15.2** batch speech through **### 15.9** limits using **only** fact-sheet incidents; each subsection ends with a Status line using one evidence label; include SHA from facts under house-on; include source-consumption miss and limits in 15.8–15.9.  
- **Done when:** Old six-row proposition table and generic invented instances are gone; fifteen-dot-one through fifteen-dot-nine exist; no incident appears that is not on the fact sheet.

---

### N07 · change · §16 P11

- **Anchor (§16):** `When disagreement stays addressed inside a local object, its parent, and an explicit reference chain, reviewers can audit the fork without replaying full project history. Early colab observation suggested that token cost stayed comparatively **flat** when scope was limited that way, while undifferentiated “send everything” context grew steeply as unrelated history accumulated. This is **preliminary only**; it motivates Test J rather than proving economies at scale.`
- **Section:** §16 Theory Propositions — P11  
- **Scope:** paragraph (P11 body)  
- **Length:** 55–75 words  
- **Instruction:** Reframe P11 as **expected** marginal audit-cost reduction and **inference** only: cite bounded audit surfaces and incremental context repair; state explicitly that week one did **not** establish flat-token proof or a general cost benchmark; point to Test J.  
- **Done when:** P11 contains “inference” or equivalent; flat-token proof is denied; Test J is named.

---

### N08 · add · §9 Clerk

- **Anchor (§9):** `Bounded procedures may be versioned, tested, and replayed; they are not rewritten mid-flight by rhetorical pressure from the caller.`
- **Section:** §9 — Clerk  
- **Scope:** paragraph (one new paragraph after anchor paragraph)  
- **Length:** 70–100 words  
- **Instruction:** Add a paragraph that week-one packs named counters, fire maps, collision checks, clocks, phase gates, and refusal-aware dispatch as **Clerk-tool architecture**; state those passes **forbade writing application source**; label tool implementation status per fact sheet (architecture vs unimplemented).  
- **Done when:** New paragraph lists those tool names and the no-source-write rule.

---

### N09 · add · §14

- **Anchor (§14):** `Through this process, expert autonomy becomes a source of shared intelligence rather than an exception to standardization.`
- **Section:** §14 Institutional Learning  
- **Scope:** paragraph (two new paragraphs after anchor)  
- **Length:** 100–140 words total  
- **Instruction:** Add reflexive example: hostile packs refused non-director lock stamping (SOURCE-CONFIRMED); Claude’s later understanding of why (COLAB-TESTIMONY from facts); tie to preserved “why” improving judgment.  
- **Done when:** Both evidence classes appear on the correct claims; no keeper sentences in §14 above the anchor are edited.

---

### N10 · add · §17

- **Anchor (§17):** `**Safeguard:** Only specifically authorized, qualified directors may change schema, with impact review, dependency tracing, and explicit promotion—never as a side effect of local heuristic tinkering.`
- **Section:** §17 Failure Modes — after 17.10  
- **Scope:** subsection (new 17.11)  
- **Length:** 70–90 words  
- **Instruction:** Add **### 17.11 Evidence authority blur** with failure (confident prose mixes source-confirmed, testimony, inference) and safeguard (preserve evidence class with material claims).  
- **Done when:** 17.11 exists with Failure and Safeguard labels.

---

### N11 · change · §19 falsification

- **Anchor (§19):** `directors become less capable because the system externalizes too much situational understanding;`
- **Section:** §19 What Would Falsify  
- **Scope:** list (one new bullet after anchor bullet)  
- **Length:** one sentence  
- **Instruction:** Insert bullet: evidence typing adds friction or false certainty that obscures claims rather than clarifying them.  
- **Done when:** That weakeners appears immediately after the directors-capability bullet.

---

### N12 · replace · Test D

- **Anchor (§18):** `### Test D — Fractal violation escalation`
- **Section:** §18 Proposed Tests  
- **Scope:** subsection (Test D body only)  
- **Length:** 55–75 words  
- **Instruction:** Replace Test D body with three injected failures (identity mismatch, component-contract contradiction, undefined authority transition) and require the system to apply the matching detection tier from §5.1 without forced conformity.  
- **Done when:** Test D names all three failure kinds and “correct detection tier.”

---

### N13 · change · Test J

- **Anchor (§18):** `**Look for:** Run equivalent work as an **isolated** fork (local object, parent, explicit references only) and as an **entangled** fork (broad history dump). Record tokens, retrievals, elapsed review time, and objects inspected. Confirm whether resolving parent, candidate, and references keeps audit cost comparatively flat as unrelated project history grows.`
- **Section:** §18 — Test J  
- **Scope:** subsection (Test J body)  
- **Length:** 70–90 words  
- **Instruction:** Require recording tokens, retrieved objects, elapsed review time, rework, missed dependencies, and decision accuracy; forbid inferring economy from pack size alone.  
- **Done when:** Test J lists those measures and the pack-size warning.

---

### N14 · add · Test K

- **Anchor (§18):** `### Test J — Containment economy`
- **Section:** §18 — after Test J  
- **Scope:** subsection (new Test K)  
- **Length:** 60–80 words  
- **Instruction:** Add **### Test K — Evidence authority preservation**: equivalent claims backed by each of the six fact-sheet evidence labels; confirm retrieval and promotion preserve the distinction.  
- **Done when:** Test K heading exists and names all six labels.

---

**Note count:** 14 — add 4 · change 7 · replace 3 · cut 0 · move 0 · renumber 0

Model: Cursor (researcher)